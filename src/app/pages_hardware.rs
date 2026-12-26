use super::widgets::{
    card, chart, heading, key_value, last_values, legend_item, pill, progress_bar, stat_tile,
};
use super::ByteOnApp;
use crate::format::*;
use crate::model::{BatteryState, GpuDeviceSnapshot, NetworkAdapterInfo};
use crate::theme::{metric_color, ThemeDefinition};
use eframe::egui::{self, Align, Color32, Layout, RichText, Ui, Vec2};

fn card_title(ui: &mut Ui, theme: &ThemeDefinition, title: &str, subtitle: &str) {
    ui.label(
        RichText::new(title)
            .size(14.5)
            .strong()
            .color(theme.palette.foreground),
    );
    if !subtitle.is_empty() {
        ui.add(
            egui::Label::new(
                RichText::new(subtitle)
                    .size(11.2)
                    .color(theme.palette.secondary_text),
            )
            .wrap(),
        );
    }
    ui.add_space(6.0);
}

fn disabled_note(ui: &mut Ui, theme: &ThemeDefinition, text: &str) {
    card(ui, theme, |ui| {
        ui.label(
            RichText::new(text)
                .size(12.5)
                .color(theme.palette.secondary_text),
        );
    });
}

impl ByteOnApp {
    pub(super) fn page_cpu(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let s = self.snapshot.clone();
        let cpu_color = metric_color(&theme, crate::model::MetricKind::Cpu);
        heading(
            ui,
            &theme,
            "Processor (CPU)",
            "Real-time utilization, frequency, per-core activity and package power",
        );
        if !self.cfg.enable_cpu {
            disabled_note(ui, &theme, "CPU monitoring is disabled. Enable it on the Settings page to collect CPU data.");
            ui.add_space(10.0);
        }

        let temp = s
            .cpu
            .temperature_c
            .map(format_temperature)
            .unwrap_or_else(|| "N/A".to_string());
        ui.columns(4, |cols| {
            stat_tile(
                &mut cols[0],
                &theme,
                "UTILIZATION",
                &format_percent(s.cpu.utilization_pct, 1),
                &format!("{} physical / {} logical cores", s.cpu.physical_cores, s.cpu.logical_cores),
                cpu_color,
            );
            stat_tile(
                &mut cols[1],
                &theme,
                "FREQUENCY",
                &format_frequency_mhz(s.cpu.frequency_mhz),
                &format!("Base {}", format_frequency_mhz(s.cpu.base_frequency_mhz)),
                theme.palette.accent_hover,
            );
            stat_tile(
                &mut cols[2],
                &theme,
                "TEMPERATURE",
                &temp,
                if s.cpu.temperature_c.is_some() {
                    "ACPI / PDH thermal zone"
                } else {
                    "Sensor not exposed"
                },
                theme.palette.status_warn,
            );
            stat_tile(
                &mut cols[3],
                &theme,
                "PACKAGE POWER",
                &s.cpu
                    .package_power_watts
                    .map(|w| format_watts(w, 1))
                    .unwrap_or_else(|| "N/A".to_string()),
                "Windows Energy Meter (RAPL)",
                theme.palette.status_warn,
            );
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(
                ui,
                &theme,
                "CPU Utilization History",
                "Up to 5 minutes at the configured refresh interval",
            );
            let hist = last_values(&s.history.cpu_pct, 300);
            chart(ui, &theme, &[(&hist, cpu_color)], Some(100.0), 170.0);
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(
                ui,
                &theme,
                "Per-core Utilization",
                "Logical processor load and live clock",
            );
            if s.cpu.per_core_pct.is_empty() {
                ui.label(
                    RichText::new("Per-core counters are not available on this system.")
                        .size(12.0)
                        .color(theme.palette.secondary_text),
                );
            } else {
                for (index, pct) in s.cpu.per_core_pct.iter().enumerate() {
                    let mhz = s.cpu.per_core_mhz.get(index).copied().unwrap_or(0.0);
                    let row_w = ui.available_width();
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(66.0, 20.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.label(
                                    RichText::new(format!("Core {index:02}"))
                                        .size(12.0)
                                        .color(theme.palette.foreground),
                                );
                            },
                        );
                        let bar_w = (row_w - 66.0 - 150.0).max(70.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(bar_w, 18.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                progress_bar(ui, &theme, *pct, cpu_color, 8.0);
                            },
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if mhz > 0.0 {
                                ui.label(
                                    RichText::new(format_frequency_mhz(mhz))
                                        .size(11.0)
                                        .color(theme.palette.secondary_text),
                                );
                            }
                            ui.label(
                                RichText::new(format!("{pct:>5.1}%"))
                                    .size(12.0)
                                    .strong()
                                    .color(if *pct >= 85.0 {
                                        theme.palette.status_critical
                                    } else if *pct >= 60.0 {
                                        theme.palette.status_warn
                                    } else {
                                        theme.palette.foreground
                                    }),
                            );
                        });
                    });
                    ui.add_space(3.0);
                }
            }
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(ui, &theme, "Processor Details", "");
            key_value(ui, &theme, "Model", &s.cpu.model_name);
            key_value(
                ui,
                &theme,
                "Cores",
                &format!(
                    "{} physical, {} logical",
                    s.cpu.physical_cores, s.cpu.logical_cores
                ),
            );
            key_value(
                ui,
                &theme,
                "Base frequency",
                &format_frequency_mhz(s.cpu.base_frequency_mhz),
            );
            key_value(
                ui,
                &theme,
                "Live frequency",
                &format_frequency_mhz(s.cpu.frequency_mhz),
            );
            key_value(
                ui,
                &theme,
                "Temperature",
                &s.cpu
                    .temperature_c
                    .map(format_temperature)
                    .unwrap_or_else(|| "N/A".to_string()),
            );
            key_value(
                ui,
                &theme,
                "Package power",
                &s.cpu
                    .package_power_watts
                    .map(|w| format_watts(w, 1))
                    .unwrap_or_else(|| "N/A".to_string()),
            );
        });
    }

    pub(super) fn page_memory(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let s = self.snapshot.clone();
        let ram_color = metric_color(&theme, crate::model::MetricKind::Ram);
        heading(
            ui,
            &theme,
            "Memory (RAM)",
            "Physical memory load, availability and commit charge",
        );
        if !self.cfg.enable_ram {
            disabled_note(ui, &theme, "Memory monitoring is disabled. Enable it on the Settings page to collect memory data.");
            ui.add_space(10.0);
        }
        let m = &s.memory;
        ui.columns(4, |cols| {
            stat_tile(
                &mut cols[0],
                &theme,
                "USED",
                &format_percent(m.utilization_pct, 1),
                &format!("{} of {}", format_bytes(m.used_bytes, 1), format_bytes(m.total_bytes, 1)),
                ram_color,
            );
            stat_tile(
                &mut cols[1],
                &theme,
                "IN USE",
                &format_bytes(m.used_bytes, 1),
                "Physical memory",
                theme.palette.foreground,
            );
            stat_tile(
                &mut cols[2],
                &theme,
                "AVAILABLE",
                &format_bytes(m.available_bytes, 1),
                "Free plus standby",
                theme.palette.status_good,
            );
            stat_tile(
                &mut cols[3],
                &theme,
                "COMMITTED",
                &format_bytes(m.commit_used_bytes, 1),
                &format!("Limit {}", format_bytes(m.commit_total_bytes, 1)),
                theme.palette.accent_hover,
            );
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(
                ui,
                &theme,
                "Memory Utilization History",
                "Up to 5 minutes at the configured refresh interval",
            );
            let hist = last_values(&s.history.ram_pct, 300);
            chart(ui, &theme, &[(&hist, ram_color)], Some(100.0), 170.0);
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(ui, &theme, "Memory Breakdown", "");
            progress_bar(ui, &theme, m.utilization_pct, ram_color, 10.0);
            ui.add_space(8.0);
            key_value(ui, &theme, "Total physical memory", &format_bytes(m.total_bytes, 2));
            key_value(ui, &theme, "Used", &format_bytes(m.used_bytes, 2));
            key_value(ui, &theme, "Available", &format_bytes(m.available_bytes, 2));
            key_value(
                ui,
                &theme,
                "Commit charge",
                &format!("{} of {}", format_bytes(m.commit_used_bytes, 2), format_bytes(m.commit_total_bytes, 2)),
            );
            key_value(
                ui,
                &theme,
                "Load",
                &format_percent(m.utilization_pct, 0),
            );
        });
    }

    pub(super) fn page_gpu(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let s = self.snapshot.clone();
        let gpu_color = metric_color(&theme, crate::model::MetricKind::Gpu);
        heading(
            ui,
            &theme,
            "Graphics (GPU)",
            "DXGI adapters, live VRAM usage, engine utilization and optional NVML telemetry",
        );
        if !self.cfg.enable_gpu {
            disabled_note(ui, &theme, "GPU monitoring is disabled. Enable it on the Settings page to collect GPU data.");
            return;
        }
        let Some(primary) = s.gpu.primary() else {
            card(ui, &theme, |ui| {
                card_title(ui, &theme, "No hardware GPU detected", "");
                ui.label(
                    RichText::new(
                        "DXGI returned no non-software display adapter. The GPU pages stay empty until a hardware adapter is present.",
                    )
                    .size(12.2)
                    .color(theme.palette.secondary_text),
                );
            });
            return;
        };

        ui.columns(4, |cols| {
            stat_tile(
                &mut cols[0],
                &theme,
                "UTILIZATION",
                &format_percent(primary.utilization_pct, 1),
                "Busiest GPU engine",
                gpu_color,
            );
            stat_tile(
                &mut cols[1],
                &theme,
                "VRAM USED",
                &format_bytes(primary.dedicated_used_bytes, 1),
                &if primary.dedicated_total_bytes > 0 {
                    format!("of {}", format_bytes(primary.dedicated_total_bytes, 1))
                } else {
                    "Shared memory adapter".to_string()
                },
                theme.palette.foreground,
            );
            stat_tile(
                &mut cols[2],
                &theme,
                "TEMPERATURE",
                &primary
                    .temperature_c
                    .map(format_temperature)
                    .unwrap_or_else(|| "N/A".to_string()),
                if primary.temperature_c.is_some() {
                    "NVIDIA NVML"
                } else {
                    "Sensor not exposed"
                },
                theme.palette.status_warn,
            );
            stat_tile(
                &mut cols[3],
                &theme,
                "POWER",
                &primary
                    .power_watts
                    .map(|w| format_watts(w, 1))
                    .unwrap_or_else(|| "N/A".to_string()),
                &primary
                    .power_limit_watts
                    .map(|w| format!("Limit {}", format_watts(w, 0)))
                    .unwrap_or_else(|| "No board sensor exposed".to_string()),
                theme.palette.status_warn,
            );
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(
                ui,
                &theme,
                "GPU Utilization History",
                "Busiest engine across the primary adapter",
            );
            let hist = last_values(&s.history.gpu_pct, 300);
            chart(ui, &theme, &[(&hist, gpu_color)], Some(100.0), 170.0);
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(ui, &theme, &primary.name, "Primary graphics adapter");
            key_value(
                ui,
                &theme,
                "Utilization",
                &format_percent(primary.utilization_pct, 1),
            );
            key_value(
                ui,
                &theme,
                "Dedicated VRAM",
                &if primary.dedicated_total_bytes > 0 {
                    format!(
                        "{} used of {}",
                        format_bytes(primary.dedicated_used_bytes, 1),
                        format_bytes(primary.dedicated_total_bytes, 1)
                    )
                } else {
                    format!(
                        "{} in use (no dedicated VRAM reported)",
                        format_bytes(primary.dedicated_used_bytes, 1)
                    )
                },
            );
            key_value(
                ui,
                &theme,
                "Shared GPU memory",
                &format!("{} in use", format_bytes(primary.shared_used_bytes, 1)),
            );
            key_value(
                ui,
                &theme,
                "VRAM utilization",
                &format_percent(primary.memory_utilization_pct, 1),
            );
            key_value(
                ui,
                &theme,
                "Temperature",
                &primary
                    .temperature_c
                    .map(format_temperature)
                    .unwrap_or_else(|| "N/A".to_string()),
            );
            key_value(
                ui,
                &theme,
                "Core clock",
                &primary
                    .core_clock_mhz
                    .map(format_frequency_mhz)
                    .unwrap_or_else(|| "N/A".to_string()),
            );
            key_value(
                ui,
                &theme,
                "Memory clock",
                &primary
                    .memory_clock_mhz
                    .map(format_frequency_mhz)
                    .unwrap_or_else(|| "N/A".to_string()),
            );
            key_value(
                ui,
                &theme,
                "Board power",
                &primary
                    .power_watts
                    .map(|w| format_watts(w, 1))
                    .unwrap_or_else(|| "N/A".to_string()),
            );
            key_value(
                ui,
                &theme,
                "Power limit",
                &primary
                    .power_limit_watts
                    .map(|w| format_watts(w, 0))
                    .unwrap_or_else(|| "N/A".to_string()),
            );
            if !primary.power_source.is_empty() {
                key_value(ui, &theme, "Power source", &primary.power_source);
            }
        });

        if s.gpu.adapters.len() > 1 {
            ui.add_space(10.0);
            card(ui, &theme, |ui| {
                card_title(ui, &theme, "Other Adapters", "Additional hardware adapters");
                for (i, dev) in s.gpu.adapters.iter().enumerate() {
                    if i == s.gpu.primary_index {
                        continue;
                    }
                    gpu_row(ui, &theme, dev);
                    if i + 1 < s.gpu.adapters.len() {
                        ui.separator();
                    }
                }
            });
        }
    }

    pub(super) fn page_network(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let s = self.snapshot.clone();
        let down_color = metric_color(&theme, crate::model::MetricKind::Network);
        let up_color = theme.palette.net_up_graph;
        heading(
            ui,
            &theme,
            "Network",
            "Live throughput, active adapters and persisted session totals",
        );
        if !self.cfg.enable_network {
            disabled_note(ui, &theme, "Network monitoring is disabled. Enable it on the Settings page to collect adapter counters.");
            ui.add_space(10.0);
        }
        let n = &s.network;
        ui.columns(4, |cols| {
            stat_tile(
                &mut cols[0],
                &theme,
                "DOWNLOAD",
                &format_speed(n.down_bytes_per_sec),
                &n.active_adapter_name,
                down_color,
            );
            stat_tile(
                &mut cols[1],
                &theme,
                "UPLOAD",
                &format_speed(n.up_bytes_per_sec),
                &n.active_adapter_name,
                up_color,
            );
            stat_tile(
                &mut cols[2],
                &theme,
                "SESSION DOWN",
                &format_bytes(n.session_down_bytes, 1),
                &format!("All-time {}", format_bytes(n.total_down_bytes, 1)),
                theme.palette.foreground,
            );
            stat_tile(
                &mut cols[3],
                &theme,
                "SESSION UP",
                &format_bytes(n.session_up_bytes, 1),
                &format!("All-time {}", format_bytes(n.total_up_bytes, 1)),
                theme.palette.foreground,
            );
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(
                ui,
                &theme,
                "Network Throughput",
                "Combined traffic for active adapters. The scale adapts, with a 64 KB/s minimum.",
            );
            let down_hist = last_values(&s.history.net_down_kbps, 300);
            let up_hist = last_values(&s.history.net_up_kbps, 300);
            let peak = down_hist
                .iter()
                .chain(up_hist.iter())
                .copied()
                .fold(0.0f32, f32::max);
            let max = (peak * 1.15).max(64.0);
            ui.horizontal(|ui| {
                legend_item(ui, down_color, "Download", &theme);
                legend_item(ui, up_color, "Upload", &theme);
            });
            ui.add_space(4.0);
            chart(
                ui,
                &theme,
                &[(&down_hist, down_color), (&up_hist, up_color)],
                Some(max),
                170.0,
            );
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(
                ui,
                &theme,
                "Adapter Selection",
                "Choose the adapter shown in the dashboard cards and monitor strip, or aggregate all active adapters.",
            );
            let current_label = if self.cfg.selected_network_adapter_id == "auto" {
                "All Active Adapters (auto)".to_string()
            } else {
                n.adapters
                    .iter()
                    .find(|a| a.id == self.cfg.selected_network_adapter_id)
                    .map(|a| a.friendly_name.clone())
                    .unwrap_or_else(|| "All Active Adapters (auto)".to_string())
            };
            let mut selected = self.cfg.selected_network_adapter_id.clone();
            let mut changed = false;
            egui::ComboBox::from_id_salt("network-adapter")
                .width(380.0)
                .selected_text(current_label)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(
                            &mut selected,
                            "auto".to_string(),
                            "All Active Adapters (auto)",
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    for adapter in &n.adapters {
                        let label = format!(
                            "{} · {}",
                            adapter.friendly_name,
                            if adapter.is_up { "Up" } else { "Disconnected" }
                        );
                        if ui
                            .selectable_value(&mut selected, adapter.id.clone(), label)
                            .changed()
                        {
                            changed = true;
                        }
                    }
                });
            if changed {
                self.cfg.selected_network_adapter_id = selected;
                self.draft.selected_network_adapter_id =
                    self.cfg.selected_network_adapter_id.clone();
                self.apply_runtime();
                self.save_config();
                self.monitor.request_immediate();
                self.set_toast("Network adapter selection saved.", true);
            }
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!("Active: {} ({} adapter(s) discovered)", n.active_adapter_name, n.adapters.len()))
                    .size(11.5)
                    .color(theme.palette.secondary_text),
            );
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(ui, &theme, "Network Adapters", "Connected hardware and virtual adapters");
            if n.adapters.is_empty() {
                ui.label(
                    RichText::new("No network adapters were reported.")
                        .size(12.0)
                        .color(theme.palette.secondary_text),
                );
            } else {
                for (i, adapter) in n.adapters.iter().enumerate() {
                    adapter_row(ui, &theme, adapter, down_color, up_color);
                    if i + 1 < n.adapters.len() {
                        ui.add_space(4.0);
                        ui.separator();
                        ui.add_space(4.0);
                    }
                }
            }
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(ui, &theme, "Session & Lifetime Totals", "");
            key_value(ui, &theme, "Session download", &format_bytes(n.session_down_bytes, 2));
            key_value(ui, &theme, "Session upload", &format_bytes(n.session_up_bytes, 2));
            key_value(ui, &theme, "All-time download", &format_bytes(n.total_down_bytes, 2));
            key_value(ui, &theme, "All-time upload", &format_bytes(n.total_up_bytes, 2));
            ui.add_space(2.0);
            ui.label(
                RichText::new("All-time totals persist in network_history.json inside the app data folder.")
                    .size(11.0)
                    .color(theme.palette.secondary_text),
            );
        });
    }

    pub(super) fn page_storage(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let s = self.snapshot.clone();
        let disk_color = metric_color(&theme, crate::model::MetricKind::Storage);
        heading(
            ui,
            &theme,
            "Storage",
            "Physical disk activity and fixed volume capacity",
        );
        if !self.cfg.enable_storage {
            disabled_note(ui, &theme, "Storage monitoring is disabled. Enable it on the Settings page to collect disk data.");
            ui.add_space(10.0);
        }
        let st = &s.storage;
        ui.columns(4, |cols| {
            stat_tile(
                &mut cols[0],
                &theme,
                "ACTIVE TIME",
                &format_percent(st.active_time_pct, 1),
                "PhysicalDisk (_Total)",
                disk_color,
            );
            stat_tile(
                &mut cols[1],
                &theme,
                "READ",
                &format_speed(st.read_bytes_per_sec),
                "Disk Read Bytes/sec",
                theme.palette.accent_hover,
            );
            stat_tile(
                &mut cols[2],
                &theme,
                "WRITE",
                &format_speed(st.write_bytes_per_sec),
                "Disk Write Bytes/sec",
                theme.palette.net_up_graph,
            );
            stat_tile(
                &mut cols[3],
                &theme,
                "CAPACITY",
                &format_bytes(st.total_capacity_bytes, 1),
                &format!("{} free", format_bytes(st.total_free_bytes, 1)),
                theme.palette.foreground,
            );
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(
                ui,
                &theme,
                "Disk Activity History",
                "Percent of time the physical disk set was busy",
            );
            let hist = last_values(&s.history.disk_active_pct, 300);
            chart(ui, &theme, &[(&hist, disk_color)], Some(100.0), 170.0);
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(
                ui,
                &theme,
                "Volumes",
                "Fixed drives reported by Windows",
            );
            if st.volumes.is_empty() {
                ui.label(
                    RichText::new("No fixed volumes detected.")
                        .size(12.0)
                        .color(theme.palette.secondary_text),
                );
            } else {
                for (i, vol) in st.volumes.iter().enumerate() {
                    let row_w = ui.available_width();
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new((row_w - 90.0).max(140.0), 24.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{}  {}",
                                        vol.root_path,
                                        if vol.label.is_empty() {
                                            "Local Disk"
                                        } else {
                                            &vol.label
                                        }
                                    ))
                                    .size(13.0)
                                    .strong()
                                    .color(theme.palette.foreground),
                                );
                                if !vol.file_system.is_empty() {
                                    pill(ui, &vol.file_system, theme.palette.accent_hover, &theme);
                                }
                            },
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{} free", format_bytes(vol.free_bytes, 1)))
                                    .size(11.5)
                                    .color(theme.palette.secondary_text),
                            );
                        });
                    });
                    progress_bar(ui, &theme, vol.used_pct, disk_color, 8.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} used of {} ({})",
                                format_bytes(vol.used_bytes, 1),
                                format_bytes(vol.total_bytes, 1),
                                format_percent(vol.used_pct, 1)
                            ))
                            .size(11.0)
                            .color(theme.palette.secondary_text),
                        );
                    });
                    if i + 1 < st.volumes.len() {
                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(6.0);
                    }
                }
            }
        });
    }

    pub(super) fn page_battery(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let s = self.snapshot.clone();
        let bat_color = metric_color(&theme, crate::model::MetricKind::Battery);
        heading(
            ui,
            &theme,
            "Battery",
            "Charge, health, wear, power rate and remaining time from Windows user-mode APIs",
        );
        if !self.cfg.enable_battery {
            disabled_note(ui, &theme, "Battery monitoring is disabled. Enable it on the Settings page.");
            return;
        }
        let b = &s.battery;
        if !b.present {
            card(ui, &theme, |ui| {
                card_title(ui, &theme, "No system battery detected", "");
                ui.label(
                    RichText::new(
                        "Windows reports no battery on this device. Battery tiles and strip modules show N/A on desktops and virtual machines.",
                    )
                    .size(12.3)
                    .color(theme.palette.secondary_text),
                );
            });
            return;
        }

        let state_color = match b.state {
            BatteryState::Charging => theme.palette.status_good,
            BatteryState::Discharging if b.percentage <= 20.0 => theme.palette.status_critical,
            BatteryState::Discharging => theme.palette.status_warn,
            _ => bat_color,
        };
        let rate_text = b
            .rate_mw
            .map(|rate| {
                let w = rate as f64 / 1000.0;
                if rate > 0 {
                    format!("{w:+.1} W charging")
                } else if rate < 0 {
                    format!("{w:+.1} W discharging")
                } else {
                    "0.0 W".to_string()
                }
            })
            .unwrap_or_else(|| "Rate unavailable".to_string());
        let remaining_text = b
            .estimated_remaining_seconds
            .map(format_duration)
            .unwrap_or_else(|| "Unknown".to_string());

        ui.columns(4, |cols| {
            stat_tile(
                &mut cols[0],
                &theme,
                "CHARGE",
                &format_percent(b.percentage, 0),
                if b.ac_online { "AC connected" } else { "On battery" },
                state_color,
            );
            stat_tile(
                &mut cols[1],
                &theme,
                "STATE",
                b.state.label(),
                &rate_text,
                state_color,
            );
            stat_tile(
                &mut cols[2],
                &theme,
                "HEALTH",
                &b.health_percent
                    .map(|h| format_percent(h, 1))
                    .unwrap_or_else(|| "N/A".to_string()),
                &b.wear_percent
                    .map(|w| format!("Wear {}", format_percent(w, 1)))
                    .unwrap_or_else(|| "Design capacity not exposed".to_string()),
                theme.palette.status_good,
            );
            stat_tile(
                &mut cols[3],
                &theme,
                "REMAINING",
                &remaining_text,
                "Windows battery estimate",
                theme.palette.foreground,
            );
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(ui, &theme, "Battery Charge History", "Charge percentage while ByteOn-RS runs");
            let hist = last_values(&s.history.battery_pct, 300);
            if hist.iter().any(|v| *v > 0.0) {
                chart(ui, &theme, &[(&hist, bat_color)], Some(100.0), 150.0);
            } else {
                ui.label(
                    RichText::new("History starts after the first battery sample.")
                        .size(12.0)
                        .color(theme.palette.secondary_text),
                );
            }
            ui.add_space(8.0);
            progress_bar(ui, &theme, b.percentage, state_color, 10.0);
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(ui, &theme, "Battery Details", "");
            key_value(
                ui,
                &theme,
                "Manufacturer",
                if b.manufacturer.is_empty() {
                    "Not reported"
                } else {
                    &b.manufacturer
                },
            );
            key_value(ui, &theme, "State", b.state.label());
            key_value(ui, &theme, "AC online", if b.ac_online { "Yes" } else { "No" });
            key_value(
                ui,
                &theme,
                "Design capacity",
                &b.design_capacity_mwh
                    .map(format_milliwatt_hours)
                    .unwrap_or_else(|| "N/A".to_string()),
            );
            key_value(
                ui,
                &theme,
                "Full charge capacity",
                &b.full_charge_capacity_mwh
                    .map(format_milliwatt_hours)
                    .unwrap_or_else(|| "N/A".to_string()),
            );
            key_value(
                ui,
                &theme,
                "Current capacity",
                &b.current_capacity_mwh
                    .map(format_milliwatt_hours)
                    .unwrap_or_else(|| "N/A".to_string()),
            );
            key_value(
                ui,
                &theme,
                "Health",
                &b.health_percent
                    .map(|h| format_percent(h, 1))
                    .unwrap_or_else(|| "N/A".to_string()),
            );
            key_value(
                ui,
                &theme,
                "Wear",
                &b.wear_percent
                    .map(|w| format_percent(w, 1))
                    .unwrap_or_else(|| "N/A".to_string()),
            );
            key_value(
                ui,
                &theme,
                "Voltage",
                &b.voltage_mv
                    .map(|mv| format!("{:.2} V", mv as f64 / 1000.0))
                    .unwrap_or_else(|| "N/A".to_string()),
            );
            key_value(ui, &theme, "Power rate", &rate_text);
            key_value(
                ui,
                &theme,
                "Cycle count",
                &b.cycle_count
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| "N/A".to_string()),
            );
            key_value(ui, &theme, "Estimated remaining", &remaining_text);
        });
    }

    pub(super) fn page_power(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let s = self.snapshot.clone();
        let total_color = theme.palette.status_warn;
        let cpu_color = metric_color(&theme, crate::model::MetricKind::Cpu);
        let gpu_color = metric_color(&theme, crate::model::MetricKind::Gpu);
        heading(
            ui,
            &theme,
            "Power Consumption",
            "Real-time CPU RAPL, GPU, battery and system power draw (measured sensors only)",
        );
        if !self.cfg.enable_power {
            disabled_note(ui, &theme, "Power monitoring is disabled. Enable it on the Settings page to read energy meters.");
            ui.add_space(10.0);
        }
        let p = &s.power;
        let cpu_power_sub = {
            let mut parts: Vec<String> = Vec::new();
            if let Some(c) = p.cpu_cores_watts {
                parts.push(format!("Cores {}", format_watts(c, 1)));
            }
            if let Some(i) = p.igpu_watts {
                parts.push(format!("iGPU {}", format_watts(i, 1)));
            }
            if parts.is_empty() {
                "Windows Energy Meter (RAPL)".to_string()
            } else {
                parts.join(" · ")
            }
        };
        let gpu_power_sub = if let Some(limit) = p.gpu_power_limit_watts {
            format!("TDP limit {}", format_watts(limit, 0))
        } else if p.gpu_power_source.is_empty() {
            "No board power sensor exposed".to_string()
        } else {
            p.gpu_power_source.clone()
        };
        let total_sub = p.total_source_label.clone();

        ui.columns(4, |cols| {
            stat_tile(
                &mut cols[0],
                &theme,
                "CPU PACKAGE POWER",
                &p.cpu_package_watts
                    .map(|w| format_watts(w, 1))
                    .unwrap_or_else(|| "N/A".to_string()),
                &cpu_power_sub,
                cpu_color,
            );
            stat_tile(
                &mut cols[1],
                &theme,
                "GPU POWER DRAW",
                &p.gpu_watts
                    .map(|w| format_watts(w, 1))
                    .unwrap_or_else(|| "N/A".to_string()),
                &gpu_power_sub,
                gpu_color,
            );
            stat_tile(
                &mut cols[2],
                &theme,
                "TOTAL SYSTEM POWER",
                &p.total_system_watts
                    .map(|w| format_watts(w, 1))
                    .unwrap_or_else(|| "N/A".to_string()),
                &total_sub,
                total_color,
            );
            stat_tile(
                &mut cols[3],
                &theme,
                "SESSION ENERGY",
                &format!("{:.3} Wh", p.session_energy_wh),
                "Measured since ByteOn-RS started",
                theme.palette.foreground,
            );
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(
                ui,
                &theme,
                "Power Consumption History (Watts)",
                "Only measured values are plotted. Gaps stay at zero.",
            );
            let total_hist = last_values(&s.history.total_power_w, 300);
            let cpu_hist = last_values(&s.history.cpu_power_w, 300);
            let gpu_hist = last_values(&s.history.gpu_power_w, 300);
            ui.horizontal(|ui| {
                legend_item(ui, total_color, "Total", &theme);
                legend_item(ui, cpu_color, "CPU", &theme);
                legend_item(ui, gpu_color, "GPU", &theme);
            });
            ui.add_space(4.0);
            chart(
                ui,
                &theme,
                &[
                    (&total_hist, total_color),
                    (&cpu_hist, cpu_color),
                    (&gpu_hist, gpu_color),
                ],
                None,
                170.0,
            );
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(
                ui,
                &theme,
                "Hardware Power Rails & Telemetry Sources",
                "RAPL energy meter rails, ACPI platform meter, battery discharge and GPU power",
            );
            if p.rails.is_empty() {
                ui.label(
                    RichText::new(
                        "No hardware power meter is exposed on this machine. Windows Energy Meter, ACPI Power Meter, battery discharge and NVIDIA NVML are read when the firmware or driver provides them.",
                    )
                    .size(12.0)
                    .color(theme.palette.secondary_text),
                );
            } else {
                let w = ui.available_width();
                ui.horizontal(|ui| {
                    let label_color = theme.palette.secondary_text;
                    ui.allocate_ui_with_layout(
                        Vec2::new(w * 0.44, 20.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.label(RichText::new("RAIL").size(10.5).strong().color(label_color));
                        },
                    );
                    ui.allocate_ui_with_layout(
                        Vec2::new(w * 0.36, 20.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.label(RichText::new("SOURCE").size(10.5).strong().color(label_color));
                        },
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new("POWER").size(10.5).strong().color(label_color));
                    });
                });
                ui.separator();
                for rail in &p.rails {
                    let w = ui.available_width();
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(w * 0.44, 22.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&rail.name)
                                            .size(12.0)
                                            .color(theme.palette.foreground),
                                    )
                                    .truncate(),
                                );
                            },
                        );
                        ui.allocate_ui_with_layout(
                            Vec2::new(w * 0.36, 22.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&rail.source)
                                            .size(10.8)
                                            .color(theme.palette.secondary_text),
                                    )
                                    .truncate(),
                                );
                            },
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format_watts(rail.watts, 2))
                                    .size(12.2)
                                    .strong()
                                    .color(theme.palette.foreground),
                            );
                        });
                    });
                }
            }
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_title(ui, &theme, "How Total Power Is Chosen", "");
            ui.label(
                RichText::new(
                    "1. Battery discharge rate on battery power (a full-system measurement).\n2. Windows ACPI platform power meter when present.\n3. Otherwise the sum of measured rails: CPU package + DRAM + discrete GPU. If the GPU sensor is missing, the label says so instead of guessing.",
                )
                .size(11.8)
                .color(theme.palette.secondary_text),
            );
        });
    }
}

fn gpu_row(ui: &mut Ui, theme: &ThemeDefinition, dev: &GpuDeviceSnapshot) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(&dev.name)
                .size(12.8)
                .strong()
                .color(theme.palette.foreground),
        );
        pill(
            ui,
            &format_percent(dev.utilization_pct, 0),
            metric_color(theme, crate::model::MetricKind::Gpu),
            theme,
        );
    });
    ui.label(
        RichText::new(format!(
            "VRAM {} / {} · shared {} · temp {} · power {}",
            format_bytes(dev.dedicated_used_bytes, 1),
            format_bytes(dev.dedicated_total_bytes, 1),
            format_bytes(dev.shared_used_bytes, 1),
            dev.temperature_c
                .map(format_temperature)
                .unwrap_or_else(|| "N/A".to_string()),
            dev.power_watts
                .map(|w| format_watts(w, 1))
                .unwrap_or_else(|| "N/A".to_string()),
        ))
        .size(11.3)
        .color(theme.palette.secondary_text),
    );
}

fn adapter_row(
    ui: &mut Ui,
    theme: &ThemeDefinition,
    adapter: &NetworkAdapterInfo,
    down_color: Color32,
    up_color: Color32,
) {
    let row_w = ui.available_width();
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new((row_w - 120.0).max(160.0), 24.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(&adapter.friendly_name)
                            .size(12.8)
                            .strong()
                            .color(theme.palette.foreground),
                    )
                    .truncate(),
                );
            },
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            pill(
                ui,
                if adapter.is_up { "UP" } else { "DOWN" },
                if adapter.is_up {
                    theme.palette.status_good
                } else {
                    theme.palette.secondary_text
                },
                theme,
            );
            ui.label(
                RichText::new(format_link_speed(adapter.link_speed_bps))
                    .size(11.0)
                    .color(theme.palette.secondary_text),
            );
        });
    });
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("DL {}", format_speed(adapter.down_bytes_per_sec)))
                .size(12.0)
                .strong()
                .color(down_color),
        );
        ui.label(
            RichText::new(format!("UL {}", format_speed(adapter.up_bytes_per_sec)))
                .size(12.0)
                .strong()
                .color(up_color),
        );
        ui.label(
            RichText::new(format!(
                "Session DL {} · UL {}",
                format_bytes(adapter.session_down_bytes, 1),
                format_bytes(adapter.session_up_bytes, 1)
            ))
            .size(11.0)
            .color(theme.palette.secondary_text),
        );
    });
}

