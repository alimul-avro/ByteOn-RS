use super::pdh::PdhQuery;
use super::wide;
use crate::model::CpuSnapshot;
use windows::core::{PCSTR, PCWSTR};
use windows::Win32::Foundation::{ERROR_SUCCESS, FILETIME};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Power::{
    CallNtPowerInformation, ProcessorInformation, PROCESSOR_POWER_INFORMATION,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
    REG_VALUE_TYPE,
};
use windows::Win32::System::SystemInformation::{
    GetLogicalProcessorInformation, GetSystemInfo, RelationProcessorCore, SYSTEM_INFO,
    SYSTEM_LOGICAL_PROCESSOR_INFORMATION,
};
use windows::Win32::System::Threading::GetSystemTimes;

fn filetime_to_u64(ft: &FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64
}

pub fn compute_utilization(
    prev: Option<(u64, u64, u64)>,
    idle: u64,
    kernel: u64,
    user: u64,
) -> f64 {
    let Some((prev_idle, prev_kernel, prev_user)) = prev else {
        return 0.0;
    };
    let d_idle = idle.saturating_sub(prev_idle);
    let d_total = kernel.saturating_sub(prev_kernel) + user.saturating_sub(prev_user);
    if d_total == 0 {
        return 0.0;
    }
    let busy = d_total.saturating_sub(d_idle.min(d_total));
    ((busy as f64 / d_total as f64) * 100.0).clamp(0.0, 100.0)
}

fn read_cpu_name() -> String {
    unsafe {
        let key = wide("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0");
        let value = wide("ProcessorNameString");
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(key.as_ptr()),
            0,
            KEY_READ,
            &mut hkey,
        ) != ERROR_SUCCESS
        {
            return "Processor".to_string();
        }
        let mut buf = vec![0u8; 512];
        let mut size = buf.len() as u32;
        let mut ty = REG_VALUE_TYPE(0);
        let status = RegQueryValueExW(
            hkey,
            PCWSTR(value.as_ptr()),
            None,
            Some(&mut ty),
            Some(buf.as_mut_ptr()),
            Some(&mut size),
        );
        let _ = RegCloseKey(hkey);
        if status != ERROR_SUCCESS || size < 2 {
            return "Processor".to_string();
        }
        let units: Vec<u16> = buf[..size as usize]
            .chunks_exact(2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .take_while(|u| *u != 0)
            .collect();
        let name = String::from_utf16_lossy(&units);
        let name = name.trim();
        if name.is_empty() {
            "Processor".to_string()
        } else {
            name.to_string()
        }
    }
}

fn count_physical_cores() -> u32 {
    unsafe {
        let mut len = 0u32;
        let _ = GetLogicalProcessorInformation(None, &mut len);
        if len == 0 {
            return 0;
        }
        let count = len as usize / std::mem::size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>();
        if count == 0 {
            return 0;
        }
        let mut buf = vec![SYSTEM_LOGICAL_PROCESSOR_INFORMATION::default(); count];
        let mut got = len;
        if GetLogicalProcessorInformation(Some(buf.as_mut_ptr()), &mut got).is_err() {
            return 0;
        }
        let n = (got as usize / std::mem::size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>()).min(count);
        buf[..n]
            .iter()
            .filter(|info| info.Relationship == RelationProcessorCore)
            .count() as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ProcessorPerfInfo {
    idle_time: i64,
    kernel_time: i64,
    user_time: i64,
    dpc_time: i64,
    interrupt_time: i64,
    interrupt_count: u32,
}

type NtQuerySystemInformationFn =
    unsafe extern "system" fn(u32, *mut core::ffi::c_void, u32, *mut u32) -> i32;

fn nt_query_system_information() -> Option<NtQuerySystemInformationFn> {
    unsafe {
        let ntdll_name = wide("ntdll.dll");
        let ntdll = GetModuleHandleW(PCWSTR(ntdll_name.as_ptr())).ok()?;
        let proc = GetProcAddress(ntdll, PCSTR(b"NtQuerySystemInformation\0".as_ptr()))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            NtQuerySystemInformationFn,
        >(proc))
    }
}

pub struct CpuMonitor {
    model_name: String,
    physical_cores: u32,
    logical_cores: u32,
    prev_total: Option<(u64, u64, u64)>,
    prev_per_core: Vec<(i64, i64, i64)>,
    thermal: Option<PdhQuery>,
    temp_cooldown: u8,
    cached_temp: Option<f64>,
}

impl CpuMonitor {
    pub fn new() -> Self {
        let logical = unsafe {
            let mut si = SYSTEM_INFO::default();
            GetSystemInfo(&mut si);
            si.dwNumberOfProcessors.max(1)
        };
        Self {
            model_name: read_cpu_name(),
            physical_cores: count_physical_cores().max(1),
            logical_cores: logical,
            prev_total: None,
            prev_per_core: Vec::new(),
            thermal: PdhQuery::new(&["\\Thermal Zone Information(*)\\Temperature"]),
            temp_cooldown: 0,
            cached_temp: None,
        }
    }

    #[allow(dead_code)]
    pub fn reinit(&mut self) {
        self.prev_total = None;
        self.prev_per_core.clear();
        self.temp_cooldown = 0;
    }

    pub fn sample(&mut self, out: &mut CpuSnapshot) {
        out.model_name = self.model_name.clone();
        out.physical_cores = self.physical_cores;
        out.logical_cores = self.logical_cores;

        unsafe {
            let mut idle_ft = FILETIME::default();
            let mut kernel_ft = FILETIME::default();
            let mut user_ft = FILETIME::default();
            if GetSystemTimes(Some(&mut idle_ft), Some(&mut kernel_ft), Some(&mut user_ft)).is_ok()
            {
                let idle = filetime_to_u64(&idle_ft);
                let kernel = filetime_to_u64(&kernel_ft);
                let user = filetime_to_u64(&user_ft);
                out.utilization_pct = compute_utilization(self.prev_total, idle, kernel, user);
                self.prev_total = Some((idle, kernel, user));
            }
        }

        // Per-core utilization via NtQuerySystemInformation(SystemProcessorPerformanceInformation).
        if let Some(query) = nt_query_system_information() {
            let n = self.logical_cores as usize;
            let mut info = vec![ProcessorPerfInfo::default(); n];
            let mut ret_len = 0u32;
            let bytes = (info.len() * std::mem::size_of::<ProcessorPerfInfo>()) as u32;
            let status = unsafe {
                query(
                    8,
                    info.as_mut_ptr() as *mut core::ffi::c_void,
                    bytes,
                    &mut ret_len,
                )
            };
            if status >= 0 {
                let count = (ret_len as usize / std::mem::size_of::<ProcessorPerfInfo>()).min(n);
                info.truncate(count);
                out.per_core_pct = vec![0.0; count];
                if self.prev_per_core.len() != count {
                    self.prev_per_core = info
                        .iter()
                        .map(|p| (p.idle_time, p.kernel_time, p.user_time))
                        .collect();
                } else {
                    for (i, p) in info.iter().enumerate() {
                        let prev = self.prev_per_core[i];
                        let d_idle = p.idle_time.saturating_sub(prev.0);
                        let d_total = p.kernel_time.saturating_sub(prev.1) + p.user_time.saturating_sub(prev.2);
                        if d_total > 0 {
                            let busy = d_total.saturating_sub(d_idle.min(d_total));
                            out.per_core_pct[i] =
                                ((busy as f64 / d_total as f64) * 100.0).clamp(0.0, 100.0);
                        }
                        self.prev_per_core[i] = (p.idle_time, p.kernel_time, p.user_time);
                    }
                }
            }
        }

        // Real-time CPU frequency via CallNtPowerInformation.
        let n = self.logical_cores as usize;
        if n > 0 {
            let mut ppi = vec![PROCESSOR_POWER_INFORMATION::default(); n];
            let status = unsafe {
                CallNtPowerInformation(
                    ProcessorInformation,
                    None,
                    0,
                    Some(ppi.as_mut_ptr() as *mut core::ffi::c_void),
                    (n * std::mem::size_of::<PROCESSOR_POWER_INFORMATION>()) as u32,
                )
            };
            if status.0 >= 0 {
                let mut sum_current = 0.0;
                let mut max_base = 0.0f64;
                out.per_core_mhz.clear();
                for p in &ppi {
                    let mhz = p.CurrentMhz as f64;
                    out.per_core_mhz.push(mhz);
                    sum_current += mhz;
                    max_base = max_base.max(p.MaxMhz as f64);
                }
                out.frequency_mhz = sum_current / n as f64;
                out.base_frequency_mhz = max_base;
            }
        }

        // Optional thermal-zone temperature. Never fabricated.
        if self.temp_cooldown == 0 {
            self.cached_temp = None;
            if let Some(q) = self.thermal.as_mut() {
                if q.collect() {
                    let mut best: Option<f64> = None;
                    for (_, kelvin) in q.array(0) {
                        let c = kelvin - 273.15;
                        if c > 0.0 && c < 130.0 {
                            best = Some(best.map_or(c, |b: f64| b.max(c)));
                        }
                    }
                    self.cached_temp = best;
                }
            }
            self.temp_cooldown = 2;
        } else {
            self.temp_cooldown -= 1;
        }
        out.temperature_c = self.cached_temp;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_sample_has_no_utilization() {
        assert_eq!(compute_utilization(None, 100, 200, 100), 0.0);
    }

    #[test]
    fn computes_busy_fraction() {
        // kernel includes idle time: idle 1000, kernel delta 1000, user delta 1000 -> 50% busy.
        let u = compute_utilization(Some((0, 1000, 1000)), 1000, 2000, 2000);
        assert!((u - 50.0).abs() < 0.001);
    }

    #[test]
    fn idle_cpu_is_zero_and_clamped() {
        let u = compute_utilization(Some((0, 0, 0)), 1000, 1000, 0);
        assert_eq!(u, 0.0);
        let full = compute_utilization(Some((0, 0, 0)), 0, 1000, 1000);
        assert!((full - 100.0).abs() < 0.001);
    }
}
