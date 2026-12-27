use super::widgets::{
    alpha, card, contrast_text, ellipsize, heading, key_value, pill, primary_button,
    secondary_button, segment_button, toggle_row,
};
use super::ByteOnApp;
use crate::config::AppConfig;
use crate::format::*;
use crate::model::SystemSnapshot;
use crate::monitor::MonitoringSettings;
use crate::theme::{metric_color, theme_by_id, ThemeCategory, ThemeDefinition};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Pos2, Rect,
    RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use std::ops::RangeInclusive;

fn paint_theme_card(
    ui: &mut Ui,
    current: &ThemeDefinition,
    t: &ThemeDefinition,
    selected: bool,
) -> (bool, bool) {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 140.0), Sense::click());
    let p = ui.painter_at(rect);
    let tp = &t.palette;

    p.rect_filled(rect, CornerRadius::same(10), tp.background);
    let stroke = if selected {
        Stroke::new(2.0_f32, current.palette.accent_hover)
    } else if resp.hovered() {
        Stroke::new(1.6_f32, tp.accent_hover)
    } else {
        Stroke::new(1.0_f32, alpha(tp.border, 255))
    };
    p.rect_stroke(rect, CornerRadius::same(10), stroke, StrokeKind::Inside);

    // Miniature dashboard preview.
    let prev = Rect::from_min_size(
        rect.min + Vec2::new(10.0, 10.0),
        Vec2::new((width - 20.0).max(10.0), 62.0),
    );
    p.rect_filled(prev, CornerRadius::same(6), tp.surface);
    p.rect_stroke(
        prev,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, alpha(tp.border, 210)),
        StrokeKind::Inside,
    );
    let side = Rect::from_min_size(
        prev.min + Vec2::new(5.0, 5.0),
        Vec2::new((prev.width() * 0.22).clamp(24.0, 42.0), (prev.height() - 10.0).max(8.0)),
    );
    p.rect_filled(side, CornerRadius::same(4), tp.background);
    for (i, col) in [tp.accent, tp.cpu_graph, tp.ram_graph].iter().enumerate() {
        let y = side.top() + 7.0 + i as f32 * 8.0;
        p.rect_filled(
            Rect::from_min_size(
                Pos2::new(side.left() + 5.0, y),
                Vec2::new((side.width() - 10.0).max(4.0), 3.0),
            ),
            CornerRadius::same(1),
            alpha(*col, 200),
        );
    }
    let content_left = side.right() + 6.0;
    let content_right = prev.right() - 6.0;
    let content_w = (content_right - content_left).max(20.0);
    p.rect_filled(
        Rect::from_min_size(
            Pos2::new(content_left, prev.top() + 7.0),
            Vec2::new((content_w * 0.34).max(8.0), 4.0),
        ),
        CornerRadius::same(2),
        alpha(tp.foreground, 180),
    );
    let tile_gap = 5.0;
    let tile_w = ((content_w - tile_gap * 2.0) / 3.0).max(8.0);
    let tile_top = prev.top() + 17.0;
    let tile_h = (prev.bottom() - tile_top - 6.0).max(14.0);
    let colors = [tp.cpu_graph, tp.ram_graph, tp.gpu_graph];
    let shape = [0.35f32, 0.62, 0.45, 0.8, 0.52];
    for (i, col) in colors.iter().enumerate() {
        let tr = Rect::from_min_size(
            Pos2::new(content_left + i as f32 * (tile_w + tile_gap), tile_top),
            Vec2::new(tile_w, tile_h),
        );
        p.rect_filled(tr, CornerRadius::same(4), tp.surface_alt);
        p.rect_filled(
            Rect::from_min_size(
                tr.min + Vec2::new(4.0, 4.0),
                Vec2::new((tile_w * 0.38).max(5.0), 2.5),
            ),
            CornerRadius::same(1),
            alpha(tp.secondary_text, 190),
        );
        let base = tr.bottom() - 6.0;
        let chart_h = (tr.height() - 16.0).max(5.0);
        let pts: Vec<Pos2> = shape
            .iter()
            .enumerate()
            .map(|(j, f)| {
                let frac = if i == 1 {
                    (f * 0.8 + 0.15).min(1.0)
                } else {
                    *f
                };
                Pos2::new(
                    tr.left() + 4.0 + (tile_w - 8.0) * (j as f32 / 4.0),
                    base - chart_h * frac,
                )
            })
            .collect();
        p.add(egui::Shape::line(pts, Stroke::new(1.5_f32, *col)));
    }

    p.text(
        Pos2::new(rect.left() + 12.0, rect.top() + 82.0),
        Align2::LEFT_TOP,
        ellipsize(t.name, 24),
        FontId::proportional(13.2),
        tp.foreground,
    );
    p.text(
        Pos2::new(rect.left() + 12.0, rect.top() + 101.0),
        Align2::LEFT_TOP,
        format!(
            "{} · {} theme · radius {}px",
            t.category.label(),
            if t.is_dark { "Dark" } else { "Light" },
            t.radius
        ),
        FontId::proportional(10.2),
        tp.secondary_text,
    );
    let swatches = [
        tp.accent,
        tp.cpu_graph,
        tp.ram_graph,
        tp.gpu_graph,
        tp.net_down_graph,
        tp.net_up_graph,
        tp.battery_graph,
        tp.storage_graph,
    ];
    for (i, col) in swatches.iter().enumerate() {
        p.circle_filled(
            Pos2::new(rect.left() + 17.0 + i as f32 * 13.0, rect.bottom() - 14.0),
            4.2,
            *col,
        );
    }

    if selected {
        let badge = Rect::from_min_size(Pos2::new(rect.right() - 60.0, rect.top() + 80.0), Vec2::new(48.0, 19.0));
        p.rect_filled(badge, CornerRadius::same(9), tp.accent);
        p.text(
            badge.center(),
            Align2::CENTER_CENTER,
            "ACTIVE",
            FontId::proportional(8.8),
            contrast_text(tp.accent),
        );
    }

    (resp.clicked(), resp.hovered())
}

fn paint_theme_preview(ui: &mut Ui, theme: &ThemeDefinition, s: &SystemSnapshot) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 104.0), Sense::hover());
    let p = ui.painter_at(rect);
    let tp = &theme.palette;
    p.rect_filled(rect, CornerRadius::same(8), tp.background);
    p.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, alpha(tp.border, 230)),
        StrokeKind::Inside,
    );

    let gpu_text = s
        .gpu
        .primary()
        .map(|g| format_percent(g.utilization_pct, 0))
        .unwrap_or_else(|| "N/A".to_string());
    let tiles: [(&str, String, Color32, f32); 4] = [
        (
            "CPU",
            format_percent(s.cpu.utilization_pct, 0),
            metric_color(theme, crate::model::MetricKind::Cpu),
            (s.cpu.utilization_pct / 100.0) as f32,
        ),
        (
            "MEMORY",
            format_percent(s.memory.utilization_pct, 0),
            metric_color(theme, crate::model::MetricKind::Ram),
            (s.memory.utilization_pct / 100.0) as f32,
        ),
        (
            "GPU",
            gpu_text,
            metric_color(theme, crate::model::MetricKind::Gpu),
            s.gpu
                .primary()
                .map(|g| (g.utilization_pct / 100.0) as f32)
                .unwrap_or(0.0),
        ),
        (
            "NETWORK",
            format!("DL {}", format_speed(s.network.down_bytes_per_sec)),
            metric_color(theme, crate::model::MetricKind::Network),
            0.3,
        ),
    ];
    let pad = 14.0;
    let gap = 10.0;
    let tile_w = ((rect.width() - pad * 2.0 - gap * 3.0) / 4.0).max(40.0);
    let top = rect.top() + 14.0;
    let tile_h = rect.height() - 28.0;
    for (i, (label, value, color, frac)) in tiles.iter().enumerate() {
        let tr = Rect::from_min_size(
            Pos2::new(rect.left() + pad + i as f32 * (tile_w + gap), top),
            Vec2::new(tile_w, tile_h),
        );
        p.rect_filled(tr, CornerRadius::same(6), tp.surface);
        p.rect_stroke(
            tr,
            CornerRadius::same(6),
            Stroke::new(1.0_f32, alpha(tp.border, 200)),
            StrokeKind::Inside,
        );
        p.text(
            Pos2::new(tr.left() + 9.0, tr.top() + 7.0),
            Align2::LEFT_TOP,
            *label,
            FontId::proportional(9.5),
            tp.secondary_text,
        );
        p.text(
            Pos2::new(tr.left() + 9.0, tr.top() + 21.0),
            Align2::LEFT_TOP,
            value,
            FontId::proportional(16.5),
            tp.foreground,
        );
        let bar = Rect::from_min_size(
            Pos2::new(tr.left() + 9.0, tr.bottom() - 13.0),
            Vec2::new((tile_w - 18.0).max(10.0), 5.0),
        );
        p.rect_filled(bar, CornerRadius::same(3), tp.surface_alt);
        let mut fill = bar;
        fill.set_width((bar.width() * frac.clamp(0.0, 1.0)).max(2.0));
        p.rect_filled(fill, CornerRadius::same(3), *color);
    }
}

fn setting_row(
    ui: &mut Ui,
    theme: &ThemeDefinition,
    title: &str,
    sub: &str,
    add_control: impl FnOnce(&mut Ui),
) {
    ui.horizontal(|ui| {
        let left_w = (ui.available_width() - 190.0).max(160.0);
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, 40.0),
            Layout::top_down(Align::Min),
            |ui| {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(title)
                        .size(13.0)
                        .strong()
                        .color(theme.palette.foreground),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(sub)
                            .size(10.8)
                            .color(theme.palette.secondary_text),
                    )
                    .truncate(),
                );
            },
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            add_control(ui);
        });
    });
}

fn slider_control(
    ui: &mut Ui,
    theme: &ThemeDefinition,
    title: &str,
    sub: &str,
    value: &mut u32,
    range: RangeInclusive<u32>,
    suffix: &str,
) {
    ui.label(
        RichText::new(title)
            .size(12.3)
            .strong()
            .color(theme.palette.foreground),
    );
    ui.label(
        RichText::new(sub)
            .size(10.7)
            .color(theme.palette.secondary_text),
    );
    ui.spacing_mut().slider_width = (ui.available_width() - 84.0).max(80.0);
    ui.add(egui::Slider::new(value, range).suffix(suffix));
    ui.add_space(6.0);
}

fn card_header(ui: &mut Ui, theme: &ThemeDefinition, title: &str, subtitle: &str) {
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

impl ByteOnApp {
    pub(super) fn page_themes(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let s = self.snapshot.clone();
        heading(
            ui,
            &theme,
            "Themes",
            "27 built-in themes ported from ByteOn. Click a card to apply it everywhere, including the taskbar monitor and floating strip. Hover for a live preview.",
        );

        let all_count = self.themes.len();
        let count_for = |cat: ThemeCategory| self.themes.iter().filter(|t| t.category == cat).count();
        ui.horizontal_wrapped(|ui| {
            if segment_button(ui, self.theme_filter.is_none(), &format!("All ({all_count})"), &theme).clicked() {
                self.theme_filter = None;
            }
            for cat in ThemeCategory::ALL {
                let label = format!("{} ({})", cat.label(), count_for(cat));
                if segment_button(ui, self.theme_filter == Some(cat), &label, &theme).clicked() {
                    self.theme_filter = Some(cat);
                }
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "Active theme: {} · Light and dark themes recolor the whole interface, including charts and status badges.",
                self.theme.name
            ))
            .size(11.5)
            .color(theme.palette.secondary_text),
        );
        ui.add_space(10.0);

        let filtered: Vec<ThemeDefinition> = self
            .themes
            .iter()
            .filter(|t| self.theme_filter.map(|c| t.category == c).unwrap_or(true))
            .cloned()
            .collect();

        let mut clicked_theme: Option<&'static str> = None;
        let mut hovered_theme: Option<&'static str> = None;
        ui.columns(3, |cols| {
            for (i, t) in filtered.iter().enumerate() {
                let col = &mut cols[i % 3];
                let (clicked, hovered) = paint_theme_card(col, &theme, t, t.id == self.cfg.theme_id);
                if clicked {
                    clicked_theme = Some(t.id);
                }
                if hovered {
                    hovered_theme = Some(t.id);
                }
            }
        });

        ui.add_space(12.0);
        let preview = hovered_theme
            .map(theme_by_id)
            .unwrap_or_else(|| self.theme.clone());
        card(ui, &theme, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Live Preview · {}", preview.name))
                        .size(14.0)
                        .strong()
                        .color(theme.palette.foreground),
                );
                if hovered_theme.is_some() {
                    pill(ui, "HOVER PREVIEW", preview.palette.accent_hover, &theme);
                } else {
                    pill(ui, "CURRENT THEME", preview.palette.accent_hover, &theme);
                }
            });
            ui.label(
                RichText::new(if hovered_theme.is_some() {
                    "Previewing the hovered theme with live values. Click its card to apply it."
                } else {
                    "Current theme with live values. Hover any theme card to preview that palette."
                })
                .size(11.2)
                .color(theme.palette.secondary_text),
            );
            ui.add_space(6.0);
            paint_theme_preview(ui, &preview, &s);
        });

        if let Some(id) = clicked_theme {
            self.select_theme(id);
            self.set_toast(format!("Theme applied: {}", theme_by_id(id).name), true);
        }
    }

    pub(super) fn page_settings(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        heading(
            ui,
            &theme,
            "Settings",
            "Refresh rate, monitored modules, alerts, startup behaviour and configuration files",
        );

        let mut apply_clicked = false;
        let mut discard_clicked = false;
        let (status_text, status_color) = if self.draft_dirty {
            ("You have unsaved changes.".to_string(), theme.palette.status_warn)
        } else if let Some((message, ok)) = &self.settings_message {
            (
                message.clone(),
                if *ok {
                    theme.palette.status_good
                } else {
                    theme.palette.status_critical
                },
            )
        } else {
            (
                "Settings are saved and active.".to_string(),
                theme.palette.secondary_text,
            )
        };
        Frame::NONE
            .fill(theme.mix(theme.palette.surface, status_color, 0.08))
            .stroke(Stroke::new(1.0_f32, alpha(status_color, 150)))
            .corner_radius(CornerRadius::same(theme.radius))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&status_text)
                            .size(12.3)
                            .strong()
                            .color(theme.palette.foreground),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_button(ui, "Apply Settings", &theme).clicked() {
                            apply_clicked = true;
                        }
                        if self.draft_dirty && secondary_button(ui, "Discard", &theme).clicked() {
                            discard_clicked = true;
                        }
                    });
                });
            });
        ui.add_space(10.0);

        // ---- General ----
        card(ui, &theme, |ui| {
            card_header(
                ui,
                &theme,
                "General & Refresh Rate",
                "Changes stay in this draft until you click Apply Settings.",
            );
            setting_row(
                ui,
                &theme,
                "Sampling interval",
                "How often hardware telemetry is collected (0.25 s to 10 s)",
                |ui| {
                    let label = format!(
                        "{:.2} s",
                        self.draft.refresh_interval_ms as f64 / 1000.0
                    );
                    egui::ComboBox::from_id_salt("refresh-interval")
                        .width(168.0)
                        .selected_text(label)
                        .show_ui(ui, |ui| {
                            for ms in [250u64, 500, 1000, 2000, 5000, 10_000] {
                                let text = if ms < 1000 {
                                    format!("{ms} ms ({:.1} Hz)", 1000.0 / ms as f64)
                                } else {
                                    format!(
                                        "{:.0} s ({:.2} Hz)",
                                        ms as f64 / 1000.0,
                                        (1000.0 / ms as f64 * 100.0).round() / 100.0
                                    )
                                };
                                ui.selectable_value(&mut self.draft.refresh_interval_ms, ms, text);
                            }
                        });
                },
            );
            ui.add_space(2.0);
            toggle_row(
                ui,
                &theme,
                "Low-End / Eco Mode",
                "Use a 2 s minimum interval to reduce CPU and battery use on slow or battery-powered devices",
                &mut self.draft.low_end_mode,
            );
            let effective = MonitoringSettings::from_config(&self.draft).effective_interval_ms();
            ui.label(
                RichText::new(format!(
                    "Effective sampling interval: {:.2} s{}.",
                    effective as f64 / 1000.0,
                    if self.draft.low_end_mode {
                        " (eco mode enforces a 2 s minimum)"
                    } else {
                        ""
                    }
                ))
                .size(11.3)
                .color(theme.palette.secondary_text),
            );
            ui.add_space(4.0);
            toggle_row(
                ui,
                &theme,
                "Start with Windows",
                "Launch ByteOn-RS automatically when you sign in (current user, HKCU Run key). Applied on save.",
                &mut self.draft.start_with_windows,
            );
        });

        // ---- Modules ----
        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_header(
                ui,
                &theme,
                "Monitored Modules",
                "Turn individual collectors off to save resources. Disabled modules show Off in cards, the taskbar monitor and the floating strip.",
            );
            let mut flags = [
                self.draft.enable_cpu,
                self.draft.enable_ram,
                self.draft.enable_gpu,
                self.draft.enable_network,
                self.draft.enable_storage,
                self.draft.enable_battery,
                self.draft.enable_power,
                self.draft.enable_processes,
            ];
            let titles = [
                "CPU",
                "Memory (RAM)",
                "Graphics (GPU)",
                "Network",
                "Storage (disks)",
                "Battery",
                "Power meter",
                "Process manager",
            ];
            let subs = [
                "Utilization, per-core load, frequency and package power",
                "Physical memory, commit charge and cache",
                "DXGI adapters, VRAM engines and optional NVML data",
                "Adapter throughput, link speed and history totals",
                "PhysicalDisk activity and fixed volume capacity",
                "Charge, health, wear, power rate and remaining time",
                "RAPL, ACPI, GPU and battery power rails",
                "Running Apps collection, search, grouping and actions",
            ];
            ui.columns(2, |cols| {
                for i in 0..flags.len() {
                    let col = &mut cols[i % 2];
                    toggle_row(col, &theme, titles[i], subs[i], &mut flags[i]);
                }
            });
            [
                &mut self.draft.enable_cpu,
                &mut self.draft.enable_ram,
                &mut self.draft.enable_gpu,
                &mut self.draft.enable_network,
                &mut self.draft.enable_storage,
                &mut self.draft.enable_battery,
                &mut self.draft.enable_power,
                &mut self.draft.enable_processes,
            ]
            .into_iter()
            .zip(flags)
            .for_each(|(slot, value)| *slot = value);
        });

        // ---- Alerts ----
        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_header(
                ui,
                &theme,
                "Resource Alerts",
                "Alerts are shown as a banner at the top of Overview while a threshold stays crossed. They stay inside the app — there are no tray notifications.",
            );
            toggle_row(
                ui,
                &theme,
                "Enable resource alerts",
                "Watch CPU, memory, temperature and battery thresholds while ByteOn-RS runs",
                &mut self.draft.alerts.enabled,
            );
            ui.add_space(4.0);
            let mut cpu_t = self.draft.alerts.cpu_threshold_pct;
            let mut ram_t = self.draft.alerts.ram_threshold_pct;
            let mut temp_t = self.draft.alerts.temp_threshold_c;
            let mut bat_t = self.draft.alerts.battery_low_pct;
            let mut sustain = self.draft.alerts.sustain_seconds;
            ui.columns(2, |cols| {
                slider_control(
                    &mut cols[0],
                    &theme,
                    "Sustained CPU usage",
                    "Alert when CPU utilization stays above this limit",
                    &mut cpu_t,
                    50..=99,
                    "%",
                );
                slider_control(
                    &mut cols[1],
                    &theme,
                    "Sustained memory usage",
                    "Alert when physical memory stays above this limit",
                    &mut ram_t,
                    50..=99,
                    "%",
                );
                slider_control(
                    &mut cols[0],
                    &theme,
                    "CPU temperature",
                    "Alert when package temperature stays above this limit",
                    &mut temp_t,
                    55..=105,
                    "°C",
                );
                slider_control(
                    &mut cols[1],
                    &theme,
                    "Low battery",
                    "Alert when on battery power and charge falls below this level",
                    &mut bat_t,
                    5..=50,
                    "%",
                );
                slider_control(
                    &mut cols[0],
                    &theme,
                    "Sustain time",
                    "How long a reading must stay over the limit before alerting",
                    &mut sustain,
                    1..=60,
                    " s",
                );
            });
            self.draft.alerts.cpu_threshold_pct = cpu_t;
            self.draft.alerts.ram_threshold_pct = ram_t;
            self.draft.alerts.temp_threshold_c = temp_t;
            self.draft.alerts.battery_low_pct = bat_t;
            self.draft.alerts.sustain_seconds = sustain;
        });

        // ---- Data & configuration ----
        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_header(
                ui,
                &theme,
                "Configuration & Data Folder",
                "ByteOn-RS keeps settings, saved network totals and runtime data in one folder. No kernel driver or service is installed.",
            );
            key_value(ui, &theme, "Data folder", &self.data_dir.display().to_string());
            key_value(ui, &theme, "Settings file", &self.config_path.display().to_string());
            key_value(
                ui,
                &theme,
                "Network history",
                &self.data_dir.join("network_history.json").display().to_string(),
            );
            key_value(
                ui,
                &theme,
                "Portable mode",
                "Enabled when portable.flag sits next to ByteOn-RS.exe; otherwise %APPDATA%\\ByteOn-RS is used.",
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if secondary_button(ui, "Open data folder", &theme).clicked() {
                    let _ = std::fs::create_dir_all(&self.data_dir);
                    let _ = std::process::Command::new("explorer")
                        .arg(&self.data_dir)
                        .spawn();
                }
                if secondary_button(ui, "Reset draft to defaults", &theme).clicked() {
                    let keep_theme = self.draft.theme_id.clone();
                    let mut defaults = AppConfig::default();
                    defaults.theme_id = keep_theme;
                    self.draft = defaults;
                    self.settings_message = None;
                }
            });
            ui.label(
                RichText::new(
                    "Reset draft keeps your current theme and only changes the draft. Click Apply Settings to make it active.",
                )
                .size(11.0)
                .color(theme.palette.secondary_text),
            );
        });

        if discard_clicked {
            self.discard_settings();
        }
        if apply_clicked {
            self.apply_settings();
        }
        self.draft_dirty = self.draft != self.cfg;
    }

    pub(super) fn page_about(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let icon_id = self.icon_tex.id();
        let data_dir = self.data_dir.display().to_string();
        heading(
            ui,
            &theme,
            "About ByteOn-RS",
            "A native Rust port of ByteOn System Monitor for Windows",
        );

        card(ui, &theme, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::new(egui::load::SizedTexture::new(icon_id, Vec2::new(58.0, 58.0)))
                        .fit_to_exact_size(Vec2::new(58.0, 58.0)),
                );
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("ByteOn-RS")
                                .size(21.0)
                                .strong()
                                .color(theme.palette.foreground),
                        );
                        pill(
                            ui,
                            &format!("v{}", env!("CARGO_PKG_VERSION")),
                            theme.palette.accent_hover,
                            &theme,
                        );
                        pill(ui, "RUST PORT", theme.palette.status_good, &theme);
                    });
                    ui.label(
                        RichText::new("Rust + egui (wgpu, OpenGL fallback) · Windows 10/11 x64 · user-mode telemetry only")
                            .size(12.0)
                            .color(theme.palette.secondary_text),
                    );
                });
            });
            ui.add_space(6.0);
            ui.add(
                egui::Label::new(
                    RichText::new(
                        "A native Windows dashboard rebuilt in Rust from ByteOn's design: live CPU, memory, GPU, network, storage, battery and power telemetry, a native Windows taskbar monitor, a Running Apps process manager, an optional floating monitor strip, and all 27 ByteOn themes. It reads hardware through user-mode Windows APIs — no kernel driver, no background service.",
                    )
                    .size(12.3)
                    .color(theme.palette.foreground),
                )
                .wrap(),
            );
        });

        ui.add_space(10.0);
        ui.columns(2, |cols| {
            card(&mut cols[0], &theme, |ui| {
                card_header(ui, &theme, "Ported from ByteOn", "");
                let items = [
                    "Overview dashboard with live cards and quick controls",
                    "CPU, Memory, GPU, Network, Storage, Battery and Power pages",
                    "Disk Analyzer: fast folder scan, largest items first, delete with confirmation",
                    "Running Apps manager: grouping, search, filters, sort, priority, pause/resume, End confirmation",
                    "Native Windows taskbar monitor: embedded child on Windows 10, docked overlay on Windows 11",
                    "Optional floating always-on-top monitor strip with configurable modules",
                    "All 27 themes (7 light, 7 dark, 8 colorful, 5 special)",
                    "In-app sustained resource alerts",
                    "Persisted all-time network totals and portable data folder",
                    "Command-line snapshot, page, theme and screenshot helpers",
                ];
                for item in items {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("•")
                                .size(12.5)
                                .strong()
                                .color(theme.palette.status_good),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(item)
                                    .size(11.8)
                                    .color(theme.palette.foreground),
                            )
                            .wrap(),
                        );
                    });
                }
            });
            card(&mut cols[1], &theme, |ui| {
                card_header(ui, &theme, "Not Ported (Scope Limits)", "");
                let items = [
                    "Multi-monitor taskbar placement: the taskbar monitor docks on the primary taskbar only",
                    "ByteOn's extended taskbar layouts and per-module surface styles",
                    "Startup Apps and Windows Services tabs",
                    "Tray icon, balloon notifications or a background daemon",
                    "Vendor-specific GPU tools (overclocking, fan curves, RGB)",
                    "CPU fan or motherboard sensor chips that need a kernel driver",
                ];
                for item in items {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("•")
                                .size(12.5)
                                .strong()
                                .color(theme.palette.status_warn),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(item)
                                    .size(11.8)
                                    .color(theme.palette.foreground),
                            )
                            .wrap(),
                        );
                    });
                }
            });
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_header(ui, &theme, "Attribution & License", "");
            ui.add(
                egui::Label::new(
                    RichText::new(
                        "ByteOn-RS is an independent Rust port of ByteOn System Monitor by alimul-avro (C++/Win32). The taskbar monitor and floating strip are inspired by ByteOn and TrafficMonitor. The port keeps the ByteOn look, metric colors, theme palettes and feature set. ByteOn and this port are distributed under the Anti-996 License v1.0, with the upstream TrafficMonitor notice preserved in LICENSE and THIRD_PARTY_NOTICES.md.",
                    )
                    .size(12.2)
                    .color(theme.palette.foreground),
                )
                .wrap(),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Original project:").size(11.8).color(theme.palette.secondary_text));
                ui.hyperlink_to(
                    RichText::new("github.com/alimul-avro/ByteOn")
                        .size(11.8)
                        .color(theme.palette.accent_hover),
                    "https://github.com/alimul-avro/ByteOn",
                );
                ui.label(RichText::new("·").color(theme.palette.secondary_text));
                ui.label(RichText::new("Rust port:").size(11.8).color(theme.palette.secondary_text));
                ui.hyperlink_to(
                    RichText::new("github.com/alimul-avro/ByteOn-RS")
                        .size(11.8)
                        .color(theme.palette.accent_hover),
                    "https://github.com/alimul-avro/ByteOn-RS",
                );
            });
        });

        ui.add_space(10.0);
        card(ui, &theme, |ui| {
            card_header(ui, &theme, "Runtime Data & CLI Helpers", "");
            key_value(ui, &theme, "Data folder", &data_dir);
            ui.add_space(2.0);
            let lines = [
                "ByteOn-RS.exe --snapshot                         Print one JSON telemetry snapshot and exit",
                "ByteOn-RS.exe --page processes                   Open a specific page",
                "ByteOn-RS.exe --theme amoled_black               Start with a specific theme",
                "ByteOn-RS.exe --screenshot shot.png              Save a PNG of the dashboard and exit",
                "ByteOn-RS.exe --help                             Show every command-line option",
            ];
            for line in lines {
                ui.label(
                    RichText::new(line)
                        .size(11.0)
                        .monospace()
                        .color(theme.palette.secondary_text),
                );
            }
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Built with Rust, eframe/egui (wgpu renderer with OpenGL fallback), windows-rs, image and serde. See THIRD_PARTY_NOTICES.md in the repository for component licenses.",
                )
                .size(11.0)
                .color(theme.palette.secondary_text),
            );
        });
    }
}
