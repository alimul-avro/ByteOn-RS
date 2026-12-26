use crate::model::MemorySnapshot;
use windows::Win32::System::ProcessStatus::{GetPerformanceInfo, PERFORMANCE_INFORMATION};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

pub struct MemoryMonitor;

impl MemoryMonitor {
    pub fn new() -> Self {
        Self
    }

    pub fn sample(&mut self, out: &mut MemorySnapshot) {
        unsafe {
            let mut ms = MEMORYSTATUSEX {
                dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
                ..Default::default()
            };
            if GlobalMemoryStatusEx(&mut ms).is_ok() {
                out.total_bytes = ms.ullTotalPhys;
                out.available_bytes = ms.ullAvailPhys;
                out.used_bytes = ms.ullTotalPhys.saturating_sub(ms.ullAvailPhys);
                out.utilization_pct = ms.dwMemoryLoad as f64;
            }

            let mut pi = PERFORMANCE_INFORMATION {
                cb: std::mem::size_of::<PERFORMANCE_INFORMATION>() as u32,
                ..Default::default()
            };
            if GetPerformanceInfo(&mut pi, pi.cb).is_ok() {
                let page = pi.PageSize as u64;
                out.commit_total_bytes = (pi.CommitLimit as u64).saturating_mul(page);
                out.commit_used_bytes = (pi.CommitTotal as u64).saturating_mul(page);
            }
        }
    }
}
