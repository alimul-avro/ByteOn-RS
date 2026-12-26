//! Native Windows taskbar monitor.
//!
//! The monitor is a real Win32 window owned by a small worker thread. On
//! Windows 10 (and in "Embedded" mode) it is a child of `Shell_TrayWnd`, so it
//! sits inside the taskbar itself. On Windows 11 (and in "Overlay" mode) it is
//! a topmost popup docked over the taskbar, directly left of the system tray,
//! matching ByteOn's `DockedOverlay` behaviour. Explorer restarts, taskbar
//! resizing, auto-hide and full-screen apps are handled by the worker loop.

use crate::config::{AppConfig, TaskbarIntegration};
use crate::format::{format_percent, format_speed, format_watts};
use crate::model::{MetricKind, SystemSnapshot};
use crate::theme::{metric_color, ThemeDefinition};
use eframe::egui::Color32;
use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    COLORREF, ERROR_SUCCESS, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateCompatibleBitmap,
    CreateCompatibleDC, CreateFontW, CreatePen, CreateRoundRectRgn, CreateSolidBrush,
    DEFAULT_CHARSET, DEFAULT_PITCH, DeleteDC, DeleteObject, EndPaint, FF_DONTCARE,
    FillRect, GetDC, GetMonitorInfoW, GetStockObject, GetTextExtentPoint32W, HFONT, HGDIOBJ,
    InvalidateRect, MONITOR_DEFAULTTONEAREST, MONITORINFO, NULL_BRUSH, OUT_DEFAULT_PRECIS, PS_SOLID,
    ReleaseDC, RoundRect, SRCCOPY, SelectObject, SetBkMode, SetTextColor, SetWindowRgn, TextOutW,
    TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, FindWindowExW, FindWindowW, GetClassNameW, GetClientRect, GetCursorPos,
    GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, IsIconic, IsWindow, IsWindowVisible,
    LoadCursorW, MF_SEPARATOR, MF_STRING, MSG, PeekMessageW, PostMessageW, RegisterClassExW,
    RegisterWindowMessageW, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    TrackPopupMenu, TranslateMessage, CREATESTRUCTW, GWLP_USERDATA, HMENU, HWND_TOPMOST, HWND_TOP,
    IDC_HAND, MA_NOACTIVATE, PM_REMOVE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE, SW_RESTORE,
    SW_SHOW, SW_SHOWNOACTIVATE, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_DPICHANGED,
    WM_DISPLAYCHANGE, WM_ERASEBKGND, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_NCCREATE, WM_NCDESTROY,
    WM_PAINT, WM_RBUTTONUP, WM_SETTINGCHANGE, WNDCLASSEXW, WNDCLASS_STYLES, WS_CHILD,
    WS_CLIPSIBLINGS, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

const CLASS_NAME: PCWSTR = w!("ByteOnRsTaskbarMonitor");
const WINDOW_TITLE: PCWSTR = w!("ByteOn-RS Taskbar Monitor");
const DASHBOARD_TITLE: PCWSTR = w!("ByteOn-RS \u{2014} System Monitor");

/// Page requests posted from the taskbar window to the dashboard UI thread.
pub const REQUEST_NONE: u8 = 255;
pub const REQUEST_OPEN_DASHBOARD: u8 = 1;
pub const REQUEST_TASKBAR_SETTINGS: u8 = 2;
pub const REQUEST_FLOATING_SETTINGS: u8 = 3;
pub const REQUEST_METRIC_BASE: u8 = 10;

const BAR_HISTORY_POINTS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TaskbarModeState {
    #[default]
    Off,
    Embedded,
    Overlay,
    Unavailable,
}

impl TaskbarModeState {
    pub fn label(self) -> &'static str {
        match self {
            TaskbarModeState::Off => "Off",
            TaskbarModeState::Embedded => "Embedded child",
            TaskbarModeState::Overlay => "Docked overlay",
            TaskbarModeState::Unavailable => "Taskbar not found",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TaskbarStatus {
    pub mode: TaskbarModeState,
    pub taskbar_found: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TaskbarModuleView {
    pub kind: MetricKind,
    pub label: &'static str,
    pub value: String,
    pub color: Color32,
    pub history: Vec<f32>,
    pub history_max: f32,
}

/// A render-ready copy of everything the taskbar window needs. Pure data, so
/// it is easy to test and send to the taskbar worker thread.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskbarView {
    pub enabled: bool,
    pub integration: TaskbarIntegration,
    pub hide_in_fullscreen: bool,
    pub show_labels: bool,
    pub show_graphs: bool,
    pub modules: Vec<TaskbarModuleView>,
    pub surface: Color32,
    pub foreground: Color32,
    pub border: Color32,
    pub radius: u8,
    pub is_dark: bool,
}

impl Default for TaskbarView {
    fn default() -> Self {
        Self {
            enabled: false,
            integration: TaskbarIntegration::Auto,
            hide_in_fullscreen: true,
            show_labels: true,
            show_graphs: true,
            modules: Vec::new(),
            surface: Color32::from_rgb(18, 24, 38),
            foreground: Color32::from_rgb(241, 245, 249),
            border: Color32::from_rgb(51, 65, 85),
            radius: 8,
            is_dark: true,
        }
    }
}

impl TaskbarView {
    pub fn from_state(
        cfg: &AppConfig,
        snapshot: &SystemSnapshot,
        theme: &ThemeDefinition,
        host_enabled: bool,
    ) -> Self {
        let mut modules = Vec::new();
        for kind in MetricKind::ALL {
            if !cfg.strip_modules.iter().any(|id| id == kind.id()) {
                continue;
            }
            // Like ByteOn, desktops without a battery do not show a battery slot.
            if kind == MetricKind::Battery && !snapshot.battery.present {
                continue;
            }
            modules.push(module_view(kind, cfg, snapshot, theme));
        }
        let surface = theme.palette.surface;
        let border = theme.mix(surface, theme.palette.border, 0.9);
        Self {
            enabled: cfg.taskbar_enabled && host_enabled,
            integration: cfg.taskbar_integration,
            hide_in_fullscreen: cfg.taskbar_hide_fullscreen,
            show_labels: cfg.taskbar_show_labels,
            show_graphs: cfg.taskbar_show_graphs,
            modules,
            surface,
            foreground: theme.palette.foreground,
            border,
            radius: theme.radius,
            is_dark: theme.is_dark,
        }
    }
}

fn tail(queue: &VecDeque<f32>, count: usize) -> Vec<f32> {
    let skip = queue.len().saturating_sub(count);
    queue.iter().skip(skip).copied().collect()
}

fn dynamic_max(history: &[f32]) -> f32 {
    let peak = history
        .iter()
        .copied()
        .filter(|v| v.is_finite())
        .fold(1.0f32, f32::max);
    (peak * 1.2).max(1.0)
}

fn module_view(
    kind: MetricKind,
    cfg: &AppConfig,
    snapshot: &SystemSnapshot,
    theme: &ThemeDefinition,
) -> TaskbarModuleView {
    let color = metric_color(theme, kind);
    let (value, history, history_max) = match kind {
        MetricKind::Cpu => {
            let value = if cfg.enable_cpu {
                format_percent(snapshot.cpu.utilization_pct, 0)
            } else {
                "Off".to_string()
            };
            (
                value,
                tail(&snapshot.history.cpu_pct, BAR_HISTORY_POINTS),
                100.0,
            )
        }
        MetricKind::Ram => {
            let value = if cfg.enable_ram {
                format_percent(snapshot.memory.utilization_pct, 0)
            } else {
                "Off".to_string()
            };
            (
                value,
                tail(&snapshot.history.ram_pct, BAR_HISTORY_POINTS),
                100.0,
            )
        }
        MetricKind::Gpu => {
            let value = if !cfg.enable_gpu {
                "Off".to_string()
            } else {
                snapshot
                    .gpu
                    .primary()
                    .map(|g| format_percent(g.utilization_pct, 0))
                    .unwrap_or_else(|| "N/A".to_string())
            };
            (
                value,
                tail(&snapshot.history.gpu_pct, BAR_HISTORY_POINTS),
                100.0,
            )
        }
        MetricKind::Network => {
            let value = if cfg.enable_network {
                format!(
                    "DL {} UL {}",
                    format_speed(snapshot.network.down_bytes_per_sec),
                    format_speed(snapshot.network.up_bytes_per_sec)
                )
            } else {
                "Off".to_string()
            };
            let history = tail(&snapshot.history.net_down_kbps, BAR_HISTORY_POINTS);
            let max = dynamic_max(&history);
            (value, history, max)
        }
        MetricKind::Battery => {
            let value = if !cfg.enable_battery {
                "Off".to_string()
            } else if snapshot.battery.present {
                format!("{:.0}%", snapshot.battery.percentage)
            } else {
                "N/A".to_string()
            };
            (
                value,
                tail(&snapshot.history.battery_pct, BAR_HISTORY_POINTS),
                100.0,
            )
        }
        MetricKind::Storage => {
            let value = if cfg.enable_storage {
                format_percent(snapshot.storage.active_time_pct, 0)
            } else {
                "Off".to_string()
            };
            (
                value,
                tail(&snapshot.history.disk_active_pct, BAR_HISTORY_POINTS),
                100.0,
            )
        }
        MetricKind::Power => {
            let value = if !cfg.enable_power {
                "Off".to_string()
            } else {
                snapshot
                    .power
                    .total_system_watts
                    .map(|w| format_watts(w, 0))
                    .unwrap_or_else(|| "N/A".to_string())
            };
            let history = tail(&snapshot.history.total_power_w, BAR_HISTORY_POINTS);
            let max = dynamic_max(&history);
            (value, history, max)
        }
    };
    TaskbarModuleView {
        kind,
        label: kind.label(),
        value,
        color,
        history,
        history_max,
    }
}

#[derive(Default)]
struct SharedView {
    view: TaskbarView,
    revision: u64,
}

struct Shared {
    view: Mutex<SharedView>,
    status: Mutex<TaskbarStatus>,
    request: AtomicU8,
    stop: AtomicBool,
}

/// Owns the taskbar worker thread. Cheap to poll from the UI thread.
pub struct TaskbarHost {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl TaskbarHost {
    pub fn start() -> Self {
        let shared = Arc::new(Shared {
            view: Mutex::new(SharedView::default()),
            status: Mutex::new(TaskbarStatus::default()),
            request: AtomicU8::new(REQUEST_NONE),
            stop: AtomicBool::new(false),
        });
        let worker_shared = Arc::clone(&shared);
        let thread = thread::Builder::new()
            .name("byteon-taskbar".to_string())
            .spawn(move || taskbar_thread(worker_shared))
            .ok();
        Self { shared, thread }
    }

    /// Push the latest view. The worker repaints only when this changes.
    pub fn update(&self, view: TaskbarView) {
        let mut guard = self
            .shared
            .view
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        if guard.view != view {
            guard.view = view;
            guard.revision = guard.revision.wrapping_add(1);
        }
    }

    pub fn take_request(&self) -> Option<u8> {
        let code = self.shared.request.swap(REQUEST_NONE, Ordering::AcqRel);
        (code != REQUEST_NONE).then_some(code)
    }

    pub fn status(&self) -> TaskbarStatus {
        *self
            .shared
            .status
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }
}

impl Drop for TaskbarHost {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

fn taskbar_thread(shared: Arc<Shared>) {
    unsafe {
        let mut state = Box::new(TaskbarThread::new(shared));
        state.register_class();
        let mut msg = MSG::default();
        let mut next_tick = Instant::now();
        while !state.shared.stop.load(Ordering::Acquire) {
            while PeekMessageW(&mut msg, HWND::default(), 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let now = Instant::now();
            if now >= next_tick {
                state.tick();
                next_tick = Instant::now() + Duration::from_millis(150);
            }
            thread::sleep(Duration::from_millis(10));
        }
        state.shutdown();
    }
}

#[derive(Clone)]
struct CellLayout {
    kind: MetricKind,
    x: i32,
    w: i32,
    label_x: i32,
    value_x: i32,
    label_y: i32,
    value_y: i32,
    label: Vec<u16>,
    value: Vec<u16>,
    color: Color32,
    history: Vec<f32>,
    history_max: f32,
}

struct TaskbarLayout {
    width: i32,
    height: i32,
    cells: Vec<CellLayout>,
    font_label_px: i32,
    font_value_px: i32,
    radius: i32,
    cell_pad: i32,
    bar_bottom_margin: i32,
}

struct TaskbarThread {
    shared: Arc<Shared>,
    hinstance: HINSTANCE,
    class_registered: bool,
    taskbar_created_msg: u32,
    hwnd: HWND,
    parent_tray: HWND,
    embedded: bool,
    view: TaskbarView,
    layout: Option<TaskbarLayout>,
    last_revision: u64,
    relayout_needed: bool,
    last_status: TaskbarStatus,
    last_geom: (i32, i32, i32, i32, i32),
    last_topmost: Instant,
}

impl TaskbarThread {
    fn new(shared: Arc<Shared>) -> Self {
        Self {
            shared,
            hinstance: HINSTANCE::default(),
            class_registered: false,
            taskbar_created_msg: 0,
            hwnd: HWND::default(),
            parent_tray: HWND::default(),
            embedded: false,
            view: TaskbarView::default(),
            layout: None,
            last_revision: 0,
            relayout_needed: false,
            last_status: TaskbarStatus::default(),
            last_geom: (i32::MIN, 0, 0, 0, 0),
            last_topmost: Instant::now() - Duration::from_secs(10),
        }
    }

    unsafe fn register_class(&mut self) {
        if self.class_registered {
            return;
        }
        let hmodule = GetModuleHandleW(None).ok();
        self.hinstance = HINSTANCE(
            hmodule
                .map(|m| m.0)
                .unwrap_or(std::ptr::null_mut::<c_void>()),
        );
        let cursor = LoadCursorW(HINSTANCE::default(), IDC_HAND).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: WNDCLASS_STYLES(0),
            lpfnWndProc: Some(taskbar_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: self.hinstance,
            hIcon: Default::default(),
            hCursor: cursor,
            hbrBackground: Default::default(),
            lpszMenuName: PCWSTR::null(),
            lpszClassName: CLASS_NAME,
            hIconSm: Default::default(),
        };
        RegisterClassExW(&wc);
        let created = RegisterWindowMessageW(w!("TaskbarCreated"));
        self.taskbar_created_msg = created;
        self.class_registered = true;
    }

    unsafe fn update_status(&mut self, mode: TaskbarModeState, found: bool) {
        let next = TaskbarStatus {
            mode,
            taskbar_found: found,
        };
        if next != self.last_status {
            self.last_status = next;
            let mut status = self
                .shared
                .status
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            *status = next;
        }
    }

    unsafe fn create_window(&mut self, tray: HWND, embedded: bool) -> bool {
        let ex = WS_EX_TOOLWINDOW
            | WS_EX_NOACTIVATE
            | if embedded {
                windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(0)
            } else {
                WS_EX_TOPMOST
            };
        let style = if embedded {
            WS_CHILD | WS_CLIPSIBLINGS
        } else {
            WS_POPUP
        };
        let parent = if embedded { tray } else { HWND::default() };
        let ptr = self as *mut TaskbarThread as *const c_void;
        match CreateWindowExW(
            ex,
            CLASS_NAME,
            WINDOW_TITLE,
            style,
            0,
            0,
            40,
            30,
            parent,
            HMENU::default(),
            self.hinstance,
            Some(ptr),
        ) {
            Ok(hwnd) if !hwnd.0.is_null() => {
                self.hwnd = hwnd;
                self.embedded = embedded;
                self.parent_tray = tray;
                self.last_geom = (i32::MIN, 0, 0, 0, 0);
                true
            }
            _ => {
                self.hwnd = HWND::default();
                false
            }
        }
    }

    unsafe fn destroy_window(&mut self) {
        if !self.hwnd.0.is_null() {
            if IsWindow(self.hwnd).as_bool() {
                let _ = DestroyWindow(self.hwnd);
            }
            self.hwnd = HWND::default();
        }
        self.layout = None;
        self.parent_tray = HWND::default();
        self.last_geom = (i32::MIN, 0, 0, 0, 0);
    }

    unsafe fn shutdown(&mut self) {
        self.destroy_window();
        self.update_status(TaskbarModeState::Off, false);
    }

    unsafe fn tick(&mut self) {
        let (view, revision) = {
            let guard = self
                .shared
                .view
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            (guard.view.clone(), guard.revision)
        };
        let revision_changed = revision != self.last_revision;
        let relayout_flag = self.relayout_needed;
        self.last_revision = revision;
        self.relayout_needed = false;
        self.view = view.clone();

        if !view.enabled {
            self.destroy_window();
            let found = FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null())
                .map(|hwnd| !hwnd.0.is_null())
                .unwrap_or(false);
            self.update_status(TaskbarModeState::Off, found);
            return;
        }

        let tray = match FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()) {
            Ok(hwnd) if !hwnd.0.is_null() => hwnd,
            _ => {
                self.destroy_window();
                self.update_status(TaskbarModeState::Unavailable, false);
                return;
            }
        };
        let mut rc_tray = RECT::default();
        if GetWindowRect(tray, &mut rc_tray).is_err()
            || rc_tray.right <= rc_tray.left
            || rc_tray.bottom <= rc_tray.top
        {
            self.destroy_window();
            self.update_status(TaskbarModeState::Unavailable, false);
            return;
        }

        let want_embedded = match view.integration {
            TaskbarIntegration::Embedded => true,
            TaskbarIntegration::Overlay => false,
            TaskbarIntegration::Auto => !is_windows_11(),
        };
        let hwnd_alive = !self.hwnd.0.is_null() && IsWindow(self.hwnd).as_bool();
        if !hwnd_alive
            || self.embedded != want_embedded
            || (want_embedded && self.parent_tray != tray)
        {
            self.destroy_window();
            if !self.create_window(tray, want_embedded) {
                self.update_status(TaskbarModeState::Unavailable, true);
                return;
            }
        }
        let active_mode = if self.embedded {
            TaskbarModeState::Embedded
        } else {
            TaskbarModeState::Overlay
        };

        let scale = {
            let dpi = GetDpiForWindow(tray);
            let dpi = if dpi == 0 { 96 } else { dpi };
            dpi as f32 / 96.0
        };
        let tray_w = rc_tray.right - rc_tray.left;
        let tray_h = rc_tray.bottom - rc_tray.top;
        let horizontal = tray_w >= tray_h;
        let margin = (8.0 * scale).round() as i32;
        let min_thickness = (22.0 * scale).round() as i32;
        let thickness = if horizontal { tray_h } else { tray_w };
        if thickness < min_thickness {
            // Auto-hide taskbar is retracted; stay attached and wait.
            let _ = ShowWindow(self.hwnd, SW_HIDE);
            self.update_status(active_mode, true);
            return;
        }

        let mut rc_notify = RECT::default();
        let notify = FindWindowExW(
            tray,
            HWND::default(),
            w!("TrayNotifyWnd"),
            PCWSTR::null(),
        )
        .unwrap_or_default();
        let notify_ok = !notify.0.is_null() && GetWindowRect(notify, &mut rc_notify).is_ok();
        let reserve = (190.0 * scale).round() as i32;

        let max_width = if horizontal {
            let notify_left = if notify_ok && rc_notify.left > rc_tray.left + 40 {
                rc_notify.left
            } else {
                rc_tray.right - reserve
            };
            (notify_left - rc_tray.left - margin * 2).max((80.0 * scale).round() as i32)
        } else {
            (tray_w - margin * 2).max((40.0 * scale).round() as i32)
        };
        let win_h = if horizontal {
            (thickness - (6.0 * scale).round() as i32).max((24.0 * scale).round() as i32)
        } else {
            (34.0 * scale).round() as i32
        };

        let screen = GetDC(HWND::default());
        let layout = if screen.0.is_null() {
            None
        } else {
            let layout = measure_layout(screen, &view, win_h, scale, max_width);
            ReleaseDC(HWND::default(), screen);
            layout
        };
        let Some(layout) = layout else {
            self.layout = None;
            let _ = ShowWindow(self.hwnd, SW_HIDE);
            self.update_status(active_mode, true);
            return;
        };

        let win_w = layout.width;
        let win_h = layout.height;
        let (x, y) = if horizontal {
            let notify_left = if notify_ok && rc_notify.left > rc_tray.left + 40 {
                rc_notify.left
            } else {
                rc_tray.right - reserve
            };
            let min_x = rc_tray.left + 4;
            let max_x = (rc_tray.right - win_w - 4).max(min_x);
            let x = (notify_left - win_w - margin).clamp(min_x, max_x);
            let y = rc_tray.top + (tray_h - win_h) / 2;
            (x, y)
        } else {
            let notify_top = if notify_ok && rc_notify.top > rc_tray.top + 40 {
                rc_notify.top
            } else {
                rc_tray.bottom - reserve
            };
            let min_x = rc_tray.left + 2;
            let max_x = (rc_tray.right - win_w - 2).max(min_x);
            let x = (rc_tray.left + (tray_w - win_w) / 2).clamp(min_x, max_x);
            let min_y = rc_tray.top + 4;
            let max_y = (rc_tray.bottom - win_h - 4).max(min_y);
            let y = (notify_top - win_h - margin).clamp(min_y, max_y);
            (x, y)
        };

        let radius = layout.radius;
        let had_layout = self.layout.is_some();
        self.layout = Some(layout);
        let geom = (x, y, win_w, win_h, radius);
        let mut dirty = revision_changed || relayout_flag || !had_layout;
        if self.last_geom != geom {
            let (px, py) = if self.embedded {
                (x - rc_tray.left, y - rc_tray.top)
            } else {
                (x, y)
            };
            let after = if self.embedded { HWND_TOP } else { HWND_TOPMOST };
            let _ = SetWindowPos(
                self.hwnd,
                after,
                px,
                py,
                win_w,
                win_h,
                SWP_NOACTIVATE,
            );
            let rgn = CreateRoundRectRgn(0, 0, win_w + 1, win_h + 1, radius * 2, radius * 2);
            if SetWindowRgn(self.hwnd, rgn, true) == 0 {
                let _ = DeleteObject(rgn);
            }
            self.last_geom = geom;
            dirty = true;
        }

        let hide_for_fullscreen = view.hide_in_fullscreen && is_fullscreen_active(tray, self.hwnd);
        let visible = IsWindowVisible(self.hwnd).as_bool();
        if hide_for_fullscreen {
            if visible {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
            self.update_status(active_mode, true);
            return;
        }
        if !visible {
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            dirty = true;
        }
        if !self.embedded && self.last_topmost.elapsed() >= Duration::from_secs(2) {
            let _ = SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            self.last_topmost = Instant::now();
        }
        if dirty {
            let _ = InvalidateRect(self.hwnd, None, false);
        }
        self.update_status(active_mode, true);
    }

    unsafe fn handle_message(
        &mut self,
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if self.taskbar_created_msg != 0 && msg == self.taskbar_created_msg {
            self.relayout_needed = true;
            return LRESULT(0);
        }
        match msg {
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                self.paint(hwnd);
                LRESULT(0)
            }
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_LBUTTONUP => {
                let cx = (lparam.0 & 0xffff) as i16 as i32;
                let cy = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
                self.on_click(cx, cy);
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                self.show_context_menu();
                LRESULT(0)
            }
            WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE => {
                self.relayout_needed = true;
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    fn on_click(&self, x: i32, y: i32) {
        let mut request = REQUEST_OPEN_DASHBOARD;
        if let Some(layout) = &self.layout {
            for cell in &layout.cells {
                if x >= cell.x && x < cell.x + cell.w && y >= 0 && y < layout.height {
                    let index = MetricKind::ALL
                        .iter()
                        .position(|kind| *kind == cell.kind)
                        .unwrap_or(0);
                    request = REQUEST_METRIC_BASE + index as u8;
                    break;
                }
            }
        }
        self.shared.request.store(request, Ordering::Release);
        unsafe {
            open_dashboard();
        }
    }

    unsafe fn show_context_menu(&self) {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        let _ = AppendMenuW(menu, MF_STRING, 1, w!("Open ByteOn-RS Dashboard"));
        let _ = AppendMenuW(menu, MF_STRING, 2, w!("Taskbar Monitor Settings..."));
        let _ = AppendMenuW(menu, MF_STRING, 3, w!("Floating Strip Settings..."));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, 4, w!("Exit ByteOn-RS"));
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(self.hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
            pt.x,
            pt.y,
            0,
            self.hwnd,
            None,
        );
        let _ = DestroyMenu(menu);
        match cmd.0 {
            1 => {
                self.shared
                    .request
                    .store(REQUEST_OPEN_DASHBOARD, Ordering::Release);
                open_dashboard();
            }
            2 => {
                self.shared
                    .request
                    .store(REQUEST_TASKBAR_SETTINGS, Ordering::Release);
                open_dashboard();
            }
            3 => {
                self.shared
                    .request
                    .store(REQUEST_FLOATING_SETTINGS, Ordering::Release);
                open_dashboard();
            }
            4 => close_dashboard(),
            _ => {}
        }
    }

    unsafe fn paint(&self, hwnd: HWND) {
        let mut ps = windows::Win32::Graphics::Gdi::PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        if hdc.0.is_null() {
            return;
        }
        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);
        let w = rc.right - rc.left;
        let h = rc.bottom - rc.top;
        if w <= 0 || h <= 0 || self.layout.is_none() {
            let _ = EndPaint(hwnd, &ps);
            return;
        }
        let layout = self.layout.as_ref().expect("layout checked above");
        let mem = CreateCompatibleDC(hdc);
        let bmp = CreateCompatibleBitmap(hdc, w, h);
        let old_bmp = SelectObject(mem, bmp);

        let bg = to_colorref(self.view.surface);
        let bg_brush = CreateSolidBrush(bg);
        FillRect(mem, &rect(0, 0, w, h), bg_brush);
        let _ = DeleteObject(bg_brush);

        if self.view.show_graphs {
            let bar_h_max = ((h as f32) * 0.40).round().max(2.0) as i32;
            for cell in &layout.cells {
                if cell.history.is_empty() {
                    continue;
                }
                let bars = BAR_HISTORY_POINTS.min(cell.history.len()) as i32;
                let area_x0 = cell.x + layout.cell_pad.min(cell.w / 3);
                let area_x1 = cell.x + cell.w - layout.cell_pad.min(cell.w / 3);
                let area_w = (area_x1 - area_x0).max(1);
                let step = area_w as f32 / bars as f32;
                let bar_w = (step * 0.62).round().max(1.0) as i32;
                let bar_color = mix_color(self.view.surface, cell.color, 0.30);
                let brush = CreateSolidBrush(to_colorref(bar_color));
                let max_v = if cell.history_max > 0.0 {
                    cell.history_max
                } else {
                    1.0
                };
                let start = cell.history.len() - bars as usize;
                for (i, value) in cell.history[start..].iter().enumerate() {
                    let frac = (value / max_v).clamp(0.0, 1.0);
                    let bh = ((frac * bar_h_max as f32).round() as i32).max(1);
                    let bx = area_x0 + (i as f32 * step).round() as i32;
                    let by = h - layout.bar_bottom_margin - bh;
                    let bar = rect(bx, by, (bx + bar_w).min(area_x1), by + bh);
                    FillRect(mem, &bar, brush);
                }
                let _ = DeleteObject(brush);
            }
        }

        // Rounded hairline border.
        let border_pen = CreatePen(PS_SOLID, 1, to_colorref(self.view.border));
        let old_pen = SelectObject(mem, border_pen);
        let null_brush = GetStockObject(NULL_BRUSH);
        let old_brush = SelectObject(mem, null_brush);
        let _ = SetBkMode(mem, TRANSPARENT);
        let diameter = layout.radius * 2;
        let _ = RoundRect(mem, 0, 0, w, h, diameter, diameter);
        SelectObject(mem, old_brush);
        SelectObject(mem, old_pen);
        let _ = DeleteObject(border_pen);

        let label_font = create_ui_font(layout.font_label_px, 600);
        let value_font = create_ui_font(layout.font_value_px, 600);
        for cell in &layout.cells {
            if self.view.show_labels {
                SelectObject(mem, label_font);
                SetTextColor(mem, to_colorref(cell.color));
                let _ = TextOutW(mem, cell.label_x, cell.label_y, &cell.label);
            }
            SelectObject(mem, value_font);
            SetTextColor(mem, to_colorref(self.view.foreground));
            let _ = TextOutW(mem, cell.value_x, cell.value_y, &cell.value);
        }
        let _ = DeleteObject(label_font);
        let _ = DeleteObject(value_font);

        let _ = BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);

        SelectObject(mem, old_bmp);
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mem);
        let _ = EndPaint(hwnd, &ps);
    }
}

unsafe extern "system" fn taskbar_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = &*(lparam.0 as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
        return LRESULT(1);
    }
    if msg == WM_NCDESTROY {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TaskbarThread;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *ptr;
    state.handle_message(hwnd, msg, wparam, lparam)
}

unsafe fn measure_layout(
    hdc: windows::Win32::Graphics::Gdi::HDC,
    view: &TaskbarView,
    win_h: i32,
    scale: f32,
    max_width_px: i32,
) -> Option<TaskbarLayout> {
    let label_px = (((win_h as f32) * 0.34).round() as i32).max(9);
    let value_px = (((win_h as f32) * 0.39).round() as i32).max(10);
    let label_font = create_ui_font(label_px, 600);
    let value_font = create_ui_font(value_px, 600);
    let outer_pad = (6.0 * scale).round() as i32;
    let cell_pad = (9.0 * scale).round() as i32;
    let gap_lv = (4.0 * scale).round() as i32;
    let gap_cells = (12.0 * scale).round() as i32;
    let radius = (view.radius as f32 * scale).round().clamp(4.0, 14.0) as i32;
    let bar_bottom_margin = (4.0 * scale).round() as i32;

    let mut cells: Vec<CellLayout> = Vec::new();
    let mut cursor_x = outer_pad;
    for module in &view.modules {
        let label: Vec<u16> = if view.show_labels {
            module.label.encode_utf16().collect()
        } else {
            Vec::new()
        };
        let value: Vec<u16> = module.value.encode_utf16().collect();
        let (label_w, label_cy) = if view.show_labels {
            measure_text(hdc, &label, label_font)
        } else {
            (0, 0)
        };
        let (value_w, value_cy) = measure_text(hdc, &value, value_font);
        let content_w = label_w + if view.show_labels { gap_lv } else { 0 } + value_w;
        let cell_w = content_w + cell_pad * 2;
        if !cells.is_empty() && cursor_x + cell_w + gap_cells + outer_pad > max_width_px {
            break;
        }
        let cell_x = cursor_x;
        let label_x = cell_x + cell_pad;
        let value_x = label_x + if view.show_labels { label_w + gap_lv } else { 0 };
        cells.push(CellLayout {
            kind: module.kind,
            x: cell_x,
            w: cell_w,
            label_x,
            value_x,
            label_y: (win_h - label_cy) / 2,
            value_y: (win_h - value_cy) / 2,
            label,
            value,
            color: module.color,
            history: module.history.clone(),
            history_max: module.history_max,
        });
        cursor_x += cell_w + gap_cells;
    }
    let _ = DeleteObject(label_font);
    let _ = DeleteObject(value_font);
    if cells.is_empty() {
        return None;
    }
    let total_w = cursor_x - gap_cells + outer_pad;
    let width = total_w
        .min(max_width_px)
        .max(outer_pad * 2 + (16.0 * scale).round() as i32);
    Some(TaskbarLayout {
        width,
        height: win_h,
        cells,
        font_label_px: label_px,
        font_value_px: value_px,
        radius,
        cell_pad,
        bar_bottom_margin,
    })
}

unsafe fn measure_text(
    hdc: windows::Win32::Graphics::Gdi::HDC,
    text: &[u16],
    font: HFONT,
) -> (i32, i32) {
    if text.is_empty() {
        return (0, 0);
    }
    let old = SelectObject(hdc, font);
    let mut size = SIZE::default();
    let ok = GetTextExtentPoint32W(hdc, text, &mut size).as_bool();
    SelectObject(hdc, old);
    if ok {
        (size.cx, size.cy)
    } else {
        ((text.len() as i32) * 7, 12)
    }
}

unsafe fn create_ui_font(px: i32, weight: u32) -> HFONT {
    CreateFontW(
        -px.max(6),
        0,
        0,
        0,
        weight as i32,
        0,
        0,
        0,
        DEFAULT_CHARSET.0 as u32,
        OUT_DEFAULT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        CLEARTYPE_QUALITY.0 as u32,
        (DEFAULT_PITCH.0 as u32) | (FF_DONTCARE.0 as u32),
        w!("Segoe UI"),
    )
}

unsafe fn open_dashboard() {
    if let Ok(hwnd) = FindWindowW(PCWSTR::null(), DASHBOARD_TITLE) {
        if !hwnd.0.is_null() {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            } else {
                let _ = ShowWindow(hwnd, SW_SHOW);
            }
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

unsafe fn close_dashboard() {
    if let Ok(hwnd) = FindWindowW(PCWSTR::null(), DASHBOARD_TITLE) {
        if !hwnd.0.is_null() {
            let _ = PostMessageW(hwnd, windows::Win32::UI::WindowsAndMessaging::WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}

unsafe fn is_fullscreen_active(tray: HWND, own: HWND) -> bool {
    if let Ok(state) = SHQueryUserNotificationState() {
        if state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_PRESENTATION_MODE {
            return true;
        }
    }
    let foreground = GetForegroundWindow();
    if foreground.0.is_null() || foreground == tray || foreground == own {
        return false;
    }
    let mut class_buf = [0u16; 64];
    let n = GetClassNameW(foreground, &mut class_buf);
    if n > 0 {
        let class = String::from_utf16_lossy(&class_buf[..n as usize]);
        if matches!(
            class.as_str(),
            "WorkerW" | "Progman" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return false;
        }
    }
    let mut fg_rc = RECT::default();
    if GetWindowRect(foreground, &mut fg_rc).is_err() {
        return false;
    }
    let monitor = windows::Win32::Graphics::Gdi::MonitorFromWindow(tray, MONITOR_DEFAULTTONEAREST);
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if !GetMonitorInfoW(monitor, &mut info).as_bool() {
        return false;
    }
    fg_rc.left <= info.rcMonitor.left
        && fg_rc.top <= info.rcMonitor.top
        && fg_rc.right >= info.rcMonitor.right
        && fg_rc.bottom >= info.rcMonitor.bottom
}

fn is_windows_11() -> bool {
    static CACHE: OnceLock<bool> = OnceLock::new();
    *CACHE.get_or_init(|| unsafe {
        let mut buf = [0u16; 64];
        let mut bytes = (buf.len() * std::mem::size_of::<u16>()) as u32;
        let status = RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
            w!("CurrentBuildNumber"),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut c_void),
            Some(&mut bytes),
        );
        if status != ERROR_SUCCESS {
            return false;
        }
        let len = buf.iter().position(|&ch| ch == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..len])
            .trim()
            .parse::<u32>()
            .map(|build| build >= 22000)
            .unwrap_or(false)
    })
}

fn to_colorref(color: Color32) -> COLORREF {
    COLORREF(
        (color.r() as u32) | ((color.g() as u32) << 8) | ((color.b() as u32) << 16),
    )
}

fn mix_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()))
}

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

// Keep HGDIOBJ in scope for SelectObject return values on some windows-rs builds.
#[allow(dead_code)]
fn _assert_hgdio(_: HGDIOBJ) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{AppConfig, TaskbarIntegration};
    use crate::theme::theme_by_id;

    #[test]
    fn view_has_cpu_ram_and_hides_missing_battery() {
        let cfg = AppConfig::default();
        let snap = SystemSnapshot::default();
        let theme = theme_by_id("midnight");
        let view = TaskbarView::from_state(&cfg, &snap, &theme, true);
        assert!(view.enabled);
        assert_eq!(view.integration, TaskbarIntegration::Auto);
        let kinds: Vec<MetricKind> = view.modules.iter().map(|m| m.kind).collect();
        assert!(kinds.contains(&MetricKind::Cpu));
        assert!(kinds.contains(&MetricKind::Ram));
        assert!(!kinds.contains(&MetricKind::Battery));
        let cpu = view.modules.iter().find(|m| m.kind == MetricKind::Cpu).unwrap();
        assert_eq!(cpu.value, "0%");
        assert_eq!(cpu.label, "CPU");
    }

    #[test]
    fn view_shows_battery_when_present_and_marks_disabled_off() {
        let mut cfg = AppConfig::default();
        cfg.enable_cpu = false;
        cfg.strip_modules = vec!["cpu".into(), "battery".into()];
        let mut snap = SystemSnapshot::default();
        snap.battery.present = true;
        snap.battery.percentage = 73.4;
        let theme = theme_by_id("pure_white");
        let view = TaskbarView::from_state(&cfg, &snap, &theme, true);
        let kinds: Vec<MetricKind> = view.modules.iter().map(|m| m.kind).collect();
        assert_eq!(kinds, vec![MetricKind::Cpu, MetricKind::Battery]);
        assert_eq!(view.modules[0].value, "Off");
        assert_eq!(view.modules[1].value, "73%");
    }

    #[test]
    fn view_is_disabled_when_host_disabled() {
        let cfg = AppConfig::default();
        let snap = SystemSnapshot::default();
        let theme = theme_by_id("midnight");
        let view = TaskbarView::from_state(&cfg, &snap, &theme, false);
        assert!(!view.enabled);
    }
}
