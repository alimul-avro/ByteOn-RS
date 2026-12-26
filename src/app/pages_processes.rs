use super::widgets::{
    alpha, card, ellipsize, heading, secondary_button, segment_button,
};
use super::{ByteOnApp, PendingKill, ProcFilter};
use crate::format::*;
use crate::model::ProcessEntry;
use crate::monitor::{self, PriorityChoice, ProcessGroup, ProcessSortBy};
use crate::theme::ThemeDefinition;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Layout, Margin, RichText, Sense, Stroke,
    Ui, Vec2,
};

#[derive(Clone, Copy)]
struct Cols {
    name_x: f32,
    name_w: f32,
    pid_x: f32,
    pid_w: f32,
    cpu_x: f32,
    cpu_w: f32,
    mem_x: f32,
    mem_w: f32,
    disk_x: f32,
    disk_w: f32,
    thr_x: f32,
    thr_w: f32,
    act_x: f32,
    act_w: f32,
}

fn columns_for(left: f32, width: f32) -> Cols {
    let gap = 6.0;
    let pid_w = 52.0;
    let cpu_w = 56.0;
    let mem_w = 74.0;
    let disk_w = 84.0;
    let thr_w = 42.0;
    let act_w = 66.0;
    let fixed = pid_w + cpu_w + mem_w + disk_w + thr_w + act_w + gap * 6.0;
    let name_w = (width - fixed - 40.0).max(150.0);
    let name_x = left + 42.0;
    let pid_x = name_x + name_w + gap;
    let cpu_x = pid_x + pid_w + gap;
    let mem_x = cpu_x + cpu_w + gap;
    let disk_x = mem_x + mem_w + gap;
    let thr_x = disk_x + disk_w + gap;
    let act_x = (left + width - act_w).max(thr_x + thr_w + gap);
    Cols {
        name_x,
        name_w,
        pid_x,
        pid_w,
        cpu_x,
        cpu_w,
        mem_x,
        mem_w,
        disk_x,
        disk_w,
        thr_x,
        thr_w,
        act_x,
        act_w,
    }
}

fn app_color(key: &str, theme: &ThemeDefinition) -> Color32 {
    let palette = [
        theme.palette.cpu_graph,
        theme.palette.ram_graph,
        theme.palette.gpu_graph,
        theme.palette.net_down_graph,
        theme.palette.net_up_graph,
        theme.palette.battery_graph,
        theme.palette.storage_graph,
        theme.palette.accent_hover,
        theme.palette.status_good,
        theme.palette.status_warn,
    ];
    let mut hash: u32 = 2166136261;
    for b in key.bytes() {
        hash ^= b as u32;
        hash = hash.wrapping_mul(16777619);
    }
    palette[(hash as usize) % palette.len()]
}

fn app_letter(name: &str) -> String {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string())
}

#[allow(clippy::too_many_arguments)]
fn draw_icon(
    painter: &egui::Painter,
    x: f32,
    cy: f32,
    size: f32,
    letter: &str,
    color: Color32,
) {
    let rect = egui::Rect::from_min_size(egui::Pos2::new(x, cy - size * 0.5), Vec2::splat(size));
    painter.rect_filled(rect, CornerRadius::same(5), alpha(color, 36));
    painter.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(1.0_f32, alpha(color, 110)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        letter,
        FontId::proportional(size * 0.55),
        color,
    );
}

#[allow(clippy::too_many_arguments)]
fn paint_process_cells(
    painter: &egui::Painter,
    cols: &Cols,
    cy: f32,
    pid: &str,
    cpu: f64,
    mem: &str,
    disk: &str,
    threads: &str,
    theme: &ThemeDefinition,
) {
    let sec = theme.palette.secondary_text;
    let fg = theme.palette.foreground;
    let font = FontId::proportional(11.8);
    let small = FontId::proportional(11.2);
    painter.text(
        egui::Pos2::new(cols.pid_x + cols.pid_w, cy),
        Align2::RIGHT_CENTER,
        pid,
        small.clone(),
        sec,
    );
    let cpu_color = if cpu >= 85.0 {
        theme.palette.status_critical
    } else if cpu >= 50.0 {
        theme.palette.status_warn
    } else if cpu >= 0.1 {
        theme.palette.cpu_graph
    } else {
        sec
    };
    painter.text(
        egui::Pos2::new(cols.cpu_x + cols.cpu_w, cy),
        Align2::RIGHT_CENTER,
        format!("{cpu:.1}%"),
        font.clone(),
        cpu_color,
    );
    painter.text(
        egui::Pos2::new(cols.mem_x + cols.mem_w, cy),
        Align2::RIGHT_CENTER,
        mem,
        font,
        fg,
    );
    painter.text(
        egui::Pos2::new(cols.disk_x + cols.disk_w, cy),
        Align2::RIGHT_CENTER,
        disk,
        small.clone(),
        sec,
    );
    painter.text(
        egui::Pos2::new(cols.thr_x + cols.thr_w, cy),
        Align2::RIGHT_CENTER,
        threads,
        small,
        sec,
    );
}

fn paint_table_header(ui: &mut Ui, theme: &ThemeDefinition, cols: &Cols) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let cy = rect.center().y;
    let font = FontId::proportional(10.6);
    let sec = theme.palette.secondary_text;
    painter.text(
        egui::Pos2::new(cols.name_x, cy),
        Align2::LEFT_CENTER,
        "App / Process",
        font.clone(),
        sec,
    );
    for (x, w, label) in [
        (cols.pid_x, cols.pid_w, "PID"),
        (cols.cpu_x, cols.cpu_w, "CPU"),
        (cols.mem_x, cols.mem_w, "Memory"),
        (cols.disk_x, cols.disk_w, "Disk I/O"),
        (cols.thr_x, cols.thr_w, "Thr"),
    ] {
        painter.text(
            egui::Pos2::new(x + w, cy),
            Align2::RIGHT_CENTER,
            label,
            font.clone(),
            sec,
        );
    }
    painter.text(
        egui::Pos2::new(cols.act_x + cols.act_w * 0.5, cy),
        Align2::CENTER_CENTER,
        "Action",
        font,
        sec,
    );
}

fn end_button(ui: &mut Ui, rect: egui::Rect, label: &str, theme: &ThemeDefinition) -> bool {
    let critical = theme.palette.status_critical;
    let button = egui::Button::new(
        RichText::new(label)
            .size(10.6)
            .strong()
            .color(critical),
    )
    .fill(alpha(critical, 24))
    .stroke(Stroke::new(1.0_f32, alpha(critical, 140)))
    .corner_radius(CornerRadius::same(5))
    .min_size(Vec2::new(58.0, 22.0));
    ui.put(rect, button).clicked()
}

fn group_pids(group: &ProcessGroup) -> Vec<u32> {
    let mut pids = Vec::with_capacity(group.members.len());
    pids.push(group.primary_pid);
    for m in &group.members {
        if m.pid != group.primary_pid {
            pids.push(m.pid);
        }
    }
    pids
}

impl ByteOnApp {
    pub(super) fn page_processes(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        heading(
            ui,
            &theme,
            "Processes & Task Manager",
            "Search running apps, group child processes, change priority, pause, resume, or end processes",
        );

        if !self.cfg.enable_processes {
            card(ui, &theme, |ui| {
                ui.label(
                    RichText::new("Process collection is disabled. Enable it on the Settings page to use the Task Manager.")
                        .size(12.5)
                        .color(theme.palette.secondary_text),
                );
            });
            return;
        }

        let ps = self.snapshot.processes.clone();
        let all_groups = monitor::group_processes(&ps.processes, ProcessSortBy::Cpu, true);
        let apps_count = all_groups.len();
        let total_processes = ps.total_processes.max(ps.processes.len() as u32);
        let total_threads = ps.total_threads;
        let top_cpu = all_groups.first().map(|g| {
            format!(
                "{} ({:.1}%)",
                g.exe_name,
                g.total_cpu_pct
            )
        });
        let top_ram = all_groups
            .iter()
            .max_by(|a, b| a.total_working_set_bytes.cmp(&b.total_working_set_bytes))
            .map(|g| format!("{} ({})", g.exe_name, format_bytes(g.total_working_set_bytes, 1)));

        // Summary bar
        card(ui, &theme, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let summary = |ui: &mut Ui, label: &str, value: String| {
                    ui.label(
                        RichText::new(format!("{label}:"))
                            .size(12.0)
                            .color(theme.palette.secondary_text),
                    );
                    ui.label(
                        RichText::new(value)
                            .size(12.3)
                            .strong()
                            .color(theme.palette.foreground),
                    );
                };
                summary(ui, "Apps", apps_count.to_string());
                ui.label(RichText::new("•").color(theme.palette.secondary_text));
                summary(ui, "Processes", total_processes.to_string());
                ui.label(RichText::new("•").color(theme.palette.secondary_text));
                summary(ui, "Threads", total_threads.to_string());
                if let Some(top) = &top_cpu {
                    ui.label(RichText::new("•").color(theme.palette.secondary_text));
                    summary(ui, "Top CPU", top.clone());
                }
                if let Some(top) = &top_ram {
                    ui.label(RichText::new("•").color(theme.palette.secondary_text));
                    summary(ui, "Top RAM", top.clone());
                }
            });
        });
        ui.add_space(8.0);

        // Search and filter controls
        card(ui, &theme, |ui| {
            let outer_w = ui.available_width();
            let search_w = (outer_w - 380.0).max(200.0);
            ui.horizontal_wrapped(|ui| {
                egui::Frame::NONE
                    .fill(theme.palette.surface_alt)
                    .stroke(Stroke::new(1.0_f32, theme.palette.border))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(6, 2))
                    .show(ui, |ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.proc_search)
                                .hint_text("Search apps, processes, or PID...  (Ctrl+F)")
                                .desired_width(search_w)
                                .frame(false)
                                .margin(Margin::symmetric(4, 4))
                                .font(FontId::proportional(12.5)),
                        );
                        if self.focus_search {
                            resp.request_focus();
                            self.focus_search = false;
                        }
                    });
                if segment_button(ui, self.proc_grouped, "Grouped", &theme).clicked() {
                    self.proc_grouped = true;
                }
                if segment_button(ui, !self.proc_grouped, "Flat", &theme).clicked() {
                    self.proc_grouped = false;
                    self.proc_selected_group = None;
                }
                for filter in [ProcFilter::All, ProcFilter::Active, ProcFilter::HighMemory] {
                    if segment_button(ui, self.proc_filter == filter, filter.label(), &theme).clicked()
                    {
                        self.proc_filter = filter;
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Sort:")
                        .size(11.5)
                        .color(theme.palette.secondary_text),
                );
                for sort in ProcessSortBy::ALL {
                    if segment_button(ui, self.proc_sort == sort, sort.label(), &theme).clicked() {
                        if self.proc_sort == sort {
                            self.proc_sort_desc = !self.proc_sort_desc;
                        } else {
                            self.proc_sort = sort;
                            self.proc_sort_desc = true;
                        }
                    }
                }
                let dir_label = if self.proc_sort_desc { "Desc" } else { "Asc" };
                if segment_button(ui, false, dir_label, &theme).clicked() {
                    self.proc_sort_desc = !self.proc_sort_desc;
                }
            });
        });
        ui.add_space(8.0);

        // Filter and sort process list.
        let mut filtered: Vec<ProcessEntry> = ps
            .processes
            .iter()
            .filter(|e| monitor::matches_query(e, &self.proc_search))
            .filter(|e| match self.proc_filter {
                ProcFilter::All => true,
                ProcFilter::Active => e.cpu_pct > 0.1,
                ProcFilter::HighMemory => e.working_set_bytes >= 100 * 1024 * 1024,
            })
            .cloned()
            .collect();

        let groups = if self.proc_grouped {
            monitor::group_processes(&filtered, self.proc_sort, self.proc_sort_desc)
        } else {
            monitor::sort_processes(&mut filtered, self.proc_sort, self.proc_sort_desc);
            Vec::new()
        };
        if self.proc_grouped {
            if let Some(key) = self.proc_selected_group.clone() {
                if !groups.iter().any(|g| g.group_key == key) {
                    self.proc_selected_group = None;
                }
            }
        }
        let selected_group: Option<ProcessGroup> = if self.proc_grouped {
            self.proc_selected_group
                .as_ref()
                .and_then(|key| groups.iter().find(|g| &g.group_key == key).cloned())
        } else {
            None
        };

        // Selected app management bar
        if let Some(group) = &selected_group {
            let mut apply_priority = false;
            let mut do_pause = false;
            let mut do_resume = false;
            let mut do_end_all = false;
            let mut priority = self.proc_priority;
            card(ui, &theme, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Selected:")
                            .size(12.0)
                            .color(theme.palette.secondary_text),
                    );
                    ui.label(
                        RichText::new(format!("{} ({} process(es))", group.exe_name, group.members.len()))
                            .size(12.5)
                            .strong()
                            .color(theme.palette.foreground),
                    );
                    ui.label(
                        RichText::new("Priority:")
                            .size(11.8)
                            .color(theme.palette.secondary_text),
                    );
                    egui::ComboBox::from_id_salt("process-priority")
                        .width(126.0)
                        .selected_text(priority.label())
                        .show_ui(ui, |ui| {
                            for choice in PriorityChoice::ALL {
                                ui.selectable_value(&mut priority, choice, choice.label());
                            }
                        });
                    if secondary_button(ui, "Apply", &theme).clicked() {
                        apply_priority = true;
                    }
                    if secondary_button(ui, "Pause", &theme).clicked() {
                        do_pause = true;
                    }
                    if secondary_button(ui, "Resume", &theme).clicked() {
                        do_resume = true;
                    }
                    if super::widgets::danger_button(ui, "End All", &theme, false).clicked() {
                        do_end_all = true;
                    }
                });
                ui.add_space(2.0);
                ui.label(
                    RichText::new("Priority, pause and resume apply to the group's root process.")
                        .size(10.8)
                        .color(theme.palette.secondary_text),
                );
            });
            self.proc_priority = priority;
            if apply_priority {
                let result = monitor::set_priority(group.primary_pid, priority);
                self.proc_status = Some(match result {
                    Ok(()) => (
                        format!(
                            "Set {} to {} priority.",
                            group.exe_name,
                            priority.label().to_lowercase()
                        ),
                        true,
                    ),
                    Err(err) => (err, false),
                });
            }
            if do_pause {
                let result = monitor::suspend_or_resume(group.primary_pid, true);
                self.proc_status = Some(match result {
                    Ok(()) => (
                        format!(
                            "Paused {} (PID {}).",
                            group.exe_name, group.primary_pid
                        ),
                        true,
                    ),
                    Err(err) => (err, false),
                });
            }
            if do_resume {
                let result = monitor::suspend_or_resume(group.primary_pid, false);
                self.proc_status = Some(match result {
                    Ok(()) => (
                        format!(
                            "Resumed {} (PID {}).",
                            group.exe_name, group.primary_pid
                        ),
                        true,
                    ),
                    Err(err) => (err, false),
                });
            }
            if do_end_all {
                self.confirm_kill(PendingKill {
                    title: format!("{} ({} process(es))", group.exe_name, group.members.len()),
                    pids: group_pids(group),
                    group_key: Some(group.group_key.clone()),
                });
            }
            if apply_priority || do_pause || do_resume {
                self.monitor.request_immediate();
            }
            ui.add_space(8.0);
        }

        if let Some((message, ok)) = self.proc_status.clone() {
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
                                self.proc_status = None;
                            }
                        });
                    });
                });
            ui.add_space(8.0);
        }

        // Process table
        card(ui, &theme, |ui| {
            let table_w = ui.available_width();
            let left = ui.cursor().left();
            let cols = columns_for(left, table_w);
            paint_table_header(ui, &theme, &cols);
            ui.add_space(2.0);

            let mut kill_request: Option<PendingKill> = None;
            let mut row_clicked_group: Option<(String, bool)> = None;

            if self.proc_grouped {
                if groups.is_empty() {
                    ui.add_space(18.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("No processes match this search or filter.")
                                .size(13.0)
                                .strong()
                                .color(theme.palette.foreground),
                        );
                        ui.label(
                            RichText::new("Clear the search box or choose the All filter to see every process.")
                                .size(11.5)
                                .color(theme.palette.secondary_text),
                        );
                    });
                    ui.add_space(18.0);
                }

                for group in &groups {
                    let selected = self.proc_selected_group.as_deref() == Some(group.group_key.as_str());
                    let expanded = self.proc_expanded.contains(&group.group_key);
                    let row_w = ui.available_width();
                    let (row_rect, row_resp) =
                        ui.allocate_exact_size(Vec2::new(row_w, 34.0), Sense::click());
                    let painter = ui.painter_at(row_rect);
                    if selected {
                        painter.rect_filled(row_rect, CornerRadius::same(6), theme.palette.selection);
                    } else if row_resp.hovered() {
                        painter.rect_filled(row_rect, CornerRadius::same(6), theme.palette.hover);
                    }
                    let cy = row_rect.center().y;
                    let color = app_color(&group.group_key, &theme);
                    let arrow = if group.members.len() > 1 {
                        if expanded {
                            "v"
                        } else {
                            ">"
                        }
                    } else {
                        ""
                    };
                    if !arrow.is_empty() {
                        painter.text(
                            egui::Pos2::new(row_rect.left() + 8.0, cy),
                            Align2::LEFT_CENTER,
                            arrow,
                            FontId::proportional(11.0),
                            theme.palette.secondary_text,
                        );
                    }
                    draw_icon(
                        &painter,
                        row_rect.left() + 20.0,
                        cy,
                        19.0,
                        &app_letter(&group.display_name),
                        color,
                    );
                    let name = if group.members.len() > 1 {
                        format!("{} ({})", group.display_name, group.members.len())
                    } else {
                        group.display_name.clone()
                    };
                    let name = ellipsize(&name, ((cols.name_w - 10.0) / 7.2).max(8.0) as usize);
                    painter.with_clip_rect(egui::Rect::from_min_max(
                        egui::Pos2::new(cols.name_x, row_rect.top()),
                        egui::Pos2::new(cols.pid_x - 4.0, row_rect.bottom()),
                    ))
                    .text(
                        egui::Pos2::new(cols.name_x, cy),
                        Align2::LEFT_CENTER,
                        name,
                        FontId::proportional(12.3),
                        theme.palette.foreground,
                    );

                    let disk_io =
                        group.total_io_read_bytes_per_sec + group.total_io_write_bytes_per_sec;
                    paint_process_cells(
                        &painter,
                        &cols,
                        cy,
                        &group.primary_pid.to_string(),
                        group.total_cpu_pct,
                        &format_bytes(group.total_working_set_bytes, 1),
                        &format_speed(disk_io),
                        &group.total_threads.to_string(),
                        &theme,
                    );

                    let btn_label = if group.members.len() > 1 { "End All" } else { "End" };
                    let btn_rect = egui::Rect::from_min_size(
                        egui::Pos2::new(cols.act_x + 2.0, cy - 11.0),
                        Vec2::new(58.0, 22.0),
                    );
                    if end_button(ui, btn_rect, btn_label, &theme) {
                        kill_request = Some(PendingKill {
                            title: format!(
                                "{} ({} process(es))",
                                group.exe_name,
                                group.members.len()
                            ),
                            pids: group_pids(group),
                            group_key: Some(group.group_key.clone()),
                        });
                    } else if row_resp.clicked() {
                        let clicked_arrow = row_resp
                            .interact_pointer_pos()
                            .map(|p| p.x < row_rect.left() + 20.0)
                            .unwrap_or(false);
                        row_clicked_group = Some((group.group_key.clone(), clicked_arrow));
                    }

                    if self.proc_grouped && expanded && group.members.len() > 1 {
                        for member in group.members.iter() {
                            let m_row_w = ui.available_width();
                            let (m_rect, m_resp) =
                                ui.allocate_exact_size(Vec2::new(m_row_w, 30.0), Sense::click());
                            let mp = ui.painter_at(m_rect);
                            if m_resp.hovered() {
                                mp.rect_filled(m_rect, CornerRadius::same(5), alpha(theme.palette.hover, 170));
                            }
                            let mcy = m_rect.center().y;
                            mp.line_segment(
                                [
                                    egui::Pos2::new(m_rect.left() + 15.0, m_rect.top()),
                                    egui::Pos2::new(m_rect.left() + 15.0, m_rect.bottom()),
                                ],
                                Stroke::new(1.0_f32, alpha(theme.palette.border, 200)),
                            );
                            let m_color = app_color(&member.name.to_lowercase(), &theme);
                            draw_icon(
                                &mp,
                                m_rect.left() + 24.0,
                                mcy,
                                16.0,
                                &app_letter(&member.name),
                                m_color,
                            );
                            let mut m_name = ellipsize(
                                &member.name,
                                ((cols.name_w - 14.0) / 7.0).max(8.0) as usize,
                            );
                            if member.pid == group.primary_pid {
                                m_name.push_str("  ·  root");
                            }
                            mp.with_clip_rect(egui::Rect::from_min_max(
                                egui::Pos2::new(cols.name_x + 14.0, m_rect.top()),
                                egui::Pos2::new(cols.pid_x - 4.0, m_rect.bottom()),
                            ))
                            .text(
                                egui::Pos2::new(cols.name_x + 14.0, mcy),
                                Align2::LEFT_CENTER,
                                m_name,
                                FontId::proportional(11.7),
                                theme.palette.foreground,
                            );
                            paint_process_cells(
                                &mp,
                                &cols,
                                mcy,
                                &member.pid.to_string(),
                                member.cpu_pct,
                                &format_bytes(member.working_set_bytes, 1),
                                &format_speed(
                                    member.io_read_bytes_per_sec + member.io_write_bytes_per_sec,
                                ),
                                &member.thread_count.to_string(),
                                &theme,
                            );
                            let m_btn = egui::Rect::from_min_size(
                                egui::Pos2::new(cols.act_x + 2.0, mcy - 10.0),
                                Vec2::new(58.0, 20.0),
                            );
                            if end_button(ui, m_btn, "End", &theme) {
                                kill_request = Some(PendingKill {
                                    title: format!("{} (PID {})", member.name, member.pid),
                                    pids: vec![member.pid],
                                    group_key: Some(group.group_key.clone()),
                                });
                            }
                        }
                    }
                }
            } else {
                if filtered.is_empty() {
                    ui.add_space(18.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("No processes match this search or filter.")
                                .size(13.0)
                                .strong()
                                .color(theme.palette.foreground),
                        );
                        ui.label(
                            RichText::new("Clear the search box or choose the All filter to see every process.")
                                .size(11.5)
                                .color(theme.palette.secondary_text),
                        );
                    });
                    ui.add_space(18.0);
                }
                for entry in &filtered {
                    let row_w = ui.available_width();
                    let (row_rect, row_resp) =
                        ui.allocate_exact_size(Vec2::new(row_w, 32.0), Sense::click());
                    let painter = ui.painter_at(row_rect);
                    if row_resp.hovered() {
                        painter.rect_filled(row_rect, CornerRadius::same(6), theme.palette.hover);
                    }
                    let cy = row_rect.center().y;
                    let color = app_color(&entry.name.to_lowercase(), &theme);
                    draw_icon(
                        &painter,
                        row_rect.left() + 20.0,
                        cy,
                        18.0,
                        &app_letter(&entry.name),
                        color,
                    );
                    let name = ellipsize(
                        &entry.name,
                        ((cols.name_w - 10.0) / 7.2).max(8.0) as usize,
                    );
                    painter.with_clip_rect(egui::Rect::from_min_max(
                        egui::Pos2::new(cols.name_x, row_rect.top()),
                        egui::Pos2::new(cols.pid_x - 4.0, row_rect.bottom()),
                    ))
                    .text(
                        egui::Pos2::new(cols.name_x, cy),
                        Align2::LEFT_CENTER,
                        name,
                        FontId::proportional(12.0),
                        theme.palette.foreground,
                    );
                    paint_process_cells(
                        &painter,
                        &cols,
                        cy,
                        &entry.pid.to_string(),
                        entry.cpu_pct,
                        &format_bytes(entry.working_set_bytes, 1),
                        &format_speed(
                            entry.io_read_bytes_per_sec + entry.io_write_bytes_per_sec,
                        ),
                        &entry.thread_count.to_string(),
                        &theme,
                    );
                    let btn_rect = egui::Rect::from_min_size(
                        egui::Pos2::new(cols.act_x + 2.0, cy - 10.0),
                        Vec2::new(58.0, 21.0),
                    );
                    if end_button(ui, btn_rect, "End", &theme) {
                        kill_request = Some(PendingKill {
                            title: format!("{} (PID {})", entry.name, entry.pid),
                            pids: vec![entry.pid],
                            group_key: None,
                        });
                    }
                }
            }

            if let Some(pending) = kill_request {
                self.pending_kill = Some(pending);
            }
            if let Some((key, arrow_clicked)) = row_clicked_group {
                let group = groups.iter().find(|g| g.group_key == key);
                if arrow_clicked && group.map(|g| g.members.len() > 1).unwrap_or(false) {
                    if self.proc_expanded.contains(&key) {
                        self.proc_expanded.remove(&key);
                    } else {
                        self.proc_expanded.insert(key);
                    }
                } else if self.proc_selected_group.as_deref() == Some(key.as_str()) {
                    self.proc_selected_group = None;
                } else {
                    self.proc_selected_group = Some(key);
                }
            }

            ui.add_space(6.0);
            let shown = if self.proc_grouped {
                format!(
                    "{} apps · {} processes shown",
                    groups.len(),
                    filtered.len()
                )
            } else {
                format!("{} processes shown", filtered.len())
            };
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Click a row to select the app group. Ending a process always asks for confirmation first.")
                        .size(10.8)
                        .color(theme.palette.secondary_text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(shown)
                            .size(10.8)
                            .color(theme.palette.secondary_text),
                    );
                });
            });
        });
    }
}
