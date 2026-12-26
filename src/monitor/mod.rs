mod battery;
mod cpu;
mod gpu;
mod memory;
mod network;
mod pdh;
mod power;
mod processes;
mod storage;

use crate::config::AppConfig;
use crate::model::{
    BatterySnapshot, GpuSnapshot, MetricHistory, PowerSnapshot, SystemSnapshot,
};
use battery::BatteryMonitor;
use cpu::CpuMonitor;
use gpu::GpuMonitor;
use memory::MemoryMonitor;
use network::NetworkMonitor;
use power::PowerMonitor;
use processes::ProcessMonitor;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use storage::StorageMonitor;

pub use processes::{
    group_processes, matches_query, set_priority, sort_processes, suspend_or_resume,
    terminate_pids, PriorityChoice, ProcessGroup, ProcessSortBy,
};

pub(crate) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[derive(Clone, Debug)]
pub struct MonitoringSettings {
    pub refresh_interval_ms: u64,
    pub low_end_mode: bool,
    pub enable_cpu: bool,
    pub enable_ram: bool,
    pub enable_gpu: bool,
    pub enable_network: bool,
    pub enable_storage: bool,
    pub enable_battery: bool,
    pub enable_processes: bool,
    pub enable_power: bool,
    pub selected_network_adapter_id: String,
}

impl Default for MonitoringSettings {
    fn default() -> Self {
        Self {
            refresh_interval_ms: 1000,
            low_end_mode: false,
            enable_cpu: true,
            enable_ram: true,
            enable_gpu: true,
            enable_network: true,
            enable_storage: true,
            enable_battery: true,
            enable_processes: true,
            enable_power: true,
            selected_network_adapter_id: "auto".to_string(),
        }
    }
}

impl MonitoringSettings {
    pub fn from_config(cfg: &AppConfig) -> Self {
        Self {
            refresh_interval_ms: cfg.refresh_interval_ms,
            low_end_mode: cfg.low_end_mode,
            enable_cpu: cfg.enable_cpu,
            enable_ram: cfg.enable_ram,
            enable_gpu: cfg.enable_gpu,
            enable_network: cfg.enable_network,
            enable_storage: cfg.enable_storage,
            enable_battery: cfg.enable_battery,
            enable_processes: cfg.enable_processes,
            enable_power: cfg.enable_power,
            selected_network_adapter_id: cfg.selected_network_adapter_id.clone(),
        }
    }

    pub fn effective_interval_ms(&self) -> u64 {
        let base = self.refresh_interval_ms.clamp(250, 10_000);
        if self.low_end_mode {
            base.max(2000)
        } else {
            base
        }
    }
}

#[derive(Clone, Debug)]
pub struct AlertThresholds {
    pub enabled: bool,
    pub cpu_threshold_pct: u32,
    pub ram_threshold_pct: u32,
    pub temp_threshold_c: u32,
    pub battery_low_pct: u32,
    pub sustain_seconds: u32,
}

impl Default for AlertThresholds {
    fn default() -> Self {
        Self::from_config(&AppConfig::default())
    }
}

impl AlertThresholds {
    pub fn from_config(cfg: &AppConfig) -> Self {
        Self {
            enabled: cfg.alerts.enabled,
            cpu_threshold_pct: cfg.alerts.cpu_threshold_pct.clamp(50, 99),
            ram_threshold_pct: cfg.alerts.ram_threshold_pct.clamp(50, 99),
            temp_threshold_c: cfg.alerts.temp_threshold_c.clamp(55, 105),
            battery_low_pct: cfg.alerts.battery_low_pct.clamp(5, 50),
            sustain_seconds: cfg.alerts.sustain_seconds.clamp(1, 60),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SustainTracker {
    cpu_ms: i64,
    ram_ms: i64,
    temp_ms: i64,
    bat_ms: i64,
    last_eval_ms: i64,
}

impl SustainTracker {
    pub fn reset(&mut self) {
        self.cpu_ms = 0;
        self.ram_ms = 0;
        self.temp_ms = 0;
        self.bat_ms = 0;
        self.last_eval_ms = 0;
    }

    pub fn evaluate(
        &mut self,
        snap: &mut SystemSnapshot,
        cfg: &AlertThresholds,
        now_ms: i64,
        fallback_interval_ms: u64,
    ) {
        snap.alert_active = false;
        snap.alert_summary.clear();
        if !cfg.enabled {
            self.reset();
            return;
        }

        let raw_dt = if self.last_eval_ms > 0 && now_ms > self.last_eval_ms {
            now_ms - self.last_eval_ms
        } else {
            fallback_interval_ms as i64
        };
        let dt = raw_dt.clamp(200, 10_000);
        self.last_eval_ms = now_ms;

        let cpu_pct = snap.cpu.utilization_pct;
        let ram_pct = snap.memory.utilization_pct;
        let mut max_temp = snap.cpu.temperature_c.unwrap_or(0.0);
        if let Some(gpu_temp) = snap.gpu.primary().and_then(|g| g.temperature_c) {
            max_temp = max_temp.max(gpu_temp);
        }
        let low_bat = snap.battery.present
            && !snap.battery.ac_online
            && snap.battery.percentage <= cfg.battery_low_pct as f64;

        if cpu_pct >= cfg.cpu_threshold_pct as f64 {
            self.cpu_ms += dt;
        } else {
            self.cpu_ms = 0;
        }
        if ram_pct >= cfg.ram_threshold_pct as f64 {
            self.ram_ms += dt;
        } else {
            self.ram_ms = 0;
        }
        if max_temp >= cfg.temp_threshold_c as f64 && max_temp > 0.0 {
            self.temp_ms += dt;
        } else {
            self.temp_ms = 0;
        }
        if low_bat {
            self.bat_ms += dt;
        } else {
            self.bat_ms = 0;
        }

        let required = cfg.sustain_seconds.max(1) as i64 * 1000;
        let mut messages: Vec<String> = Vec::new();
        if self.cpu_ms >= required {
            messages.push(format!("CPU at {}%", (cpu_pct + 0.5) as i64));
        }
        if self.ram_ms >= required {
            messages.push(format!("RAM at {}%", (ram_pct + 0.5) as i64));
        }
        if self.temp_ms >= required {
            messages.push(format!("Temp at {}°C", (max_temp + 0.5) as i64));
        }
        if self.bat_ms >= required {
            messages.push(format!(
                "Battery low ({}%)",
                (snap.battery.percentage + 0.5) as i64
            ));
        }
        if !messages.is_empty() {
            snap.alert_active = true;
            snap.alert_summary = messages.join(" • ");
        }
    }
}

pub struct Collector {
    cpu: CpuMonitor,
    memory: MemoryMonitor,
    gpu: GpuMonitor,
    network: NetworkMonitor,
    storage: StorageMonitor,
    battery: BatteryMonitor,
    processes: ProcessMonitor,
    power: PowerMonitor,
    history: MetricHistory,
}

impl Collector {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            cpu: CpuMonitor::new(),
            memory: MemoryMonitor::new(),
            gpu: GpuMonitor::new(),
            network: NetworkMonitor::new(data_dir),
            storage: StorageMonitor::new(),
            battery: BatteryMonitor::new(),
            processes: ProcessMonitor::new(),
            power: PowerMonitor::new(),
            history: MetricHistory::default(),
        }
    }

    pub fn sample(&mut self, settings: &MonitoringSettings) -> SystemSnapshot {
        let timestamp_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        let mut snap = SystemSnapshot {
            timestamp_ms,
            ..Default::default()
        };

        if settings.enable_cpu {
            self.cpu.sample(&mut snap.cpu);
        }
        if settings.enable_ram {
            self.memory.sample(&mut snap.memory);
        }
        if settings.enable_gpu {
            self.gpu.sample(&mut snap.gpu);
        } else {
            snap.gpu = GpuSnapshot::default();
        }
        if settings.enable_network {
            self.network
                .sample(&mut snap.network, &settings.selected_network_adapter_id);
        }
        if settings.enable_storage {
            self.storage.sample(&mut snap.storage);
        }
        if settings.enable_battery {
            self.battery.sample(&mut snap.battery);
        } else {
            snap.battery = BatterySnapshot::default();
        }
        if settings.enable_power {
            self.power.sample(&mut snap.power, &snap.gpu, &snap.battery);
            snap.cpu.package_power_watts = snap.power.cpu_package_watts;
        } else {
            snap.power = PowerSnapshot::default();
        }
        if settings.enable_processes {
            self.processes.sample(&mut snap.processes);
        }

        let gpu_pct = snap.primary_gpu_utilization().unwrap_or(0.0);
        self.history.record(
            snap.cpu.utilization_pct as f32,
            snap.memory.utilization_pct as f32,
            gpu_pct as f32,
            (snap.network.down_bytes_per_sec / 1024.0) as f32,
            (snap.network.up_bytes_per_sec / 1024.0) as f32,
            snap.storage.active_time_pct as f32,
            if snap.battery.present {
                snap.battery.percentage as f32
            } else {
                0.0
            },
            snap.power.cpu_package_watts.unwrap_or(0.0) as f32,
            snap.power.gpu_watts.unwrap_or(0.0) as f32,
            snap.power.total_system_watts.unwrap_or(0.0) as f32,
        );
        snap.history = self.history.clone();
        snap
    }
}

struct Shared {
    latest: RwLock<SystemSnapshot>,
    settings: Mutex<MonitoringSettings>,
    alerts: Mutex<AlertThresholds>,
    stop: AtomicBool,
    immediate: AtomicBool,
    version: Mutex<u64>,
    cv: Condvar,
}

pub struct Monitor {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Monitor {
    pub fn start(
        settings: MonitoringSettings,
        alerts: AlertThresholds,
        data_dir: &Path,
    ) -> Self {
        let shared = Arc::new(Shared {
            latest: RwLock::new(SystemSnapshot::default()),
            settings: Mutex::new(settings),
            alerts: Mutex::new(alerts),
            stop: AtomicBool::new(false),
            immediate: AtomicBool::new(false),
            version: Mutex::new(0),
            cv: Condvar::new(),
        });
        let worker_shared = Arc::clone(&shared);
        let dir = data_dir.to_path_buf();
        let thread = thread::Builder::new()
            .name("byteon-monitor".to_string())
            .spawn(move || worker_loop(worker_shared, &dir))
            .expect("spawn monitoring worker");
        Self {
            shared,
            thread: Some(thread),
        }
    }

    pub fn snapshot(&self) -> SystemSnapshot {
        self.shared
            .latest
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn sequence(&self) -> u64 {
        self.shared
            .latest
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .sequence
    }

    pub fn update_settings(&self, settings: MonitoringSettings) {
        {
            let mut guard = self
                .shared
                .settings
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            *guard = settings;
        }
        self.bump_version();
    }

    pub fn update_alerts(&self, alerts: AlertThresholds) {
        let mut guard = self.shared.alerts.lock().unwrap_or_else(|e| e.into_inner());
        *guard = alerts;
    }

    pub fn request_immediate(&self) {
        self.shared.immediate.store(true, Ordering::Release);
        let _guard = self.shared.version.lock().unwrap_or_else(|e| e.into_inner());
        self.shared.cv.notify_all();
    }

    fn bump_version(&self) {
        let mut version = self.shared.version.lock().unwrap_or_else(|e| e.into_inner());
        *version = version.wrapping_add(1);
        self.shared.cv.notify_all();
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        self.shared.immediate.store(true, Ordering::Release);
        {
            let _version = self.shared.version.lock().unwrap_or_else(|e| e.into_inner());
            self.shared.cv.notify_all();
        }
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

fn worker_loop(shared: Arc<Shared>, data_dir: &Path) {
    let mut collector = Collector::new(data_dir);

    // Prime delta-based collectors (CPU, disk, network, processes), then take
    // the first published sample shortly after so the window opens with data.
    {
        let settings = shared.settings.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let _ = collector.sample(&settings);
    }
    let prime_deadline = Instant::now() + Duration::from_millis(300);
    while Instant::now() < prime_deadline && !shared.stop.load(Ordering::Acquire) {
        thread::sleep(Duration::from_millis(25));
    }

    let mut sequence = 0u64;
    let mut sustain = SustainTracker::default();

    while !shared.stop.load(Ordering::Acquire) {
        let settings = shared.settings.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let alerts = shared.alerts.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let mut snap = collector.sample(&settings);
        let sample_time_ms = snap.timestamp_ms;
        sustain.evaluate(&mut snap, &alerts, sample_time_ms, settings.refresh_interval_ms);
        sequence += 1;
        snap.sequence = sequence;
        {
            let mut latest = shared.latest.write().unwrap_or_else(|e| e.into_inner());
            *latest = snap;
        }

        let deadline = Instant::now() + Duration::from_millis(settings.effective_interval_ms());
        let mut version = shared.version.lock().unwrap_or_else(|e| e.into_inner());
        let observed = *version;
        loop {
            if shared.stop.load(Ordering::Acquire) {
                break;
            }
            if shared.immediate.swap(false, Ordering::AcqRel) {
                break;
            }
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let (guard, _) = shared
                .cv
                .wait_timeout(version, deadline.saturating_duration_since(now))
                .unwrap_or_else(|e| e.into_inner());
            version = guard;
            if *version != observed {
                break;
            }
        }
    }
    // NetworkMonitor::drop flushes persisted totals when the collector leaves scope.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alert_config(enabled: bool, sustain: u32) -> AlertThresholds {
        AlertThresholds {
            enabled,
            cpu_threshold_pct: 90,
            ram_threshold_pct: 90,
            temp_threshold_c: 85,
            battery_low_pct: 20,
            sustain_seconds: sustain,
        }
    }

    #[test]
    fn alert_needs_to_be_sustained() {
        let mut tracker = SustainTracker::default();
        let cfg = alert_config(true, 3);
        let mut snap = SystemSnapshot::default();
        snap.cpu.utilization_pct = 95.0;

        // First tick uses the fallback interval, so each tick adds 1000 ms.
        tracker.evaluate(&mut snap, &cfg, 1_000, 1000);
        tracker.evaluate(&mut snap, &cfg, 2_000, 1000);
        assert!(!snap.alert_active);
        assert_eq!(tracker.cpu_ms, 2000);

        tracker.evaluate(&mut snap, &cfg, 3_000, 1000);
        assert!(snap.alert_active);
        assert!(snap.alert_summary.contains("CPU at 95%"));
    }

    #[test]
    fn alert_resets_when_usage_drops() {
        let mut tracker = SustainTracker::default();
        let cfg = alert_config(true, 2);
        let mut snap = SystemSnapshot::default();
        snap.cpu.utilization_pct = 95.0;
        tracker.evaluate(&mut snap, &cfg, 1_000, 1000);
        tracker.evaluate(&mut snap, &cfg, 2_000, 1000);
        assert!(snap.alert_active);

        snap.cpu.utilization_pct = 10.0;
        tracker.evaluate(&mut snap, &cfg, 3_000, 1000);
        assert!(!snap.alert_active);
        assert!(snap.alert_summary.is_empty());
        assert_eq!(tracker.cpu_ms, 0);
    }

    #[test]
    fn low_battery_alert_only_on_battery_power() {
        let mut tracker = SustainTracker::default();
        let cfg = alert_config(true, 1);
        let mut snap = SystemSnapshot::default();
        snap.battery.present = true;
        snap.battery.ac_online = false;
        snap.battery.percentage = 15.0;
        tracker.evaluate(&mut snap, &cfg, 1_000, 1000);
        assert!(snap.alert_active);
        assert!(snap.alert_summary.contains("Battery low (15%)"));

        snap.battery.ac_online = true;
        tracker.evaluate(&mut snap, &cfg, 2_000, 1000);
        assert!(!snap.alert_active);
    }

    #[test]
    fn disabled_alerts_do_not_fire() {
        let mut tracker = SustainTracker::default();
        let cfg = alert_config(false, 1);
        let mut snap = SystemSnapshot::default();
        snap.cpu.utilization_pct = 99.0;
        snap.memory.utilization_pct = 99.0;
        tracker.evaluate(&mut snap, &cfg, 1_000, 1000);
        tracker.evaluate(&mut snap, &cfg, 2_000, 1000);
        assert!(!snap.alert_active);
        assert_eq!(tracker.cpu_ms, 0);
    }

    #[test]
    fn effective_interval_obeys_low_end_mode() {
        let mut s = MonitoringSettings::default();
        s.refresh_interval_ms = 500;
        assert_eq!(s.effective_interval_ms(), 500);
        s.low_end_mode = true;
        assert_eq!(s.effective_interval_ms(), 2000);
        s.refresh_interval_ms = 20_000;
        s.low_end_mode = false;
        assert_eq!(s.effective_interval_ms(), 10_000);
    }
}
