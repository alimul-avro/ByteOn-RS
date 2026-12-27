mod pages_analyzer;
mod pages_config;
mod pages_hardware;
mod pages_overview;
mod pages_processes;
pub mod widgets;

use crate::autostart;
use crate::config::{self, AppConfig};
use crate::model::{MetricKind, SystemSnapshot};
use crate::monitor::{
    self, AlertThresholds, Monitor, MonitoringSettings, PriorityChoice, ProcessSortBy,
};
use crate::taskbar::{
    TaskbarHost, TaskbarView, REQUEST_FLOATING_SETTINGS, REQUEST_METRIC_BASE,
    REQUEST_OPEN_DASHBOARD, REQUEST_TASKBAR_SETTINGS,
};
use crate::theme::{builtin_themes, theme_by_id, ThemeCategory, ThemeDefinition};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Frame, Margin, RichText, Sense, Stroke, StrokeKind,
    TextureHandle, Ui, Vec2,
};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use widgets::{alpha, ellipsize, secondary_button};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Overview,
    Cpu,
    Memory,
    Gpu,
    Network,
    Storage,
    Analyzer,
    Battery,
    Processes,
    Power,
    Taskbar,
    Strip,
    Themes,
    Settings,
    About,
}

impl Page {
    const NAV: [Page; 15] = [
        Page::Processes,
        Page::Overview,
        Page::Power,
        Page::Cpu,
        Page::Memory,
        Page::Gpu,
        Page::Network,
        Page::Storage,
        Page::Analyzer,
        Page::Battery,
        Page::Taskbar,
        Page::Strip,
        Page::Themes,
        Page::Settings,
        Page::About,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Page::Overview => "Overview",
            Page::Cpu => "CPU",
            Page::Memory => "Memory",
            Page::Gpu => "GPU",
            Page::Network => "Network",
            Page::Storage => "Storage",
            Page::Analyzer => "Disk Analyzer",
            Page::Battery => "Battery",
            Page::Processes => "Processes",
            Page::Power => "Power",
            Page::Taskbar => "Taskbar",
            Page::Strip => "Floating Strip",
            Page::Themes => "Themes",
            Page::Settings => "Settings",
            Page::About => "About",
        }
    }

    fn chip(self) -> &'static str {
        match self {
            Page::Overview => "OV",
            Page::Cpu => "CPU",
            Page::Memory => "MEM",
            Page::Gpu => "GPU",
            Page::Network => "NET",
            Page::Storage => "DSK",
            Page::Analyzer => "TREE",
            Page::Battery => "BAT",
            Page::Processes => "PROC",
            Page::Power => "PWR",
            Page::Taskbar => "TSK",
            Page::Strip => "FLT",
            Page::Themes => "THM",
            Page::Settings => "SET",
            Page::About => "ABT",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Page::Overview => "Real-time hardware telemetry and quick controls",
            Page::Cpu => "Processor load, frequency and per-core activity",
            Page::Memory => "Physical memory and commit charge",
            Page::Gpu => "Graphics adapters, VRAM and engine utilization",
            Page::Network => "Live throughput and active adapters",
            Page::Storage => "Disk activity and fixed volumes",
            Page::Analyzer => "Scan folders, find large files, free space",
            Page::Battery => "Battery charge, health and power rate",
            Page::Processes => "Search, group and manage running processes",
            Page::Power => "Measured CPU, GPU and system power draw",
            Page::Taskbar => "Native monitor inside the Windows taskbar",
            Page::Strip => "Borderless always-on-top floating telemetry bar",
            Page::Themes => "27 built-in themes from the ByteOn palette",
            Page::Settings => "Refresh, modules, alerts and startup",
            Page::About => "Version, scope and attribution",
        }
    }

    fn accent(self, theme: &ThemeDefinition) -> Color32 {
        use MetricKind as M;
        match self {
            Page::Cpu => crate::theme::metric_color(theme, M::Cpu),
            Page::Memory => crate::theme::metric_color(theme, M::Ram),
            Page::Gpu => crate::theme::metric_color(theme, M::Gpu),
            Page::Network => crate::theme::metric_color(theme, M::Network),
            Page::Storage | Page::Analyzer => crate::theme::metric_color(theme, M::Storage),
            Page::Battery => crate::theme::metric_color(theme, M::Battery),
            Page::Power => crate::theme::metric_color(theme, M::Power),
            Page::Themes => theme.palette.ram_graph,
            Page::About | Page::Settings => theme.palette.secondary_text,
            _ => theme.palette.accent_hover,
        }
    }

    pub fn from_cli(value: &str) -> Option<Page> {
        match value.trim().to_lowercase().as_str() {
            "overview" | "home" | "ov" => Some(Page::Overview),
            "processes" | "process" | "proc" | "tasks" => Some(Page::Processes),
            "power" | "pwr" => Some(Page::Power),
            "cpu" => Some(Page::Cpu),
            "memory" | "mem" | "ram" => Some(Page::Memory),
            "gpu" | "graphics" => Some(Page::Gpu),
            "network" | "net" => Some(Page::Network),
            "storage" | "disk" | "disks" => Some(Page::Storage),
            "analyzer" | "analyse" | "analyze" | "tree" | "treesize" | "diskspace" | "space" => {
                Some(Page::Analyzer)
            }
            "battery" | "bat" => Some(Page::Battery),
            "taskbar" | "tb" => Some(Page::Taskbar),
            "strip" | "bar" | "floating" | "monitor" => Some(Page::Strip),
            "themes" | "theme" => Some(Page::Themes),
            "settings" | "set" => Some(Page::Settings),
            "about" | "info" => Some(Page::About),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcFilter {
    All,
    Active,
    HighMemory,
}

impl ProcFilter {
    pub fn label(self) -> &'static str {
        match self {
            ProcFilter::All => "All",
            ProcFilter::Active => "Active",
            ProcFilter::HighMemory => ">100 MB",
        }
    }
}

#[derive(Clone, Debug)]
pub struct PendingDelete {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
    pub items: u64,
}

#[derive(Clone, Debug)]
pub struct PendingKill {
    pub title: String,
    pub pids: Vec<u32>,
    pub group_key: Option<String>,
}

#[derive(Clone, Debug)]
pub struct AppOptions {
    pub initial_page: Page,
    pub screenshot_path: Option<PathBuf>,
    pub theme_override: Option<String>,
    pub no_strip: bool,
}

impl Default for AppOptions {
    fn default() -> Self {
        Self {
            initial_page: Page::Overview,
            screenshot_path: None,
            theme_override: None,
            no_strip: false,
        }
    }
}

pub fn window_icon() -> egui::IconData {
    let img = image::load_from_memory(include_bytes!("../../assets/byteon-icon-256.png"))
        .expect("embedded ByteOn icon")
        .to_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

pub fn run_gui(opts: AppOptions) -> eframe::Result {
    let icon = Arc::new(window_icon());
    let viewport = egui::ViewportBuilder::default()
        .with_title("ByteOn-RS — System Monitor")
        .with_inner_size([1280.0, 820.0])
        .with_min_inner_size([1120.0, 700.0])
        .with_icon(icon);

    // wgpu (DirectX 12, with a software fallback adapter) works on remote
    // desktops and VMs where OpenGL 2.0 is not available. If wgpu cannot
    // start at all, retry with the OpenGL (glow) renderer.
    let wgpu_options = eframe::NativeOptions {
        viewport: viewport.clone(),
        centered: true,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let opts_cell = std::sync::Arc::new(std::sync::Mutex::new(Some(opts)));
    let first_try = opts_cell.clone();
    let result = eframe::run_native(
        "ByteOn-RS",
        wgpu_options,
        Box::new(move |cc| {
            let opts = first_try
                .lock()
                .ok()
                .and_then(|mut slot| slot.take())
                .unwrap_or_default();
            Ok(Box::new(ByteOnApp::new(cc, opts)))
        }),
    );
    match result {
        Ok(()) => Ok(()),
        Err(wgpu_err) => {
            let fallback_opts = opts_cell
                .lock()
                .ok()
                .and_then(|mut slot| slot.take());
            let Some(fallback_opts) = fallback_opts else {
                // The app started and then exited with an error; do not retry.
                return Err(wgpu_err);
            };
            eprintln!(
                "wgpu renderer could not start ({wgpu_err}); retrying with the OpenGL renderer"
            );
            let glow_options = eframe::NativeOptions {
                viewport,
                centered: true,
                renderer: eframe::Renderer::Glow,
                ..Default::default()
            };
            eframe::run_native(
                "ByteOn-RS",
                glow_options,
                Box::new(move |cc| Ok(Box::new(ByteOnApp::new(cc, fallback_opts)))),
            )
        }
    }
}

pub struct ByteOnApp {
    cfg: AppConfig,
    draft: AppConfig,
    draft_dirty: bool,
    settings_message: Option<(String, bool)>,
    data_dir: PathBuf,
    config_path: PathBuf,
    themes: Vec<ThemeDefinition>,
    theme: ThemeDefinition,
    applied_theme_id: String,
    snapshot: SystemSnapshot,
    last_sequence: u64,
    monitor: Monitor,
    page: Page,
    icon_tex: TextureHandle,
    toast: Option<(String, Instant, bool)>,
    opts: AppOptions,
    // Process manager
    proc_search: String,
    proc_filter: ProcFilter,
    proc_grouped: bool,
    proc_sort: ProcessSortBy,
    proc_sort_desc: bool,
    proc_expanded: HashSet<String>,
    proc_selected_group: Option<String>,
    proc_priority: PriorityChoice,
    proc_status: Option<(String, bool)>,
    pending_kill: Option<PendingKill>,
    focus_search: bool,
    // Disk analyzer
    analyzer_path: String,
    analyzer_scan: Option<crate::diskscan::ScanHandle>,
    analyzer_progress: crate::diskscan::Progress,
    analyzer_result: Option<crate::diskscan::ScanResult>,
    analyzer_current: Vec<usize>,
    analyzer_status: Option<(String, bool)>,
    pending_delete: Option<PendingDelete>,
    // Theme gallery
    theme_filter: Option<ThemeCategory>,
    // Taskbar monitor
    taskbar: TaskbarHost,
    // Floating monitor strip
    strip_open: bool,
    // Screenshot harness
    frame_count: u64,
    ready_frames: u64,
    sample_seen_at: Option<Instant>,
    screenshot_requested: bool,
    screenshot_done: bool,
}

impl ByteOnApp {
    fn new(cc: &eframe::CreationContext<'_>, opts: AppOptions) -> Self {
        let data_dir = config::data_dir();
        let config_path = data_dir.join("config.json");
        let mut cfg = AppConfig::load(&config_path);
        if let Some(id) = opts.theme_override.as_deref() {
            if builtin_themes().iter().any(|t| t.id == id) {
                cfg.theme_id = id.to_string();
            }
        }
        cfg.sanitize();
        if opts.theme_override.is_some() {
            // --theme is documented as remembered, so persist it immediately.
            let _ = cfg.save(&config_path);
        }
        let theme = theme_by_id(&cfg.theme_id);
        // Screenshot runs use a fast fixed interval so charts have enough points
        // by capture time. This is in memory only and is never saved.
        let mut monitor_cfg = cfg.clone();
        if opts.screenshot_path.is_some() {
            monitor_cfg.refresh_interval_ms = 500;
            monitor_cfg.low_end_mode = false;
        }
        let monitor = Monitor::start(
            MonitoringSettings::from_config(&monitor_cfg),
            AlertThresholds::from_config(&cfg),
            &data_dir,
        );

        let icon_bytes = include_bytes!("../../assets/byteon-icon-128.png");
        let icon_img = image::load_from_memory(icon_bytes)
            .expect("embedded icon")
            .to_rgba8();
        let color_image = egui::ColorImage::from_rgba_unmultiplied(
            [icon_img.width() as usize, icon_img.height() as usize],
            icon_img.as_raw(),
        );
        let icon_tex =
            cc.egui_ctx
                .load_texture("byteon-icon", color_image, egui::TextureOptions::LINEAR);

        Self {
            draft: cfg.clone(),
            cfg,
            draft_dirty: false,
            settings_message: None,
            data_dir,
            config_path,
            themes: builtin_themes(),
            theme,
            applied_theme_id: String::new(),
            snapshot: SystemSnapshot::default(),
            last_sequence: 0,
            monitor,
            page: opts.initial_page,
            icon_tex,
            toast: None,
            opts,
            proc_search: String::new(),
            proc_filter: ProcFilter::All,
            proc_grouped: true,
            proc_sort: ProcessSortBy::Cpu,
            proc_sort_desc: true,
            proc_expanded: HashSet::new(),
            proc_selected_group: None,
            proc_priority: PriorityChoice::Normal,
            proc_status: None,
            pending_kill: None,
            focus_search: false,
            analyzer_path: default_analyzer_path(),
            analyzer_scan: None,
            analyzer_progress: crate::diskscan::Progress::default(),
            analyzer_result: None,
            analyzer_current: Vec::new(),
            analyzer_status: None,
            pending_delete: None,
            theme_filter: None,
            taskbar: TaskbarHost::start(),
            strip_open: false,
            frame_count: 0,
            ready_frames: 0,
            sample_seen_at: None,
            screenshot_requested: false,
            screenshot_done: false,
        }
    }

    fn set_toast(&mut self, message: impl Into<String>, ok: bool) {
        self.toast = Some((message.into(), Instant::now(), ok));
    }

    fn save_config(&mut self) {
        if let Err(err) = self.cfg.save(&self.config_path) {
            self.set_toast(format!("Could not save settings: {err}"), false);
        }
    }

    fn apply_runtime(&mut self) {
        self.monitor
            .update_settings(MonitoringSettings::from_config(&self.cfg));
        self.monitor
            .update_alerts(AlertThresholds::from_config(&self.cfg));
    }

    fn select_theme(&mut self, id: &str) {
        if self.cfg.theme_id == id {
            return;
        }
        self.cfg.theme_id = id.to_string();
        self.draft.theme_id = id.to_string();
        self.theme = theme_by_id(id);
        self.save_config();
    }

    fn apply_settings(&mut self) {
        let old_startup = self.cfg.start_with_windows;
        let mut next = self.draft.clone();
        next.sanitize();
        let mut ok = true;
        let mut message = "Settings applied.".to_string();
        if next.start_with_windows != old_startup {
            if let Err(err) = autostart::set_start_with_windows(next.start_with_windows) {
                next.start_with_windows = old_startup;
                ok = false;
                message = format!("Could not update the startup setting: {err}");
            }
        }
        self.cfg = next;
        self.cfg.sanitize();
        self.draft = self.cfg.clone();
        self.draft_dirty = false;
        self.theme = theme_by_id(&self.cfg.theme_id);
        self.apply_runtime();
        if ok {
            self.save_config();
        }
        self.monitor.request_immediate();
        self.settings_message = Some((message.clone(), ok));
        self.set_toast(message, ok);
    }

    fn discard_settings(&mut self) {
        self.draft = self.cfg.clone();
        self.draft_dirty = false;
        self.settings_message = Some(("Changes discarded.".to_string(), true));
    }

    fn confirm_kill(&mut self, pending: PendingKill) {
        self.pending_kill = Some(pending);
    }

    fn execute_pending_kill(&mut self) {
        let Some(pending) = self.pending_kill.take() else {
            return;
        };
        let (ended, failed, summary) = monitor::terminate_pids(&pending.pids);
        self.proc_status = Some((summary.clone(), failed == 0));
        if ended > 0 {
            if let Some(key) = &pending.group_key {
                if self.proc_selected_group.as_deref() == Some(key.as_str()) {
                    self.proc_selected_group = None;
                }
                self.proc_expanded.remove(key);
            }
            self.set_toast(summary, failed == 0);
        } else {
            self.set_toast(summary, false);
        }
        self.monitor.request_immediate();
    }

    fn execute_pending_delete(&mut self) {
        let Some(pending) = self.pending_delete.take() else {
            return;
        };
        match crate::diskscan::delete_path(&pending.path, pending.is_dir) {
            Ok(()) => {
                let mut freed = pending.size;
                if let Some(result) = self.analyzer_result.as_mut() {
                    if let Some(removed) = result.root.remove_path(&pending.path) {
                        freed = removed.size;
                    }
                }
                let still_valid = self
                    .analyzer_result
                    .as_ref()
                    .and_then(|r| analyzer_node_at(&r.root, &self.analyzer_current))
                    .is_some();
                if !still_valid {
                    self.analyzer_current.clear();
                }
                let what = if pending.is_dir { "folder" } else { "file" };
                let message = format!(
                    "Deleted {what} {} and freed {}.",
                    pending.name,
                    crate::format::format_bytes(freed, 1)
                );
                self.analyzer_status = Some((message.clone(), true));
                self.set_toast(message, true);
            }
            Err(err) => {
                let message = format!("Could not delete {}: {err}", pending.name);
                self.analyzer_status = Some((message.clone(), false));
                self.set_toast(message, false);
            }
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frame_count += 1;

        let seq = self.monitor.sequence();
        if seq != self.last_sequence {
            self.last_sequence = seq;
            self.snapshot = self.monitor.snapshot();
            if self.sample_seen_at.is_none() && seq > 0 {
                self.sample_seen_at = Some(Instant::now());
            }
        }

        // Page requests from the native taskbar monitor (clicks and its menu).
        if let Some(request) = self.taskbar.take_request() {
            let target = match request {
                REQUEST_OPEN_DASHBOARD => Some(Page::Overview),
                REQUEST_TASKBAR_SETTINGS => Some(Page::Taskbar),
                REQUEST_FLOATING_SETTINGS => Some(Page::Strip),
                code if code >= REQUEST_METRIC_BASE => {
                    let index = (code - REQUEST_METRIC_BASE) as usize;
                    crate::model::MetricKind::ALL.get(index).map(|kind| match kind {
                        crate::model::MetricKind::Cpu => Page::Cpu,
                        crate::model::MetricKind::Ram => Page::Memory,
                        crate::model::MetricKind::Gpu => Page::Gpu,
                        crate::model::MetricKind::Network => Page::Network,
                        crate::model::MetricKind::Battery => Page::Battery,
                        crate::model::MetricKind::Storage => Page::Storage,
                        crate::model::MetricKind::Power => Page::Power,
                    })
                }
                _ => None,
            };
            if let Some(page) = target {
                self.page = page;
            }
        }

        if self.applied_theme_id != self.theme.id {
            widgets::apply_theme(ctx, &self.theme);
            self.applied_theme_id = self.theme.id.to_string();
        }

        // Keep the native taskbar monitor in sync with config, telemetry and theme.
        self.taskbar.update(TaskbarView::from_state(
            &self.cfg,
            &self.snapshot,
            &self.theme,
            !self.opts.no_strip,
        ));

        // Ctrl+F jumps to the process search box.
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::F)) {
            self.page = Page::Processes;
            self.focus_search = true;
        }

        let theme = self.theme.clone();

        // Sidebar
        let sidebar_width = if self.cfg.sidebar_collapsed { 62.0 } else { 214.0 };
        let side = egui::SidePanel::left("byteon-sidebar")
            .resizable(false)
            .exact_width(sidebar_width)
            .frame(
                Frame::NONE
                    .fill(theme.palette.surface)
                    .inner_margin(Margin::symmetric(7, 10)),
            )
            .show(ctx, |ui| self.ui_sidebar(ui));
        let side_rect = side.response.rect;
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Background,
            egui::Id::new("sidebar-border"),
        ))
        .line_segment(
            [side_rect.right_top(), side_rect.right_bottom()],
            Stroke::new(1.0_f32, theme.palette.border),
        );

        // Main content
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(theme.palette.background))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        Frame::NONE
                            .inner_margin(Margin::symmetric(22, 20))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                self.ui_page(ui);
                                ui.add_space(22.0);
                            });
                    });
            });

        self.ui_confirm_dialog(ctx);
        self.ui_delete_dialog(ctx);
        self.ui_toast(ctx);
        self.show_strip(ctx);
        self.handle_screenshot(ctx);

        if self.opts.screenshot_path.is_some() {
            ctx.request_repaint();
        } else {
            let wait = if self.analyzer_scan.is_some() {
                100
            } else if self.page == Page::Processes || self.snapshot.alert_active {
                250
            } else {
                500
            };
            ctx.request_repaint_after(Duration::from_millis(wait));
        }
    }

    fn ui_sidebar(&mut self, ui: &mut Ui) {
        let theme = self.theme.clone();
        let collapsed = self.cfg.sidebar_collapsed;
        let width = ui.available_width();

        if collapsed {
            ui.vertical_centered(|ui| {
                ui.add_space(2.0);
                ui.add(
                    egui::Image::new(egui::load::SizedTexture::new(
                        self.icon_tex.id(),
                        Vec2::new(34.0, 34.0),
                    ))
                    .fit_to_exact_size(Vec2::new(34.0, 34.0)),
                );
            });
        } else {
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::new(egui::load::SizedTexture::new(
                        self.icon_tex.id(),
                        Vec2::new(34.0, 34.0),
                    ))
                    .fit_to_exact_size(Vec2::new(34.0, 34.0)),
                );
                ui.vertical(|ui| {
                    ui.add_space(1.0);
                    ui.label(
                        RichText::new("ByteOn")
                            .size(17.0)
                            .strong()
                            .color(theme.palette.foreground),
                    );
                    ui.label(
                        RichText::new("RS SYSTEM MONITOR")
                            .size(9.2)
                            .strong()
                            .color(theme.palette.secondary_text),
                    );
                });
            });
        }
        ui.add_space(12.0);

        let selected_page = self.page;
        ui.spacing_mut().item_spacing.y = 4.0;
        for page in Page::NAV {
            if sidebar_item(ui, page, page == selected_page, &theme, collapsed) {
                self.page = page;
                if page == Page::Processes {
                    self.monitor.request_immediate();
                }
            }
        }
        ui.spacing_mut().item_spacing.y = 8.0;

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(4.0);

        if collapsed {
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), Sense::hover());
                ui.painter()
                    .circle_filled(rect.center(), 4.0, theme.palette.status_good);
            });
            ui.add_space(4.0);
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("»")
                            .size(16.0)
                            .strong()
                            .color(theme.palette.foreground),
                    )
                    .fill(theme.palette.surface_alt)
                    .stroke(Stroke::new(1.0_f32, theme.palette.border))
                    .corner_radius(CornerRadius::same(6))
                    .min_size(Vec2::new(width, 28.0)),
                )
                .on_hover_text("Expand sidebar")
                .clicked()
            {
                self.cfg.sidebar_collapsed = false;
                self.draft.sidebar_collapsed = false;
                self.save_config();
            }
        } else {
            let refresh = MonitoringSettings::from_config(&self.cfg).effective_interval_ms();
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), Sense::hover());
                ui.painter()
                    .circle_filled(rect.center(), 4.0, theme.palette.status_good);
                ui.label(
                    RichText::new(format!("Live · {:.1} s refresh", refresh as f64 / 1000.0))
                        .size(11.0)
                        .color(theme.palette.secondary_text),
                );
            });
            if self.cfg.low_end_mode {
                ui.add_space(2.0);
                widgets::pill(
                    ui,
                    "ECO MODE · 2 s MINIMUM",
                    theme.palette.status_good,
                    &theme,
                );
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!("ByteOn-RS v{}", env!("CARGO_PKG_VERSION")))
                    .size(10.5)
                    .strong()
                    .color(theme.palette.secondary_text),
            );
            ui.label(
                RichText::new("Rust port · zero kernel drivers")
                    .size(10.0)
                    .color(alpha(theme.palette.secondary_text, 190)),
            );
            ui.add_space(6.0);
            if secondary_button(ui, "« Collapse sidebar", &theme).clicked() {
                self.cfg.sidebar_collapsed = true;
                self.draft.sidebar_collapsed = true;
                self.save_config();
            }
        }
    }

    fn ui_page(&mut self, ui: &mut Ui) {
        match self.page {
            Page::Overview => self.page_overview(ui),
            Page::Cpu => self.page_cpu(ui),
            Page::Memory => self.page_memory(ui),
            Page::Gpu => self.page_gpu(ui),
            Page::Network => self.page_network(ui),
            Page::Storage => self.page_storage(ui),
            Page::Analyzer => self.page_analyzer(ui),
            Page::Battery => self.page_battery(ui),
            Page::Processes => self.page_processes(ui),
            Page::Power => self.page_power(ui),
            Page::Taskbar => self.page_taskbar_settings(ui),
            Page::Strip => self.page_strip_settings(ui),
            Page::Themes => self.page_themes(ui),
            Page::Settings => self.page_settings(ui),
            Page::About => self.page_about(ui),
        }
    }

    fn ui_toast(&mut self, ctx: &egui::Context) {
        let Some((message, when, ok)) = self.toast.clone() else {
            return;
        };
        if when.elapsed().as_secs_f32() > 4.2 {
            self.toast = None;
            return;
        }
        let theme = &self.theme;
        let color = if ok {
            theme.palette.status_good
        } else {
            theme.palette.status_critical
        };
        egui::Area::new(egui::Id::new("byteon-toast"))
            .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-18.0, -16.0))
            .order(egui::Order::Tooltip)
            .interactable(false)
            .show(ctx, |ui| {
                Frame::NONE
                    .fill(theme.mix(theme.palette.surface, color, 0.12))
                    .stroke(Stroke::new(1.0_f32, alpha(color, 180)))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(ellipsize(&message, 90))
                                .size(12.0)
                                .strong()
                                .color(theme.palette.foreground),
                        );
                    });
            });
        ctx.request_repaint_after(Duration::from_millis(200));
    }

    fn show_strip(&mut self, ctx: &egui::Context) {
        let strip_id = egui::ViewportId::from_hash_of("byteon-monitor-strip");
        let floating_hidden = self.opts.no_strip || self.opts.screenshot_path.is_some();
        if !self.cfg.strip_enabled || floating_hidden {
            if self.strip_open {
                ctx.send_viewport_cmd_to(strip_id, egui::ViewportCommand::Close);
                self.strip_open = false;
            }
            return;
        }

        let width = self.strip_width();
        let screen = ctx
            .input(|i| i.viewport().monitor_size)
            .unwrap_or_else(|| ctx.screen_rect().size());
        let x = if self.cfg.strip_x >= 0 {
            self.cfg.strip_x as f32
        } else {
            (screen.x - width - 18.0).max(0.0)
        };
        let y = if self.cfg.strip_y >= 0 {
            self.cfg.strip_y as f32
        } else {
            (screen.y - 58.0).max(0.0)
        };
        let builder = egui::ViewportBuilder::default()
            .with_title("ByteOn-RS Monitor")
            .with_decorations(false)
            .with_resizable(false)
            .with_always_on_top()
            .with_taskbar(false)
            .with_mouse_passthrough(self.cfg.strip_click_through)
            .with_inner_size([width, 44.0])
            .with_min_inner_size([width, 44.0])
            .with_max_inner_size([width, 44.0])
            .with_position([x, y]);

        let theme = self.theme.clone();
        self.strip_open = true;
        let (outer, released) = ctx.show_viewport_immediate(strip_id, builder, |ctx, _class| {
            egui::CentralPanel::default()
                .frame(Frame::NONE.fill(theme.palette.surface))
                .show(ctx, |ui| {
                    self.ui_strip(ui, width, &theme);
                });
            ctx.input(|i| (i.viewport().outer_rect, i.pointer.any_released()))
        });

        if released {
            if let Some(rect) = outer {
                let nx = rect.min.x.round() as i32;
                let ny = rect.min.y.round() as i32;
                if nx != self.cfg.strip_x || ny != self.cfg.strip_y {
                    self.cfg.strip_x = nx;
                    self.cfg.strip_y = ny;
                    self.save_config();
                }
            }
        }
    }

    fn strip_width(&self) -> f32 {
        let n = self.cfg.strip_modules.len().max(1) as f32;
        16.0 + n * 106.0 + (n - 1.0) * 6.0
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        if self.opts.screenshot_path.is_none() {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for event in events {
            if let egui::Event::Screenshot { image, .. } = event {
                if let Some(path) = &self.opts.screenshot_path {
                    save_color_image(path, &image);
                }
                self.screenshot_done = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        if self.screenshot_done {
            return;
        }
        if self.last_sequence > 0 {
            self.ready_frames += 1;
        }
        let sampled_for = self
            .sample_seen_at
            .map(|t| t.elapsed().as_secs_f32())
            .unwrap_or(0.0);
        if !self.screenshot_requested
            && self.last_sequence > 0
            && self.ready_frames >= 10
            && self.frame_count >= 10
            && (sampled_for >= 4.0 || self.frame_count > 60 * 25)
        {
            self.screenshot_requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        } else if !self.screenshot_requested && self.frame_count > 60 * 25 {
            eprintln!("screenshot helper timed out before the first telemetry sample");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn ui_confirm_dialog(&mut self, ctx: &egui::Context) {
        let Some(pending) = self.pending_kill.clone() else {
            return;
        };
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.pending_kill = None;
            return;
        }
        let theme = self.theme.clone();
        let mut confirm = false;
        let mut cancel = false;
        egui::Window::new("End processes?")
            .collapsible(false)
            .resizable(false)
            .title_bar(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_max_width(430.0);
                ui.label(
                    RichText::new(format!(
                        "End {} process(es) for {}?",
                        pending.pids.len(),
                        pending.title
                    ))
                    .size(15.5)
                    .strong()
                    .color(theme.palette.foreground),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Unsaved work in that app may be lost. Protected Windows processes and ByteOn-RS cannot be ended.",
                    )
                    .size(12.0)
                    .color(theme.palette.secondary_text),
                );
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if widgets::danger_button(ui, "End processes", &theme, false).clicked() {
                        confirm = true;
                    }
                    if widgets::secondary_button(ui, "Cancel", &theme).clicked() {
                        cancel = true;
                    }
                });
            });
        if confirm {
            self.pending_kill = Some(pending);
            self.execute_pending_kill();
        } else if cancel {
            self.pending_kill = None;
        }
    }
}

impl eframe::App for ByteOnApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        ByteOnApp::update(self, ctx, frame);
    }
}

fn default_analyzer_path() -> String {
    let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
    format!("{drive}\\")
}

fn analyzer_node_at<'a>(
    root: &'a crate::diskscan::ScanNode,
    indices: &[usize],
) -> Option<&'a crate::diskscan::ScanNode> {
    let mut node = root;
    for &i in indices {
        node = node.children.get(i)?;
    }
    Some(node)
}

fn save_color_image(path: &std::path::Path, image: &egui::ColorImage) {
    let [w, h] = image.size;
    let mut rgba = Vec::with_capacity(w * h * 4);
    for px in image.pixels.iter() {
        rgba.extend_from_slice(&[px.r(), px.g(), px.b(), px.a()]);
    }
    match image::RgbaImage::from_raw(w as u32, h as u32, rgba) {
        Some(img) => {
            if let Err(err) = img.save(path) {
                eprintln!("screenshot save failed: {err}");
            } else {
                eprintln!("screenshot saved: {} ({w}x{h})", path.display());
            }
        }
        None => eprintln!("screenshot capture returned an invalid buffer"),
    }
}

fn sidebar_item(
    ui: &mut Ui,
    page: Page,
    selected: bool,
    theme: &ThemeDefinition,
    collapsed: bool,
) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
    let painter = ui.painter_at(rect);
    let p = &theme.palette;
    if selected {
        painter.rect_filled(rect, CornerRadius::same(7), p.selection);
        painter.rect_stroke(
            rect,
            CornerRadius::same(7),
            Stroke::new(1.0_f32, alpha(p.accent, 170)),
            StrokeKind::Inside,
        );
    } else if response.hovered() {
        painter.rect_filled(rect, CornerRadius::same(7), p.hover);
    }
    if selected {
        let bar = egui::Rect::from_min_size(
            egui::Pos2::new(rect.left() + 1.0, rect.top() + 7.0),
            Vec2::new(2.5, rect.height() - 14.0),
        );
        painter.rect_filled(bar, CornerRadius::same(2), page.accent(theme));
    }

    let accent = page.accent(theme);
    let chip_rect = if collapsed {
        egui::Rect::from_center_size(rect.center(), Vec2::new(34.0, 24.0))
    } else {
        egui::Rect::from_min_size(
            egui::Pos2::new(rect.left() + 8.0, rect.center().y - 11.0),
            Vec2::new(30.0, 22.0),
        )
    };
    painter.rect_filled(chip_rect, CornerRadius::same(6), alpha(accent, 34));
    painter.rect_stroke(
        chip_rect,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, alpha(accent, 100)),
        StrokeKind::Inside,
    );
    painter.text(
        chip_rect.center(),
        Align2::CENTER_CENTER,
        page.chip(),
        FontId::proportional(if page.chip().len() >= 3 { 8.4 } else { 9.2 }),
        accent,
    );
    if !collapsed {
        let label_color = if selected {
            p.foreground
        } else {
            p.secondary_text
        };
        painter.text(
            egui::Pos2::new(rect.left() + 46.0, rect.center().y),
            Align2::LEFT_CENTER,
            page.label(),
            FontId::proportional(if selected { 13.2 } else { 12.8 }),
            label_color,
        );
    }

    response
        .on_hover_text(format!("{} — {}", page.label(), page.subtitle()))
        .clicked()
}

