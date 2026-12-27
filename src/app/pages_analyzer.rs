use super::widgets::{
    alpha, card, danger_button, ellipsize, heading, primary_button, secondary_button,
    segment_button, stat_tile,
};
use super::{ByteOnApp, PendingDelete};
use crate::diskscan::{self, ScanNode};
use crate::format::*;
use crate::theme::{metric_color, ThemeDefinition};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Layout, RichText, Sense, Stroke, StrokeKind,
    Ui, Vec2,
};

const MAX_ROWS: usize = 400;

fn node_at<'a>(root: &'a ScanNode, indices: &[usize]) -> Option<&'a ScanNode> {
    let mut node = root;
    for &i in indices {
        node = node.children.get(i)?;
    }
    Some(node)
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

fn row_delete_button(ui: &mut Ui, rect: egui::Rect, theme: &ThemeDefinition) -> bool {
    let critical = theme.palette.status_critical;
    let button = egui::Button::new(
        RichText::new("Delete")
            .size(10.6)
            .strong()
            .color(critical),
    )
    .fill(alpha(critical, 24))
    .stroke(Stroke::new(1.0_f32, alpha(critical, 140)))
    .corner_radius(CornerRadius::same(5))
    .min_size(Vec2::new(60.0, 22.0));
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
            "Scan a drive or folder, see the largest items first, and delete files or folders to free space",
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
                    self.analyzer_result = Some(result);
                    self.analyzer_current.clear();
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
                let path = std::path::PathBuf::from(&raw);
                if !path.is_dir() {
                    self.analyzer_status =
                        Some((format!("{raw} is not an accessible folder."), false));
                } else {
                    if let Some(handle) = self.analyzer_scan.take() {
                        handle.cancel();
                    }
                    self.analyzer_progress = diskscan::Progress::default();
                    self.analyzer_result = None;
                    self.analyzer_current.clear();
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

        // ---- Folder browser ----
        let mut navigate: Option<Vec<usize>> = None;
        let mut delete_request: Option<PendingDelete> = None;
        if let Some(result) = &self.analyzer_result {
            if node_at(&result.root, &self.analyzer_current).is_none() {
                self.analyzer_current.clear();
            }
            let current_indices = self.analyzer_current.clone();
            let Some(current) = node_at(&result.root, &current_indices) else {
                return;
            };
            let crumbs: Vec<(Vec<usize>, String)> = {
                let mut crumbs = vec![(Vec::new(), ellipsize(&result.root.name, 28))];
                let mut node = &result.root;
                let mut prefix = Vec::new();
                for &i in &current_indices {
                    let Some(child) = node.children.get(i) else {
                        break;
                    };
                    prefix.push(i);
                    crumbs.push((prefix.clone(), ellipsize(&child.name, 28)));
                    node = child;
                }
                crumbs
            };

            ui.add_space(8.0);
            card(ui, &theme, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if secondary_button(ui, "Up", &theme).clicked() {
                        let mut up = current_indices.clone();
                        up.pop();
                        navigate = Some(up);
                    }
                    for (idx, (indices, name)) in crumbs.iter().enumerate() {
                        if idx > 0 {
                            ui.label(
                                RichText::new("›")
                                    .size(13.0)
                                    .color(theme.palette.secondary_text),
                            );
                        }
                        let selected = idx + 1 == crumbs.len();
                        if segment_button(ui, selected, name, &theme).clicked() && !selected {
                            navigate = Some(indices.clone());
                        }
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "{} · {} files in {} folders · showing {} of {} items",
                        current.path.display(),
                        current.files,
                        current.dirs.saturating_sub(1),
                        current.children.len().min(MAX_ROWS),
                        current.children.len()
                    ))
                    .size(11.2)
                    .color(theme.palette.secondary_text),
                );
                ui.add_space(6.0);

                let table_w = ui.available_width();
                let left = ui.cursor().left();
                let gap = 6.0;
                let act_w = 70.0;
                let size_w = 88.0;
                let pct_w = 66.0;
                let items_w = 84.0;
                let act_x = left + table_w - act_w;
                let size_x = act_x - gap - size_w;
                let pct_x = size_x - gap - pct_w;
                let items_x = pct_x - gap - items_w;
                let name_x = left + 28.0;
                let name_w = (items_x - gap - name_x).max(120.0);

                // Header
                let (head_rect, _) =
                    ui.allocate_exact_size(Vec2::new(table_w, 24.0), Sense::hover());
                let head_painter = ui.painter_at(head_rect);
                let hcy = head_rect.center().y;
                let hfont = FontId::proportional(10.6);
                let sec = theme.palette.secondary_text;
                head_painter.text(
                    egui::Pos2::new(name_x, hcy),
                    Align2::LEFT_CENTER,
                    "Name (largest first)",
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
                    "% of folder",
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
                    "Action",
                    hfont,
                    sec,
                );
                ui.add_space(2.0);

                if current.children.is_empty() {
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

                for (row_index, child) in current.children.iter().take(MAX_ROWS).enumerate() {
                    let (row_rect, row_resp) = ui.allocate_exact_size(
                        Vec2::new(table_w, 32.0),
                        Sense::click(),
                    );
                    let painter = ui.painter_at(row_rect);
                    if row_resp.hovered() {
                        painter.rect_filled(row_rect, CornerRadius::same(6), theme.palette.hover);
                    }
                    let cy = row_rect.center().y;

                    let (chip_label, chip_color) = if child.is_dir {
                        ("DIR", accent)
                    } else {
                        ("FILE", item_color(&child.name, &theme))
                    };
                    let chip = egui::Rect::from_min_size(
                        egui::Pos2::new(row_rect.left() + 2.0, cy - 9.0),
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

                    let display_name = if child.is_dir {
                        format!("{}\\", child.name)
                    } else {
                        child.name.clone()
                    };
                    let max_chars = ((name_w - 6.0) / 7.2).max(8.0) as usize;
                    painter
                        .with_clip_rect(egui::Rect::from_min_max(
                            egui::Pos2::new(name_x, row_rect.top()),
                            egui::Pos2::new(items_x - 4.0, row_rect.bottom()),
                        ))
                        .text(
                            egui::Pos2::new(name_x, cy),
                            Align2::LEFT_CENTER,
                            ellipsize(&display_name, max_chars),
                            FontId::proportional(12.3),
                            theme.palette.foreground,
                        );
                    painter.text(
                        egui::Pos2::new(size_x + size_w, cy),
                        Align2::RIGHT_CENTER,
                        format_bytes(child.size, 1),
                        FontId::proportional(12.0),
                        theme.palette.foreground,
                    );
                    let pct = if current.size > 0 {
                        child.size as f64 / current.size as f64 * 100.0
                    } else {
                        0.0
                    };
                    painter.text(
                        egui::Pos2::new(pct_x + pct_w, cy),
                        Align2::RIGHT_CENTER,
                        format!("{pct:.1}%"),
                        FontId::proportional(11.5),
                        sec,
                    );
                    let items_text = if child.is_dir {
                        format!("{} files", child.files)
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

                    let btn_rect = egui::Rect::from_min_size(
                        egui::Pos2::new(act_x + 4.0, cy - 11.0),
                        Vec2::new(60.0, 22.0),
                    );
                    if row_delete_button(ui, btn_rect, &theme) {
                        delete_request = Some(PendingDelete {
                            path: child.path.clone(),
                            name: child.name.clone(),
                            size: child.size,
                            is_dir: child.is_dir,
                            items: child.files,
                        });
                    } else if row_resp.clicked() && child.is_dir {
                        let mut next = current_indices.clone();
                        next.push(row_index);
                        navigate = Some(next);
                    }
                }

                if current.children.len() > MAX_ROWS {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!(
                            "Showing the {} largest of {} items. Open a folder to see the rest.",
                            MAX_ROWS,
                            current.children.len()
                        ))
                        .size(11.0)
                        .color(theme.palette.secondary_text),
                    );
                }
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Click a folder row to open it. Delete removes the file or folder permanently and asks for confirmation first.",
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
                        "Pick a drive or folder and click Scan. The scan runs in the background, shows live progress, and you can stop it at any time.",
                    )
                    .size(12.3)
                    .color(theme.palette.secondary_text),
                );
            });
        }

        if let Some(next) = navigate {
            self.analyzer_current = next;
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

use eframe::egui::Margin;
