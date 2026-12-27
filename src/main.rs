#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod autostart;
mod config;
mod diskscan;
mod format;
mod model;
mod monitor;
mod taskbar;
mod theme;

use app::{AppOptions, Page};
use config::AppConfig;
use monitor::{AlertThresholds, Monitor, MonitoringSettings};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const VERSION: &str = env!("CARGO_PKG_VERSION");

struct Cli {
    help: bool,
    version: bool,
    snapshot: bool,
    page: Option<Page>,
    theme: Option<String>,
    screenshot: Option<PathBuf>,
    no_strip: bool,
}

fn print_help() {
    println!(
        "ByteOn-RS {VERSION} — native Rust system monitor for Windows

USAGE:
    ByteOn-RS [OPTIONS]

OPTIONS:
    --snapshot               Print one JSON telemetry snapshot and exit
    --page <name>            Open on a page: overview, cpu, memory, gpu, network,
                             storage, analyzer, battery, processes, power,
                             taskbar, strip, themes, settings, about
    --theme <id>             Start with a built-in theme id (for example midnight
                             or amoled_black) and remember it
    --screenshot <file.png>  Save a PNG screenshot of the dashboard and exit
                             (the floating strip is hidden in this mode)
    --no-strip               Do not open the taskbar monitor or floating strip
    -h, --help               Show this help
    -V, --version            Show the version

DATA:
    %APPDATA%\\ByteOn-RS      Settings, network history and runtime data
    .\\data                  Used instead when portable.flag sits next to the exe
"
    );
}

fn take_value(args: &[String], i: &mut usize, flag: &str) -> Result<String, String> {
    if let Some(rest) = args[*i].strip_prefix(&format!("{flag}=")) {
        if rest.is_empty() {
            return Err(format!("{flag} needs a value"));
        }
        return Ok(rest.to_string());
    }
    *i += 1;
    args.get(*i)
        .cloned()
        .ok_or_else(|| format!("{flag} needs a value"))
}

fn parse_args() -> Result<Cli, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cli = Cli {
        help: false,
        version: false,
        snapshot: false,
        page: None,
        theme: None,
        screenshot: None,
        no_strip: false,
    };
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "-h" | "--help" => cli.help = true,
            "-V" | "--version" => cli.version = true,
            "--snapshot" => cli.snapshot = true,
            "--no-strip" => cli.no_strip = true,
            "--page" => {
                let value = take_value(&args, &mut i, "--page")?;
                let page = Page::from_cli(&value).ok_or_else(|| {
                    format!(
                        "unknown page '{value}'. Use one of: overview, cpu, memory, gpu, network, storage, analyzer, battery, processes, power, taskbar, strip, themes, settings, about"
                    )
                })?;
                cli.page = Some(page);
            }
            "--theme" => {
                let value = take_value(&args, &mut i, "--theme")?;
                if !theme::builtin_themes().iter().any(|t| t.id == value) {
                    return Err(format!(
                        "unknown theme '{value}'. Run with --page themes to browse the 27 built-in themes"
                    ));
                }
                cli.theme = Some(value);
            }
            "--screenshot" => {
                let value = take_value(&args, &mut i, "--screenshot")?;
                cli.screenshot = Some(png_path("--screenshot", &value)?);
            }
            other if other.starts_with("--page=") => {
                let value = other.trim_start_matches("--page=").to_string();
                let page = Page::from_cli(&value)
                    .ok_or_else(|| format!("unknown page '{value}'"))?;
                cli.page = Some(page);
            }
            other if other.starts_with("--theme=") => {
                let value = other.trim_start_matches("--theme=").to_string();
                if !theme::builtin_themes().iter().any(|t| t.id == value) {
                    return Err(format!("unknown theme '{value}'"));
                }
                cli.theme = Some(value);
            }
            other if other.starts_with("--screenshot=") => {
                let value = other.trim_start_matches("--screenshot=").to_string();
                cli.screenshot = Some(png_path("--screenshot", &value)?);
            }
            other => return Err(format!("unknown option '{other}'. Use --help for usage")),
        }
        i += 1;
    }
    Ok(cli)
}

fn png_path(flag: &str, value: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(value);
    let is_png = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("png"))
        .unwrap_or(false);
    if !is_png {
        return Err(format!("{flag} needs a path that ends with .png"));
    }
    Ok(path)
}

fn run_snapshot() -> Result<(), String> {
    let data_dir = config::data_dir();
    let cfg = AppConfig::load(&data_dir.join("config.json"));
    let monitor = Monitor::start(
        MonitoringSettings::from_config(&cfg),
        AlertThresholds::from_config(&cfg),
        &data_dir,
    );
    let deadline = Instant::now() + Duration::from_secs(12);
    loop {
        let snap = monitor.snapshot();
        let processes_ready = !cfg.enable_processes
            || !snap.processes.processes.is_empty()
            || monitor.sequence() >= 3;
        if monitor.sequence() >= 2 && processes_ready {
            let json = serde_json::to_string_pretty(&snap)
                .map_err(|e| format!("serialize snapshot: {e}"))?;
            println!("{json}");
            break;
        }
        if Instant::now() >= deadline {
            return Err("timed out while waiting for the first telemetry samples".to_string());
        }
        std::thread::sleep(Duration::from_millis(60));
    }
    // Dropping the monitor stops the collector and flushes network history.
    drop(monitor);
    Ok(())
}

fn main() {
    let cli = match parse_args() {
        Ok(cli) => cli,
        Err(message) => {
            eprintln!("error: {message}");
            std::process::exit(2);
        }
    };
    if cli.help {
        print_help();
        return;
    }
    if cli.version {
        println!("ByteOn-RS {VERSION}");
        return;
    }
    if cli.snapshot {
        if let Err(err) = run_snapshot() {
            eprintln!("error: {err}");
            std::process::exit(1);
        }
        return;
    }

    // Screenshot mode: remove any stale file, make sure the folder exists, and
    // keep a watchdog so an unattended capture can never hang forever.
    let screenshot_mode = cli.screenshot.is_some();
    if screenshot_mode {
        if let Some(path) = &cli.screenshot {
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(parent);
                }
            }
            let _ = std::fs::remove_file(path);
        }
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(40));
            eprintln!("screenshot helper timed out after 40 seconds");
            std::process::exit(2);
        });
    }

    let opts = AppOptions {
        initial_page: cli.page.unwrap_or(Page::Overview),
        screenshot_path: cli.screenshot,
        theme_override: cli.theme,
        no_strip: cli.no_strip,
    };
    if let Err(err) = app::run_gui(opts) {
        eprintln!("ByteOn-RS could not start the window: {err}");
        std::process::exit(1);
    }
}
