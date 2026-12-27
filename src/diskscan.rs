//! Lightweight background folder scanner for the Disk Analyzer page.
//!
//! One directory listing (FindFirstFile/FindNextFile via `std::fs::read_dir`)
//! is enough to read each entry's type and size, so the scan stays fast and
//! does not call extra APIs per file. Junctions, symlinks and other reparse
//! points are skipped so the tree never loops or double counts.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_DEPTH: usize = 128;
const PUBLISH_INTERVAL: Duration = Duration::from_millis(120);

#[derive(Clone, Debug)]
pub struct ScanNode {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub is_dir: bool,
    /// Recursive file count (1 for a file node).
    pub files: u64,
    /// Recursive folder count, including this node when it is a folder.
    pub dirs: u64,
    pub children: Vec<ScanNode>,
}

impl ScanNode {
    /// Find a node anywhere under this node by its full path.
    pub fn find(&self, target: &Path) -> Option<&ScanNode> {
        if self.path == target {
            return Some(self);
        }
        if !target.starts_with(&self.path) {
            return None;
        }
        for child in &self.children {
            if let Some(found) = child.find(target) {
                return Some(found);
            }
        }
        None
    }

    pub fn remove_path(&mut self, target: &Path) -> Option<ScanNode> {
        if let Some(pos) = self.children.iter().position(|c| c.path == target) {
            let removed = self.children.remove(pos);
            self.size = self.size.saturating_sub(removed.size);
            self.files = self.files.saturating_sub(removed.files);
            self.dirs = self.dirs.saturating_sub(removed.dirs);
            return Some(removed);
        }
        for child in self.children.iter_mut() {
            if child.is_dir && target.starts_with(&child.path) {
                if let Some(removed) = child.remove_path(target) {
                    self.size = self.size.saturating_sub(removed.size);
                    self.files = self.files.saturating_sub(removed.files);
                    self.dirs = self.dirs.saturating_sub(removed.dirs);
                    return Some(removed);
                }
            }
        }
        None
    }
}

#[derive(Clone, Debug)]
pub struct ScanResult {
    pub root: ScanNode,
    pub elapsed_ms: u64,
    pub errors: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub active: bool,
    pub current_path: String,
    pub files: u64,
    pub dirs: u64,
    pub bytes: u64,
    pub error: Option<String>,
}

#[derive(Default)]
struct ScanState {
    progress: Progress,
    result: Option<ScanResult>,
}

#[derive(Clone)]
pub struct ScanHandle {
    state: Arc<Mutex<ScanState>>,
    cancel: Arc<AtomicBool>,
}

impl ScanHandle {
    pub fn progress(&self) -> Progress {
        self.state
            .lock()
            .map(|s| s.progress.clone())
            .unwrap_or_default()
    }

    pub fn take_result(&self) -> Option<ScanResult> {
        self.state.lock().ok().and_then(|mut s| s.result.take())
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

struct ScanCtx {
    cancel: Arc<AtomicBool>,
    state: Arc<Mutex<ScanState>>,
    files: u64,
    dirs: u64,
    bytes: u64,
    errors: u64,
    last_publish: Instant,
}

impl ScanCtx {
    fn canceled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    fn publish(&mut self, current: &Path, force: bool) {
        let now = Instant::now();
        if !force && now.duration_since(self.last_publish) < PUBLISH_INTERVAL {
            return;
        }
        self.last_publish = now;
        if let Ok(mut state) = self.state.lock() {
            state.progress.current_path = current.display().to_string();
            state.progress.files = self.files;
            state.progress.dirs = self.dirs;
            state.progress.bytes = self.bytes;
        }
    }
}

#[cfg(windows)]
fn is_reparse_point(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & 0x400 != 0
}

#[cfg(not(windows))]
fn is_reparse_point(_meta: &std::fs::Metadata) -> bool {
    false
}

fn clean_root(path: &Path) -> PathBuf {
    let text = path.display().to_string();
    let trimmed = text.trim_end_matches(['\\', '/']);
    if trimmed.is_empty() {
        path.to_path_buf()
    } else if trimmed.len() != text.len() && trimmed.ends_with(':') {
        PathBuf::from(format!("{trimmed}\\"))
    } else {
        PathBuf::from(trimmed)
    }
}

fn root_name(path: &Path) -> String {
    let text = path.display().to_string();
    if text.len() <= 3 && text.ends_with(':') || text.ends_with(":\\") {
        return text.trim_end_matches('\\').to_string();
    }
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or(text)
}

/// Collect the children of `dir` into `children`. Returns true when canceled.
fn scan_dir(ctx: &mut ScanCtx, dir: &Path, depth: usize, children: &mut Vec<ScanNode>) -> bool {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => {
            ctx.errors += 1;
            return false;
        }
    };
    for entry in entries {
        if ctx.canceled() {
            return true;
        }
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => {
                ctx.errors += 1;
                continue;
            }
        };
        let meta = match entry.metadata() {
            Ok(meta) => meta,
            Err(_) => {
                ctx.errors += 1;
                continue;
            }
        };
        let file_type = meta.file_type();
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if file_type.is_dir() {
            if is_reparse_point(&meta) {
                continue;
            }
            let mut sub_children = Vec::new();
            if depth < MAX_DEPTH {
                ctx.dirs += 1;
                ctx.publish(&path, false);
                if scan_dir(ctx, &path, depth + 1, &mut sub_children) {
                    return true;
                }
            }
            sub_children.sort_by(|a, b| b.size.cmp(&a.size));
            let mut size = 0u64;
            let mut files = 0u64;
            let mut dirs = 0u64;
            for child in &sub_children {
                size = size.saturating_add(child.size);
                files = files.saturating_add(child.files);
                dirs = dirs.saturating_add(child.dirs);
            }
            children.push(ScanNode {
                name,
                path,
                size,
                is_dir: true,
                files,
                dirs: dirs.saturating_add(1),
                children: sub_children,
            });
        } else if file_type.is_file() {
            let size = meta.len();
            ctx.files += 1;
            ctx.bytes = ctx.bytes.saturating_add(size);
            ctx.publish(&path, false);
            children.push(ScanNode {
                name,
                path,
                size,
                is_dir: false,
                files: 1,
                dirs: 0,
                children: Vec::new(),
            });
        }
    }
    false
}

fn run_scan(root: &Path, ctx: &mut ScanCtx) -> Result<Option<ScanNode>, String> {
    if !root.is_dir() {
        return Err(format!("{} is not an accessible folder.", root.display()));
    }
    ctx.publish(root, true);
    let mut children = Vec::new();
    if scan_dir(ctx, root, 0, &mut children) {
        return Ok(None);
    }
    children.sort_by(|a, b| b.size.cmp(&a.size));
    let mut size = 0u64;
    let mut files = 0u64;
    let mut dirs = 0u64;
    for child in &children {
        size = size.saturating_add(child.size);
        files = files.saturating_add(child.files);
        dirs = dirs.saturating_add(child.dirs);
    }
    Ok(Some(ScanNode {
        name: root_name(root),
        path: root.to_path_buf(),
        size,
        is_dir: true,
        files,
        dirs: dirs.saturating_add(1),
        children,
    }))
}

pub fn start(root: PathBuf) -> ScanHandle {
    let state = Arc::new(Mutex::new(ScanState {
        progress: Progress {
            active: true,
            ..Default::default()
        },
        result: None,
    }));
    let cancel = Arc::new(AtomicBool::new(false));
    let handle = ScanHandle {
        state: state.clone(),
        cancel: cancel.clone(),
    };
    let root = clean_root(&root);
    std::thread::spawn(move || {
        let started = Instant::now();
        let mut ctx = ScanCtx {
            cancel,
            state: state.clone(),
            files: 0,
            dirs: 0,
            bytes: 0,
            errors: 0,
            last_publish: Instant::now() - PUBLISH_INTERVAL,
        };
        let outcome = run_scan(&root, &mut ctx);
        if let Ok(mut locked) = state.lock() {
            locked.progress.active = false;
            match outcome {
                Ok(Some(node)) => {
                    locked.progress.bytes = node.size;
                    locked.progress.files = node.files;
                    locked.progress.dirs = node.dirs;
                    locked.result = Some(ScanResult {
                        root: node,
                        elapsed_ms: started.elapsed().as_millis() as u64,
                        errors: ctx.errors,
                    });
                }
                Ok(None) => {}
                Err(message) => {
                    locked.progress.error = Some(message);
                }
            }
        }
    });
    handle
}

/// Open Windows File Explorer with `path` selected. Drive roots open directly.
pub fn reveal_in_explorer(path: &Path) -> Result<(), String> {
    let mut cmd = std::process::Command::new("explorer.exe");
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            cmd.arg("/select,").arg(path);
        }
        _ => {
            cmd.arg(path);
        }
    }
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("explorer.exe failed to start: {e}"))
}

/// Delete a file or folder permanently. Refuses drive roots.
pub fn delete_path(path: &Path, is_dir: bool) -> Result<(), String> {
    if path.parent().is_none() {
        return Err("Refusing to delete a drive root.".to_string());
    }
    if !path.exists() {
        return Err("the item no longer exists".to_string());
    }
    if is_dir && !path.is_dir() {
        return Err("the folder no longer exists".to_string());
    }
    let result = if is_dir {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    };
    match result {
        Ok(()) => Ok(()),
        Err(err) => {
            // Read-only files fail the first remove; clear the flag and retry once.
            if !is_dir {
                if let Ok(meta) = std::fs::metadata(path) {
                    let mut perms = meta.permissions();
                    if perms.readonly() {
                        perms.set_readonly(false);
                        let _ = std::fs::set_permissions(path, perms);
                        return std::fs::remove_file(path).map_err(|e| e.to_string());
                    }
                }
            }
            Err(err.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, size: u64) -> ScanNode {
        ScanNode {
            name: name.to_string(),
            path: PathBuf::from(name),
            size,
            is_dir: false,
            files: 1,
            dirs: 0,
            children: Vec::new(),
        }
    }

    #[test]
    fn remove_path_updates_ancestor_sizes() {
        let sub = ScanNode {
            name: "sub".to_string(),
            path: PathBuf::from("root\\sub"),
            size: 60,
            is_dir: true,
            files: 1,
            dirs: 1,
            children: vec![file("root\\sub\\big.bin", 60)],
        };
        let mut root = ScanNode {
            name: "root".to_string(),
            path: PathBuf::from("root"),
            size: 100,
            is_dir: true,
            files: 2,
            dirs: 2,
            children: vec![sub, file("root\\small.txt", 40)],
        };
        let removed = root
            .remove_path(Path::new("root\\sub\\big.bin"))
            .expect("nested file removed");
        assert_eq!(removed.size, 60);
        assert_eq!(root.size, 40);
        assert_eq!(root.files, 1);
        assert_eq!(root.dirs, 2);
        assert_eq!(root.children[0].size, 0);
        assert!(root.children[0].children.is_empty());
    }

    #[test]
    fn clean_root_keeps_drive_roots() {
        assert_eq!(clean_root(Path::new("C:\\")).display().to_string(), "C:\\");
        assert_eq!(clean_root(Path::new("C:\\Temp\\")).display().to_string(), "C:\\Temp");
        assert_eq!(root_name(Path::new("C:\\")), "C:");
        assert_eq!(root_name(Path::new("C:\\Temp")), "Temp");
    }

    #[test]
    fn find_locates_nested_nodes_and_skips_other_paths() {
        let sub = ScanNode {
            name: "sub".to_string(),
            path: PathBuf::from("root\\sub"),
            size: 60,
            is_dir: true,
            files: 1,
            dirs: 1,
            children: vec![file("root\\sub\\big.bin", 60)],
        };
        let root = ScanNode {
            name: "root".to_string(),
            path: PathBuf::from("root"),
            size: 100,
            is_dir: true,
            files: 2,
            dirs: 2,
            children: vec![sub, file("root\\small.txt", 40)],
        };
        assert_eq!(root.find(Path::new("root")).map(|n| n.size), Some(100));
        assert_eq!(
            root.find(Path::new("root\\sub\\big.bin")).map(|n| n.size),
            Some(60)
        );
        assert!(root.find(Path::new("root\\missing")).is_none());
        assert!(root.find(Path::new("other\\sub")).is_none());
    }

    #[test]
    fn scan_counts_files_and_sizes() {
        let base = std::env::temp_dir().join(format!("byteon-scan-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("inner")).unwrap();
        std::fs::write(base.join("a.bin"), vec![0u8; 100]).unwrap();
        std::fs::write(base.join("inner").join("b.bin"), vec![0u8; 300]).unwrap();

        let handle = start(base.clone());
        let mut result = None;
        for _ in 0..200 {
            if !handle.progress().active {
                result = handle.take_result();
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let result = result.expect("scan result");
        assert_eq!(result.root.size, 400);
        assert_eq!(result.root.files, 2);
        assert_eq!(result.root.dirs, 2);
        assert_eq!(result.root.children[0].name, "inner");
        assert_eq!(result.root.children[1].name, "a.bin");

        let target = base.join("a.bin");
        delete_path(&target, false).unwrap();
        assert!(!target.exists());
        let _ = std::fs::remove_dir_all(&base);
    }
}
