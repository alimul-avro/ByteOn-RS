# ByteOn-RS v0.3.0

Upgrades the **Disk Analyzer** into a TreeSize-style size tree with **Show in Explorer**, while keeping the app light: the scanner runs only when you click Scan and uses no resources while idle.

## Downloads

| File | Use |
| --- | --- |
| `ByteOn-RS-0.3.0-win64-setup.exe` | Recommended per-user installer and uninstaller. No administrator rights needed. |
| `ByteOn-RS-0.3.0-win64-portable.zip` | Portable build. Extract and run `byteon-rs.exe`. |
| `SHA256SUMS.txt` | SHA-256 checksums for both files (LF line endings). |

## Highlights

- **Disk Analyzer tree view** (sidebar: **Disk Analyzer**, CLI: `--page analyzer`):
  - Browse the scan result as an expandable tree. Each folder has an arrow to expand or collapse it; rows show the type chip, name, size, percent of the parent folder, file count, and a size bar behind the name.
  - Rows are sorted largest first at every level. Indent guides show the depth.
  - Click a row to select it. The toolbar shows the selected item with **Show in Explorer** and **Delete selected**.
  - Every row has **Explorer** and **Delete** actions. **Show in Explorer** opens Windows File Explorer with that file or folder selected. Drive roots open directly.
  - **Delete** asks for confirmation with the item path, size and file count, then removes the file or folder and updates all parent sizes in the tree. Selection and expanded branches inside the removed item are cleared. Read-only files are cleared and retried once. Drive roots cannot be deleted.
  - **Collapse all** closes every branch. **Clear results** drops the scan tree from memory.
  - Visible rows are capped per frame (largest visible items) so huge volumes stay responsive.
- **Light by design:** scanning starts only on **Scan** or a quick pick, runs in one background thread and ends by itself (or on **Stop scan**). Nothing runs while the page is idle. The scan tree is held in memory only until you scan again, click **Clear results**, or close the app.
- **Version shown from the build:** sidebar and About page read the version from package metadata, now 0.3.0.
- 41 unit tests pass, including a new test for finding tree nodes by path.

## Install and uninstall

- Run `ByteOn-RS-0.3.0-win64-setup.exe`. It installs to `%LOCALAPPDATA%\Programs\ByteOn-RS`, adds a Start Menu shortcut and asks whether to start ByteOn-RS when you sign in.
- Silent install: `ByteOn-RS-0.3.0-win64-setup.exe /SILENT`.
- Uninstall from **Settings > Apps** (the entry is **ByteOn-RS System Monitor**), or run `"%LOCALAPPDATA%\Programs\ByteOn-RS\byteon-rs-setup.exe" --uninstall`. Add `/SILENT` to skip prompts.
- Your settings in `%APPDATA%\ByteOn-RS` are kept on upgrade and uninstall.
- The executables are **not code-signed**. Windows SmartScreen can show a warning; verify `SHA256SUMS.txt` before running them.

## Verified on the build machine

- `cargo test`: 41 unit tests pass, including the new Disk Analyzer node lookup test.
- The Disk Analyzer page was rendered with `--screenshot --page analyzer` and checked (see `docs/screenshots/analyzer.png`). A full scan with the expanded tree, row actions and the delete dialog were not clicked through by hand. Check them on a real desktop.

## Known limits

- The Disk Analyzer holds the scanned tree in memory while the result is shown. Very large volumes use more memory until you click **Clear results**, scan again, or close the app.
- Hard links are counted once per path, so they can add to folder totals.
- Files that are deleted skip the Recycle Bin. The confirmation dialog says this clearly.
- The taskbar monitor docks on the **primary taskbar only**. No Startup Apps or Windows Services tabs, no tray icon, no background daemon.
- User-mode telemetry only; no kernel drivers or vendor GPU tools.
- Release binaries are unsigned, so SmartScreen warnings are expected.
