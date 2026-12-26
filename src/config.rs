use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AlertConfig {
    pub enabled: bool,
    pub cpu_threshold_pct: u32,
    pub ram_threshold_pct: u32,
    pub temp_threshold_c: u32,
    pub battery_low_pct: u32,
    pub sustain_seconds: u32,
}

impl Default for AlertConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            cpu_threshold_pct: 90,
            ram_threshold_pct: 90,
            temp_threshold_c: 85,
            battery_low_pct: 20,
            sustain_seconds: 5,
        }
    }
}

impl AlertConfig {
    pub fn sanitize(&mut self) {
        self.cpu_threshold_pct = self.cpu_threshold_pct.clamp(50, 99);
        self.ram_threshold_pct = self.ram_threshold_pct.clamp(50, 99);
        self.temp_threshold_c = self.temp_threshold_c.clamp(55, 105);
        self.battery_low_pct = self.battery_low_pct.clamp(5, 50);
        self.sustain_seconds = self.sustain_seconds.clamp(1, 60);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskbarIntegration {
    #[default]
    Auto,
    Embedded,
    Overlay,
}

impl TaskbarIntegration {
    pub fn label(self) -> &'static str {
        match self {
            TaskbarIntegration::Auto => "Auto",
            TaskbarIntegration::Embedded => "Embedded child",
            TaskbarIntegration::Overlay => "Docked overlay",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub theme_id: String,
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
    pub taskbar_enabled: bool,
    pub taskbar_integration: TaskbarIntegration,
    pub taskbar_hide_fullscreen: bool,
    pub taskbar_show_labels: bool,
    pub taskbar_show_graphs: bool,
    pub strip_enabled: bool,
    pub strip_x: i32,
    pub strip_y: i32,
    pub strip_click_through: bool,
    pub strip_show_labels: bool,
    pub strip_modules: Vec<String>,
    pub sidebar_collapsed: bool,
    pub start_with_windows: bool,
    pub alerts: AlertConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme_id: "midnight".to_string(),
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
            taskbar_enabled: true,
            taskbar_integration: TaskbarIntegration::Auto,
            taskbar_hide_fullscreen: true,
            taskbar_show_labels: true,
            taskbar_show_graphs: true,
            strip_enabled: false,
            strip_x: -1,
            strip_y: -1,
            strip_click_through: false,
            strip_show_labels: true,
            strip_modules: vec![
                "cpu".to_string(),
                "ram".to_string(),
                "gpu".to_string(),
                "network".to_string(),
                "battery".to_string(),
                "power".to_string(),
            ],
            sidebar_collapsed: false,
            start_with_windows: false,
            alerts: AlertConfig::default(),
        }
    }
}

impl AppConfig {
    pub fn sanitize(&mut self) {
        if self.theme_id.is_empty() {
            self.theme_id = "midnight".to_string();
        }
        self.refresh_interval_ms = self.refresh_interval_ms.clamp(250, 10_000);
        if self.low_end_mode {
            self.refresh_interval_ms = self.refresh_interval_ms.max(2000);
        }
        if self.selected_network_adapter_id.is_empty() {
            self.selected_network_adapter_id = "auto".to_string();
        }
        if self.strip_modules.is_empty() {
            self.strip_modules = AppConfig::default().strip_modules;
        }
        self.strip_modules
            .retain(|id| crate::model::MetricKind::ALL.iter().any(|k| k.id() == id));
        self.strip_modules.dedup();
        self.alerts.sanitize();
    }

    pub fn load(path: &Path) -> Self {
        let text = std::fs::read_to_string(path).ok();
        // Configs from before the taskbar monitor existed have strip_enabled=true
        // and no taskbar_enabled key. Move those users to the taskbar monitor
        // instead of showing both monitors at once.
        let legacy = text
            .as_deref()
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok())
            .map(|value| value.get("taskbar_enabled").is_none() && value.get("strip_enabled").is_some())
            .unwrap_or(false);
        let mut cfg = text
            .as_deref()
            .and_then(|raw| serde_json::from_str::<AppConfig>(raw).ok())
            .unwrap_or_default();
        if legacy {
            cfg.strip_enabled = false;
        }
        cfg.sanitize();
        cfg
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create data folder: {e}"))?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| format!("write config: {e}"))?;
        if std::fs::rename(&tmp, path).is_err() {
            let _ = std::fs::remove_file(path);
            std::fs::rename(&tmp, path).map_err(|e| format!("replace config: {e}"))?;
        }
        Ok(())
    }
}

/// Data folder next to the executable (portable mode) or under %APPDATA%.
pub fn data_dir() -> PathBuf {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()));
    if let Some(dir) = &exe_dir {
        if dir.join("portable.flag").exists() {
            return dir.join("data");
        }
    }
    if Path::new("portable.flag").exists() {
        return PathBuf::from("data");
    }
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir());
    base.join("ByteOn-RS")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sane() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.refresh_interval_ms, 1000);
        assert_eq!(cfg.theme_id, "midnight");
        assert!(cfg.strip_modules.contains(&"cpu".to_string()));
        assert!(cfg.taskbar_enabled);
        assert_eq!(cfg.taskbar_integration, TaskbarIntegration::Auto);
        assert!(!cfg.strip_enabled);
    }

    #[test]
    fn legacy_config_moves_floating_strip_to_taskbar() {
        let mut path = std::env::temp_dir();
        path.push(format!("byteon-rs-config-legacy-{}.json", std::process::id()));
        std::fs::write(
            &path,
            r#"{"theme_id":"midnight","strip_enabled":true,"strip_modules":["cpu","ram"]}"#,
        )
        .unwrap();
        let loaded = AppConfig::load(&path);
        assert!(loaded.taskbar_enabled);
        assert!(!loaded.strip_enabled);
        assert_eq!(loaded.strip_modules, vec!["cpu".to_string(), "ram".to_string()]);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn taskbar_integration_round_trips() {
        let mut cfg = AppConfig::default();
        cfg.taskbar_integration = TaskbarIntegration::Overlay;
        cfg.taskbar_show_graphs = false;
        let json = serde_json::to_string(&cfg).unwrap();
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back.taskbar_integration, TaskbarIntegration::Overlay);
        assert!(!back.taskbar_show_graphs);
    }

    #[test]
    fn sanitize_clamps_values() {
        let mut cfg = AppConfig::default();
        cfg.refresh_interval_ms = 10;
        cfg.alerts.cpu_threshold_pct = 500;
        cfg.alerts.sustain_seconds = 0;
        cfg.strip_modules = vec!["cpu".into(), "cpu".into(), "bogus".into()];
        cfg.sanitize();
        assert_eq!(cfg.refresh_interval_ms, 250);
        assert_eq!(cfg.alerts.cpu_threshold_pct, 99);
        assert_eq!(cfg.alerts.sustain_seconds, 1);
        assert_eq!(cfg.strip_modules, vec!["cpu".to_string()]);
    }

    #[test]
    fn low_end_mode_enforces_slow_refresh() {
        let mut cfg = AppConfig::default();
        cfg.low_end_mode = true;
        cfg.refresh_interval_ms = 500;
        cfg.sanitize();
        assert_eq!(cfg.refresh_interval_ms, 2000);
    }

    #[test]
    fn round_trips_json() {
        let mut path = std::env::temp_dir();
        path.push(format!("byteon-rs-config-test-{}.json", std::process::id()));
        let mut cfg = AppConfig::default();
        cfg.theme_id = "amoled_black".into();
        cfg.alerts.enabled = true;
        cfg.save(&path).unwrap();
        let loaded = AppConfig::load(&path);
        assert_eq!(loaded.theme_id, "amoled_black");
        assert!(loaded.alerts.enabled);
        assert!(loaded.taskbar_enabled);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn bad_json_falls_back_to_defaults() {
        let mut path = std::env::temp_dir();
        path.push(format!("byteon-rs-config-bad-{}.json", std::process::id()));
        std::fs::write(&path, "{ not json").unwrap();
        let loaded = AppConfig::load(&path);
        assert_eq!(loaded.theme_id, "midnight");
        let _ = std::fs::remove_file(path);
    }
}
