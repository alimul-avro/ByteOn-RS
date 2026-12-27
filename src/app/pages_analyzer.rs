use super::widgets::{
    alpha, card, danger_button, ellipsize, heading, primary_button, secondary_button, stat_tile,
};
use super::{ByteOnApp, PendingDelete};
use crate::diskscan::{self, ScanNode};
use crate::format::*;
use crate::theme::{metric_color, ThemeDefinition};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Layout, Margin, RichText, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};
use std::collections::HashSet;
use std::path::PathBuf;

/// Most rows drawn in one frame. Deeper items are still reachable by collapsing
/// other branches; this keeps the page fast and light on huge volumes.
const MAX_VISIBLE_ROWS: usize = 800;

struct VisibleRow<'a> {
    node: &'a ScanNode,
    depth: usize,
    parent_size: u64,
    expanded: bool,
}

fn collect_visible<'a>(
    node: &'a ScanNode,
    depth: usize,
    parent_size: u64,
    expanded: &HashSet<PathBuf>,
    out: &mut Vec<VisibleRow<'a>>,
) {
    if out.len() >= MAX_VISIBLE_ROWS {
        return;
    }
    let is_expanded = node.is_dir && expanded.contains(&node.path);
    out.push(VisibleRow {
        node,
        depth,
        parent_size,
        expanded: is_expanded,
    });
    if is_expanded {
        for child in &node.children {
            collect_visible(child, depth + 1, node.size, expanded, out);
            if out.len() >= MAX_VISIBLE_ROWS {
                break;
            }
        }
    }
}

fn item_color(name: &str, theme: &ThemeDefinition) -> Color32 {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "exe" | "dll" | "msi" | "sys" => theme.palette.status_critical,
        "zip" | "7z" | "rar" | "iso" | "cab" | "tar" | "gz" => theme.palette.status_warn,
        "mp4" | "mkv" | "avi" | "mov" | "mp3" | "wav" | "flac" => theme.palette.accent_hover,
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" => theme.palette.gpu_graph,
        _ => theme.palette.secondary_text,
    }
}

fn row_text_button(
    ui: &mut Ui,
    rect: egui::Rect,
    label: &str,
    color: Color32,
    width: f32,
) -> bool {
    let button = egui::Button::new(RichText::new(label).size(10.4).strong().color(color))
        .fill(alpha(color, 24))
        .stroke(Stroke::new(1.0_f32, alpha(color, 140)))
        .corner_radius(CornerRadius::same(5))
        .min_size(Vec2::new(width, 22.0));
    ui.put(rect, button).clicked()
}

impl ByteOnApp {
    pub(super) fn page_analyzer(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let accent = metric_color(&theme, crate::model::MetricKind::Storage);
        heading(
            ui,
            &theme,
            "Disk Analyzer",
            "Scan a drive or folder, browse the size tree, open items in Explorer, and delete files or folders to free space",
        );

        // Collect progress from the background scan and take its result.
        if let Some(handle) = self.analyzer_scan.clone() {
            let progress = handle.progress();
            if !progress.active {
                self.analyzer_progress = progress.clone();
                if let Some(result) = handle.take_result() {
                    self.analyzer_status = Some((
                        format!(
                            "Scan complete: {} files in {} folders, {}.",
                            result.root.files,
                            result.root.dirs,
                            format_bytes(result.root.size, 1)
                        ),
                        true,
                    ));
                    self.analyzer_expanded.clear();
                    self.analyzer_selected = None;
                    self.analyzer_expanded.insert(result.root.path.clone());
                    self.analyzer_result = Some(result);
                } else if let Some(err) = progress.error.clone() {
                    self.analyzer_status = Some((err, false));
                }
                self.analyzer_scan = None;
            } else {
                self.analyzer_progress = progress;
            }
        }
        let scanning = self.analyzer_scan.is_some();

        // ---- Scan controls ----
        let volumes = self.snapshot.storage.volumes.clone();
        let mut start_scan = false;
        let mut stop_scan = false;
        let mut pick_path: Option<String> = None;
        card(ui, &theme, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Folder or drive:")
                        .size(12.0)
                        .color(theme.palette.secondary_text),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut self.analyzer_path)
                        .hint_text("C:\\ or C:\\Users\\name")
                        .desired_width(360.0)
                        .font(FontId::proportional(12.5)),
                );
                if scanning {
                    if secondary_button(ui, "Stop scan", &theme).clicked() {
                        stop_scan = true;
                    }
                } else if primary_button(ui, "Scan", &theme).clicked() {
                    start_scan = true;
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Quick pick:")
                        .size(11.5)
                        .color(theme.palette.secondary_text),
                );
                for vol in &volumes {
                    let label = format!(
                        "{} {}",
                        vol.root_path,
                        if vol.label.is_empty() {
                            "Local Disk".to_string()
                        } else {
                            vol.label.clone()
                        }
                    );
                    if secondary_button(ui, &label, &theme).clicked() {
                        pick_path = Some(vol.root_path.clone());
                    }
                }
                if let Ok(profile) = std::env::var("USERPROFILE") {
                    if secondary_button(ui, &format!("{profile} (user)"), &theme).clicked() {
                        pick_path = Some(profile);
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Scanning runs only when you click Scan and stops by itself when done. Nothing runs in the background. Use Clear results to free the tree from memory.",
                )
                .size(10.8)
                .color(theme.palette.secondary_text),
            );
        });

        if let Some(path) = pick_path {
            self.analyzer_path = path;
            start_scan = true;
        }
        if stop_scan {
            if let Some(handle) = &self.analyzer_scan {
                handle.cancel();
            }
        }
        if start_scan {
            let raw = self
                .analyzer_path
                .trim()
                .trim_matches('"')
                .trim()
                .to_string();
            if raw.is_empty() {
                self.analyzer_status =
                    Some(("Enter a folder or drive path to scan.".to_string(), false));
            } else {
                let path = PathBuf::from(&raw);
                if !path.is_dir() {
                    self.analyzer_status =
                        Some((format!("{raw} is not an accessible folder."), false));
                } else {
                    if let Some(handle) = self.analyzer_scan.take() {
                        handle.cancel();
                    }
                    self.analyzer_progress = diskscan::Progress::default();
                    self.analyzer_result = None;
                    self.analyzer_selected = None;
                    self.analyzer_expanded.clear();
                    self.analyzer_status = None;
                    self.analyzer_scan = Some(diskscan::start(path));
                }
            }
        }

        // ---- Status banner ----
        if let Some((message, ok)) = self.analyzer_status.clone() {
            ui.add_space(8.0);
            let color = if ok {
                theme.palette.status_good
            } else {
                theme.palette.status_critical
            };
            egui::Frame::NONE
                .fill(theme.mix(theme.palette.surface, color, 0.12))
                .stroke(Stroke::new(1.0_f32, alpha(color, 160)))
                .corner_radius(CornerRadius::same(theme.radius))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&message)
                                .size(12.0)
                                .strong()
                                .color(theme.palette.foreground),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if secondary_button(ui, "Dismiss", &theme).clicked() {
                                self.analyzer_status = None;
                            }
                        });
                    });
                });
        }

        // ---- Live progress ----
        if scanning {
            ui.add_space(8.0);
            let progress = self.analyzer_progress.clone();
            let mut cancel_now = false;
            card(ui, &theme, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(16.0));
                    ui.label(
                        RichText::new("Scanning...")
                            .size(13.5)
                            .strong()
                            .color(theme.palette.foreground),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if secondary_button(ui, "Cancel", &theme).clicked() {
                            cancel_now = true;
                        }
                    });
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(ellipsize(&progress.current_path, 96))
                        .size(11.5)
                        .color(theme.palette.secondary_text),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (label, value) in [
                        ("Files", progress.files.to_string()),
                        ("Folders", progress.dirs.to_string()),
                        ("Size so far", format_bytes(progress.bytes, 1)),
                    ] {
                        ui.label(
                            RichText::new(format!("{label}:"))
                                .size(11.8)
                                .color(theme.palette.secondary_text),
                        );
                        ui.label(
                            RichText::new(value)
                                .size(12.0)
                                .strong()
                                .color(theme.palette.foreground),
                        );
                    }
                });
            });
            if cancel_now {
                if let Some(handle) = &self.analyzer_scan {
                    handle.cancel();
                }
            }
        }

        // ---- Summary tiles ----
        if let Some(result) = &self.analyzer_result {
            let root = &result.root;
            ui.add_space(8.0);
            ui.columns(4, |cols| {
                stat_tile(
                    &mut cols[0],
                    &theme,
                    "TOTAL SIZE",
                    &format_bytes(root.size, 1),
                    &format!("Root: {}", ellipsize(&root.name, 34)),
                    accent,
                );
                stat_tile(
                    &mut cols[1],
                    &theme,
                    "FILES",
                    &root.files.to_string(),
                    "Files counted in the tree",
                    theme.palette.foreground,
                );
                stat_tile(
                    &mut cols[2],
                    &theme,
                    "FOLDERS",
                    &root.dirs.to_string(),
                    "Junctions and symlinks are skipped",
                    theme.palette.foreground,
                );
                stat_tile(
                    &mut cols[3],
                    &theme,
                    "SCAN TIME",
                    &format!("{:.2} s", result.elapsed_ms as f64 / 1000.0),
                    &if result.errors > 0 {
                        format!("{} items skipped (no access)", result.errors)
                    } else {
                        "All items read".to_string()
                    },
                    theme.palette.accent_hover,
                );
            });
        }

        // ---- Tree view ----
        let mut toggle_expand: Option<PathBuf> = None;
        let mut select_path: Option<PathBuf> = None;
        let mut reveal_path: Option<PathBuf> = None;
        let mut delete_request: Option<PendingDelete> = None;
        let mut collapse_all = false;
        let mut clear_results = false;

        if let Some(result) = &self.analyzer_result {
            let root = &result.root;
            let expanded_snapshot = self.analyzer_expanded.clone();
            let mut rows = Vec::new();
            collect_visible(root, 0, root.size, &expanded_snapshot, &mut rows);
            let truncated = rows.len() >= MAX_VISIBLE_ROWS;

            ui.add_space(8.0);
            card(ui, &theme, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let selected = self
                        .analyzer_selected
                        .as_ref()
                        .and_then(|p| root.find(p))
                        .cloned();
                    if let Some(sel) = &selected {
                        ui.label(
                            RichText::new(format!(
                                "Selected: {}  ({})",
                                ellipsize(&sel.path.display().to_string(), 48),
                                format_bytes(sel.size, 1)
                            ))
                            .size(11.2)
                            .color(theme.palette.secondary_text),
                        );
                        if secondary_button(ui, "Show in Explorer", &theme).clicked() {
                            reveal_path = Some(sel.path.clone());
                        }
                        if sel.path != root.path
                            && danger_button(ui, "Delete selected", &theme, true).clicked()
                        {
                            delete_request = Some(PendingDelete {
                                path: sel.path.clone(),
                                name: sel.name.clone(),
                                size: sel.size,
                                is_dir: sel.is_dir,
                                items: sel.files,
                            });
                        }
                    } else {
                        ui.label(
                            RichText::new("Click an item to select it, click the arrow to expand or collapse a folder.")
                                .size(11.2)
                                .color(theme.palette.secondary_text),
                        );
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if secondary_button(ui, "Clear results", &theme)
                            .on_hover_text("Free the scan tree from memory")
                            .clicked()
                        {
                            clear_results = true;
                        }
                        if secondary_button(ui, "Collapse all", &theme).clicked() {
                            collapse_all = true;
                        }
                    });
                });
                ui.add_space(6.0);

                let table_w = ui.available_width();
                let left = ui.cursor().left();
                let gap = 6.0;
                let exp_w = 66.0;
                let del_w = 58.0;
                let act_gap = 4.0;
                let act_w = exp_w + act_gap + del_w;
                let size_w = 82.0;
                let pct_w = 66.0;
                let items_w = 76.0;
                let act_x = left + table_w - act_w;
                let size_x = act_x - gap - size_w;
                let pct_x = size_x - gap - pct_w;
                let items_x = pct_x - gap - items_w;
                let name_x = left + 4.0;
                let row_h = 30.0;

                // Header
                let (head_rect, _) =
                    ui.allocate_exact_size(Vec2::new(table_w, 24.0), Sense::hover());
                let head_painter = ui.painter_at(head_rect);
                let hcy = head_rect.center().y;
                let hfont = FontId::proportional(10.6);
                let sec = theme.palette.secondary_text;
                head_painter.text(
                    egui::Pos2::new(name_x + 22.0, hcy),
                    Align2::LEFT_CENTER,
                    "Name · tree (largest first)",
                    hfont.clone(),
                    sec,
                );
                head_painter.text(
                    egui::Pos2::new(size_x + size_w, hcy),
                    Align2::RIGHT_CENTER,
                    "Size",
                    hfont.clone(),
                    sec,
                );
                head_painter.text(
                    egui::Pos2::new(pct_x + pct_w, hcy),
                    Align2::RIGHT_CENTER,
                    "% of parent",
                    hfont.clone(),
                    sec,
                );
                head_painter.text(
                    egui::Pos2::new(items_x + items_w, hcy),
                    Align2::RIGHT_CENTER,
                    "Items",
                    hfont.clone(),
                    sec,
                );
                head_painter.text(
                    egui::Pos2::new(act_x + act_w * 0.5, hcy),
                    Align2::CENTER_CENTER,
                    "Actions",
                    hfont,
                    sec,
                );
                ui.add_space(2.0);

                if root.children.is_empty() {
                    ui.add_space(14.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("This folder is empty or its contents could not be read.")
                                .size(12.5)
                                .strong()
                                .color(theme.palette.foreground),
                        );
                    });
                    ui.add_space(14.0);
                }

                for row in &rows {
                    let node = row.node;
                    let is_selected = self
                        .analyzer_selected
                        .as_deref()
                        .map(|p| p == node.path.as_path())
                        .unwrap_or(false);
                    let (row_rect, row_resp) =
                        ui.allocate_exact_size(Vec2::new(table_w, row_h), Sense::click());
                    let painter = ui.painter_at(row_rect);
                    if is_selected {
                        painter.rect_filled(
                            row_rect,
                            CornerRadius::same(6),
                            theme.palette.selection,
                        );
                    } else if row_resp.hovered() {
                        painter.rect_filled(row_rect, CornerRadius::same(6), theme.palette.hover);
                    }
                    let cy = row_rect.center().y;

                    // Indent guides and branch lines.
                    let indent = row.depth as f32 * 15.0;
                    let arrow_x = name_x + indent;
                    for level in 0..row.depth {
                        let gx = name_x + level as f32 * 15.0 + 6.0;
                        painter.line_segment(
                            [
                                egui::Pos2::new(gx, row_rect.top() + 2.0),
                                egui::Pos2::new(gx, row_rect.bottom() - 2.0),
                            ],
                            Stroke::new(1.0_f32, alpha(theme.palette.border, 150)),
                        );
                    }

                    // Expand / collapse arrow for folders that have children.
                    let has_children = node.is_dir && !node.children.is_empty();
                    if has_children {
                        let arrow_rect = egui::Rect::from_min_size(
                            egui::Pos2::new(arrow_x, cy - 9.0),
                            Vec2::new(16.0, 18.0),
                        );
                        let arrow_resp = ui.interact(
                            arrow_rect,
                            ui.id().with(("analyzer-arrow", &node.path)),
                            Sense::click(),
                        );
                        let arrow_color = if arrow_resp.hovered() {
                            theme.palette.foreground
                        } else {
                            theme.palette.secondary_text
                        };
                        let center = arrow_rect.center();
                        let pts = if row.expanded {
                            vec![
                                egui::Pos2::new(center.x - 4.0, center.y - 2.0),
                                egui::Pos2::new(center.x + 4.0, center.y - 2.0),
                                egui::Pos2::new(center.x, center.y + 3.0),
                            ]
                        } else {
                            vec![
                                egui::Pos2::new(center.x - 2.0, center.y - 4.0),
                                egui::Pos2::new(center.x + 3.0, center.y),
                                egui::Pos2::new(center.x - 2.0, center.y + 4.0),
                            ]
                        };
                        painter.add(egui::Shape::convex_polygon(
                            pts,
                            arrow_color,
                            Stroke::NONE,
                        ));
                        if arrow_resp.clicked() {
                            toggle_expand = Some(node.path.clone());
                        }
                    }

                    // Type chip
                    let chip_x = arrow_x + 18.0;
                    let (chip_label, chip_color) = if node.is_dir {
                        ("DIR", accent)
                    } else {
                        ("FILE", item_color(&node.name, &theme))
                    };
                    let chip = egui::Rect::from_min_size(
                        egui::Pos2::new(chip_x, cy - 9.0),
                        Vec2::new(23.0, 18.0),
                    );
                    painter.rect_filled(chip, CornerRadius::same(4), alpha(chip_color, 34));
                    painter.rect_stroke(
                        chip,
                        CornerRadius::same(4),
                        Stroke::new(1.0_f32, alpha(chip_color, 100)),
                        StrokeKind::Inside,
                    );
                    painter.text(
                        chip.center(),
                        Align2::CENTER_CENTER,
                        chip_label,
                        FontId::proportional(7.0),
                        chip_color,
                    );

                    // Size share bar behind the name (share of the parent folder).
                    let frac = if row.parent_size > 0 {
                        (node.size as f64 / row.parent_size as f64).clamp(0.0, 1.0) as f32
                    } else {
                        0.0
                    };
                    let bar_left = chip_x + 27.0;
                    let bar_right = items_x - 4.0;
                    if frac > 0.0 && bar_right > bar_left {
                        let bar = egui::Rect::from_min_max(
                            egui::Pos2::new(bar_left, cy - 8.0),
                            egui::Pos2::new(
                                bar_left + (bar_right - bar_left) * frac,
                                cy + 8.0,
                            ),
                        );
                        painter.rect_filled(
                            bar,
                            CornerRadius::same(3),
                            alpha(if node.is_dir { accent } else { chip_color }, 26),
                        );
                    }

                    // Name
                    let display_name = if node.is_dir {
                        format!("{}\\", node.name)
                    } else {
                        node.name.clone()
                    };
                    let text_x = bar_left + 4.0;
                    let max_chars = ((bar_right - text_x) / 7.0).max(8.0) as usize;
                    painter
                        .with_clip_rect(egui::Rect::from_min_max(
                            egui::Pos2::new(text_x, row_rect.top()),
                            egui::Pos2::new(bar_right, row_rect.bottom()),
                        ))
                        .text(
                            egui::Pos2::new(text_x, cy),
                            Align2::LEFT_CENTER,
                            ellipsize(&display_name, max_chars),
                            FontId::proportional(12.3),
                            theme.palette.foreground,
                        );

                    // Size
                    painter.text(
                        egui::Pos2::new(size_x + size_w, cy),
                        Align2::RIGHT_CENTER,
                        format_bytes(node.size, 1),
                        FontId::proportional(12.0),
                        theme.palette.foreground,
                    );

                    // Percent of parent
                    painter.text(
                        egui::Pos2::new(pct_x + pct_w, cy),
                        Align2::RIGHT_CENTER,
                        format!("{:.1}%", frac * 100.0),
                        FontId::proportional(11.5),
                        sec,
                    );

                    // Items
                    let items_text = if node.is_dir {
                        format!("{} files", node.files)
                    } else {
                        "-".to_string()
                    };
                    painter.text(
                        egui::Pos2::new(items_x + items_w, cy),
                        Align2::RIGHT_CENTER,
                        items_text,
                        FontId::proportional(11.2),
                        sec,
                    );

                    // Actions: Show in Explorer and Delete.
                    let exp_rect = egui::Rect::from_min_size(
                        egui::Pos2::new(act_x + 2.0, cy - 11.0),
                        Vec2::new(exp_w, 22.0),
                    );
                    if row_text_button(ui, exp_rect, "Explorer", sec, exp_w) {
                        reveal_path = Some(node.path.clone());
                    }
                    let is_root = node.path == root.path;
                    if !is_root {
                        let del_rect = egui::Rect::from_min_size(
                            egui::Pos2::new(act_x + 2.0 + exp_w + act_gap, cy - 11.0),
                            Vec2::new(del_w, 22.0),
                        );
                        if row_text_button(
                            ui,
                            del_rect,
                            "Delete",
                            theme.palette.status_critical,
                            del_w,
                        ) {
                            delete_request = Some(PendingDelete {
                                path: node.path.clone(),
                                name: node.name.clone(),
                                size: node.size,
                                is_dir: node.is_dir,
                                items: node.files,
                            });
                        }
                    }

                    let resp = row_resp
                        .on_hover_text(node.path.display().to_string())
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if resp.clicked() {
                        select_path = Some(node.path.clone());
                    }
                    if resp.double_clicked() && has_children {
                        toggle_expand = Some(node.path.clone());
                    }
                }

                if truncated {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!(
                            "Showing the largest {} visible rows. Collapse folders to see others.",
                            MAX_VISIBLE_ROWS
                        ))
                        .size(11.0)
                        .color(theme.palette.secondary_text),
                    );
                }
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Arrow expands or collapses a folder. Explorer opens the item in Windows File Explorer. Delete removes the file or folder permanently and asks for confirmation first.",
                    )
                    .size(10.8)
                    .color(theme.palette.secondary_text),
                );
            });
        } else if !scanning && self.analyzer_status.is_none() {
            ui.add_space(8.0);
            card(ui, &theme, |ui| {
                ui.label(
                    RichText::new(
                        "Pick a drive or folder and click Scan. The scan runs in the background, shows live progress, and you can stop it at any time. Nothing uses disk or CPU while the page is idle.",
                    )
                    .size(12.3)
                    .color(theme.palette.secondary_text),
                );
            });
        }

        if let Some(path) = toggle_expand {
            if !self.analyzer_expanded.remove(&path) {
                self.analyzer_expanded.insert(path);
            }
        }
        if let Some(path) = select_path {
            self.analyzer_selected = Some(path);
        }
        if collapse_all {
            self.analyzer_expanded.clear();
            self.analyzer_selected = None;
        }
        if clear_results {
            if let Some(handle) = self.analyzer_scan.take() {
                handle.cancel();
            }
            self.analyzer_result = None;
            self.analyzer_expanded.clear();
            self.analyzer_selected = None;
            self.analyzer_status = None;
        }
        if let Some(path) = reveal_path {
            if let Err(err) = diskscan::reveal_in_explorer(&path) {
                self.analyzer_status =
                    Some((format!("Could not open Explorer: {err}"), false));
            }
        }
        if let Some(request) = delete_request {
            self.pending_delete = Some(request);
        }
    }

    pub(super) fn ui_delete_dialog(&mut self, ctx: &egui::Context) {
        let Some(pending) = self.pending_delete.clone() else {
            return;
        };
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.pending_delete = None;
            return;
        }
        let theme = self.theme.clone();
        let mut confirm = false;
        let mut cancel = false;
        egui::Window::new("Delete item?")
            .collapsible(false)
            .resizable(false)
            .title_bar(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_max_width(460.0);
                let what = if pending.is_dir { "folder" } else { "file" };
                ui.label(
                    RichText::new(format!(
                        "Delete {what} \"{}\"?",
                        ellipsize(&pending.name, 60)
                    ))
                    .size(15.5)
                    .strong()
                    .color(theme.palette.foreground),
                );
                ui.add_space(6.0);
                let detail = if pending.is_dir {
                    format!(
                        "This permanently removes the folder and its {} file(s) ({}).",
                        pending.items,
                        format_bytes(pending.size, 1)
                    )
                } else {
                    format!(
                        "This permanently removes the file ({}).",
                        format_bytes(pending.size, 1)
                    )
                };
                ui.label(
                    RichText::new(format!("{detail} This action cannot be undone."))
                        .size(12.0)
                        .color(theme.palette.secondary_text),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(pending.path.display().to_string())
                            .size(10.8)
                            .color(theme.palette.secondary_text),
                    )
                    .wrap(),
                );
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if danger_button(ui, "Delete permanently", &theme, false).clicked() {
                        confirm = true;
                    }
                    if secondary_button(ui, "Cancel", &theme).clicked() {
                        cancel = true;
                    }
                });
            });
        if confirm {
            self.pending_delete = Some(pending);
            self.execute_pending_delete();
        } else if cancel {
            self.pending_delete = None;
        }
    }
}

