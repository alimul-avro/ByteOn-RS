#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Small per-user installer and uninstaller for ByteOn-RS.
//!
//! The application files are embedded as a zip payload at build time.
//! Interactive use shows message boxes; `/SILENT` (or `/S`) installs or
//! removes without UI. Extra flags used by the packaging tests:
//! `--dir <path>`, `--no-shortcuts`, `--no-registry`, `--no-launch`.

use std::ffi::c_void;
use std::fs::{self, File};
use std::io::Cursor;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::{BOOL, ERROR_SUCCESS, HWND};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW, RegGetValueW, RegOpenKeyExW,
    RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, KEY_WRITE, REG_DWORD,
    REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_SZ,
};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK,
    MB_YESNO, MESSAGEBOX_RESULT, MESSAGEBOX_STYLE,
};

const PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.zip"));
const VERSION: &str = include_str!(concat!(env!("OUT_DIR"), "/version.txt"));
const APP_NAME: &str = "ByteOn-RS";
const DISPLAY_NAME: &str = "ByteOn-RS System Monitor";
const EXE_NAME: &str = "byteon-rs.exe";
const SETUP_NAME: &str = "byteon-rs-setup.exe";
const SHORTCUT_NAME: &str = "ByteOn-RS.lnk";
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "ByteOn-RS";
const UNINSTALL_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ByteOn-RS";
const INSTALLED_FILES: [&str; 4] = [
    "byteon-rs.exe",
    "README.md",
    "LICENSE",
    "THIRD_PARTY_NOTICES.md",
];

struct Options {
    silent: bool,
    uninstall: bool,
    dir: Option<PathBuf>,
    no_shortcuts: bool,
    no_registry: bool,
    no_launch: bool,
}

impl Options {
    fn parse(args: &[String]) -> Self {
        let mut opts = Options {
            silent: false,
            uninstall: false,
            dir: None,
            no_shortcuts: false,
            no_registry: false,
            no_launch: false,
        };
        let mut i = 0;
        while i < args.len() {
            let a = args[i].as_str();
            if eq_any(a, &["/SILENT", "/S", "/VERYSILENT", "--silent"]) {
                opts.silent = true;
            } else if eq_any(a, &["--uninstall", "/UNINSTALL"]) {
                opts.uninstall = true;
            } else if a.eq_ignore_ascii_case("--no-shortcuts") {
                opts.no_shortcuts = true;
            } else if a.eq_ignore_ascii_case("--no-registry") {
                opts.no_registry = true;
            } else if a.eq_ignore_ascii_case("--no-launch") {
                opts.no_launch = true;
            } else if let Some(value) = inline_value(a, &["--dir", "/DIR"]) {
                opts.dir = Some(PathBuf::from(value));
            } else if eq_any(a, &["--dir", "/DIR"]) && i + 1 < args.len() {
                i += 1;
                opts.dir = Some(PathBuf::from(&args[i]));
            }
            i += 1;
        }
        opts
    }
}

fn eq_any(value: &str, names: &[&str]) -> bool {
    names.iter().any(|name| value.eq_ignore_ascii_case(name))
}

fn inline_value(value: &str, names: &[&str]) -> Option<String> {
    for name in names {
        if value.len() > name.len()
            && value.is_char_boundary(name.len())
            && value[..name.len()].eq_ignore_ascii_case(name)
            && value.as_bytes()[name.len()] == b'='
        {
            return Some(value[name.len() + 1..].to_string());
        }
    }
    None
}

fn main() {
    let opts = Options::parse(&std::env::args().skip(1).collect::<Vec<_>>());
    let result = if opts.uninstall {
        uninstall(&opts)
    } else {
        install(&opts)
    };
    if let Err(err) = result {
        eprintln!("{APP_NAME} setup error: {err}");
        if !opts.silent {
            message(&format!("{APP_NAME} setup failed.\n\n{err}"), MB_OK | MB_ICONERROR);
        }
        std::process::exit(1);
    }
}

fn install(opts: &Options) -> Result<(), String> {
    let install_dir = normalize_dir(
        &opts
            .dir
            .clone()
            .unwrap_or_else(default_install_dir),
    );

    let start_with_windows = if !opts.silent && !opts.no_registry {
        message(
            "Start ByteOn-RS automatically when you sign in?",
            MB_YESNO | MB_ICONQUESTION,
        ) == IDYES
    } else {
        false
    };

    fs::create_dir_all(&install_dir)
        .map_err(|e| format!("create {}: {e}", install_dir.display()))?;

    stop_running_app();
    let files = extract_payload(&install_dir)?;
    let total_kb = (files.iter().map(|(_, size)| *size).sum::<u64>() / 1024).min(u32::MAX as u64) as u32;

    let self_exe = std::env::current_exe().map_err(|e| format!("locate installer: {e}"))?;
    let setup_dest = install_dir.join(SETUP_NAME);
    if !same_path(&self_exe, &setup_dest) {
        fs::copy(&self_exe, &setup_dest)
            .map_err(|e| format!("copy installer to {}: {e}", setup_dest.display()))?;
    }

    if !opts.no_registry {
        let install_str = install_dir.display().to_string();
        let exe_str = install_dir.join(EXE_NAME).display().to_string();
        let setup_str = setup_dest.display().to_string();
        let entries = [
            ("DisplayName", DISPLAY_NAME.to_string()),
            ("DisplayVersion", VERSION.to_string()),
            ("Publisher", "alimul-avro".to_string()),
            ("InstallLocation", install_str),
            ("DisplayIcon", format!("{exe_str},0")),
            ("UninstallString", format!("\"{setup_str}\" --uninstall")),
            (
                "QuietUninstallString",
                format!("\"{setup_str}\" --uninstall /SILENT"),
            ),
        ];
        write_reg_strings(UNINSTALL_SUBKEY, &entries)?;
        write_reg_dwords(
            UNINSTALL_SUBKEY,
            &[("NoModify", 1), ("NoRepair", 1), ("EstimatedSize", total_kb)],
        )?;
        if start_with_windows {
            write_run_value(&format!("\"{exe_str}\""))?;
        }
    }

    if !opts.no_shortcuts {
        let shortcut = start_menu_shortcut();
        if let Some(parent) = shortcut.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        create_shortcut(
            &shortcut,
            &install_dir.join(EXE_NAME),
            &install_dir,
            "ByteOn-RS System Monitor",
        )?;
    }

    if !opts.silent {
        if !opts.no_launch {
            Command::new(install_dir.join(EXE_NAME))
                .current_dir(&install_dir)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("start {EXE_NAME}: {e}"))?;
        }
        message(
            &format!(
                "{DISPLAY_NAME} {VERSION} is installed.\n\n{}",
                install_dir.display()
            ),
            MB_OK | MB_ICONINFORMATION,
        );
    }
    Ok(())
}

fn uninstall(opts: &Options) -> Result<(), String> {
    if !opts.silent {
        let answer = message(
            &format!(
                "Remove {DISPLAY_NAME} from this computer?\n\nYour settings in %APPDATA%\\ByteOn-RS are kept."
            ),
            MB_YESNO | MB_ICONQUESTION,
        );
        if answer != IDYES {
            return Ok(());
        }
    }

    let install_dir = normalize_dir(
        &opts
            .dir
            .clone()
            .or_else(read_install_location)
            .unwrap_or_else(default_install_dir),
    );
    stop_running_app();

    if !opts.no_shortcuts {
        let shortcut = start_menu_shortcut();
        if shortcut.exists() {
            let _ = fs::remove_file(&shortcut);
        }
    }
    if !opts.no_registry {
        delete_run_value();
        delete_uninstall_key();
    }

    let self_exe = std::env::current_exe().map_err(|e| format!("locate uninstaller: {e}"))?;
    let self_in_dir = is_inside(&self_exe, &install_dir);
    let mut errors = Vec::new();
    for name in INSTALLED_FILES.iter().copied().chain(std::iter::once(SETUP_NAME)) {
        let path = install_dir.join(name);
        if !path.exists() || same_path(&self_exe, &path) {
            continue;
        }
        if let Err(e) = fs::remove_file(&path) {
            errors.push(format!("remove {}: {e}", path.display()));
        }
    }
    if !self_in_dir {
        let _ = fs::remove_dir(&install_dir);
    }
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    if self_in_dir {
        schedule_self_delete(&self_exe, &install_dir);
    }
    if !opts.silent {
        message(&format!("{DISPLAY_NAME} was removed."), MB_OK | MB_ICONINFORMATION);
    }
    Ok(())
}

fn extract_payload(dir: &Path) -> Result<Vec<(PathBuf, u64)>, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(PAYLOAD))
        .map_err(|e| format!("read installer payload: {e}"))?;
    let mut extracted = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("read payload entry {i}: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let name = entry
            .enclosed_name()
            .ok_or_else(|| format!("unsafe payload path {}", entry.name()))?
            .to_path_buf();
        let dest = dir.join(&name);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        let mut file = File::create(&dest)
            .map_err(|e| format!("create {}: {e}", dest.display()))?;
        let size = std::io::copy(&mut entry, &mut file)
            .map_err(|e| format!("extract {}: {e}", dest.display()))?;
        extracted.push((dest, size));
    }
    Ok(extracted)
}

fn stop_running_app() {
    let _ = Command::new("taskkill")
        .args(["/IM", EXE_NAME, "/F"])
        .creation_flags(CREATE_NO_WINDOW.0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn schedule_self_delete(setup: &Path, dir: &Path) {
    let script = format!(
        "/C ping 127.0.0.1 -n 3 >nul & del /f /q \"{}\" 2>nul & rmdir \"{}\" 2>nul",
        setup.display(),
        dir.display()
    );
    let _ = Command::new("cmd.exe")
        .raw_arg(script)
        .creation_flags(CREATE_NO_WINDOW.0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn normalize_dir(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    let trimmed = text.trim_end_matches(['\\', '/']);
    if trimmed.is_empty() || trimmed.ends_with(':') {
        path.to_path_buf()
    } else {
        PathBuf::from(trimmed)
    }
}

fn same_path(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

fn is_inside(path: &Path, dir: &Path) -> bool {
    match (fs::canonicalize(path), fs::canonicalize(dir)) {
        (Ok(p), Ok(d)) => p.starts_with(&d),
        _ => false,
    }
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn home_dir() -> PathBuf {
    env_path("USERPROFILE").unwrap_or_else(|| PathBuf::from("."))
}

fn default_install_dir() -> PathBuf {
    env_path("LOCALAPPDATA")
        .unwrap_or_else(|| home_dir().join("AppData\\Local"))
        .join("Programs")
        .join(APP_NAME)
}

fn start_menu_shortcut() -> PathBuf {
    env_path("APPDATA")
        .unwrap_or_else(|| home_dir().join("AppData\\Roaming"))
        .join("Microsoft\\Windows\\Start Menu\\Programs")
        .join(SHORTCUT_NAME)
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_bytes(value: &str) -> Vec<u8> {
    value
        .encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(|unit| unit.to_le_bytes())
        .collect()
}

fn message(text: &str, style: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let text_w = wide(text);
    let caption_w = wide("ByteOn-RS Setup");
    unsafe {
        MessageBoxW(
            HWND::default(),
            PCWSTR(text_w.as_ptr()),
            PCWSTR(caption_w.as_ptr()),
            style,
        )
    }
}

fn create_shortcut(lnk: &Path, target: &Path, work_dir: &Path, description: &str) -> Result<(), String> {
    unsafe {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if init.is_err() {
            return Err(format!("initialize COM failed ({init:?})"));
        }
        let result = (|| {
            let link: IShellLinkW = CoCreateInstance(
                &ShellLink,
                None::<&windows::core::IUnknown>,
                CLSCTX_INPROC_SERVER,
            )
            .map_err(|e| format!("create ShellLink: {e}"))?;
            let target_w = wide(&target.display().to_string());
            let work_w = wide(&work_dir.display().to_string());
            let desc_w = wide(description);
            let icon_w = wide(&target.display().to_string());
            let lnk_w = wide(&lnk.display().to_string());
            link.SetPath(PCWSTR(target_w.as_ptr()))
                .map_err(|e| format!("shortcut target: {e}"))?;
            link.SetWorkingDirectory(PCWSTR(work_w.as_ptr()))
                .map_err(|e| format!("shortcut folder: {e}"))?;
            link.SetDescription(PCWSTR(desc_w.as_ptr()))
                .map_err(|e| format!("shortcut description: {e}"))?;
            link.SetIconLocation(PCWSTR(icon_w.as_ptr()), 0)
                .map_err(|e| format!("shortcut icon: {e}"))?;
            let file: IPersistFile = link.cast().map_err(|e| format!("shortcut interface: {e}"))?;
            file.Save(PCWSTR(lnk_w.as_ptr()), BOOL(1))
                .map_err(|e| format!("save shortcut: {e}"))?;
            Ok(())
        })();
        CoUninitialize();
        result
    }
}

fn open_reg_key(subkey: &str) -> Result<HKEY, String> {
    unsafe {
        let sub = wide(subkey);
        let mut key = HKEY::default();
        let status = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(sub.as_ptr()),
            0,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut key,
            None,
        );
        if status != ERROR_SUCCESS {
            Err(format!("open registry key {subkey} failed ({})", status.0))
        } else {
            Ok(key)
        }
    }
}

fn write_reg_strings(subkey: &str, values: &[(&str, String)]) -> Result<(), String> {
    unsafe {
        let key = open_reg_key(subkey)?;
        let mut error = None;
        for (name, value) in values {
            let name_w = wide(name);
            let data = wide_bytes(value);
            let status = RegSetValueExW(key, PCWSTR(name_w.as_ptr()), 0, REG_SZ, Some(&data));
            if status != ERROR_SUCCESS && error.is_none() {
                error = Some(format!("write registry value {name} failed ({})", status.0));
            }
        }
        let _ = RegCloseKey(key);
        match error {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
}

fn write_reg_dwords(subkey: &str, values: &[(&str, u32)]) -> Result<(), String> {
    unsafe {
        let key = open_reg_key(subkey)?;
        let mut error = None;
        for (name, value) in values {
            let name_w = wide(name);
            let data = value.to_le_bytes();
            let status = RegSetValueExW(key, PCWSTR(name_w.as_ptr()), 0, REG_DWORD, Some(&data));
            if status != ERROR_SUCCESS && error.is_none() {
                error = Some(format!("write registry value {name} failed ({})", status.0));
            }
        }
        let _ = RegCloseKey(key);
        match error {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
}

fn write_run_value(command: &str) -> Result<(), String> {
    unsafe {
        let key = open_reg_key(RUN_KEY)?;
        let name_w = wide(RUN_VALUE);
        let data = wide_bytes(command);
        let status = RegSetValueExW(key, PCWSTR(name_w.as_ptr()), 0, REG_SZ, Some(&data));
        let _ = RegCloseKey(key);
        if status != ERROR_SUCCESS {
            Err(format!("write Run registry value failed ({})", status.0))
        } else {
            Ok(())
        }
    }
}

fn read_install_location() -> Option<PathBuf> {
    unsafe {
        let sub = wide(UNINSTALL_SUBKEY);
        let name = wide("InstallLocation");
        let mut buf = [0u16; 1024];
        let mut size = (buf.len() * 2) as u32;
        let status = RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(sub.as_ptr()),
            PCWSTR(name.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut c_void),
            Some(&mut size),
        );
        if status != ERROR_SUCCESS || size < 2 {
            return None;
        }
        let len = (size as usize / 2).saturating_sub(1);
        let text = String::from_utf16_lossy(&buf[..len]);
        if text.trim().is_empty() {
            None
        } else {
            Some(PathBuf::from(text))
        }
    }
}

fn delete_run_value() {
    unsafe {
        let sub = wide(RUN_KEY);
        let mut key = HKEY::default();
        let status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(sub.as_ptr()),
            0,
            KEY_SET_VALUE,
            &mut key,
        );
        if status == ERROR_SUCCESS {
            let name = wide(RUN_VALUE);
            let _ = RegDeleteValueW(key, PCWSTR(name.as_ptr()));
            let _ = RegCloseKey(key);
        }
    }
}

fn delete_uninstall_key() {
    unsafe {
        let sub = wide(UNINSTALL_SUBKEY);
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(sub.as_ptr()));
    }
}
