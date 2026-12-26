<p align="center">
  <img src="assets/byteon-banner-1200x400.png" alt="ByteOn – System Monitor" width="820">
</p>

<h1 align="center">ByteOn-RS</h1>

<p align="center">
  <strong>ByteOn System Monitor rebuilt in Rust.</strong><br>
  A native Windows dashboard with live hardware telemetry, a power meter, a grouped process manager and a floating monitor strip.<br>
  Zero kernel drivers. Zero .NET. Windows 10 / 11 (x64).
</p>

<p align="center">
  <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20x64-0078D4?style=flat-square&logo=windows11&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2021%20edition-000000?style=flat-square&logo=rust&logoColor=white">
  <img alt="UI" src="https://img.shields.io/badge/UI-egui%20%2B%20wgpu-EA5A1E?style=flat-square">
  <img alt="Kernel drivers" src="https://img.shields.io/badge/Kernel%20drivers-zero-16A34A?style=flat-square">
  <img alt="Tests" src="https://img.shields.io/badge/Tests-32%20passed-22C55E?style=flat-square">
  <img alt="License" src="https://img.shields.io/badge/License-Anti--996%20v1.0-6366F1?style=flat-square">
</p>

---

## What is ByteOn-RS?

ByteOn-RS is a Rust port of [ByteOn](https://github.com/alimul-avro/ByteOn), the C++/Win32 Windows system monitor. It keeps the ByteOn dashboard design, metric colors, theme palettes and feature set, and rebuilds the whole application in Rust with [egui](https://github.com/emilk/egui) / eframe and [windows-rs](https://github.com/microsoft/windows-rs).

- **13 pages:** Overview, CPU, Memory, GPU, Network, Storage, Battery, Processes, Power, Monitor Strip, Themes, Settings and About.
- **All 27 ByteOn themes** (7 light, 7 dark, 8 colorful, 5 special).
- **Grouped task manager:** search, filters, sort, app grouping, priority, pause/resume and End with confirmation.
- **Floating monitor strip:** a borderless, always-on-top telemetry bar with configurable modules and optional click-through.
- **User-mode telemetry only:** Windows APIs, PDH counters and optional `nvml.dll` — no kernel driver and no background service.

> ByteOn-RS is a source project at `v0.1.0`. No installer or prebuilt binary is published yet; build it from source with the steps below.

## Screenshots — from the running app

These are real captures from the running Rust application, saved with `byteon-rs.exe --screenshot` at 1280×820. They were taken on a 4 vCPU Windows VM with 4 GB RAM, a Microsoft Basic Render Driver, no battery and no RAPL/ACPI power meter, so tiles that need those sensors honestly show **N/A** (or are empty on the Battery page). On physical hardware those tiles fill in.

| System overview | Processes — grouped Running Apps |
| :---: | :---: |
| ![ByteOn-RS system overview](docs/screenshots/overview.png) | ![ByteOn-RS grouped process manager](docs/screenshots/processes.png) |
| **Power & telemetry sources** | **Themes — 27 palettes** |
| ![ByteOn-RS power page](docs/screenshots/power.png) | ![ByteOn-RS themes gallery](docs/screenshots/themes.png) |
| **CPU — per-core activity** | **Network — adapters and throughput** |
| ![ByteOn-RS CPU page](docs/screenshots/cpu.png) | ![ByteOn-RS network page](docs/screenshots/network.png) |
| **Monitor strip settings** | **Settings** |
| ![ByteOn-RS monitor strip settings](docs/screenshots/strip.png) | ![ByteOn-RS settings page](docs/screenshots/settings.png) |

More real captures in [`docs/screenshots/`](docs/screenshots/): [Memory](docs/screenshots/memory.png), [GPU](docs/screenshots/gpu.png), [Storage](docs/screenshots/storage.png), [Battery](docs/screenshots/battery.png) and [About](docs/screenshots/about.png).

> The dashboard capture helper runs with `--no-strip`, so the floating monitor strip is not visible in these screenshots. The strip is a separate topmost window; its settings page is shown above.

## Features

### Live telemetry

| Page | What it shows | Windows source |
| --- | --- | --- |
| **CPU** | Total and per-core utilization, live frequency, base frequency, temperature and package power | `GetSystemTimes`, `NtQuerySystemInformation`, `CallNtPowerInformation`, registry model name, PDH `Thermal Zone Information`, Windows Energy Meter (RAPL) |
| **Memory** | Used / available physical memory, commit charge and history | `GlobalMemoryStatusEx`, `GetPerformanceInfo` |
| **GPU** | DXGI hardware adapters, engine utilization, dedicated/shared VRAM, temperature, clocks and board power | DXGI `IDXGIFactory4` + `IDXGIAdapter3`, PDH `GPU Engine(*)`, optional dynamically loaded `nvml.dll` for NVIDIA sensors |
| **Network** | Download/upload throughput, adapter list, link speed, session totals and persisted all-time totals | `GetIfTable2` (IP Helper); totals saved to `network_history.json` |
| **Storage** | Physical disk active time, read/write throughput and fixed volume capacity | PDH `PhysicalDisk` / `LogicalDisk`, `GetLogicalDriveStringsW`, `GetDriveTypeW`, `GetDiskFreeSpaceExW`, `GetVolumeInformationW` |
| **Battery** | Charge, state, health, wear, capacities, voltage, power rate, cycle count and remaining time | SetupAPI battery interface + `IOCTL_BATTERY_QUERY_INFORMATION` / `IOCTL_BATTERY_QUERY_STATUS`; `GetSystemPowerStatus` fallback |
| **Power** | CPU package / core / iGPU / DRAM rails, GPU power, ACPI platform meter, battery discharge, total system power and session energy | PDH `Energy Meter(*)` and `Power Meter(*)`, battery discharge rate, GPU telemetry |
| **Processes** | Running apps with CPU, memory, disk I/O, threads, priority, pause/resume and End | Toolhelp32 snapshot, `GetProcessTimes`, `GetProcessMemoryInfo`, `GetProcessIoCounters`, `QueryFullProcessImageNameW`; `SetPriorityClass`, `NtSuspendProcess` / `NtResumeProcess` via `ntdll` |

Missing sensors are shown as **N/A**. ByteOn-RS never invents a reading when firmware or drivers expose no meter.

### Power metering

Total system power follows the same precedence as ByteOn:

1. **Battery discharge rate** when running on battery power (a full-system measurement).
2. **Windows ACPI platform power meter** when the firmware exposes one.
3. **Sum of measured rails** (CPU package + DRAM + discrete GPU), with the source label stating clearly when the GPU sensor is missing.

### Process manager (Running Apps)

- **Grouped** view groups child processes under their top-level window owner (for example `chrome.exe (12)`), or switch to a **Flat** process list.
- **Search** by app name, process name, path or PID (`Ctrl+F` jumps to the search box).
- **Filters:** All, Active (CPU > 0.1%), > 100 MB.
- **Sort** by CPU, Memory, Disk I/O, Name or PID; click again to flip direction.
- **Manage** the selected group: change priority, Pause, Resume, or End All. Actions on a group target its root process; **End All** ends every PID shown in that group.
- **Confirmation dialog** before any process is ended. Protected Windows processes (PID 0, PID 4, system-owned processes) and ByteOn-RS itself cannot be ended, and failures are reported in the UI.

### Monitor strip

- Separate borderless, always-on-top window. It starts above the taskbar at the bottom-right and can be dragged anywhere.
- Modules: CPU, RAM, GPU, Network, Battery, Storage and Power. Toggle each module and module labels on the **Monitor Strip** page.
- Optional **click-through** mode lets mouse input pass to apps below the strip (turn it off to drag the strip).
- Click the strip to bring the dashboard to the front.
- **Not embedded inside the Windows taskbar.** The strip is a separate topmost window, not a `Shell_TrayWnd` toolbar. See [Not ported](#not-ported-from-byteon).

### Themes

All 27 ByteOn palettes are included and recolor the whole interface, charts, status colors and the monitor strip. Hover a card on the **Themes** page for a live preview.

| Category | Themes |
| --- | --- |
| **Light (7)** | Pure White (`pure_white`), Soft Light (`soft_light`), Minimal Gray (`minimal_gray`), Arctic Blue (`arctic_blue`), Clean Silver (`clean_silver`), Frost (`frost`), Cloud (`cloud`) |
| **Dark (7)** | Midnight (`midnight`, default), Deep Graphite (`deep_graphite`), AMOLED Black (`amoled_black`), Dark Slate (`dark_slate`), Carbon (`carbon`), Obsidian (`obsidian`), Night Blue (`night_blue`) |
| **Colorful (8)** | Ocean Blue (`ocean_blue`), Cyber Cyan (`cyber_cyan`), Purple Haze (`purple_haze`), Emerald (`emerald`), Sunset (`sunset`), Neon (`neon`), Aurora (`aurora`), Retro Terminal (`retro_terminal`) |
| **Special (5)** | Windows 11 Inspired (`win11_inspired`), Minimal Monochrome (`minimal_monochrome`), Professional (`professional`), High Contrast (`high_contrast`), Battery Saver (`battery_saver`) |

### Settings and alerts

- **Sampling interval:** 250 ms, 500 ms, 1 s, 2 s, 5 s or 10 s.
- **Low-End / Eco Mode:** enforces a 2 s minimum sampling interval.
- **Monitored modules:** toggle CPU, memory, GPU, network, storage, battery, power and process collection individually.
- **Resource alerts:** sustained CPU, memory, temperature and low-battery thresholds, with configurable sustain time. Alerts appear as an in-app banner on Overview (no tray notifications).
- **Start with Windows:** optional per-user autostart via the `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` registry value `ByteOn-RS`.
- Draft / Apply / Discard workflow for settings; a toast confirms saves.

## Ported vs. not ported

| Area | Status in ByteOn-RS |
| --- | --- |
| Overview dashboard, 7 hardware pages, Power, Themes, Settings, About | Ported |
| Grouped Running Apps manager (search, filters, sort, priority, pause/resume, End confirmation) | Ported |
| Current ByteOn version's **Startup Apps** and **Windows Services** tabs | Not ported — ByteOn-RS manages running processes only |
| Floating monitor strip | Ported as a separate borderless topmost window (not embedded in the Windows taskbar) |
| ByteOn's 27 themes, metric colors and card language | Ported |
| In-app sustained alert banner | Ported |
| Tray icon, balloon notifications, background daemon | Not ported |
| Vendor GPU tools (overclocking, fan curves, RGB) and kernel-driver sensor chips | Not ported — user-mode telemetry only |
| Persisted network totals and portable data folder | Ported |
| JSON snapshot, page/theme launch flags and screenshot helper | Added for the Rust port |

## Requirements and build

**OS:** Windows 10 or Windows 11 (x64).

**Toolchain:** [Rust](https://rustup.rs) (stable, 2021 edition). The default Windows host toolchain is `stable-x86_64-pc-windows-msvc`.

- **MSVC toolchain (recommended):** install Visual Studio Build Tools with the **Desktop development with C++** workload, then:
  ```powershell
  git clone https://github.com/alimul-avro/ByteOn-RS.git
  cd ByteOn-RS
  cargo build --release
  .\target\release\byteon-rs.exe
  ```
- **GNU toolchain (no Visual Studio needed):** install [WinLibs MinGW-w64 (UCRT)](https://winlibs.com/) and make sure `gcc.exe` and `dlltool.exe` are on `PATH`, then:
  ```powershell
  rustup toolchain install stable-x86_64-pc-windows-gnu
  $env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
  cargo build --release
  ```
  ByteOn-RS was built and tested with `stable-x86_64-pc-windows-gnu` and WinLibs UCRT MinGW-w64.

**Run the tests or a debug build:**

```powershell
cargo test
cargo run -- --no-strip
```

**Renderer:** the app starts with eframe's **wgpu** renderer (DirectX 12, with a software fallback adapter for VMs and remote desktops). If wgpu cannot create an adapter, it retries automatically with the **OpenGL (glow)** renderer. For wgpu on Windows, the project enables wgpu's `dx12` backend directly, because eframe 0.31 does not enable it on its own.

## Usage

Just run `byteon-rs.exe`. Settings and data are stored automatically.

### Command line

```text
ByteOn-RS.exe [OPTIONS]

  --snapshot               Print one JSON telemetry snapshot and exit
  --page <name>            Open on a page (see below)
  --theme <id>             Start with a built-in theme id and remember it
  --screenshot <file.png>  Save a PNG screenshot of the dashboard and exit
                           (the monitor strip is hidden in this mode)
  --no-strip               Do not open the floating monitor strip
  -h, --help               Show help
  -V, --version            Show the version
```

- **Pages for `--page`:** `overview`, `cpu`, `memory`, `gpu`, `network`, `storage`, `battery`, `processes`, `power`, `strip`, `themes`, `settings`, `about`.
- **Theme ids for `--theme`:** any id from the [themes table](#themes), for example `midnight`, `amoled_black`, `pure_white`, `neon` or `high_contrast`.
- **`--screenshot`** waits for several telemetry samples so charts have live data, saves a 1280×820 PNG to the given path, then exits. The path must end in `.png`. The monitor strip is hidden for dashboard captures.

Examples:

```powershell
.\byteon-rs.exe --page processes
.\byteon-rs.exe --page power --theme cyber_cyan
.\byteon-rs.exe --snapshot > snapshot.json
.\byteon-rs.exe --screenshot docs/screenshots/overview.png --page overview
```

### Data folder and portable mode

| Mode | Location |
| --- | --- |
| Default | `%APPDATA%\ByteOn-RS\` (`config.json`, `network_history.json`) |
| Portable | `.\data\` next to `byteon-rs.exe` (or in the current directory) when a file named `portable.flag` exists there |

`network_history.json` keeps all-time download/upload totals across runs. Delete it to reset those totals.

## Project structure

```text
src/
  main.rs            CLI entry point, --snapshot runner, renderer launch
  app/
    mod.rs           eframe app, sidebar, page routing, toast, strip viewport, dialogs
    widgets.rs       theme application, cards, charts, stat tiles, buttons, toggles
    pages_overview.rs    Overview dashboard and monitor strip page/view
    pages_hardware.rs    CPU, Memory, GPU, Network, Storage, Battery, Power pages
    pages_processes.rs   Running Apps task manager
    pages_config.rs      Themes, Settings, About pages
  monitor/
    mod.rs           collector thread, sampling loop, alert thresholds
    cpu.rs memory.rs gpu.rs network.rs storage.rs battery.rs power.rs processes.rs
    pdh.rs           PDH query helper
  model.rs           snapshot, telemetry and history data types
  config.rs          AppConfig, data folder, JSON load/save
  autostart.rs       HKCU Run registry toggle
  theme.rs           27 built-in palettes and metric colors
  format.rs          byte/speed/frequency/duration formatters
assets/              icons, banner, logo and SVG branding from ByteOn
docs/screenshots/    real screenshots captured from this app
```

## Not ported from ByteOn

ByteOn-RS intentionally keeps a smaller surface than the original ByteOn:

- **No Windows taskbar embedding.** The monitor strip is a separate borderless, always-on-top window; ByteOn-RS does not inject a toolbar into `Shell_TrayWnd`.
- **No Startup Apps or Windows Services tabs.** Only running processes are managed.
- **No tray icon or background daemon.** Closing the window exits the app.
- **No kernel-level sensors or vendor tools.** Fan control, motherboard Super I/O chips, overclocking and RGB are out of scope.

## Verified scope

- `cargo test`: **32 unit tests pass** (format, config, themes, CPU utilization math, power precedence, process grouping/sorting/search, alert sustain logic, PDH-related parsing helpers).
- All 13 pages were rendered and visually checked through `--screenshot` on a Windows VM; the screenshots in `docs/screenshots/` come from those runs.
- This VM exposes no battery, no RAPL/ACPI power meter, no CPU/GPU temperature sensors and a Microsoft Basic Render Driver. Battery, temperature, GPU NVML and power-meter paths are therefore shown as **N/A** in the screenshots; they compile and are covered by unit tests where the logic is pure, but they were not exercised against physical sensors here.
- End/Pause/Priority actions, drag-to-move for the strip and Windows sign-in autostart change system state and were not executed on the test VM. Their code paths are built and unit-tested where pure, but interactive use on a real desktop is the remaining check.

## License and credits

ByteOn-RS is an independent Rust port of [ByteOn – System Monitor](https://github.com/alimul-avro/ByteOn) (C++/Win32) by alimul-avro. The floating strip and the original project are inspired by [TrafficMonitor](https://github.com/zhongyang219/TrafficMonitor) (Copyright © 2019 zhongyang219).

ByteOn and ByteOn-RS are distributed under the **Anti-996 License v1.0**. The upstream TrafficMonitor notice is preserved in [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Rust dependencies use permissive licenses (MIT / Apache-2.0); see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for details.
