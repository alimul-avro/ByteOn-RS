use super::widgets::{
    alpha, card, ellipsize, heading, last_values, metric_card, pill, secondary_button, toggle_row,
};
use super::{ByteOnApp, Page};
use crate::autostart;
use crate::format::*;
use crate::model::MetricKind;
use crate::monitor::AlertThresholds;
use crate::theme::{metric_color, ThemeDefinition};
use eframe::egui::{
    self, Align2, CornerRadius, FontId, Frame, Margin, RichText, Sense, Stroke, Ui, Vec2,
};

impl ByteOnApp {
    pub(super) fn page_overview(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let s = self.snapshot.clone();
        heading(
            ui,
            &theme,
            "System Overview",
            "Real-time hardware telemetry, active appearance, and quick monitor controls",
        );

        if s.alert_active {
            Frame::NONE
                .fill(theme.mix(
                    theme.palette.surface,
                    theme.palette.status_critical,
                    0.14,
                ))
                .stroke(Stroke::new(1.0_f32, theme.palette.status_critical))
                .corner_radius(CornerRadius::same(theme.radius))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        pill(
                            ui,
                            "RESOURCE ALERT",
                            theme.palette.status_critical,
                            &theme,
                        );
                        ui.label(
                            RichText::new(&s.alert_summary)
                                .size(12.5)
                                .strong()
                                .color(theme.palette.foreground),
                        );
                    });
                });
            ui.add_space(10.0);
        }

        // Quick controls
        let old_strip = self.cfg.strip_enabled;
        let old_click = self.cfg.strip_click_through;
        let old_start = self.cfg.start_with_windows;
        let old_alerts = self.cfg.alerts.enabled;
        card(ui, &theme, |ui| {
            ui.columns(2, |cols| {
                toggle_row(
                    &mut cols[0],
                    &theme,
                    "Monitor Strip",
                    "Borderless always-on-top telemetry bar",
                    &mut self.cfg.strip_enabled,
                );
                toggle_row(
                    &mut cols[1],
                    &theme,
                    "Click-Through Strip",
                    "Let mouse input pass to apps below the strip",
                    &mut self.cfg.strip_click_through,
                );
                toggle_row(
                    &mut cols[0],
                    &theme,
                    "Start with Windows",
                    "Launch automatically on Windows sign-in",
                    &mut self.cfg.start_with_windows,
                );
                toggle_row(
                    &mut cols[1],
                    &theme,
                    "Resource Alerts",
                    "Warn when CPU, RAM, temperature or battery crosses a limit",
                    &mut self.cfg.alerts.enabled,
                );
            });
        });

        if self.cfg.strip_enabled != old_strip || self.cfg.strip_click_through != old_click {
            self.draft.strip_enabled = self.cfg.strip_enabled;
            self.draft.strip_click_through = self.cfg.strip_click_through;
            self.save_config();
        }
        if self.cfg.start_with_windows != old_start {
            if let Err(err) = autostart::set_start_with_windows(self.cfg.start_with_windows) {
                self.cfg.start_with_windows = old_start;
                self.draft.start_with_windows = old_start;
                self.set_toast(format!("Could not update the startup setting: {err}"), false);
            } else {
                self.draft.start_with_windows = self.cfg.start_with_windows;
                self.save_config();
                self.set_toast(
                    if self.cfg.start_with_windows {
                        "Start with Windows enabled."
                    } else {
                        "Start with Windows disabled."
                    },
                    true,
                );
            }
        }
        if self.cfg.alerts.enabled != old_alerts {
            self.draft.alerts.enabled = self.cfg.alerts.enabled;
            self.monitor.update_alerts(AlertThresholds::from_config(&self.cfg));
            self.save_config();
            self.set_toast(
                if self.cfg.alerts.enabled {
                    "Resource alerts enabled."
                } else {
                    "Resource alerts disabled."
                },
                true,
            );
        }

        ui.add_space(12.0);
        let mut nav: Option<Page> = None;

        // Row 1: CPU / Memory
        ui.columns(2, |cols| {
            let cpu_value = if self.cfg.enable_cpu {
                format_percent(s.cpu.utilization_pct, 1)
            } else {
                "Off".to_string()
            };
            let mut cpu_parts: Vec<String> = Vec::new();
            if self.cfg.enable_cpu {
                cpu_parts.push(s.cpu.model_name.clone());
                if s.cpu.frequency_mhz > 0.0 {
                    cpu_parts.push(format_frequency_mhz(s.cpu.frequency_mhz));
                }
                if let Some(t) = s.cpu.temperature_c {
                    cpu_parts.push(format_temperature(t));
                }
                if let Some(w) = s.cpu.package_power_watts {
                    cpu_parts.push(format_watts(w, 1));
                }
            } else {
                cpu_parts.push("CPU monitoring is disabled in Settings".to_string());
            }
            if metric_card(
                &mut cols[0],
                &theme,
                MetricKind::Cpu,
                &cpu_value,
                &cpu_parts.join(" · "),
                &last_values(&s.history.cpu_pct, 90),
                Some(100.0),
                170.0,
            ) {
                nav = Some(Page::Cpu);
            }

            let ram_value = if self.cfg.enable_ram {
                format_percent(s.memory.utilization_pct, 1)
            } else {
                "Off".to_string()
            };
            let ram_sub = if self.cfg.enable_ram {
                format!(
                    "{} used of {}",
                    format_bytes(s.memory.used_bytes, 1),
                    format_bytes(s.memory.total_bytes, 1)
                )
            } else {
                "Memory monitoring is disabled in Settings".to_string()
            };
            if metric_card(
                &mut cols[1],
                &theme,
                MetricKind::Ram,
                &ram_value,
                &ram_sub,
                &last_values(&s.history.ram_pct, 90),
                Some(100.0),
                170.0,
            ) {
                nav = Some(Page::Memory);
            }
        });
        ui.add_space(10.0);

        // Row 2: GPU / Network
        ui.columns(2, |cols| {
            let gpu = s.gpu.primary();
            let (gpu_value, mut gpu_sub) = if !self.cfg.enable_gpu {
                ("Off".to_string(), "GPU monitoring is disabled in Settings".to_string())
            } else if let Some(g) = gpu {
                let mut parts = vec![g.name.clone()];
                if g.dedicated_total_bytes > 0 {
                    parts.push(format!(
                        "{}/{}",
                        format_bytes(g.dedicated_used_bytes, 1),
                        format_bytes(g.dedicated_total_bytes, 1)
                    ));
                }
                if let Some(p) = g.power_watts {
                    parts.push(format_watts(p, 1));
                }
                (format_percent(g.utilization_pct, 1), parts.join(" · "))
            } else {
                ("N/A".to_string(), "No hardware GPU detected".to_string())
            };
            if gpu_sub.is_empty() {
                gpu_sub = "No hardware GPU detected".to_string();
            }
            if metric_card(
                &mut cols[0],
                &theme,
                MetricKind::Gpu,
                &gpu_value,
                &gpu_sub,
                &last_values(&s.history.gpu_pct, 90),
                Some(100.0),
                170.0,
            ) {
                nav = Some(Page::Gpu);
            }

            let (net_value, net_sub) = if self.cfg.enable_network {
                (
                    format!("DL {}", format_speed(s.network.down_bytes_per_sec)),
                    format!(
                        "UL {} · {}",
                        format_speed(s.network.up_bytes_per_sec),
                        s.network.active_adapter_name
                    ),
                )
            } else {
                (
                    "Off".to_string(),
                    "Network monitoring is disabled in Settings".to_string(),
                )
            };
            let net_hist = last_values(&s.history.net_down_kbps, 90);
            let net_max = net_hist
                .iter()
                .copied()
                .fold(64.0f32, f32::max)
                * 1.15;
            if metric_card(
                &mut cols[1],
                &theme,
                MetricKind::Network,
                &net_value,
                &net_sub,
                &net_hist,
                Some(net_max.max(64.0)),
                170.0,
            ) {
                nav = Some(Page::Network);
            }
        });
        ui.add_space(10.0);

        // Row 3: Storage / Power
        ui.columns(2, |cols| {
            let (disk_value, disk_sub) = if self.cfg.enable_storage {
                (
                    format_percent(s.storage.active_time_pct, 1),
                    format!(
                        "R: {} · W: {} · {} volume(s)",
                        format_speed(s.storage.read_bytes_per_sec),
                        format_speed(s.storage.write_bytes_per_sec),
                        s.storage.volumes.len()
                    ),
                )
            } else {
                (
                    "Off".to_string(),
                    "Storage monitoring is disabled in Settings".to_string(),
                )
            };
            if metric_card(
                &mut cols[0],
                &theme,
                MetricKind::Storage,
                &disk_value,
                &disk_sub,
                &last_values(&s.history.disk_active_pct, 90),
                Some(100.0),
                170.0,
            ) {
                nav = Some(Page::Storage);
            }

            let (pwr_value, pwr_sub) = if !self.cfg.enable_power {
                (
                    "Off".to_string(),
                    "Power monitoring is disabled in Settings".to_string(),
                )
            } else {
                (
                    s.power
                        .total_system_watts
                        .map(|w| format_watts(w, 1))
                        .unwrap_or_else(|| "N/A".to_string()),
                    s.power.total_source_label.clone(),
                )
            };
            let pwr_hist = last_values(&s.history.total_power_w, 90);
            let pwr_max = {
                let m = pwr_hist.iter().copied().fold(0.0f32, f32::max);
                if m > 0.5 {
                    Some(m * 1.2)
                } else {
                    Some(10.0)
                }
            };
            if metric_card(
                &mut cols[1],
                &theme,
                MetricKind::Power,
                &pwr_value,
                &pwr_sub,
                &pwr_hist,
                pwr_max,
                170.0,
            ) {
                nav = Some(Page::Power);
            }
        });

        if let Some(page) = nav {
            self.page = page;
        }
    }

    pub(super) fn page_strip_settings(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        heading(
            ui,
            &theme,
            "Floating Monitor Strip",
            "A borderless, always-on-top telemetry bar. Drag it anywhere; it starts above the taskbar at the bottom-right.",
        );

        let old_enabled = self.cfg.strip_enabled;
        let old_click = self.cfg.strip_click_through;
        let old_labels = self.cfg.strip_show_labels;
        card(ui, &theme, |ui| {
            ui.columns(2, |cols| {
                toggle_row(
                    &mut cols[0],
                    &theme,
                    "Show Monitor Strip",
                    "Always-on-top live telemetry window",
                    &mut self.cfg.strip_enabled,
                );
                toggle_row(
                    &mut cols[1],
                    &theme,
                    "Show Module Labels",
                    "Show CPU, RAM, GPU and other labels above values",
                    &mut self.cfg.strip_show_labels,
                );
                toggle_row(
                    &mut cols[0],
                    &theme,
                    "Click-Through",
                    "Let mouse input pass to apps below the strip (turn off to drag)",
                    &mut self.cfg.strip_click_through,
                );
            });
        });
        if self.cfg.strip_enabled != old_enabled
            || self.cfg.strip_click_through != old_click
            || self.cfg.strip_show_labels != old_labels
        {
            self.draft.strip_enabled = self.cfg.strip_enabled;
            self.draft.strip_click_through = self.cfg.strip_click_through;
            self.draft.strip_show_labels = self.cfg.strip_show_labels;
            self.save_config();
        }

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Modules on the strip")
                        .size(14.0)
                        .strong()
                        .color(theme.palette.foreground),
                );
                ui.label(
                    RichText::new(format!("{} selected", self.cfg.strip_modules.len()))
                        .size(11.5)
                        .color(theme.palette.secondary_text),
                );
            });
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                for (i, kind) in MetricKind::ALL.iter().enumerate() {
                    let mut enabled = self
                        .cfg
                        .strip_modules
                        .iter()
                        .any(|id| id == kind.id());
                    let col = &mut cols[i % 2];
                    let changed = toggle_row(
                        col,
                        &theme,
                        kind.full_name(),
                        &format!("Show {} in the monitor strip", kind.label()),
                        &mut enabled,
                    );
                    if changed {
                        if enabled {
                            if !self.cfg.strip_modules.iter().any(|id| id == kind.id()) {
                                self.cfg.strip_modules.push(kind.id().to_string());
                            }
                        } else if self.cfg.strip_modules.len() > 1 {
                            self.cfg
                                .strip_modules
                                .retain(|id| id != kind.id());
                        } else {
                            self.set_toast("Keep at least one module on the strip.", false);
                        }
                        // Keep a stable, ByteOn-like module order.
                        self.cfg.strip_modules.sort_by_key(|id| {
                            MetricKind::ALL
                                .iter()
                                .position(|k| k.id() == id)
                                .unwrap_or(99)
                        });
                        self.draft.strip_modules = self.cfg.strip_modules.clone();
                        self.save_config();
                    }
                }
            });
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            ui.label(
                RichText::new("Position")
                    .size(14.0)
                    .strong()
                    .color(theme.palette.foreground),
            );
            let pos_text = if self.cfg.strip_x >= 0 && self.cfg.strip_y >= 0 {
                format!("Custom position: {}, {}", self.cfg.strip_x, self.cfg.strip_y)
            } else {
                "Bottom-right, above the taskbar (auto)".to_string()
            };
            ui.label(
                RichText::new(pos_text)
                    .size(12.0)
                    .color(theme.palette.secondary_text),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let strip_id = egui::ViewportId::from_hash_of("byteon-monitor-strip");
                let screen = ui
                    .ctx()
                    .input(|i| i.viewport().monitor_size)
                    .unwrap_or_else(|| egui::vec2(1280.0, 720.0));
                let width = self.strip_width();
                if secondary_button(ui, "Dock bottom-right", &theme).clicked() {
                    self.cfg.strip_x = -1;
                    self.cfg.strip_y = -1;
                    self.draft.strip_x = -1;
                    self.draft.strip_y = -1;
                    let pos = egui::pos2(
                        (screen.x - width - 18.0).max(0.0),
                        (screen.y - 58.0).max(0.0),
                    );
                    ui.ctx()
                        .send_viewport_cmd_to(strip_id, egui::ViewportCommand::OuterPosition(pos));
                    self.save_config();
                    self.set_toast("Strip docked at the bottom-right.", true);
                }
                if secondary_button(ui, "Center on screen", &theme).clicked() {
                    let x = ((screen.x - width) * 0.5).max(0.0) as i32;
                    let y = ((screen.y - 44.0) * 0.5).max(0.0) as i32;
                    self.cfg.strip_x = x;
                    self.cfg.strip_y = y;
                    self.draft.strip_x = x;
                    self.draft.strip_y = y;
                    ui.ctx().send_viewport_cmd_to(
                        strip_id,
                        egui::ViewportCommand::OuterPosition(egui::pos2(x as f32, y as f32)),
                    );
                    self.save_config();
                    self.set_toast("Strip centered on the primary screen.", true);
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new("The strip is a separate topmost window, not embedded inside the Windows taskbar. Click it to focus this dashboard, or drag it to a new place.")
                    .size(11.5)
                    .color(theme.palette.secondary_text),
            );
        });
    }

    pub(super) fn ui_strip(&mut self, ui: &mut Ui, _width: f32, theme: &ThemeDefinition) {
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), ui.available_height().max(32.0)),
            Sense::click_and_drag(),
        );
        let painter = ui.painter_at(rect);
        let show_labels = self.cfg.strip_show_labels;
        let modules: Vec<MetricKind> = MetricKind::ALL
            .iter()
            .copied()
            .filter(|k| self.cfg.strip_modules.iter().any(|id| id == k.id()))
            .collect();

        if modules.is_empty() {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "No strip modules selected",
                FontId::proportional(12.0),
                theme.palette.secondary_text,
            );
        } else {
            let cell_w = 106.0;
            let gap = 6.0;
            let n = modules.len() as f32;
            let total = n * cell_w + (n - 1.0) * gap;
            let start_x = rect.left() + ((rect.width() - total) * 0.5).max(4.0);
            let top = rect.top() + 4.0;
            let cell_h = (rect.height() - 8.0).max(28.0);
            let s = &self.snapshot;

            for (i, kind) in modules.iter().enumerate() {
                let x = start_x + i as f32 * (cell_w + gap);
                let cell = egui::Rect::from_min_size(egui::Pos2::new(x, top), Vec2::new(cell_w, cell_h));
                let color = metric_color(theme, *kind);
                painter.rect_filled(
                    cell,
                    CornerRadius::same(6),
                    theme.mix(theme.palette.surface_alt, theme.palette.background, 0.25),
                );
                painter.rect_stroke(
                    cell,
                    CornerRadius::same(6),
                    Stroke::new(1.0_f32, alpha(theme.palette.border, 140)),
                    egui::StrokeKind::Inside,
                );
                let bar = egui::Rect::from_min_size(
                    egui::Pos2::new(cell.left() + 1.0, cell.top() + 6.0),
                    Vec2::new(2.5, (cell.height() - 12.0).max(4.0)),
                );
                painter.rect_filled(bar, CornerRadius::same(2), color);

                let value = strip_value(*kind, s, &self.cfg);
                let clipped = painter.with_clip_rect(cell.shrink2(Vec2::new(6.0, 0.0)));
                if show_labels {
                    clipped.text(
                        egui::Pos2::new(cell.left() + 10.0, cell.top() + 4.0),
                        Align2::LEFT_TOP,
                        kind.label(),
                        FontId::proportional(8.6),
                        theme.palette.secondary_text,
                    );
                    clipped.text(
                        egui::Pos2::new(cell.left() + 10.0, cell.top() + 16.0),
                        Align2::LEFT_TOP,
                        ellipsize(&value, 16),
                        FontId::proportional(12.3),
                        theme.palette.foreground,
                    );
                } else {
                    clipped.text(
                        egui::Pos2::new(cell.left() + 10.0, cell.center().y),
                        Align2::LEFT_CENTER,
                        ellipsize(&value, 17),
                        FontId::proportional(12.8),
                        theme.palette.foreground,
                    );
                }
            }
            painter.line_segment(
                [
                    egui::Pos2::new(rect.left() + 8.0, rect.bottom() - 1.0),
                    egui::Pos2::new(rect.right() - 8.0, rect.bottom() - 1.0),
                ],
                Stroke::new(1.0_f32, alpha(theme.palette.accent, 110)),
            );
        }

        if response.drag_started() {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::StartDrag);
        } else if response.clicked() {
            ui.ctx().send_viewport_cmd_to(
                egui::ViewportId::ROOT,
                egui::ViewportCommand::Visible(true),
            );
            ui.ctx().send_viewport_cmd_to(
                egui::ViewportId::ROOT,
                egui::ViewportCommand::Minimized(false),
            );
            ui.ctx().send_viewport_cmd_to(
                egui::ViewportId::ROOT,
                egui::ViewportCommand::Focus,
            );
        }
    }
}

fn strip_value(
    kind: MetricKind,
    s: &crate::model::SystemSnapshot,
    cfg: &crate::config::AppConfig,
) -> String {
    match kind {
        MetricKind::Cpu => {
            if cfg.enable_cpu {
                format_percent(s.cpu.utilization_pct, 0)
            } else {
                "Off".into()
            }
        }
        MetricKind::Ram => {
            if cfg.enable_ram {
                format_percent(s.memory.utilization_pct, 0)
            } else {
                "Off".into()
            }
        }
        MetricKind::Gpu => {
            if !cfg.enable_gpu {
                "Off".into()
            } else {
                s.gpu
                    .primary()
                    .map(|g| format_percent(g.utilization_pct, 0))
                    .unwrap_or_else(|| "N/A".into())
            }
        }
        MetricKind::Network => {
            if cfg.enable_network {
                format!("DL {}", format_speed(s.network.down_bytes_per_sec))
            } else {
                "Off".into()
            }
        }
        MetricKind::Battery => {
            if !cfg.enable_battery {
                "Off".into()
            } else if s.battery.present {
                format!("{:.0}%", s.battery.percentage)
            } else {
                "N/A".into()
            }
        }
        MetricKind::Storage => {
            if cfg.enable_storage {
                format_percent(s.storage.active_time_pct, 0)
            } else {
                "Off".into()
            }
        }
        MetricKind::Power => {
            if !cfg.enable_power {
                "Off".into()
            } else {
                s.power
                    .total_system_watts
                    .map(|w| format_watts(w, 0))
                    .unwrap_or_else(|| "N/A".into())
            }
        }
    }
}

