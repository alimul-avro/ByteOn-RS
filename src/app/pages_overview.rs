use super::widgets::{
    alpha, card, ellipsize, heading, last_values, metric_card, pill, secondary_button,
    segment_button, toggle_row,
};
use super::{ByteOnApp, Page};
use crate::autostart;
use crate::config::TaskbarIntegration;
use crate::format::*;
use crate::model::MetricKind;
use crate::monitor::AlertThresholds;
use crate::taskbar::{TaskbarModeState, TaskbarView};
use crate::theme::{metric_color, ThemeDefinition};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Frame, Margin, RichText, Sense, Stroke, Ui, Vec2,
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
        let old_taskbar = self.cfg.taskbar_enabled;
        let old_strip = self.cfg.strip_enabled;
        let old_click = self.cfg.strip_click_through;
        let old_graphs = self.cfg.taskbar_show_graphs;
        let old_start = self.cfg.start_with_windows;
        let old_alerts = self.cfg.alerts.enabled;
        card(ui, &theme, |ui| {
            ui.columns(2, |cols| {
                toggle_row(
                    &mut cols[0],
                    &theme,
                    "Taskbar Monitor",
                    "Native monitor inside the Windows taskbar",
                    &mut self.cfg.taskbar_enabled,
                );
                toggle_row(
                    &mut cols[1],
                    &theme,
                    "Floating Monitor Strip",
                    "Borderless always-on-top telemetry bar",
                    &mut self.cfg.strip_enabled,
                );
                toggle_row(
                    &mut cols[0],
                    &theme,
                    "Taskbar Mini Graphs",
                    "History bars behind each taskbar module",
                    &mut self.cfg.taskbar_show_graphs,
                );
                toggle_row(
                    &mut cols[1],
                    &theme,
                    "Click-Through Strip",
                    "Let mouse input pass to apps below the floating strip",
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

        if self.cfg.taskbar_enabled != old_taskbar
            || self.cfg.strip_enabled != old_strip
            || self.cfg.strip_click_through != old_click
            || self.cfg.taskbar_show_graphs != old_graphs
        {
            self.draft.taskbar_enabled = self.cfg.taskbar_enabled;
            self.draft.strip_enabled = self.cfg.strip_enabled;
            self.draft.strip_click_through = self.cfg.strip_click_through;
            self.draft.taskbar_show_graphs = self.cfg.taskbar_show_graphs;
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

    pub(super) fn page_taskbar_settings(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let status = self.taskbar.status();
        heading(
            ui,
            &theme,
            "Windows Taskbar Monitor",
            "Places ByteOn-RS in the Windows taskbar beside the system tray. Works on Windows 10 and Windows 11.",
        );

        let old_enabled = self.cfg.taskbar_enabled;
        let old_labels = self.cfg.taskbar_show_labels;
        let old_graphs = self.cfg.taskbar_show_graphs;
        let old_fullscreen = self.cfg.taskbar_hide_fullscreen;
        card(ui, &theme, |ui| {
            ui.columns(2, |cols| {
                toggle_row(
                    &mut cols[0],
                    &theme,
                    "Show Taskbar Monitor",
                    "Native monitor docked in the Windows taskbar",
                    &mut self.cfg.taskbar_enabled,
                );
                toggle_row(
                    &mut cols[1],
                    &theme,
                    "Show Module Labels",
                    "Show CPU, RAM, GPU and other labels before values",
                    &mut self.cfg.taskbar_show_labels,
                );
                toggle_row(
                    &mut cols[0],
                    &theme,
                    "Mini Graphs",
                    "Faint history bars behind each taskbar module",
                    &mut self.cfg.taskbar_show_graphs,
                );
                toggle_row(
                    &mut cols[1],
                    &theme,
                    "Auto-Hide in Fullscreen",
                    "Hide the taskbar monitor while a fullscreen app is active",
                    &mut self.cfg.taskbar_hide_fullscreen,
                );
            });
        });
        if self.cfg.taskbar_enabled != old_enabled
            || self.cfg.taskbar_show_labels != old_labels
            || self.cfg.taskbar_show_graphs != old_graphs
            || self.cfg.taskbar_hide_fullscreen != old_fullscreen
        {
            self.draft.taskbar_enabled = self.cfg.taskbar_enabled;
            self.draft.taskbar_show_labels = self.cfg.taskbar_show_labels;
            self.draft.taskbar_show_graphs = self.cfg.taskbar_show_graphs;
            self.draft.taskbar_hide_fullscreen = self.cfg.taskbar_hide_fullscreen;
            self.save_config();
        }

        ui.add_space(10.0);
        let preview_view = TaskbarView::from_state(&self.cfg, &self.snapshot, &self.theme, true);
        card(ui, &theme, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Live Taskbar Preview")
                        .size(14.0)
                        .strong()
                        .color(theme.palette.foreground),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (text, color) = if !self.cfg.taskbar_enabled {
                        (
                            "Taskbar monitor is off".to_string(),
                            theme.palette.secondary_text,
                        )
                    } else {
                        match status.mode {
                            TaskbarModeState::Embedded => (
                                "Active · embedded in the taskbar".to_string(),
                                theme.palette.status_good,
                            ),
                            TaskbarModeState::Overlay => (
                                "Active · docked over the taskbar".to_string(),
                                theme.palette.status_good,
                            ),
                            TaskbarModeState::Unavailable => (
                                "Windows taskbar not found".to_string(),
                                theme.palette.status_warn,
                            ),
                            TaskbarModeState::Off => (
                                "Waiting for the Windows taskbar".to_string(),
                                theme.palette.secondary_text,
                            ),
                        }
                    };
                    pill(ui, &text, color, &theme);
                });
            });
            ui.label(
                RichText::new(
                    "The real taskbar card follows the active theme, modules, labels and graph settings. A desktop without a battery hides the battery slot, like ByteOn.",
                )
                .size(11.2)
                .color(theme.palette.secondary_text),
            );
            ui.add_space(6.0);
            paint_taskbar_preview(ui, &theme, &preview_view);
        });

        ui.add_space(10.0);
        let mut new_integration: Option<TaskbarIntegration> = None;
        card(ui, &theme, |ui| {
            ui.label(
                RichText::new("Integration Mode")
                    .size(14.0)
                    .strong()
                    .color(theme.palette.foreground),
            );
            ui.label(
                RichText::new(
                    "Auto uses an embedded child window on Windows 10 and a docked overlay on Windows 11, like ByteOn.",
                )
                .size(11.4)
                .color(theme.palette.secondary_text),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                for mode in [
                    TaskbarIntegration::Auto,
                    TaskbarIntegration::Embedded,
                    TaskbarIntegration::Overlay,
                ] {
                    if segment_button(
                        ui,
                        self.cfg.taskbar_integration == mode,
                        mode.label(),
                        &theme,
                    )
                    .clicked()
                    {
                        new_integration = Some(mode);
                    }
                }
                ui.label(
                    RichText::new(format!(
                        "Current state: {} · Windows taskbar {}.",
                        status.mode.label(),
                        if status.taskbar_found {
                            "found"
                        } else {
                            "not found"
                        }
                    ))
                    .size(11.3)
                    .color(theme.palette.secondary_text),
                );
            });
            ui.add_space(4.0);
            let detail = match self.cfg.taskbar_integration {
                TaskbarIntegration::Auto => {
                    "Auto: embedded child window on Windows 10, docked overlay directly left of the system tray on Windows 11."
                }
                TaskbarIntegration::Embedded => {
                    "Embedded child: attaches as a child window of the Windows taskbar (Shell_TrayWnd). Best on Windows 10."
                }
                TaskbarIntegration::Overlay => {
                    "Docked overlay: a topmost window docked over the Windows taskbar, directly left of the system tray. Best on Windows 11."
                }
            };
            ui.label(
                RichText::new(detail)
                    .size(11.3)
                    .color(theme.palette.secondary_text),
            );
        });
        if let Some(mode) = new_integration {
            if mode != self.cfg.taskbar_integration {
                self.cfg.taskbar_integration = mode;
                self.draft.taskbar_integration = mode;
                self.save_config();
            }
        }

        ui.add_space(10.0);
        self.ui_module_toggles(ui, &theme);

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            ui.label(
                RichText::new("Taskbar Behaviour")
                    .size(14.0)
                    .strong()
                    .color(theme.palette.foreground),
            );
            for line in [
                "Click a module on the taskbar to open its page in ByteOn-RS. Right-click the taskbar monitor for a short menu.",
                "Docks on the primary Windows taskbar, left of the system tray. It follows taskbar height, DPI, theme changes and Explorer restarts.",
                "The floating strip is separate. Both can run at the same time.",
            ] {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("•")
                            .size(12.5)
                            .strong()
                            .color(theme.palette.accent_hover),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(line)
                                .size(11.8)
                                .color(theme.palette.foreground),
                        )
                        .wrap(),
                    );
                });
            }
        });
    }

    fn ui_module_toggles(&mut self, ui: &mut Ui, theme: &ThemeDefinition) {
        let mut changed_any = false;
        card(ui, theme, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Modules on the monitor")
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
            ui.label(
                RichText::new(
                    "One module set is shared by the taskbar monitor and the floating strip. Disabled collectors show Off.",
                )
                .size(11.2)
                .color(theme.palette.secondary_text),
            );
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
                        theme,
                        kind.full_name(),
                        &format!("Show {} on the monitor", kind.label()),
                        &mut enabled,
                    );
                    if changed {
                        if enabled {
                            if !self.cfg.strip_modules.iter().any(|id| id == kind.id()) {
                                self.cfg.strip_modules.push(kind.id().to_string());
                            }
                        } else if self.cfg.strip_modules.len() > 1 {
                            self.cfg.strip_modules.retain(|id| id != kind.id());
                        } else {
                            self.set_toast("Keep at least one module on the monitor.", false);
                        }
                        // Keep a stable, ByteOn-like module order.
                        self.cfg.strip_modules.sort_by_key(|id| {
                            MetricKind::ALL
                                .iter()
                                .position(|k| k.id() == id)
                                .unwrap_or(99)
                        });
                        self.draft.strip_modules = self.cfg.strip_modules.clone();
                        changed_any = true;
                    }
                }
            });
        });
        if changed_any {
            self.save_config();
        }
    }

    pub(super) fn page_strip_settings(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        heading(
            ui,
            &theme,
            "Floating Monitor Strip",
            "An optional borderless, always-on-top telemetry bar. It is separate from the Windows taskbar monitor. Drag it anywhere; it starts above the taskbar at the bottom-right.",
        );

        let old_enabled = self.cfg.strip_enabled;
        let old_click = self.cfg.strip_click_through;
        let old_labels = self.cfg.strip_show_labels;
        card(ui, &theme, |ui| {
            ui.columns(2, |cols| {
                toggle_row(
                    &mut cols[0],
                    &theme,
                    "Show Floating Strip",
                    "Always-on-top live telemetry window (separate from the taskbar monitor)",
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
        self.ui_module_toggles(ui, &theme);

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
                RichText::new("The floating strip is separate from the native Windows taskbar monitor. Click it to focus this dashboard, or drag it to a new place.")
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

fn paint_taskbar_preview(ui: &mut Ui, theme: &ThemeDefinition, view: &TaskbarView) {
    let width = ui.available_width().max(300.0);
    let sim_h = 58.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, sim_h), Sense::hover());
    let painter = ui.painter_at(rect);
    let taskbar_bg = if view.is_dark {
        Color32::from_rgb(28, 28, 30)
    } else {
        Color32::from_rgb(238, 240, 244)
    };
    let taskbar_fg = if view.is_dark {
        Color32::from_rgb(225, 228, 235)
    } else {
        Color32::from_rgb(32, 36, 44)
    };
    painter.rect_filled(rect, CornerRadius::same(8), taskbar_bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, alpha(theme.palette.border, 140)),
        egui::StrokeKind::Inside,
    );

    // Simulated taskbar: Start button, three pinned app icons, system tray clock.
    let start_rect = egui::Rect::from_min_size(
        rect.left_top() + Vec2::new(14.0, 19.0),
        Vec2::new(20.0, 20.0),
    );
    painter.rect_filled(start_rect, CornerRadius::same(4), Color32::from_rgb(0, 120, 212));
    let mut icon_x = start_rect.right() + 12.0;
    for i in 0..3 {
        let color = if i == 0 {
            Color32::from_rgb(0, 120, 212)
        } else if view.is_dark {
            Color32::from_rgb(84, 90, 102)
        } else {
            Color32::from_rgb(150, 156, 168)
        };
        let icon_rect = egui::Rect::from_min_size(
            egui::Pos2::new(icon_x, rect.top() + 20.0),
            Vec2::new(18.0, 18.0),
        );
        painter.rect_filled(icon_rect, CornerRadius::same(4), alpha(color, 180));
        icon_x += 28.0;
    }
    let clock_rect = egui::Rect::from_min_max(
        egui::Pos2::new(rect.right() - 72.0, rect.top() + 14.0),
        egui::Pos2::new(rect.right() - 12.0, rect.bottom() - 14.0),
    );
    painter.text(
        clock_rect.center(),
        Align2::CENTER_CENTER,
        "15:46",
        FontId::proportional(11.0),
        taskbar_fg,
    );

    let label_size = 9.6;
    let value_size = 10.8;
    let measure = |text: &str, size: f32| -> f32 {
        let font = FontId::proportional(size);
        ui.fonts(|fonts| {
            fonts
                .layout_no_wrap(text.to_owned(), font, Color32::WHITE)
                .size()
                .x
        })
    };
    let gap_cells = 10.0;
    let mut widths: Vec<f32> = Vec::with_capacity(view.modules.len());
    for module in &view.modules {
        let label_w = if view.show_labels {
            measure(module.label, label_size)
        } else {
            0.0
        };
        let value_w = measure(&module.value, value_size);
        let gap = if view.show_labels { 4.0 } else { 0.0 };
        widths.push(label_w + gap + value_w + 18.0);
    }
    let gaps = if view.modules.is_empty() {
        0.0
    } else {
        gap_cells * (view.modules.len() - 1) as f32
    };
    let wanted = 12.0 + widths.iter().sum::<f32>() + gaps;
    let avail_left = icon_x + 12.0;
    let avail_right = rect.right() - 84.0;
    let avail_w = (avail_right - avail_left).max(80.0);
    let card_w = wanted.min(avail_w).max(60.0);
    let card = egui::Rect::from_min_size(
        egui::Pos2::new(avail_right - card_w, rect.top() + 5.0),
        Vec2::new(card_w, sim_h - 10.0),
    );
    let radius = (view.radius as f32 * 0.75).clamp(4.0, 10.0) as u8;
    painter.rect_filled(card, CornerRadius::same(radius), view.surface);
    painter.rect_stroke(
        card,
        CornerRadius::same(radius),
        Stroke::new(1.0_f32, view.border),
        egui::StrokeKind::Inside,
    );
    let clip = painter.with_clip_rect(card);

    if view.modules.is_empty() {
        clip.text(
            card.center(),
            Align2::CENTER_CENTER,
            if view.enabled {
                "No modules selected"
            } else {
                "Taskbar monitor is off"
            },
            FontId::proportional(11.0),
            view.foreground,
        );
        return;
    }

    let mut x = card.left() + 6.0;
    for (i, module) in view.modules.iter().enumerate() {
        let cell_w = widths[i];
        if x + cell_w > card.right() + gap_cells + 1.0 {
            break;
        }
        if view.show_graphs && !module.history.is_empty() {
            let bars = module.history.len().min(12);
            let area_x0 = x + 9.0;
            let area_w = (cell_w - 18.0).max(10.0);
            let step = area_w / bars as f32;
            let bar_w = (step * 0.62).max(1.5);
            let max_v = if module.history_max > 0.0 {
                module.history_max
            } else {
                1.0
            };
            let max_h = (card.height() - 10.0) * 0.42;
            let start = module.history.len() - bars;
            for (j, value) in module.history[start..].iter().enumerate() {
                let frac = (value / max_v).clamp(0.0, 1.0);
                let bh = (frac * max_h).max(1.5);
                let bx = area_x0 + j as f32 * step;
                let bar = egui::Rect::from_min_size(
                    egui::Pos2::new(bx, card.bottom() - 5.0 - bh),
                    Vec2::new(bar_w, bh),
                );
                clip.rect_filled(bar, CornerRadius::same(1), theme.mix(view.surface, module.color, 0.30));
            }
        }
        let mut tx = x + 9.0;
        if view.show_labels {
            clip.text(
                egui::Pos2::new(tx, card.center().y - 1.0),
                Align2::LEFT_CENTER,
                module.label,
                FontId::proportional(label_size),
                module.color,
            );
            tx += measure(module.label, label_size) + 4.0;
        }
        clip.text(
            egui::Pos2::new(tx, card.center().y - 1.0),
            Align2::LEFT_CENTER,
            module.value.as_str(),
            FontId::proportional(value_size),
            view.foreground,
        );
        x += cell_w + gap_cells;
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

