use std::collections::VecDeque;

pub const HISTORY_CAPACITY: usize = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize)]
pub enum MetricKind {
    Cpu,
    Ram,
    Gpu,
    Network,
    Battery,
    Storage,
    Power,
}

impl MetricKind {
    pub const ALL: [MetricKind; 7] = [
        MetricKind::Cpu,
        MetricKind::Ram,
        MetricKind::Gpu,
        MetricKind::Network,
        MetricKind::Battery,
        MetricKind::Storage,
        MetricKind::Power,
    ];

    pub fn id(self) -> &'static str {
        match self {
            MetricKind::Cpu => "cpu",
            MetricKind::Ram => "ram",
            MetricKind::Gpu => "gpu",
            MetricKind::Network => "network",
            MetricKind::Battery => "battery",
            MetricKind::Storage => "storage",
            MetricKind::Power => "power",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            MetricKind::Cpu => "CPU",
            MetricKind::Ram => "RAM",
            MetricKind::Gpu => "GPU",
            MetricKind::Network => "NET",
            MetricKind::Battery => "BAT",
            MetricKind::Storage => "DISK",
            MetricKind::Power => "PWR",
        }
    }

    pub fn full_name(self) -> &'static str {
        match self {
            MetricKind::Cpu => "Processor (CPU)",
            MetricKind::Ram => "Memory (RAM)",
            MetricKind::Gpu => "Graphics (GPU)",
            MetricKind::Network => "Network",
            MetricKind::Battery => "Battery",
            MetricKind::Storage => "Storage",
            MetricKind::Power => "Power",
        }
    }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct CpuSnapshot {
    pub model_name: String,
    pub physical_cores: u32,
    pub logical_cores: u32,
    pub utilization_pct: f64,
    pub frequency_mhz: f64,
    pub base_frequency_mhz: f64,
    pub temperature_c: Option<f64>,
    pub package_power_watts: Option<f64>,
    pub per_core_pct: Vec<f64>,
    pub per_core_mhz: Vec<f64>,
}

impl Default for CpuSnapshot {
    fn default() -> Self {
        Self {
            model_name: "Processor".to_string(),
            physical_cores: 0,
            logical_cores: 0,
            utilization_pct: 0.0,
            frequency_mhz: 0.0,
            base_frequency_mhz: 0.0,
            temperature_c: None,
            package_power_watts: None,
            per_core_pct: Vec::new(),
            per_core_mhz: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct MemorySnapshot {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub utilization_pct: f64,
    pub commit_total_bytes: u64,
    pub commit_used_bytes: u64,
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct GpuDeviceSnapshot {
    pub name: String,
    pub luid_low: u32,
    pub luid_high: i32,
    pub utilization_pct: f64,
    pub dedicated_total_bytes: u64,
    pub dedicated_used_bytes: u64,
    pub shared_used_bytes: u64,
    pub memory_utilization_pct: f64,
    pub temperature_c: Option<f64>,
    pub core_clock_mhz: Option<f64>,
    pub memory_clock_mhz: Option<f64>,
    pub power_watts: Option<f64>,
    pub power_limit_watts: Option<f64>,
    pub power_source: String,
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct GpuSnapshot {
    pub adapters: Vec<GpuDeviceSnapshot>,
    pub primary_index: usize,
}

impl GpuSnapshot {
    pub fn primary(&self) -> Option<&GpuDeviceSnapshot> {
        if self.adapters.is_empty() {
            None
        } else {
            self.adapters
                .get(self.primary_index)
                .or_else(|| self.adapters.first())
        }
    }
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct NetworkAdapterInfo {
    pub id: String,
    pub friendly_name: String,
    pub description: String,
    pub link_speed_bps: u64,
    pub down_bytes_per_sec: f64,
    pub up_bytes_per_sec: f64,
    pub session_down_bytes: u64,
    pub session_up_bytes: u64,
    pub is_up: bool,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct NetworkSnapshot {
    pub active_adapter_id: String,
    pub active_adapter_name: String,
    pub down_bytes_per_sec: f64,
    pub up_bytes_per_sec: f64,
    pub session_down_bytes: u64,
    pub session_up_bytes: u64,
    pub total_down_bytes: u64,
    pub total_up_bytes: u64,
    pub adapters: Vec<NetworkAdapterInfo>,
}

impl Default for NetworkSnapshot {
    fn default() -> Self {
        Self {
            active_adapter_id: "auto".to_string(),
            active_adapter_name: "All Active Adapters".to_string(),
            down_bytes_per_sec: 0.0,
            up_bytes_per_sec: 0.0,
            session_down_bytes: 0,
            session_up_bytes: 0,
            total_down_bytes: 0,
            total_up_bytes: 0,
            adapters: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct StorageVolumeInfo {
    pub root_path: String,
    pub label: String,
    pub file_system: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub used_bytes: u64,
    pub used_pct: f64,
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct StorageSnapshot {
    pub active_time_pct: f64,
    pub read_bytes_per_sec: f64,
    pub write_bytes_per_sec: f64,
    pub primary_temp_c: Option<f64>,
    pub volumes: Vec<StorageVolumeInfo>,
    pub total_capacity_bytes: u64,
    pub total_free_bytes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize)]
pub enum BatteryState {
    #[default]
    NotPresent,
    Discharging,
    Charging,
    FullOnAc,
    Unknown,
}

impl BatteryState {
    pub fn label(self) -> &'static str {
        match self {
            BatteryState::NotPresent => "Not present",
            BatteryState::Discharging => "Discharging",
            BatteryState::Charging => "Charging",
            BatteryState::FullOnAc => "On AC power",
            BatteryState::Unknown => "Unknown",
        }
    }
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct BatterySnapshot {
    pub present: bool,
    pub ac_online: bool,
    pub state: BatteryState,
    pub percentage: f64,
    pub health_percent: Option<f64>,
    pub wear_percent: Option<f64>,
    pub design_capacity_mwh: Option<u32>,
    pub full_charge_capacity_mwh: Option<u32>,
    pub current_capacity_mwh: Option<u32>,
    pub rate_mw: Option<i32>,
    pub voltage_mv: Option<u32>,
    pub cycle_count: Option<u32>,
    pub manufacturer: String,
    pub estimated_remaining_seconds: Option<i64>,
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct ProcessEntry {
    pub pid: u32,
    pub parent_pid: u32,
    pub name: String,
    pub exe_path: String,
    pub cpu_pct: f64,
    pub working_set_bytes: u64,
    pub private_bytes: u64,
    pub io_read_bytes_per_sec: f64,
    pub io_write_bytes_per_sec: f64,
    pub thread_count: u32,
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct ProcessSnapshot {
    pub total_processes: u32,
    pub total_threads: u32,
    pub processes: Vec<ProcessEntry>,
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct PowerRailReading {
    pub name: String,
    pub watts: f64,
    pub source: String,
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct PowerSnapshot {
    pub cpu_package_watts: Option<f64>,
    pub cpu_cores_watts: Option<f64>,
    pub igpu_watts: Option<f64>,
    pub dram_watts: Option<f64>,
    pub gpu_watts: Option<f64>,
    pub gpu_power_limit_watts: Option<f64>,
    pub gpu_power_source: String,
    pub gpu_power_is_igpu_rapl: bool,
    pub acpi_platform_watts: Option<f64>,
    pub battery_discharge_watts: Option<f64>,
    pub total_system_watts: Option<f64>,
    pub total_source_label: String,
    pub session_energy_wh: f64,
    pub rails: Vec<PowerRailReading>,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct MetricHistory {
    pub cpu_pct: VecDeque<f32>,
    pub ram_pct: VecDeque<f32>,
    pub gpu_pct: VecDeque<f32>,
    pub net_down_kbps: VecDeque<f32>,
    pub net_up_kbps: VecDeque<f32>,
    pub disk_active_pct: VecDeque<f32>,
    pub battery_pct: VecDeque<f32>,
    pub cpu_power_w: VecDeque<f32>,
    pub gpu_power_w: VecDeque<f32>,
    pub total_power_w: VecDeque<f32>,
}

impl Default for MetricHistory {
    fn default() -> Self {
        let mut h = Self {
            cpu_pct: VecDeque::with_capacity(HISTORY_CAPACITY),
            ram_pct: VecDeque::with_capacity(HISTORY_CAPACITY),
            gpu_pct: VecDeque::with_capacity(HISTORY_CAPACITY),
            net_down_kbps: VecDeque::with_capacity(HISTORY_CAPACITY),
            net_up_kbps: VecDeque::with_capacity(HISTORY_CAPACITY),
            disk_active_pct: VecDeque::with_capacity(HISTORY_CAPACITY),
            battery_pct: VecDeque::with_capacity(HISTORY_CAPACITY),
            cpu_power_w: VecDeque::with_capacity(HISTORY_CAPACITY),
            gpu_power_w: VecDeque::with_capacity(HISTORY_CAPACITY),
            total_power_w: VecDeque::with_capacity(HISTORY_CAPACITY),
        };
        h.clear();
        h
    }
}

impl MetricHistory {
    pub fn clear(&mut self) {
        for q in [
            &mut self.cpu_pct,
            &mut self.ram_pct,
            &mut self.gpu_pct,
            &mut self.net_down_kbps,
            &mut self.net_up_kbps,
            &mut self.disk_active_pct,
            &mut self.battery_pct,
            &mut self.cpu_power_w,
            &mut self.gpu_power_w,
            &mut self.total_power_w,
        ] {
            q.clear();
            q.reserve(HISTORY_CAPACITY - q.capacity().min(HISTORY_CAPACITY));
        }
    }

    fn push(q: &mut VecDeque<f32>, value: f32) {
        if q.len() >= HISTORY_CAPACITY {
            q.pop_front();
        }
        q.push_back(value);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record(
        &mut self,
        cpu_pct: f32,
        ram_pct: f32,
        gpu_pct: f32,
        net_down_kbps: f32,
        net_up_kbps: f32,
        disk_active_pct: f32,
        battery_pct: f32,
        cpu_power_w: f32,
        gpu_power_w: f32,
        total_power_w: f32,
    ) {
        Self::push(&mut self.cpu_pct, cpu_pct);
        Self::push(&mut self.ram_pct, ram_pct);
        Self::push(&mut self.gpu_pct, gpu_pct);
        Self::push(&mut self.net_down_kbps, net_down_kbps);
        Self::push(&mut self.net_up_kbps, net_up_kbps);
        Self::push(&mut self.disk_active_pct, disk_active_pct);
        Self::push(&mut self.battery_pct, battery_pct);
        Self::push(&mut self.cpu_power_w, cpu_power_w);
        Self::push(&mut self.gpu_power_w, gpu_power_w);
        Self::push(&mut self.total_power_w, total_power_w);
    }
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct SystemSnapshot {
    pub sequence: u64,
    pub timestamp_ms: i64,
    pub cpu: CpuSnapshot,
    pub memory: MemorySnapshot,
    pub gpu: GpuSnapshot,
    pub network: NetworkSnapshot,
    pub storage: StorageSnapshot,
    pub battery: BatterySnapshot,
    pub processes: ProcessSnapshot,
    pub power: PowerSnapshot,
    pub history: MetricHistory,
    pub alert_active: bool,
    pub alert_summary: String,
}

impl SystemSnapshot {
    pub fn primary_gpu_utilization(&self) -> Option<f64> {
        self.gpu.primary().map(|g| g.utilization_pct)
    }
}
