# ByteOn-RS v0.2.0

Adds the **Disk Analyzer** — a lightweight TreeSize-style tool for finding and deleting large files and folders inside ByteOn-RS.

## Downloads

| File | Use |
| --- | --- |
| `ByteOn-RS-0.2.0-win64-setup.exe` | Recommended per-user installer and uninstaller. No administrator rights needed. |
| `ByteOn-RS-0.2.0-win64-portable.zip` | Portable build. Extract and run `byteon-rs.exe`. |
| `SHA256SUMS.txt` | SHA-256 checksums for both files (LF line endings). |

## Highlights

- **New Disk Analyzer page** (sidebar: **Disk Analyzer**, CLI: `--page analyzer`):
  - Scan any drive or folder in a background thread with live progress (current path, files, folders, size so far) and a **Stop scan** button.
  - Fast, light scan: one directory listing per folder, no extra API calls per file. Junctions, symlinks and other reparse points are skipped so the tree never loops or double counts.
  - Summary tiles show total size, file count, folder count and scan time. Items that could not be read (no access) are counted.
  - Folder browser: breadcrumbs and **Up**, folders and files listed largest first, with size, percent of the current folder and file count. Click a folder row to open it.
  - **Delete** any file or folder with a confirmation dialog that shows the size and path. After a successful delete, the tree sizes update in place. Read-only files are cleared and retried once. Drive roots cannot be deleted.
  - Quick pick buttons for every fixed volume and the user profile folder.
  - New module `src/diskscan.rs` with unit tests for tree size updates, path cleanup, scanning and file deletion.
- **Version shown from the build:** the sidebar and About page now read the version from the package metadata, so the app reports its own version.
- 40 unit tests pass.

## Install and uninstall

- Run `ByteOn-RS-0.2.0-win64-setup.exe`. It installs to `%LOCALAPPDATA%\Programs\ByteOn-RS`, adds a Start Menu shortcut and asks whether to start ByteOn-RS when you sign in.
- Silent install: `ByteOn-RS-0.2.0-win64-setup.exe /SILENT`.
- Uninstall from **Settings > Apps** (the entry is **ByteOn-RS System Monitor**), or run `"%LOCALAPPDATA%\Programs\ByteOn-RS\byteon-rs-setup.exe" --uninstall`. Add `/SILENT` to skip prompts.
- Your settings in `%APPDATA%\ByteOn-RS` are kept on upgrade and uninstall.
- The executables are **not code-signed**. Windows SmartScreen can show a warning; verify `SHA256SUMS.txt` before running them.

## Verified on the build machine

- `cargo test`: 40 unit tests pass, including 3 new tests for the Disk Analyzer scanner and delete helper.
- The Disk Analyzer page was rendered with `--screenshot --page analyzer` on the build machine and checked (see `docs/screenshots/analyzer.png`). A full scan with results, the progress view and the delete dialog were not clicked through by hand. Check them on a real desktop.

## Known limits

- The Disk Analyzer holds the scanned tree in memory while the page result is shown. Very large volumes use more memory until you scan again or close the app.
- Hard links are counted once per path, so they can add to folder totals.
- Files that are deleted skip the Recycle Bin. The confirmation dialog says this clearly.
- The taskbar monitor docks on the **primary taskbar only**. No Startup Apps or Windows Services tabs, no tray icon, no background daemon.
- User-mode telemetry only; no kernel drivers or vendor GPU tools.
- Release binaries are unsigned, so SmartScreen warnings are expected.
