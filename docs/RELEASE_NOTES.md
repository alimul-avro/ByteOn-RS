# ByteOn-RS v0.1.0

First public release of ByteOn-RS, the Rust port of ByteOn - System Monitor for Windows 10 and Windows 11 (x64).

## Downloads

| File | Use |
| --- | --- |
| `ByteOn-RS-0.1.0-win64-setup.exe` | Recommended per-user installer and uninstaller. No administrator rights needed. |
| `ByteOn-RS-0.1.0-win64-portable.zip` | Portable build. Extract and run `byteon-rs.exe`. |
| `SHA256SUMS.txt` | SHA-256 checksums for both files (LF line endings). |

## Highlights

- **Native Windows taskbar monitor**: a real Win32 window drawn with GDI, using the active theme and metric colors.
  - **Embedded child** of `Shell_TrayWnd` on Windows 10.
  - **Docked overlay**: topmost, no-activate tool window left of the system tray on Windows 11.
  - **Auto** mode picks the right one by Windows build; you can force **Embedded child** or **Docked overlay** on the new **Taskbar** page.
  - Modules: CPU, RAM, GPU, NET (download/upload rate), BAT (auto-hidden when there is no battery), DISK and PWR, with optional labels and mini history bars.
  - Click a module to open its dashboard page, click the card background for Overview, or right-click for Open Dashboard, Taskbar Settings, Floating Strip Settings and Exit.
  - Auto-hide over full-screen apps, follow taskbar size and DPI, hide while an auto-hidden taskbar is retracted, and re-attach after an Explorer restart.
- **New Taskbar page** with live status, live preview and mode controls. The module set is shared with the floating strip.
- **New Floating Strip page**: the borderless floating strip is now optional and off by default. Enable it on this page if you want it in addition to the taskbar monitor.
- **Installers and releases**: per-user setup executable with Start Menu shortcut, optional autostart, Add/Remove Programs entry and uninstaller; portable zip; checksum file; GitHub Actions release workflow.
- **Dashboard and telemetry**: Overview, CPU, Memory, GPU, Network, Storage, Battery, Processes, Power, Themes, Settings and About pages; 27 themes; grouped Running Apps manager; user-mode telemetry only (no kernel driver, no background service).
- **Existing settings migrate automatically**: when an older config has `strip_enabled` but no taskbar setting, the old floating strip is turned off so the new taskbar monitor takes over.

## Install and uninstall

- Run `ByteOn-RS-0.1.0-win64-setup.exe`. It installs to `%LOCALAPPDATA%\Programs\ByteOn-RS`, adds a Start Menu shortcut and asks whether to start ByteOn-RS when you sign in.
- Silent install: `ByteOn-RS-0.1.0-win64-setup.exe /SILENT`.
- Uninstall from **Settings > Apps** (the entry is **ByteOn-RS System Monitor**), or run `"%LOCALAPPDATA%\Programs\ByteOn-RS\byteon-rs-setup.exe" --uninstall`. Add `/SILENT` to skip prompts.
- Your settings in `%APPDATA%\ByteOn-RS` are kept on upgrade and uninstall.
- The executables are **not code-signed**. Windows SmartScreen can show a warning; verify `SHA256SUMS.txt` before running them.

## Verified on the build machine

Build and test machine: Windows 10 22H2 (build 19045) VM, 4 vCPU, 4 GB RAM, Microsoft Basic Render Driver, no battery, no RAPL/ACPI power meter.

- `cargo test`: 37 unit tests pass.
- All 14 dashboard pages were captured and visually checked with `--screenshot` at 1280×720.
- Taskbar monitor, embedded mode: verified live. `ByteOnRsTaskbarMonitor` was a child of `Shell_TrayWnd` at 543,683-1065,717 (522×34) and rendered correctly in a `PrintWindow` capture (`docs/screenshots/taskbar-monitor.png`).
- Taskbar monitor, overlay mode: forced with `"taskbar_integration":"overlay"` on this Windows 10 VM. The window was a topmost, no-activate popup at the same rectangle and rendered correctly. It was not run on a real Windows 11 machine.
- Taskbar interaction: a synthetic click on the overlay widget restored a minimized dashboard. `--no-strip` produced no taskbar window.
- Installer: silent install to a temporary folder and real per-user silent install both completed. The Start Menu shortcut (target, working folder, icon, description) and the `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\ByteOn-RS` values were checked. Uninstalling from the installed copy removed the files, shortcut, registry key and folder.
- Portable zip: checksum verified, extracted, `--version` and `--help` ran, and the binary imports only Windows system DLLs.

Not exercised automatically: real mouse clicks, the right-click menu, auto-hide in full-screen apps, taskbar auto-hide retraction, Explorer restart recovery, the interactive installer dialogs, the autostart registry value, End/Pause/Priority process actions and physical hardware sensors (battery, temperatures, NVML, ACPI power meter).

## Known limits

- The taskbar monitor docks on the **primary taskbar only**. Multi-monitor taskbar placement is not supported.
- One themed card style with optional labels and mini graphs; ByteOn's extended taskbar layouts and per-module surface styles are not ported.
- No Startup Apps or Windows Services tabs, no tray icon, no background daemon. Closing the dashboard exits the app and its taskbar monitor.
- User-mode telemetry only; no kernel drivers or vendor GPU tools.
- Release binaries are unsigned, so SmartScreen warnings are expected.
