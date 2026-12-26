use crate::model::MetricKind;
use crate::theme::{metric_color, ThemeDefinition};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, Pos2, Rect, Response,
    RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
};


pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

pub fn contrast_text(bg: Color32) -> Color32 {
    let luma = (0.299 * bg.r() as f32 + 0.587 * bg.g() as f32 + 0.114 * bg.b() as f32) / 255.0;
    if luma > 0.62 {
        Color32::from_rgb(10, 14, 22)
    } else {
        Color32::WHITE
    }
}

pub fn ellipsize(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

pub fn apply_theme(ctx: &egui::Context, theme: &ThemeDefinition) {
    let p = &theme.palette;
    let mut style = (*ctx.style()).clone();
    let mut visuals = if theme.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.override_text_color = Some(p.foreground);
    visuals.panel_fill = p.background;
    visuals.window_fill = p.surface;
    visuals.window_stroke = Stroke::new(theme.border_thickness, p.border);
    visuals.window_corner_radius = CornerRadius::same(theme.radius);
    visuals.menu_corner_radius = CornerRadius::same(theme.radius.min(10));
    visuals.extreme_bg_color = p.surface_alt;
    visuals.faint_bg_color = p.surface_alt;
    visuals.code_bg_color = p.surface_alt;
    visuals.selection.bg_fill = p.selection;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.foreground);
    visuals.hyperlink_color = p.accent_hover;

    let radius = CornerRadius::same(6);
    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.weak_bg_fill = p.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.foreground);
    visuals.widgets.noninteractive.corner_radius = radius;

    visuals.widgets.inactive.bg_fill = p.surface_alt;
    visuals.widgets.inactive.weak_bg_fill = p.surface_alt;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.foreground);
    visuals.widgets.inactive.corner_radius = radius;

    visuals.widgets.hovered.bg_fill = p.hover;
    visuals.widgets.hovered.weak_bg_fill = p.hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.foreground);
    visuals.widgets.hovered.corner_radius = radius;

    visuals.widgets.active.bg_fill = p.active;
    visuals.widgets.active.weak_bg_fill = p.active;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent_hover);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.foreground);
    visuals.widgets.active.corner_radius = radius;

    visuals.widgets.open.bg_fill = p.hover;
    visuals.widgets.open.weak_bg_fill = p.hover;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.foreground);
    visuals.widgets.open.corner_radius = radius;

    style.visuals = visuals;
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 5.0);
    style.spacing.interact_size.y = 30.0;
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.floating = true;
    style.text_styles.insert(
        egui::TextStyle::Body,
        FontId::proportional(13.5),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        FontId::proportional(13.0),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        FontId::proportional(11.0),
    );
    style.text_styles.insert(
        egui::TextStyle::Heading,
        FontId::proportional(22.0),
    );
    style.text_styles.insert(
        egui::TextStyle::Monospace,
        FontId::monospace(12.5),
    );
    ctx.set_style(style);
}

pub fn card<R>(
    ui: &mut Ui,
    theme: &ThemeDefinition,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let frame = Frame::NONE
        .fill(theme.palette.surface)
        .stroke(Stroke::new(theme.border_thickness, theme.palette.border))
        .corner_radius(CornerRadius::same(theme.radius))
        .inner_margin(Margin::same(14));
    frame
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui)
        })
        .inner
}

pub fn fixed_card<R>(
    ui: &mut Ui,
    theme: &ThemeDefinition,
    width: f32,
    height: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let frame = Frame::NONE
        .fill(theme.palette.surface)
        .stroke(Stroke::new(theme.border_thickness, theme.palette.border))
        .corner_radius(CornerRadius::same(theme.radius))
        .inner_margin(Margin::same(14));
    ui.allocate_ui_with_layout(
        Vec2::new(width, height),
        Layout::top_down(Align::Min),
        |ui| {
            ui.set_min_size(Vec2::new(width, height));
            frame
                .show(ui, |ui| {
                    let inner_w = (width - 28.0).max(0.0);
                    ui.set_width(inner_w);
                    ui.set_min_size(Vec2::new(inner_w, (height - 28.0).max(0.0)));
                    add_contents(ui)
                })
                .inner
        },
    )
    .inner
}

pub fn heading(ui: &mut Ui, theme: &ThemeDefinition, title: &str, subtitle: &str) {
    ui.label(
        RichText::new(title)
            .size(24.0)
            .strong()
            .color(theme.palette.foreground),
    );
    ui.add(
        egui::Label::new(
            RichText::new(subtitle)
                .size(12.5)
                .color(theme.palette.secondary_text),
        )
        .wrap(),
    );
    ui.add_space(14.0);
}

pub fn primary_button(ui: &mut Ui, label: &str, theme: &ThemeDefinition) -> Response {
    let fill = theme.palette.accent;
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(12.5)
                .strong()
                .color(contrast_text(fill)),
        )
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, theme.palette.accent_hover))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 30.0)),
    )
}

pub fn secondary_button(ui: &mut Ui, label: &str, theme: &ThemeDefinition) -> Response {
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(12.5)
                .color(theme.palette.foreground),
        )
        .fill(theme.palette.surface_alt)
        .stroke(Stroke::new(1.0_f32, theme.palette.border))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 28.0)),
    )
}

pub fn small_button(ui: &mut Ui, label: &str, theme: &ThemeDefinition) -> Response {
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(11.5)
                .color(theme.palette.foreground),
        )
        .fill(theme.palette.surface_alt)
        .stroke(Stroke::new(1.0_f32, theme.palette.border))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 24.0)),
    )
}

pub fn danger_button(ui: &mut Ui, label: &str, theme: &ThemeDefinition, tiny: bool) -> Response {
    let color = theme.palette.status_critical;
    let size = if tiny { 11.0 } else { 12.5 };
    let height = if tiny { 23.0 } else { 28.0 };
    ui.add(
        egui::Button::new(RichText::new(label).size(size).strong().color(color))
            .fill(alpha(color, 24))
            .stroke(Stroke::new(1.0_f32, alpha(color, 140)))
            .corner_radius(CornerRadius::same(5))
            .min_size(Vec2::new(if tiny { 48.0 } else { 0.0 }, height)),
    )
}

pub fn segment_button(
    ui: &mut Ui,
    selected: bool,
    label: &str,
    theme: &ThemeDefinition,
) -> Response {
    let fill = if selected {
        theme.palette.accent
    } else {
        theme.palette.surface_alt
    };
    let stroke = if selected {
        theme.palette.accent_hover
    } else {
        theme.palette.border
    };
    let color = if selected {
        contrast_text(fill)
    } else {
        theme.palette.foreground
    };
    ui.add(
        egui::Button::new(RichText::new(label).size(11.5).strong().color(color))
            .fill(fill)
            .stroke(Stroke::new(1.0_f32, stroke))
            .corner_radius(CornerRadius::same(6))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

pub fn toggle(ui: &mut Ui, value: &mut bool, theme: &ThemeDefinition) -> Response {
    let (rect, mut response) =
        ui.allocate_exact_size(Vec2::new(38.0, 20.0), Sense::click());
    let t = ui.ctx().animate_bool_with_time(response.id, *value, 0.12);
    let bg = theme.mix(theme.palette.surface_alt, theme.palette.accent, t);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(10), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, alpha(theme.palette.border, 200)),
        StrokeKind::Inside,
    );
    let cx = rect.left() + 10.0 + (rect.width() - 20.0) * t;
    painter.circle_filled(Pos2::new(cx, rect.center().y), 7.5, Color32::WHITE);
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    response
}

pub fn toggle_row(
    ui: &mut Ui,
    theme: &ThemeDefinition,
    title: &str,
    subtitle: &str,
    value: &mut bool,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let left_w = (ui.available_width() - 46.0).max(60.0);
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
                        RichText::new(ellipsize(subtitle, 44))
                            .size(10.8)
                            .color(theme.palette.secondary_text),
                    )
                    .truncate(),
                );
            },
        );
        if toggle(ui, value, theme).changed() {
            changed = true;
        }
    });
    changed
}

pub fn badge_chip(ui: &mut Ui, label: &str, color: Color32, theme: &ThemeDefinition) -> Response {
    let width = label.chars().count() as f32 * 7.2 + 16.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(6), alpha(color, 26));
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, alpha(color, 110)),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::proportional(10.5),
        color,
    );
    let _ = theme;
    response
}

pub fn pill(
    ui: &mut Ui,
    label: &str,
    color: Color32,
    _theme: &ThemeDefinition,
) {
    Frame::NONE
        .fill(alpha(color, 24))
        .stroke(Stroke::new(1.0_f32, alpha(color, 100)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(label).size(10.5).strong().color(color));
        });
}

pub fn stat_tile(
    ui: &mut Ui,
    theme: &ThemeDefinition,
    label: &str,
    value: &str,
    sub: &str,
    accent: Color32,
) {
    Frame::NONE
        .fill(theme.palette.surface)
        .stroke(Stroke::new(theme.border_thickness, theme.palette.border))
        .corner_radius(CornerRadius::same(theme.radius))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            let w = ui.available_width();
            ui.set_min_width(w);
            ui.set_min_height(62.0);
            ui.label(
                RichText::new(label)
                    .size(11.3)
                    .color(theme.palette.secondary_text),
            );
            ui.label(
                RichText::new(value)
                    .size(20.0)
                    .strong()
                    .color(accent),
            );
            ui.add(
                egui::Label::new(
                    RichText::new(sub)
                        .size(10.3)
                        .color(theme.palette.secondary_text),
                )
                .truncate(),
            );
        });
}

pub fn progress_bar(
    ui: &mut Ui,
    theme: &ThemeDefinition,
    pct: f64,
    color: Color32,
    height: f32,
) -> Response {
    let width = ui.available_width().max(8.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter_at(rect);
    let radius = CornerRadius::same((height * 0.5).round().min(255.0) as u8);
    painter.rect_filled(rect, radius, theme.palette.surface_alt);
    let frac = (pct / 100.0).clamp(0.0, 1.0) as f32;
    if frac > 0.0 {
        let mut fill = rect;
        fill.set_width((rect.width() * frac).max(2.0).min(rect.width()));
        painter.rect_filled(fill, radius, color);
    }
    response
}

pub fn key_value(ui: &mut Ui, theme: &ThemeDefinition, key: &str, value: &str) {
    ui.horizontal(|ui| {
        let key_w = (ui.available_width() * 0.36).max(96.0);
        ui.allocate_ui_with_layout(
            Vec2::new(key_w, 22.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.label(
                    RichText::new(key)
                        .size(12.0)
                        .color(theme.palette.secondary_text),
                );
            },
        );
        ui.add(
            egui::Label::new(
                RichText::new(value)
                    .size(12.3)
                    .strong()
                    .color(theme.palette.foreground),
            )
            .wrap(),
        );
    });
}

pub fn paint_chart(
    painter: &egui::Painter,
    rect: Rect,
    theme: &ThemeDefinition,
    series: &[(&[f32], Color32)],
    max_value: Option<f32>,
    grid: bool,
) {
    if rect.width() < 4.0 || rect.height() < 4.0 {
        return;
    }
    let p = &theme.palette;
    let bg = theme.mix(p.surface_alt, p.background, 0.22);
    painter.rect_filled(rect, CornerRadius::same(6), bg);

    let inner = rect.shrink2(Vec2::new(8.0, 7.0));
    if inner.width() < 4.0 || inner.height() < 4.0 {
        return;
    }

    let max = match max_value {
        Some(m) => m.max(0.1),
        None => {
            let mut m = 0.0f32;
            for (vals, _) in series {
                for &v in *vals {
                    if v.is_finite() {
                        m = m.max(v);
                    }
                }
            }
            (m * 1.15).max(1.0)
        }
    };

    if grid {
        for frac in [0.25f32, 0.5, 0.75] {
            let y = inner.bottom() - inner.height() * frac;
            painter.line_segment(
                [Pos2::new(inner.left(), y), Pos2::new(inner.right(), y)],
                Stroke::new(1.0_f32, alpha(p.border, 55)),
            );
        }
    }

    let clipped = painter.with_clip_rect(inner);
    let multi = series.len() > 1;
    for (vals, color) in series {
        if vals.len() < 2 {
            continue;
        }
        let n = vals.len();
        let points: Vec<Pos2> = vals
            .iter()
            .enumerate()
            .map(|(i, &value)| {
                let x = inner.left() + inner.width() * (i as f32 / (n - 1) as f32);
                let frac = ((if value.is_finite() { value } else { 0.0 }) / max).clamp(0.0, 1.0);
                let y = inner.bottom() - inner.height() * frac;
                Pos2::new(x, y)
            })
            .collect();

        if !multi {
            let fill = alpha(*color, 42);
            for pair in points.windows(2) {
                let a = pair[0];
                let b = pair[1];
                let quad = vec![
                    Pos2::new(a.x, inner.bottom()),
                    Pos2::new(b.x, inner.bottom()),
                    b,
                    a,
                ];
                clipped.add(egui::Shape::convex_polygon(
                    quad,
                    fill,
                    Stroke::NONE,
                ));
            }
        }
        clipped.add(egui::Shape::line(points.clone(), Stroke::new(2.0_f32, *color)));
        if let Some(last) = points.last() {
            clipped.circle_filled(*last, 2.6, *color);
        }
    }

    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, alpha(p.border, 150)),
        StrokeKind::Inside,
    );
}

pub fn chart(
    ui: &mut Ui,
    theme: &ThemeDefinition,
    series: &[(&[f32], Color32)],
    max_value: Option<f32>,
    height: f32,
) -> Response {
    let width = ui.available_width().max(16.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter_at(rect);
    paint_chart(&painter, rect, theme, series, max_value, true);
    response
}

pub fn area_chart(
    ui: &mut Ui,
    theme: &ThemeDefinition,
    values: &[f32],
    color: Color32,
    max_value: Option<f32>,
    height: f32,
) -> Response {
    chart(ui, theme, &[(values, color)], max_value, height)
}

pub fn metric_card(
    ui: &mut Ui,
    theme: &ThemeDefinition,
    kind: MetricKind,
    value: &str,
    subtitle: &str,
    history: &[f32],
    max_value: Option<f32>,
    height: f32,
) -> bool {
    let width = ui.available_width();
    let color = metric_color(theme, kind);
    let mut open = false;
    fixed_card(ui, theme, width, height, |ui| {
        ui.horizontal(|ui| {
            badge_chip(ui, kind.label(), color, theme);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if small_button(ui, "Open", theme).clicked() {
                    open = true;
                }
            });
        });
        ui.add_space(2.0);
        ui.label(
            RichText::new(value)
                .size(24.0)
                .strong()
                .color(theme.palette.foreground),
        );
        ui.add(
            egui::Label::new(
                RichText::new(subtitle)
                    .size(11.3)
                    .color(theme.palette.secondary_text),
            )
            .truncate(),
        );
        ui.add_space(6.0);
        let chart_h = ui.available_height().clamp(36.0, 84.0);
        if history.is_empty() {
            let (rect, _) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), chart_h),
                Sense::hover(),
            );
            ui.painter().rect_filled(
                rect,
                CornerRadius::same(6),
                theme.mix(theme.palette.surface_alt, theme.palette.background, 0.22),
            );
        } else {
            area_chart(ui, theme, history, color, max_value, chart_h);
        }
    });
    open
}

pub fn last_values(values: &std::collections::VecDeque<f32>, max_points: usize) -> Vec<f32> {
    let skip = values.len().saturating_sub(max_points);
    values.iter().skip(skip).copied().collect()
}

pub fn legend_item(ui: &mut Ui, color: Color32, label: &str, theme: &ThemeDefinition) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 4.0, color);
        ui.label(
            RichText::new(label)
                .size(11.3)
                .color(theme.palette.secondary_text),
        );
    });
}
