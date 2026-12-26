use super::wide;
use crate::model::{ProcessEntry, ProcessSnapshot};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::time::Instant;
use windows::core::{PCSTR, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
    TH32CS_SNAPPROCESS,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, GetProcessIoCounters, GetProcessTimes, OpenProcess, QueryFullProcessImageNameW,
    SetPriorityClass, TerminateProcess, ABOVE_NORMAL_PRIORITY_CLASS, BELOW_NORMAL_PRIORITY_CLASS,
    HIGH_PRIORITY_CLASS, IO_COUNTERS, NORMAL_PRIORITY_CLASS, PROCESS_ACCESS_RIGHTS,
    PROCESS_CREATION_FLAGS, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SET_INFORMATION, PROCESS_SUSPEND_RESUME, PROCESS_TERMINATE, PROCESS_VM_READ,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcessSortBy {
    Cpu,
    Memory,
    DiskIo,
    Name,
    Pid,
}

impl ProcessSortBy {
    pub const ALL: [ProcessSortBy; 5] = [
        ProcessSortBy::Cpu,
        ProcessSortBy::Memory,
        ProcessSortBy::DiskIo,
        ProcessSortBy::Name,
        ProcessSortBy::Pid,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ProcessSortBy::Cpu => "CPU %",
            ProcessSortBy::Memory => "Memory",
            ProcessSortBy::DiskIo => "Disk I/O",
            ProcessSortBy::Name => "Name",
            ProcessSortBy::Pid => "PID",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriorityChoice {
    BelowNormal,
    Normal,
    AboveNormal,
    High,
}

impl PriorityChoice {
    pub const ALL: [PriorityChoice; 4] = [
        PriorityChoice::BelowNormal,
        PriorityChoice::Normal,
        PriorityChoice::AboveNormal,
        PriorityChoice::High,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PriorityChoice::BelowNormal => "Below normal",
            PriorityChoice::Normal => "Normal",
            PriorityChoice::AboveNormal => "Above normal",
            PriorityChoice::High => "High",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ProcessGroup {
    pub group_key: String,
    pub display_name: String,
    pub exe_name: String,
    pub primary_exe_path: String,
    pub primary_pid: u32,
    pub total_cpu_pct: f64,
    pub total_working_set_bytes: u64,
    pub total_private_bytes: u64,
    pub total_io_read_bytes_per_sec: f64,
    pub total_io_write_bytes_per_sec: f64,
    pub total_threads: u32,
    pub members: Vec<ProcessEntry>,
}

fn filetime_to_u64(ft: &FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64
}

pub fn friendly_app_name(exe_name: &str) -> String {
    if exe_name.len() > 4 && exe_name[exe_name.len() - 4..].eq_ignore_ascii_case(".exe") {
        exe_name[..exe_name.len() - 4].to_string()
    } else {
        exe_name.to_string()
    }
}

pub fn matches_query(entry: &ProcessEntry, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    entry.name.to_lowercase().contains(&q)
        || friendly_app_name(&entry.name).to_lowercase().contains(&q)
        || entry.exe_path.to_lowercase().contains(&q)
        || entry.pid.to_string().contains(&q)
}

fn compare_groups(a: &ProcessGroup, b: &ProcessGroup, by: ProcessSortBy) -> Ordering {
    let primary = match by {
        ProcessSortBy::Cpu => a
            .total_cpu_pct
            .partial_cmp(&b.total_cpu_pct)
            .unwrap_or(Ordering::Equal)
            .then_with(|| a.total_working_set_bytes.cmp(&b.total_working_set_bytes)),
        ProcessSortBy::Memory => a.total_working_set_bytes.cmp(&b.total_working_set_bytes),
        ProcessSortBy::DiskIo => {
            let io_a = a.total_io_read_bytes_per_sec + a.total_io_write_bytes_per_sec;
            let io_b = b.total_io_read_bytes_per_sec + b.total_io_write_bytes_per_sec;
            io_a.partial_cmp(&io_b)
                .unwrap_or(Ordering::Equal)
                .then_with(|| {
                    a.total_cpu_pct
                        .partial_cmp(&b.total_cpu_pct)
                        .unwrap_or(Ordering::Equal)
                })
        }
        ProcessSortBy::Name => a
            .display_name
            .to_lowercase()
            .cmp(&b.display_name.to_lowercase()),
        ProcessSortBy::Pid => a.primary_pid.cmp(&b.primary_pid),
    };
    primary.then_with(|| {
        a.display_name
            .to_lowercase()
            .cmp(&b.display_name.to_lowercase())
    })
}

pub fn group_processes(
    list: &[ProcessEntry],
    by: ProcessSortBy,
    descending: bool,
) -> Vec<ProcessGroup> {
    let mut key_to_idx: HashMap<String, usize> = HashMap::new();
    let mut groups: Vec<ProcessGroup> = Vec::with_capacity(list.len() / 2 + 1);

    for entry in list {
        let mut key = entry.name.to_lowercase();
        if key.is_empty() {
            key = "unknown".to_string();
        }
        if let Some(&idx) = key_to_idx.get(&key) {
            groups[idx].members.push(entry.clone());
        } else {
            let idx = groups.len();
            key_to_idx.insert(key.clone(), idx);
            groups.push(ProcessGroup {
                group_key: key,
                display_name: friendly_app_name(&entry.name),
                exe_name: entry.name.clone(),
                primary_exe_path: String::new(),
                primary_pid: entry.pid,
                total_cpu_pct: 0.0,
                total_working_set_bytes: 0,
                total_private_bytes: 0,
                total_io_read_bytes_per_sec: 0.0,
                total_io_write_bytes_per_sec: 0.0,
                total_threads: 0,
                members: vec![entry.clone()],
            });
        }
    }

    for group in groups.iter_mut() {
        let pids: HashSet<u32> = group.members.iter().map(|m| m.pid).collect();
        let mut sum_cpu = 0.0;
        let mut root_candidate: Option<&ProcessEntry> = None;
        let mut fallback: Option<&ProcessEntry> = None;

        for member in &group.members {
            sum_cpu += member.cpu_pct;
            group.total_working_set_bytes += member.working_set_bytes;
            group.total_private_bytes += member.private_bytes;
            group.total_io_read_bytes_per_sec += member.io_read_bytes_per_sec;
            group.total_io_write_bytes_per_sec += member.io_write_bytes_per_sec;
            group.total_threads = group.total_threads.saturating_add(member.thread_count);
            if group.primary_exe_path.is_empty() && !member.exe_path.is_empty() {
                group.primary_exe_path = member.exe_path.clone();
            }
            let is_root = !pids.contains(&member.parent_pid);
            if is_root && root_candidate.map_or(true, |c| member.pid < c.pid) {
                root_candidate = Some(member);
            }
            if fallback.map_or(true, |c| member.pid < c.pid) {
                fallback = Some(member);
            }
        }

        if let Some(primary) = root_candidate.or(fallback) {
            group.primary_pid = primary.pid;
            if !primary.exe_path.is_empty() {
                group.primary_exe_path = primary.exe_path.clone();
            }
        }
        group.total_cpu_pct = sum_cpu.clamp(0.0, 100.0);

        let primary_pid = group.primary_pid;
        group.members.sort_by(|a, b| {
            let a_primary = a.pid == primary_pid;
            let b_primary = b.pid == primary_pid;
            b_primary
                .cmp(&a_primary)
                .then_with(|| b.cpu_pct.partial_cmp(&a.cpu_pct).unwrap_or(Ordering::Equal))
                .then_with(|| b.working_set_bytes.cmp(&a.working_set_bytes))
                .then_with(|| a.pid.cmp(&b.pid))
        });
    }

    groups.sort_by(|a, b| {
        let ord = compare_groups(a, b, by);
        if descending {
            ord.reverse()
        } else {
            ord
        }
    });
    groups
}

pub fn sort_processes(list: &mut [ProcessEntry], by: ProcessSortBy, descending: bool) {
    list.sort_by(|a, b| {
        let primary = match by {
            ProcessSortBy::Cpu => a
                .cpu_pct
                .partial_cmp(&b.cpu_pct)
                .unwrap_or(Ordering::Equal)
                .then_with(|| a.working_set_bytes.cmp(&b.working_set_bytes)),
            ProcessSortBy::Memory => a.working_set_bytes.cmp(&b.working_set_bytes),
            ProcessSortBy::DiskIo => {
                let io_a = a.io_read_bytes_per_sec + a.io_write_bytes_per_sec;
                let io_b = b.io_read_bytes_per_sec + b.io_write_bytes_per_sec;
                io_a.partial_cmp(&io_b)
                    .unwrap_or(Ordering::Equal)
                    .then_with(|| a.cpu_pct.partial_cmp(&b.cpu_pct).unwrap_or(Ordering::Equal))
            }
            ProcessSortBy::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            ProcessSortBy::Pid => a.pid.cmp(&b.pid),
        };
        let ord = primary.then_with(|| a.pid.cmp(&b.pid));
        if descending {
            ord.reverse()
        } else {
            ord
        }
    });
}

fn friendly_error(error: &windows::core::Error) -> String {
    match error.code().0 as u32 {
        0x8007_0005 => "Access denied (elevated or protected process).".to_string(),
        _ => error.to_string(),
    }
}

pub fn current_pid() -> u32 {
    unsafe { GetCurrentProcessId() }
}

fn is_protected_pid(pid: u32) -> bool {
    pid == 0 || pid == 4 || pid == current_pid()
}

pub fn terminate_process(pid: u32) -> Result<(), String> {
    if pid == 0 || pid == 4 {
        return Err("Cannot end a critical Windows kernel process.".to_string());
    }
    if pid == current_pid() {
        return Err("Use Exit to close ByteOn-RS itself.".to_string());
    }
    unsafe {
        let handle = OpenProcess(PROCESS_TERMINATE, false, pid).map_err(|e| friendly_error(&e))?;
        let result = TerminateProcess(handle, 1).map_err(|e| friendly_error(&e));
        let _ = CloseHandle(handle);
        result
    }
}

/// End each process once. Already-exited processes are reported as errors and
/// do not stop the remaining attempts.
pub fn terminate_pids(pids: &[u32]) -> (u32, u32, String) {
    let mut ended = 0u32;
    let mut failed = 0u32;
    let mut last_error = String::new();
    let mut seen = HashSet::new();
    for &pid in pids {
        if !seen.insert(pid) {
            continue;
        }
        match terminate_process(pid) {
            Ok(()) => ended += 1,
            Err(err) => {
                failed += 1;
                last_error = err;
            }
        }
    }
    let summary = if ended > 0 && failed == 0 {
        format!("Ended {ended} process(es).")
    } else if ended > 0 {
        format!("Ended {ended} process(es); {failed} could not be closed. {last_error}")
    } else if !last_error.is_empty() {
        last_error
    } else {
        "No processes were ended.".to_string()
    };
    (ended, failed, summary)
}

pub fn set_priority(pid: u32, priority: PriorityChoice) -> Result<(), String> {
    if is_protected_pid(pid) {
        return Err("Cannot change priority of this process.".to_string());
    }
    let class: PROCESS_CREATION_FLAGS = match priority {
        PriorityChoice::BelowNormal => BELOW_NORMAL_PRIORITY_CLASS,
        PriorityChoice::Normal => NORMAL_PRIORITY_CLASS,
        PriorityChoice::AboveNormal => ABOVE_NORMAL_PRIORITY_CLASS,
        PriorityChoice::High => HIGH_PRIORITY_CLASS,
    };
    unsafe {
        let access = PROCESS_ACCESS_RIGHTS(
            PROCESS_SET_INFORMATION.0 | PROCESS_QUERY_LIMITED_INFORMATION.0,
        );
        let handle = OpenProcess(access, false, pid).map_err(|e| friendly_error(&e))?;
        let result = SetPriorityClass(handle, class).map_err(|e| friendly_error(&e));
        let _ = CloseHandle(handle);
        result
    }
}

type NtSuspendResumeFn = unsafe extern "system" fn(HANDLE) -> i32;

pub fn suspend_or_resume(pid: u32, suspend: bool) -> Result<(), String> {
    if pid == 0 || pid == 4 {
        return Err("Cannot suspend or resume a critical Windows kernel process.".to_string());
    }
    if pid == current_pid() {
        return Err("Cannot suspend ByteOn-RS itself.".to_string());
    }
    unsafe {
        let ntdll_name = wide("ntdll.dll");
        let ntdll = GetModuleHandleW(PCWSTR(ntdll_name.as_ptr()))
            .map_err(|e| format!("ntdll.dll not found: {e}"))?;
        let symbol: &[u8] = if suspend {
            b"NtSuspendProcess\0"
        } else {
            b"NtResumeProcess\0"
        };
        let proc = GetProcAddress(ntdll, PCSTR(symbol.as_ptr()))
            .ok_or_else(|| "Suspend/resume API is unavailable on this version of Windows.".to_string())?;
        let func: NtSuspendResumeFn = std::mem::transmute(proc);
        let handle = OpenProcess(PROCESS_SUSPEND_RESUME, false, pid).map_err(|e| friendly_error(&e))?;
        let status = func(handle);
        let _ = CloseHandle(handle);
        if status < 0 {
            Err(format!(
                "Failed to {} process (NTSTATUS 0x{:08X}).",
                if suspend { "suspend" } else { "resume" },
                status as u32
            ))
        } else {
            Ok(())
        }
    }
}

#[derive(Default)]
struct PrevCounters {
    proc_time_100ns: u64,
    io_read_bytes: u64,
    io_write_bytes: u64,
    cached_path: String,
}

pub struct ProcessMonitor {
    prev: HashMap<u32, PrevCounters>,
    last: Instant,
    logical_cores: u32,
}

impl ProcessMonitor {
    pub fn new() -> Self {
        let logical = std::thread::available_parallelism()
            .map(|n| n.get() as u32)
            .unwrap_or(1)
            .max(1);
        Self {
            prev: HashMap::new(),
            last: Instant::now(),
            logical_cores: logical,
        }
    }

    #[allow(dead_code)]
    pub fn reinit(&mut self) {
        self.prev.clear();
        self.last = Instant::now();
    }

    pub fn sample(&mut self, out: &mut ProcessSnapshot) {
        out.processes.clear();
        out.total_processes = 0;
        out.total_threads = 0;

        let now = Instant::now();
        let mut dt = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        if dt < 0.05 {
            dt = 1.0;
        }

        unsafe {
            let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
                return;
            };
            let mut pe = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut alive: HashSet<u32> = HashSet::with_capacity(self.prev.len() + 32);
            if Process32FirstW(snapshot, &mut pe).is_ok() {
                loop {
                    let pid = pe.th32ProcessID;
                    out.total_processes = out.total_processes.saturating_add(1);
                    out.total_threads = out.total_threads.saturating_add(pe.cntThreads);
                    if pid == 0 {
                        if Process32NextW(snapshot, &mut pe).is_err() {
                            break;
                        }
                        continue;
                    }
                    alive.insert(pid);

                    let name_end = pe
                        .szExeFile
                        .iter()
                        .position(|&u| u == 0)
                        .unwrap_or(pe.szExeFile.len());
                    let name = String::from_utf16_lossy(&pe.szExeFile[..name_end]);
                    let mut entry = ProcessEntry {
                        pid,
                        parent_pid: pe.th32ParentProcessID,
                        name,
                        thread_count: pe.cntThreads,
                        ..Default::default()
                    };

                    let prev = self.prev.entry(pid).or_default();
                    entry.exe_path = prev.cached_path.clone();

                    let query_access =
                        PROCESS_ACCESS_RIGHTS(PROCESS_QUERY_LIMITED_INFORMATION.0 | PROCESS_VM_READ.0);
                    if let Ok(handle) = OpenProcess(query_access, false, pid) {
                        if prev.cached_path.is_empty() {
                            let mut buf = [0u16; 520];
                            let mut len = buf.len() as u32;
                            if QueryFullProcessImageNameW(
                                handle,
                                PROCESS_NAME_FORMAT(0),
                                PWSTR(buf.as_mut_ptr()),
                                &mut len,
                            )
                            .is_ok()
                            {
                                prev.cached_path = String::from_utf16_lossy(&buf[..len as usize]);
                            }
                        }
                        entry.exe_path = prev.cached_path.clone();

                        let mut pmc = PROCESS_MEMORY_COUNTERS {
                            cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                            ..Default::default()
                        };
                        if GetProcessMemoryInfo(handle, &mut pmc, pmc.cb).is_ok() {
                            entry.working_set_bytes = pmc.WorkingSetSize as u64;
                            entry.private_bytes = pmc.PagefileUsage as u64;
                        }

                        let mut create = FILETIME::default();
                        let mut exit = FILETIME::default();
                        let mut kernel = FILETIME::default();
                        let mut user = FILETIME::default();
                        if GetProcessTimes(handle, &mut create, &mut exit, &mut kernel, &mut user)
                            .is_ok()
                        {
                            let total = filetime_to_u64(&kernel).saturating_add(filetime_to_u64(&user));
                            if prev.proc_time_100ns > 0 && total >= prev.proc_time_100ns {
                                let sec_cpu = (total - prev.proc_time_100ns) as f64 / 10_000_000.0;
                                entry.cpu_pct = ((sec_cpu / (dt * self.logical_cores as f64)) * 100.0)
                                    .clamp(0.0, 100.0);
                            }
                            prev.proc_time_100ns = total;
                        }

                        let mut io = IO_COUNTERS::default();
                        if GetProcessIoCounters(handle, &mut io).is_ok() {
                            if prev.io_read_bytes > 0 && io.ReadTransferCount >= prev.io_read_bytes {
                                entry.io_read_bytes_per_sec =
                                    (io.ReadTransferCount - prev.io_read_bytes) as f64 / dt;
                            }
                            if prev.io_write_bytes > 0
                                && io.WriteTransferCount >= prev.io_write_bytes
                            {
                                entry.io_write_bytes_per_sec =
                                    (io.WriteTransferCount - prev.io_write_bytes) as f64 / dt;
                            }
                            prev.io_read_bytes = io.ReadTransferCount;
                            prev.io_write_bytes = io.WriteTransferCount;
                        }
                        let _ = CloseHandle(handle);
                    }

                    out.processes.push(entry);
                    if Process32NextW(snapshot, &mut pe).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snapshot);
            self.prev.retain(|pid, _| alive.contains(pid));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(pid: u32, parent: u32, name: &str, cpu: f64, mem: u64) -> ProcessEntry {
        ProcessEntry {
            pid,
            parent_pid: parent,
            name: name.to_string(),
            cpu_pct: cpu,
            working_set_bytes: mem,
            thread_count: 1,
            ..Default::default()
        }
    }

    #[test]
    fn friendly_names_strip_exe() {
        assert_eq!(friendly_app_name("chrome.exe"), "chrome");
        assert_eq!(friendly_app_name("CHROME.EXE"), "CHROME");
        assert_eq!(friendly_app_name("System"), "System");
    }

    #[test]
    fn search_matches_name_path_and_pid() {
        let mut e = entry(4321, 0, "chrome.exe", 1.0, 100);
        e.exe_path = "C:\\Program Files\\Google\\Chrome\\chrome.exe".to_string();
        assert!(matches_query(&e, "  "));
        assert!(matches_query(&e, "chrome"));
        assert!(matches_query(&e, "google"));
        assert!(matches_query(&e, "432"));
        assert!(!matches_query(&e, "firefox"));
    }

    #[test]
    fn groups_sum_members_and_pick_root_pid() {
        let list = vec![
            entry(200, 100, "chrome.exe", 10.0, 400),
            entry(100, 50, "chrome.exe", 2.0, 100),
            entry(300, 100, "chrome.exe", 3.0, 200),
            entry(50, 1, "explorer.exe", 1.0, 50),
        ];
        let groups = group_processes(&list, ProcessSortBy::Cpu, true);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].display_name, "chrome");
        assert_eq!(groups[0].members.len(), 3);
        assert_eq!(groups[0].primary_pid, 100);
        assert_eq!(groups[0].primary_exe_path, "");
        assert!((groups[0].total_cpu_pct - 15.0).abs() < 0.001);
        assert_eq!(groups[0].total_working_set_bytes, 700);
        assert_eq!(groups[0].total_threads, 3);
        assert_eq!(groups[0].members[0].pid, 100);
    }

    #[test]
    fn group_cpu_is_capped_at_100() {
        let list = vec![
            entry(1, 0, "busy.exe", 80.0, 10),
            entry(2, 1, "busy.exe", 80.0, 10),
        ];
        let groups = group_processes(&list, ProcessSortBy::Cpu, true);
        assert_eq!(groups[0].total_cpu_pct, 100.0);
    }

    #[test]
    fn sorts_ascending_and_descending() {
        let list = vec![
            entry(1, 0, "a.exe", 5.0, 500),
            entry(2, 0, "b.exe", 15.0, 100),
            entry(3, 0, "c.exe", 1.0, 900),
        ];
        let mut by_mem = list.clone();
        sort_processes(&mut by_mem, ProcessSortBy::Memory, true);
        assert_eq!(by_mem.iter().map(|e| e.pid).collect::<Vec<_>>(), vec![3, 1, 2]);
        let mut by_cpu = list.clone();
        sort_processes(&mut by_cpu, ProcessSortBy::Cpu, false);
        assert_eq!(by_cpu.iter().map(|e| e.pid).collect::<Vec<_>>(), vec![3, 1, 2]);

        let groups = group_processes(&list, ProcessSortBy::Name, true);
        assert_eq!(groups.iter().map(|g| g.display_name.as_str()).collect::<Vec<_>>(), vec!["c", "b", "a"]);
    }
}
