use super::pdh::PdhQuery;
use crate::model::{BatterySnapshot, GpuSnapshot, PowerRailReading, PowerSnapshot};
use std::time::Instant;

/// Choose the measured total. Battery discharge is a full-system measurement,
/// ACPI is a platform meter, and otherwise only measured rails are summed.
pub fn compute_total_power(
    cpu_package: Option<f64>,
    dram: Option<f64>,
    gpu: Option<f64>,
    gpu_is_igpu_rapl: bool,
    battery_discharge: Option<f64>,
    acpi_platform: Option<f64>,
) -> (Option<f64>, String) {
    if let Some(b) = battery_discharge {
        if b > 0.1 {
            return (Some(b), "Battery Discharge (Full System)".to_string());
        }
    }
    if let Some(a) = acpi_platform {
        if a > 0.1 {
            return (Some(a), "Windows ACPI Power Meter".to_string());
        }
    }

    let mut sum = 0.0;
    let mut has_any = false;
    let mut parts: Vec<&str> = Vec::new();
    if let Some(c) = cpu_package {
        sum += c;
        has_any = true;
        parts.push("CPU Pkg");
    }
    let discrete_gpu = match gpu {
        Some(g) if !gpu_is_igpu_rapl => Some(g),
        _ => None,
    };
    if let Some(d) = dram {
        if d > 0.01 {
            sum += d;
            parts.push("DRAM");
        }
    }
    if let Some(g) = discrete_gpu {
        sum += g;
        has_any = true;
        parts.push("GPU");
    }

    if has_any {
        let label = if discrete_gpu.is_some() {
            format!("Measured ({})", parts.join(" + "))
        } else if gpu_is_igpu_rapl {
            format!("Measured ({} incl. iGPU)", parts.join(" + "))
        } else {
            format!("Measured ({}; GPU sensor N/A)", parts.join(" + "))
        };
        (Some(sum), label)
    } else {
        (None, "No hardware power meter exposed".to_string())
    }
}

pub struct PowerMonitor {
    energy: Option<PdhQuery>,
    meter: Option<PdhQuery>,
    last: Instant,
    session_wh: f64,
}

impl PowerMonitor {
    pub fn new() -> Self {
        Self {
            energy: PdhQuery::new(&["\\Energy Meter(*)\\Power"]),
            meter: PdhQuery::new(&["\\Power Meter(*)\\Power"]),
            last: Instant::now(),
            session_wh: 0.0,
        }
    }

    #[allow(dead_code)]
    pub fn reinit(&mut self) {
        self.energy = PdhQuery::new(&["\\Energy Meter(*)\\Power"]);
        self.meter = PdhQuery::new(&["\\Power Meter(*)\\Power"]);
        self.last = Instant::now();
    }

    pub fn sample(
        &mut self,
        out: &mut PowerSnapshot,
        gpu_snap: &GpuSnapshot,
        battery_snap: &BatterySnapshot,
    ) {
        *out = PowerSnapshot::default();
        let now = Instant::now();
        let mut dt_sec = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        if !(0.0..=30.0).contains(&dt_sec) || dt_sec <= 0.0 {
            dt_sec = 1.0;
        }

        // Windows Energy Meter (RAPL, milliwatts) and Power Meter (milliwatts).
        if let Some(q) = self.energy.as_mut() {
            if q.collect() {
                for (name, raw) in q.array(0) {
                    let watts = (raw / 1000.0).max(0.0);
                    let low = name.to_lowercase();
                    if low == "_total" || low.contains("total") {
                        continue;
                    }
                    if low.contains("_pkg") {
                        *out.cpu_package_watts.get_or_insert(0.0) += watts;
                        out.rails.push(PowerRailReading {
                            name: format!("CPU Package ({name})"),
                            watts,
                            source: "Windows Energy Meter (RAPL)".to_string(),
                        });
                    } else if low.contains("_pp0") {
                        *out.cpu_cores_watts.get_or_insert(0.0) += watts;
                        out.rails.push(PowerRailReading {
                            name: format!("CPU Cores IA ({name})"),
                            watts,
                            source: "Windows Energy Meter (RAPL)".to_string(),
                        });
                    } else if low.contains("_pp1") {
                        if watts > 0.001 {
                            *out.igpu_watts.get_or_insert(0.0) += watts;
                        }
                        out.rails.push(PowerRailReading {
                            name: format!("CPU Uncore / iGPU ({name})"),
                            watts,
                            source: "Windows Energy Meter (RAPL)".to_string(),
                        });
                    } else if low.contains("_dram") {
                        if watts > 0.001 {
                            *out.dram_watts.get_or_insert(0.0) += watts;
                        }
                        out.rails.push(PowerRailReading {
                            name: format!("Memory / DRAM ({name})"),
                            watts,
                            source: "Windows Energy Meter (RAPL)".to_string(),
                        });
                    } else {
                        out.rails.push(PowerRailReading {
                            name,
                            watts,
                            source: "Windows Energy Meter".to_string(),
                        });
                    }
                }
            }
        }

        if let Some(q) = self.meter.as_mut() {
            if q.collect() {
                for (name, raw) in q.array(0) {
                    let watts = (raw / 1000.0).max(0.0);
                    if watts > 0.05 {
                        *out.acpi_platform_watts.get_or_insert(0.0) += watts;
                        out.rails.push(PowerRailReading {
                            name,
                            watts,
                            source: "Windows ACPI Power Meter".to_string(),
                        });
                    }
                }
            }
        }

        // GPU power: NVML value (if the driver exposes it).
        for gpu in &gpu_snap.adapters {
            if let Some(watts) = gpu.power_watts {
                *out.gpu_watts.get_or_insert(0.0) += watts;
                let source = if gpu.power_source.is_empty() {
                    "NVIDIA NVML".to_string()
                } else {
                    gpu.power_source.clone()
                };
                if out.gpu_power_source.is_empty() {
                    out.gpu_power_source = source.clone();
                }
                out.rails.push(PowerRailReading {
                    name: format!("GPU: {}", gpu.name),
                    watts,
                    source,
                });
            } else if out.gpu_power_source.is_empty() && !gpu.power_source.is_empty() {
                out.gpu_power_source = gpu.power_source.clone();
            }
            if let Some(limit) = gpu.power_limit_watts {
                if out.gpu_power_limit_watts.map_or(true, |cur| limit > cur) {
                    out.gpu_power_limit_watts = Some(limit);
                }
            }
        }

        if out.gpu_watts.is_none() {
            if let Some(igpu) = out.igpu_watts {
                if igpu > 0.001 {
                    if let Some(primary) = gpu_snap.primary() {
                        let low = primary.name.to_lowercase();
                        let is_integrated = low.contains("intel") || primary.dedicated_total_bytes <= 512 * 1024 * 1024;
                        if is_integrated {
                            out.gpu_watts = Some(igpu);
                            out.gpu_power_is_igpu_rapl = true;
                            out.gpu_power_source = "Windows Energy Meter (iGPU RAPL)".to_string();
                        }
                    }
                }
            }
        }

        // Battery discharge rate is a full-system power reading on battery.
        if battery_snap.present && !battery_snap.ac_online {
            if let Some(rate_mw) = battery_snap.rate_mw {
                if rate_mw != 0 {
                    let watts = (rate_mw.abs() as f64) / 1000.0;
                    if watts > 0.1 {
                        out.battery_discharge_watts = Some(watts);
                        out.rails.push(PowerRailReading {
                            name: "System Battery Discharge".to_string(),
                            watts,
                            source: "IOCTL_BATTERY_QUERY_STATUS".to_string(),
                        });
                    }
                }
            }
        }

        let (total, label) = compute_total_power(
            out.cpu_package_watts,
            out.dram_watts,
            out.gpu_watts,
            out.gpu_power_is_igpu_rapl,
            out.battery_discharge_watts,
            out.acpi_platform_watts,
        );
        out.total_system_watts = total;
        out.total_source_label = label;

        if let Some(total) = out.total_system_watts {
            self.session_wh += total * (dt_sec / 3600.0);
        }
        out.session_energy_wh = self.session_wh;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_discharge_wins_over_acpi() {
        let (total, label) =
            compute_total_power(Some(20.0), None, None, false, Some(42.0), Some(30.0));
        assert_eq!(total, Some(42.0));
        assert_eq!(label, "Battery Discharge (Full System)");
    }

    #[test]
    fn acpi_wins_over_rail_sum() {
        let (total, label) =
            compute_total_power(Some(20.0), None, Some(15.0), false, None, Some(30.0));
        assert_eq!(total, Some(30.0));
        assert_eq!(label, "Windows ACPI Power Meter");
    }

    #[test]
    fn sums_measured_rails_and_names_gaps() {
        let (total, label) = compute_total_power(Some(20.0), Some(3.0), None, false, None, None);
        assert_eq!(total, Some(23.0));
        assert_eq!(label, "Measured (CPU Pkg + DRAM; GPU sensor N/A)");

        let (total, label) =
            compute_total_power(Some(20.0), None, Some(15.0), false, None, None);
        assert_eq!(total, Some(35.0));
        assert_eq!(label, "Measured (CPU Pkg + GPU)");
    }

    #[test]
    fn no_meter_is_reported_honestly() {
        let (total, label) = compute_total_power(None, None, None, false, None, None);
        assert_eq!(total, None);
        assert_eq!(label, "No hardware power meter exposed");
    }
}
