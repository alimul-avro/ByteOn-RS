<!-- header:start (made from .github/website/card.json, so edit it there) -->
<p align="center"><a href="https://alimul-avro.github.io/projects/byteon-rs/"><img src=".github/website/banner.png" width="100%" alt="ByteOn-RS: ByteOn, rebuilt from the ground up in Rust."></a></p>

<h1 align="center"><img src="assets/byteon-icon-128.png" height="44" align="top" alt=""> ByteOn-RS</h1>

<p align="center"><strong>ByteOn, rebuilt from the ground up in Rust.</strong><br>The ByteOn system monitor rebuilt in Rust, with a power meter, a process manager and a floating strip.</p>

<p align="center">
  <a href="https://github.com/alimul-avro/ByteOn-RS/releases/latest"><img src="https://img.shields.io/github/v/release/alimul-avro/ByteOn-RS?style=flat-square&label=version&color=b4501f" alt="Latest version"></a>
  <img src="https://img.shields.io/badge/Windows-191420?style=flat-square" alt="Windows">
  <img src="https://img.shields.io/badge/Rust-191420?style=flat-square" alt="Rust">
  <img src="https://img.shields.io/badge/egui-191420?style=flat-square" alt="egui">
  <img src="https://img.shields.io/badge/wgpu-191420?style=flat-square" alt="wgpu">
</p>

<p align="center">
  <a href="https://alimul-avro.github.io/projects/byteon-rs/"><img src="https://img.shields.io/badge/Take%20the%20tour-b4501f?style=for-the-badge" alt="Take the tour"></a>
  <a href="https://github.com/alimul-avro/ByteOn-RS/releases/latest"><img src="https://img.shields.io/badge/Download%20for%20Windows-191420?style=for-the-badge&logo=windows11&logoColor=white" alt="Download for Windows"></a>
</p>

<p align="center"><sub><b>15</b> pages &nbsp;·&nbsp; <b>27</b> themes &nbsp;·&nbsp; <b>0</b> kernel drivers &nbsp;·&nbsp; <b>1.0 s</b> refresh</sub></p>
<!-- header:end -->

<!-- tour:start (made from .github/website/tour.json and the release notes, so edit it there) -->
## Meet ByteOn-RS

ByteOn-RS keeps the design, colours and themes of ByteOn on a new Rust engine.

<table>
<tr>
<td width="33%" valign="top"><strong>Everything live</strong><br />15 pages of readings, down to each core.</td>
<td width="33%" valign="top"><strong>On your taskbar</strong><br />A native taskbar monitor and a click-through floating strip.</td>
<td width="33%" valign="top"><strong>See the watts</strong><br />CPU, GPU and system power.</td>
</tr>
<tr>
<td width="33%" valign="top"><strong>Find what fills your drive</strong><br />A disk analyser with progress and a Stop button.</td>
<td width="33%" valign="top"><strong>Familiar look</strong><br />The design, colours and themes of ByteOn.</td>
<td width="33%" valign="top"><strong>Light and safe</strong><br />No kernel driver and no background service.</td>
</tr>
</table>

## What's new in v0.3.0

- **Disk Analyzer tree view** (sidebar: **Disk Analyzer**, CLI: `--page analyzer`)
- **Light by design:** scanning starts only on **Scan** or a quick pick, runs in one background thread and ends by itself (or on **Stop scan**). Nothing runs while the page is idle. The scan tree is held in memory only until you scan again, click **Clear results**, or close the app.
- **Version shown from the build:** sidebar and About page read the version from package metadata, now 0.3.0.
- 41 unit tests pass, including a new test for finding tree nodes by path.

[Full release notes](https://github.com/alimul-avro/ByteOn-RS/releases/tag/v0.3.0)

## Guided tour

**[Take the interactive tour](https://alimul-avro.github.io/projects/byteon-rs/)**, or see the steps here.

<table>
<tr>
<td width="50%" valign="top">
<a href="https://alimul-avro.github.io/projects/byteon-rs/"><img src=".github/website/tour/1.webp" width="100%" alt="ByteOn-RS: A familiar overview" /></a>
<p><strong>A familiar overview.</strong> The same layout as ByteOn, drawn by a new engine.</p>
</td>
<td width="50%" valign="top">
<a href="https://alimul-avro.github.io/projects/byteon-rs/"><img src=".github/website/tour/2.webp" width="100%" alt="ByteOn-RS: Down to each core" /></a>
<p><strong>Down to each core.</strong> Total load, speed and the activity of every core.</p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<a href="https://alimul-avro.github.io/projects/byteon-rs/"><img src=".github/website/tour/3.webp" width="100%" alt="ByteOn-RS: Grouped processes" /></a>
<p><strong>Grouped processes.</strong> Search, sort, change priority, pause or end a whole app.</p>
</td>
<td width="50%" valign="top">
<a href="https://alimul-avro.github.io/projects/byteon-rs/"><img src=".github/website/tour/4.webp" width="100%" alt="ByteOn-RS: Disk activity" /></a>
<p><strong>Disk activity.</strong> Read and write speed, and how full each drive is.</p>
</td>
</tr>
</table>

<details>
<summary><b>See the other 2 steps</b></summary>

<table>
<tr>
<td width="50%" valign="top">
<a href="https://alimul-avro.github.io/projects/byteon-rs/"><img src=".github/website/tour/5.webp" width="100%" alt="ByteOn-RS: All 27 themes" /></a>
<p><strong>All 27 themes.</strong> Hover to preview a theme and click to apply it everywhere.</p>
</td>
<td width="50%" valign="top">
<a href="https://alimul-avro.github.io/projects/byteon-rs/"><img src=".github/website/tour/6.webp" width="100%" alt="ByteOn-RS: An optional floating strip" /></a>
<p><strong>An optional floating strip.</strong> A small bar that stays on top, with the readings you choose.</p>
</td>
</tr>
</table>

</details>
<!-- tour:end -->

## Download and install

Get the latest build from [GitHub Releases](https://github.com/alimul-avro/ByteOn-RS/releases/latest). Version **v0.3.0** assets:

| File | Use |
| --- | --- |
| [`ByteOn-RS-0.3.0-win64-setup.exe`](https://github.com/alimul-avro/ByteOn-RS/releases/download/v0.3.0/ByteOn-RS-0.3.0-win64-setup.exe) | **Recommended.** Per-user installer. No administrator rights needed. |
| [`ByteOn-RS-0.3.0-win64-portable.zip`](https://github.com/alimul-avro/ByteOn-RS/releases/download/v0.3.0/ByteOn-RS-0.3.0-win64-portable.zip) | Portable build. Extract the zip and run `byteon-rs.exe`. |
| [`SHA256SUMS.txt`](https://github.com/alimul-avro/ByteOn-RS/releases/download/v0.3.0/SHA256SUMS.txt) | SHA-256 checksums for both files. |

**Installer**

- Installs to `%LOCALAPPDATA%\Programs\ByteOn-RS` and adds a **ByteOn-RS** shortcut to the Start Menu.
- Asks whether ByteOn-RS should start automatically when you sign in.
- Registers ByteOn-RS in **Settings > Apps** (Add or Remove Programs) with an uninstaller.
- Keeps your settings in `%APPDATA%\ByteOn-RS` when you upgrade or uninstall.
- Silent install: `ByteOn-RS-0.3.0-win64-setup.exe /SILENT`
- Silent uninstall: `"%LOCALAPPDATA%\Programs\ByteOn-RS\byteon-rs-setup.exe" --uninstall /SILENT`. Interactive uninstall is available from **Settings > Apps**.

**Portable**

- Extract `ByteOn-RS-0.3.0-win64-portable.zip` to any folder and run `byteon-rs.exe`.
- Add an empty file named `portable.flag` next to `byteon-rs.exe` to store settings in `.\data` instead of `%APPDATA%\ByteOn-RS`.

**Notes**

- **Requirements:** Windows 10 or Windows 11 (x64).
- The binaries are not code-signed, so Windows SmartScreen can show a warning. Check the SHA-256 hash before you run them: `Get-FileHash .\ByteOn-RS-0.3.0-win64-setup.exe -Algorithm SHA256` in PowerShell, or `sha256sum -c SHA256SUMS.txt` in Git Bash.
- The release binaries use only Windows system DLLs. No MinGW runtime DLL is needed.

## What is ByteOn-RS?

ByteOn-RS is a Rust port of [ByteOn](https://github.com/alimul-avro/ByteOn), the C++/Win32 Windows system monitor. It keeps the ByteOn dashboard design, metric colors, theme palettes and feature set, and rebuilds the whole application in Rust with [egui](https://github.com/emilk/egui) / eframe and [windows-rs](https://github.com/microsoft/windows-rs).

- **15 pages:** Overview, CPU, Memory, GPU, Network, Storage, Disk Analyzer, Battery, Processes, Power, Taskbar, Floating Strip, Themes, Settings and About.
- **Disk Analyzer:** a lightweight TreeSize-style folder scanner. Scan a drive or folder in the background with live progress and Stop, then browse the result as an expandable size tree with percentages and size bars. Open any item in File Explorer or delete it with a confirmation dialog. The scan runs only on demand, and **Clear results** frees the tree from memory.
- **Native Windows taskbar monitor:** a real Win32 window docked next to the system tray. It is an embedded child of the Windows 10 taskbar and a docked topmost overlay on Windows 11.
- **All 27 ByteOn themes** (7 light, 7 dark, 8 colorful, 5 special).
- **Grouped task manager:** search, filters, sort, app grouping, priority, pause/resume and End with confirmation.
- **Optional floating monitor strip:** a borderless, always-on-top telemetry bar with configurable modules and optional click-through. It is separate from the taskbar monitor and off by default.
- **User-mode telemetry only:** Windows APIs, PDH counters and optional `nvml.dll` — no kernel driver and no background service.

## Screenshots — from the running app

These are real captures from the running Rust application, saved with `byteon-rs.exe --screenshot` at 1280×720. They were taken on a 4 vCPU Windows 10 22H2 VM with 4 GB RAM, a Microsoft Basic Render Driver, no battery and no RAPL/ACPI power meter, so tiles that need those sensors honestly show **N/A** (or are empty on the Battery page). On physical hardware those tiles fill in. The Disk Analyzer capture is from the v0.2.0 build machine.

| System overview | Taskbar monitor settings |
| :---: | :---: |
| ![ByteOn-RS system overview](docs/screenshots/overview.png) | ![ByteOn-RS taskbar monitor settings](docs/screenshots/taskbar.png) |
| **Processes — grouped Running Apps** | **Power & telemetry sources** |
| ![ByteOn-RS grouped process manager](docs/screenshots/processes.png) | ![ByteOn-RS power page](docs/screenshots/power.png) |
| **Themes — 27 palettes** | **CPU — per-core activity** |
| ![ByteOn-RS themes gallery](docs/screenshots/themes.png) | ![ByteOn-RS CPU page](docs/screenshots/cpu.png) |
| **Network — adapters and throughput** | **Floating Strip settings (off by default)** |
| ![ByteOn-RS network page](docs/screenshots/network.png) | ![ByteOn-RS floating strip settings](docs/screenshots/strip.png) |
| **Settings** | **About** |
| ![ByteOn-RS settings page](docs/screenshots/settings.png) | ![ByteOn-RS about page](docs/screenshots/about.png) |
| **Disk Analyzer — scan controls** | |
| ![ByteOn-RS disk analyzer page](docs/screenshots/analyzer.png) | |

More real captures in [`docs/screenshots/`](docs/screenshots/): [Memory](docs/screenshots/memory.png), [GPU](docs/screenshots/gpu.png), [Storage](docs/screenshots/storage.png) and [Battery](docs/screenshots/battery.png).

### Real taskbar capture

![ByteOn-RS taskbar monitor window](docs/screenshots/taskbar-monitor.png)

This is a `PrintWindow` capture of the live taskbar monitor window on the Windows 10 test VM. The 522×34 native child window `ByteOnRsTaskbarMonitor` is embedded in `Shell_TrayWnd`, directly left of the system tray. It shows the CPU, RAM, GPU, NET and PWR modules with mini history bars. The Battery slot is hidden on this desktop because the VM has no battery.

> The screenshot helper keeps the taskbar monitor live during captures but hides the floating strip. Use `--no-strip` to disable both the taskbar monitor and the floating strip.

## Features

### Native taskbar monitor

The Taskbar page controls a native Win32 monitor window owned by a small worker thread and drawn with GDI. It uses the active theme and metric colors.

- **Two docking modes:**
  - **Embedded child** (Windows 10): a real child window of `Shell_TrayWnd`, placed inside the taskbar window.
  - **Docked overlay** (Windows 11): a topmost, no-activate tool window docked in the taskbar area directly left of `TrayNotifyWnd`.
- **Auto mode (default):** uses the embedded child on Windows 10 and the docked overlay on Windows 11 (registry build 22000 or newer). You can force **Embedded child** or **Docked overlay** on the Taskbar page.
- **Modules:** CPU, RAM, GPU, NET (download/upload rate), BAT, DISK and PWR. Battery is hidden automatically on a desktop without a battery. The module set is shared with the floating strip; disabled collectors show `OFF`.
- **Display options:** Show Taskbar Monitor, Show Module Labels, Mini Graphs (history bars behind each module) and Auto-Hide in Fullscreen. All are on by default.
- **Interaction:**
  - Click a module to open the dashboard on that metric's page (for example CPU, Memory, GPU, Network, Storage, Battery or Power).
  - Click the empty part of the card to open the Overview page.
  - Right-click for a menu: **Open Dashboard**, **Taskbar Settings**, **Floating Strip Settings** and **Exit ByteOn-RS**.
- **Desktop behaviour:** follows taskbar size and DPI, hides while the taskbar is retracted in auto-hide mode, hides over full-screen apps when Auto-Hide in Fullscreen is on, and re-attaches after an Explorer restart (`TaskbarCreated`).
- **Status:** the Taskbar page shows whether the monitor is active, hidden, disabled or waiting for the Windows taskbar, plus the current mode and docking state.
- **Scope limits:** the monitor docks on the **primary taskbar only**. It uses one themed card style with optional labels and mini graphs; ByteOn's extended taskbar layouts and per-module surface styles are not ported.

### Floating monitor strip (optional)

- Separate borderless, always-on-top window. It is **off by default**; enable **Show Floating Strip** on the Floating Strip page.
- It starts above the taskbar at the bottom-right and can be dragged anywhere, or re-docked with **Dock bottom-right** / **Center on screen**.
- It shares modules, labels and theme with the taskbar monitor.
- Optional **click-through** mode lets mouse input pass to apps below the strip (turn it off to drag the strip).
- Click the strip to bring the dashboard to the front.
- The taskbar monitor and the floating strip can run at the same time.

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

### Themes

All 27 ByteOn palettes are included and recolor the whole interface, charts, status colors, the taskbar monitor and the floating strip. Hover a card on the **Themes** page for a live preview.

| Category | Themes |
| --- | --- |
| **Light (7)** | Pure White (`pure_white`), Soft Light (`soft_light`), Minimal Gray (`minimal_gray`), Arctic Blue (`arctic_blue`), Clean Silver (`clean_silver`), Frost (`frost`), Cloud (`cloud`) |
| **Dark (7)** | Midnight (`midnight`, default), Deep Graphite (`deep_graphite`), AMOLED Black (`amoled_black`), Dark Slate (`dark_slate`), Carbon (`carbon`), Obsidian (`obsidian`), Night Blue (`night_blue`) |
| **Colorful (8)** | Ocean Blue (`ocean_blue`), Cyber Cyan (`cyber_cyan`), Purple Haze (`purple_haze`), Emerald (`emerald`), Sunset (`sunset`), Neon (`neon`), Aurora (`aurora`), Retro Terminal (`retro_terminal`) |
| **Special (5)** | Windows 11 Inspired (`win11_inspired`), Minimal Monochrome (`minimal_monochrome`), Professional (`professional`), High Contrast (`high_contrast`), Battery Saver (`battery_saver`) |

### Settings and alerts

- **Sampling interval:** 250 ms, 500 ms, 1 s, 2 s, 5 s or 10 s.
- **Low-End / Eco Mode:** enforces a 2 s minimum sampling interval.
- **Monitored modules:** toggle CPU, memory, GPU, network, storage, battery, power and process collection individually. Disabled modules show `OFF` in cards, the taskbar monitor and the floating strip.
- **Resource alerts:** sustained CPU, memory, temperature and low-battery thresholds, with configurable sustain time. Alerts appear as an in-app banner on Overview (no tray notifications).
- **Start with Windows:** optional per-user autostart via the `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` registry value `ByteOn-RS`.
- Draft / Apply / Discard workflow for settings; a toast confirms saves.

## Ported vs. not ported

| Area | Status in ByteOn-RS |
| --- | --- |
| Overview dashboard, 7 hardware pages, Power, Themes, Settings, About | Ported |
| Grouped Running Apps manager (search, filters, sort, priority, pause/resume, End confirmation) | Ported |
| Native Windows taskbar monitor (Windows 10 embedded child, Windows 11 docked overlay, click, right-click menu, fullscreen hide, Explorer restart recovery) | Ported — primary taskbar only; extended layouts and surface styles are not ported |
| Floating monitor strip | Ported as an optional separate borderless topmost window (off by default) |
| ByteOn's 27 themes, metric colors and card language | Ported |
| In-app sustained alert banner | Ported |
| Per-user installer, Start Menu shortcut, Add/Remove Programs entry, portable zip | Ported for the Rust app |
| Current ByteOn version's **Startup Apps** and **Windows Services** tabs | Not ported — ByteOn-RS manages running processes only |
| Tray icon, balloon notifications, background daemon | Not ported |
| Multi-monitor taskbar placement | Not ported — the taskbar monitor docks on the primary taskbar only |
| Vendor GPU tools (overclocking, fan curves, RGB) and kernel-driver sensor chips | Not ported — user-mode telemetry only |
| Persisted network totals and portable data folder | Ported |
| Disk Analyzer (on-demand folder scan, expandable tree view, Show in Explorer, delete with confirmation, Clear results) | Added in v0.2.0; tree view, Show in Explorer and Clear results in v0.3.0 |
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

### Package a release

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\package-release.ps1
```

The script builds the release app, then builds the embedded installer crate in `installer/` and writes three files to `dist/`:

- `ByteOn-RS-<version>-win64-portable.zip` (app, README, LICENSE, notices)
- `ByteOn-RS-<version>-win64-setup.exe` (per-user installer and uninstaller)
- `SHA256SUMS.txt` (LF line endings, `sha256sum -c` compatible)

A `v*` tag push runs [`.github/workflows/release.yml`](.github/workflows/release.yml) on Windows (MSVC): it runs the tests, packages the same artifacts and creates or updates the GitHub release. You can also start the workflow manually; a manual run uploads artifacts without creating a release.

## Usage

Just run `byteon-rs.exe`. Settings and data are stored automatically. On first start the taskbar monitor is on and the floating strip is off.

### Command line

```text
ByteOn-RS.exe [OPTIONS]

  --snapshot               Print one JSON telemetry snapshot and exit
  --page <name>            Open on a page (see below)
  --theme <id>             Start with a built-in theme id and remember it
  --screenshot <file.png>  Save a PNG screenshot of the dashboard and exit
                           (the floating strip is hidden in this mode)
  --no-strip               Do not open the taskbar monitor or floating strip
  -h, --help               Show help
  -V, --version            Show the version
```

- **Pages for `--page`:** `overview`, `cpu`, `memory`, `gpu`, `network`, `storage`, `analyzer`, `battery`, `processes`, `power`, `taskbar`, `strip`, `themes`, `settings`, `about`.
- **Theme ids for `--theme`:** any id from the [themes table](#themes), for example `midnight`, `amoled_black`, `pure_white`, `neon` or `high_contrast`.
- **`--screenshot`** waits for several telemetry samples so charts have live data, saves a 1280×720 PNG to the given path, then exits. The path must end in `.png`. The floating strip is hidden; the taskbar monitor stays live.
- **`--no-strip`** disables the taskbar monitor and the floating strip for that run (it does not change the saved settings). Use `--page taskbar` to turn the taskbar monitor on or off permanently.

Examples:

```powershell
.\byteon-rs.exe --page taskbar
.\byteon-rs.exe --page processes
.\byteon-rs.exe --page power --theme cyber_cyan
.\byteon-rs.exe --snapshot > snapshot.json
.\byteon-rs.exe --screenshot docs/screenshots/overview.png --page overview
```

### Installer command line

```text
ByteOn-RS-0.3.0-win64-setup.exe [OPTIONS]

  /SILENT                  Install without dialogs (also /S, /VERYSILENT)
  --uninstall              Remove an existing per-user installation
  --dir <path>             Install to, or uninstall from, a specific folder
  --no-shortcuts           Do not create or remove the Start Menu shortcut
  --no-registry            Do not write or remove registry entries
  --no-launch              Do not start the app after an interactive install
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
    pages_overview.rs    Overview dashboard, Taskbar page and Floating Strip page/view
    pages_hardware.rs    CPU, Memory, GPU, Network, Storage, Battery, Power pages
    pages_processes.rs   Running Apps task manager
    pages_analyzer.rs    Disk Analyzer page (scan progress, expandable size tree, Explorer, delete)
    pages_config.rs      Themes, Settings, About pages
  monitor/
    mod.rs           collector thread, sampling loop, alert thresholds
    cpu.rs memory.rs gpu.rs network.rs storage.rs battery.rs power.rs processes.rs
    pdh.rs           PDH query helper
  diskscan.rs        background folder scanner, tree helpers, Show in Explorer, safe delete
  taskbar.rs         native Win32 taskbar monitor worker thread, GDI painting, menus
  model.rs           snapshot, telemetry and history data types
  config.rs          AppConfig, data folder, JSON load/save, legacy config migration
  autostart.rs       HKCU Run registry toggle
  theme.rs           27 built-in palettes and metric colors
  format.rs          byte/speed/frequency/duration formatters
installer/           per-user installer/uninstaller crate (embeds payload zip, shortcut, registry)
scripts/
  package-release.ps1  builds release app, portable zip, setup exe and SHA256SUMS
.github/workflows/
  release.yml          tests, packages and publishes releases on Windows
assets/              icons, banner, logo and SVG branding from ByteOn
docs/screenshots/    real screenshots captured from this app
docs/RELEASE_NOTES.md  release notes for the current version
```

## Not ported from ByteOn

ByteOn-RS intentionally keeps a smaller surface than the original ByteOn:

- **No multi-monitor taskbar support.** The taskbar monitor docks on the primary taskbar only. ByteOn's extended taskbar layouts and per-module surface styles are also not ported; ByteOn-RS draws one themed card with optional labels and mini graphs.
- **No Startup Apps or Windows Services tabs.** Only running processes are managed.
- **No tray icon or background daemon.** Closing the dashboard exits the app, including the taskbar monitor.
- **No kernel-level sensors or vendor tools.** Fan control, motherboard Super I/O chips, overclocking and RGB are out of scope.

## Verified scope

- `cargo test`: **41 unit tests pass** (format, config, taskbar integration settings and legacy migration, themes, CPU utilization math, power precedence, process grouping/sorting/search, alert sustain logic, PDH-related parsing helpers, disk scan tree updates, node lookup and file deletion).
- The 14 original pages were rendered and visually checked through `--screenshot` on the Windows 10 22H2 VM; the screenshots in `docs/screenshots/` come from those runs. The live taskbar capture `docs/screenshots/taskbar-monitor.png` comes from the running release build.
- The Disk Analyzer page (v0.3.0 tree view) was rendered with `--screenshot --page analyzer` on the build machine and visually checked (capture: `docs/screenshots/analyzer.png`): scan controls, quick-pick buttons, help text and the sidebar entry show correctly. A live scan with the expanded tree, row buttons and the delete dialog were not clicked through by hand in this session; scanning, tree size updates, node lookup and file deletion are covered by unit tests.
- **Taskbar monitor, embedded mode:** verified live on Windows 10 22H2 (build 19045). The worker created `ByteOnRsTaskbarMonitor` as a child of `Shell_TrayWnd` at `543,683–1065,717` (522×34). A `PrintWindow` capture shows the rendered modules and history bars. The Taskbar page reported **Active · embedded in the taskbar**.
- **Taskbar monitor, overlay mode:** forced with `"taskbar_integration":"overlay"` on the same Windows 10 VM. The worker created a topmost, no-activate popup at the same taskbar rectangle, and its `PrintWindow` capture rendered correctly. Overlay mode was **not** run on a real Windows 11 machine; automatic selection on Windows 11 (registry build 22000 or newer) is implemented but was not observed here.
- **Taskbar interaction:** a synthetic left-click on the overlay widget restored a minimized dashboard. `--no-strip` produced no taskbar window. A real mouse click, the right-click menu, auto-hide in fullscreen, taskbar auto-hide retraction and Explorer restart recovery were not exercised automatically.
- **Installer:** tested on the same VM. A silent install to a temporary folder and a real per-user silent install both completed. The real install wrote the expected files, a Start Menu shortcut (target, working folder, icon and description checked) and the `HKCU\...\Uninstall\ByteOn-RS` values. Uninstalling from the installed copy removed the files, shortcut, registry key and folder. The interactive dialogs (autostart question, confirmation and completion boxes) and the autostart registry value were not clicked or created in these automated runs.
- **Portable zip:** checksum verified, extracted, `--version` and `--help` ran, and the release binary imports only Windows system DLLs.
- This VM exposes no battery, no RAPL/ACPI power meter, no CPU/GPU temperature sensors and a Microsoft Basic Render Driver. Battery, temperature, GPU NVML and power-meter paths are therefore shown as **N/A** in the screenshots; they compile and are covered by unit tests where the logic is pure, but they were not exercised against physical sensors here.
- End/Pause/Priority actions, drag-to-move for the strip and Windows sign-in autostart change system state and were not executed on the test VM. Their code paths are built and unit-tested where pure, but interactive use on a real desktop is the remaining check.

## License and credits

ByteOn-RS is an independent Rust port of [ByteOn – System Monitor](https://github.com/alimul-avro/ByteOn) (C++/Win32) by alimul-avro. The taskbar monitor, the floating strip and the original project are inspired by [TrafficMonitor](https://github.com/zhongyang219/TrafficMonitor) (Copyright © 2019 zhongyang219).

ByteOn and ByteOn-RS are distributed under the **Anti-996 License v1.0**. The upstream TrafficMonitor notice is preserved in [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Rust dependencies use permissive licenses (MIT / Apache-2.0); see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for details.
