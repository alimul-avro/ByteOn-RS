use super::pdh::PdhQuery;
use super::wide;
use crate::model::{StorageSnapshot, StorageVolumeInfo};
use windows::core::PCWSTR;
use windows::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDriveStringsW, GetVolumeInformationW,
};

const DRIVE_FIXED: u32 = 3;

fn utf16_to_string(units: &[u16]) -> String {
    let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
    String::from_utf16_lossy(&units[..end])
}

pub struct StorageMonitor {
    pdh: Option<PdhQuery>,
}

impl StorageMonitor {
    pub fn new() -> Self {
        Self {
            pdh: PdhQuery::new(&[
                "\\PhysicalDisk(_Total)\\% Disk Time",
                "\\PhysicalDisk(_Total)\\Disk Read Bytes/sec",
                "\\PhysicalDisk(_Total)\\Disk Write Bytes/sec",
            ]),
        }
    }

    #[allow(dead_code)]
    pub fn reinit(&mut self) {
        self.pdh = PdhQuery::new(&[
            "\\PhysicalDisk(_Total)\\% Disk Time",
            "\\PhysicalDisk(_Total)\\Disk Read Bytes/sec",
            "\\PhysicalDisk(_Total)\\Disk Write Bytes/sec",
        ]);
    }

    pub fn sample(&mut self, out: &mut StorageSnapshot) {
        out.volumes.clear();
        out.total_capacity_bytes = 0;
        out.total_free_bytes = 0;
        out.primary_temp_c = None;

        let mut buf = vec![0u16; 512];
        let len = unsafe { GetLogicalDriveStringsW(Some(&mut buf)) } as usize;
        if len > 0 {
            let mut start = 0usize;
            while start < len.min(buf.len()) {
                let end = buf[start..]
                    .iter()
                    .position(|&u| u == 0)
                    .map(|p| start + p)
                    .unwrap_or(len);
                if end <= start {
                    break;
                }
                let root_units = &buf[start..end];
                let root = String::from_utf16_lossy(root_units);
                let mut root_wide = root_units.to_vec();
                root_wide.push(0);
                if unsafe { GetDriveTypeW(PCWSTR(root_wide.as_ptr())) } == DRIVE_FIXED {
                    let mut free_avail = 0u64;
                    let mut total = 0u64;
                    let mut total_free = 0u64;
                    let ok = unsafe {
                        GetDiskFreeSpaceExW(
                            PCWSTR(root_wide.as_ptr()),
                            Some(&mut free_avail),
                            Some(&mut total),
                            Some(&mut total_free),
                        )
                    }
                    .is_ok();
                    if ok && total > 0 {
                        let mut label_buf = vec![0u16; 261];
                        let mut fs_buf = vec![0u16; 64];
                        let mut label = String::new();
                        let mut file_system = String::new();
                        if unsafe {
                            GetVolumeInformationW(
                                PCWSTR(root_wide.as_ptr()),
                                Some(&mut label_buf),
                                None,
                                None,
                                None,
                                Some(&mut fs_buf),
                            )
                        }
                        .is_ok()
                        {
                            label = utf16_to_string(&label_buf);
                            file_system = utf16_to_string(&fs_buf);
                        }
                        let used = total.saturating_sub(total_free);
                        out.volumes.push(StorageVolumeInfo {
                            root_path: root,
                            label,
                            file_system,
                            total_bytes: total,
                            free_bytes: total_free,
                            used_bytes: used,
                            used_pct: ((used as f64 / total as f64) * 100.0).clamp(0.0, 100.0),
                        });
                        out.total_capacity_bytes = out.total_capacity_bytes.saturating_add(total);
                        out.total_free_bytes = out.total_free_bytes.saturating_add(total_free);
                    }
                }
                start = end + 1;
            }
        }

        if let Some(pdh) = self.pdh.as_mut() {
            if pdh.collect() {
                if let Some(v) = pdh.scalar(0) {
                    out.active_time_pct = v.clamp(0.0, 100.0);
                }
                if let Some(v) = pdh.scalar(1) {
                    out.read_bytes_per_sec = v.max(0.0);
                }
                if let Some(v) = pdh.scalar(2) {
                    out.write_bytes_per_sec = v.max(0.0);
                }
            }
        }
    }
}

#[allow(dead_code)]
fn _wide_helper(s: &str) -> Vec<u16> {
    wide(s)
}
