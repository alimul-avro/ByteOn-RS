use super::pdh::PdhQuery;
use super::wide;
use crate::model::{GpuDeviceSnapshot, GpuSnapshot};
use std::collections::HashMap;
use std::ffi::c_void;
use windows::core::{Interface, PCSTR, PCWSTR};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIFactory4, IDXGIAdapter3, DXGI_ADAPTER_FLAG_SOFTWARE,
    DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL,
    DXGI_QUERY_VIDEO_MEMORY_INFO,
};
use windows::Win32::Foundation::FreeLibrary;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

type NvmlInitFn = unsafe extern "C" fn() -> i32;
type NvmlShutdownFn = unsafe extern "C" fn() -> i32;
type NvmlCountFn = unsafe extern "C" fn(*mut u32) -> i32;
type NvmlHandleFn = unsafe extern "C" fn(u32, *mut *mut c_void) -> i32;
type NvmlNameFn = unsafe extern "C" fn(*mut c_void, *mut i8, u32) -> i32;
type NvmlTempFn = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;
type NvmlClockFn = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;
type NvmlUtilFn = unsafe extern "C" fn(*mut c_void, *mut NvmlUtilization) -> i32;
type NvmlMemFn = unsafe extern "C" fn(*mut c_void, *mut NvmlMemory) -> i32;
type NvmlPowerFn = unsafe extern "C" fn(*mut c_void, *mut u32) -> i32;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct NvmlUtilization {
    gpu: u32,
    memory: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct NvmlMemory {
    total: u64,
    free: u64,
    used: u64,
}

struct Nvml {
    lib: windows::Win32::Foundation::HMODULE,
    shutdown: Option<NvmlShutdownFn>,
    device_get_count: NvmlCountFn,
    device_get_handle: NvmlHandleFn,
    device_get_name: Option<NvmlNameFn>,
    device_get_temp: Option<NvmlTempFn>,
    device_get_clock: Option<NvmlClockFn>,
    device_get_util: Option<NvmlUtilFn>,
    device_get_mem: Option<NvmlMemFn>,
    device_get_power: Option<NvmlPowerFn>,
    device_get_power_limit: Option<NvmlPowerFn>,
}

unsafe fn load_symbol<T: Copy>(
    lib: windows::Win32::Foundation::HMODULE,
    name: &[u8],
) -> Option<T> {
    let proc = GetProcAddress(lib, PCSTR(name.as_ptr()))?;
    Some(std::mem::transmute_copy(&proc))
}

impl Nvml {
    fn load() -> Option<Self> {
        unsafe {
            let mut lib = LoadLibraryW(PCWSTR(wide("nvml.dll").as_ptr())).ok();
            if lib.is_none() {
                if let Ok(root) = std::env::var("SystemRoot") {
                    let p = wide(&format!("{root}\\System32\\nvml.dll"));
                    lib = LoadLibraryW(PCWSTR(p.as_ptr())).ok();
                }
            }
            if lib.is_none() {
                if let Ok(pf) = std::env::var("ProgramFiles") {
                    let p = wide(&format!("{pf}\\NVIDIA Corporation\\NVSMI\\nvml.dll"));
                    lib = LoadLibraryW(PCWSTR(p.as_ptr())).ok();
                }
            }
            let lib = lib?;

            let init: Option<NvmlInitFn> = load_symbol(lib, b"nvmlInit_v2\0")
                .or_else(|| load_symbol(lib, b"nvmlInit\0"));
            let Some(init) = init else {
                let _ = FreeLibrary(lib);
                return None;
            };
            let count: Option<NvmlCountFn> = load_symbol(lib, b"nvmlDeviceGetCount_v2\0")
                .or_else(|| load_symbol(lib, b"nvmlDeviceGetCount\0"));
            let handle: Option<NvmlHandleFn> = load_symbol(lib, b"nvmlDeviceGetHandleByIndex_v2\0")
                .or_else(|| load_symbol(lib, b"nvmlDeviceGetHandleByIndex\0"));
            let (Some(device_get_count), Some(device_get_handle)) = (count, handle) else {
                let _ = FreeLibrary(lib);
                return None;
            };

            let limit_primary: Option<NvmlPowerFn> =
                load_symbol(lib, b"nvmlDeviceGetEnforcedPowerLimit\0");
            let limit_fallback: Option<NvmlPowerFn> =
                load_symbol(lib, b"nvmlDeviceGetPowerManagementLimit\0");
            let device_get_power_limit = limit_primary.or(limit_fallback);

            if init() != 0 {
                let _ = FreeLibrary(lib);
                return None;
            }

            Some(Self {
                lib,
                shutdown: load_symbol(lib, b"nvmlShutdown\0"),
                device_get_count,
                device_get_handle,
                device_get_name: load_symbol(lib, b"nvmlDeviceGetName\0"),
                device_get_temp: load_symbol(lib, b"nvmlDeviceGetTemperature\0"),
                device_get_clock: load_symbol(lib, b"nvmlDeviceGetClockInfo\0"),
                device_get_util: load_symbol(lib, b"nvmlDeviceGetUtilizationRates\0"),
                device_get_mem: load_symbol(lib, b"nvmlDeviceGetMemoryInfo\0"),
                device_get_power: load_symbol(lib, b"nvmlDeviceGetPowerUsage\0"),
                device_get_power_limit,
            })
        }
    }

    fn enrich(&self, adapters: &mut [GpuDeviceSnapshot]) {
        let mut count = 0u32;
        if unsafe { (self.device_get_count)(&mut count) } != 0 {
            return;
        }
        for index in 0..count {
            let mut handle: *mut c_void = std::ptr::null_mut();
            if unsafe { (self.device_get_handle)(index, &mut handle) } != 0 || handle.is_null() {
                continue;
            }
            let mut nv_name = String::new();
            if let Some(get_name) = self.device_get_name {
                let mut buf = [0i8; 128];
                if unsafe { get_name(handle, buf.as_mut_ptr(), buf.len() as u32) } == 0 {
                    nv_name = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr()) }
                        .to_string_lossy()
                        .to_string();
                }
            }
            let nv_lower = nv_name.to_lowercase();
            for dev in adapters.iter_mut() {
                let dev_lower = dev.name.to_lowercase();
                let name_match = (!nv_lower.is_empty()
                    && (dev_lower.contains(&nv_lower) || nv_lower.contains(&dev_lower)))
                    || (dev_lower.contains("nvidia") && count == 1);
                if !name_match {
                    continue;
                }

                if let Some(get_temp) = self.device_get_temp {
                    let mut temp = 0u32;
                    if unsafe { get_temp(handle, 0, &mut temp) } == 0 && temp > 0 {
                        dev.temperature_c = Some(temp as f64);
                    }
                }
                if let Some(get_clock) = self.device_get_clock {
                    let mut gfx = 0u32;
                    if unsafe { get_clock(handle, 0, &mut gfx) } == 0 && gfx > 0 {
                        dev.core_clock_mhz = Some(gfx as f64);
                    }
                    let mut mem_clk = 0u32;
                    if unsafe { get_clock(handle, 2, &mut mem_clk) } == 0 && mem_clk > 0 {
                        dev.memory_clock_mhz = Some(mem_clk as f64);
                    }
                }
                if let Some(get_util) = self.device_get_util {
                    let mut util = NvmlUtilization::default();
                    if unsafe { get_util(handle, &mut util) } == 0 {
                        if dev.utilization_pct <= 0.1 && util.gpu > 0 {
                            dev.utilization_pct = util.gpu.min(100) as f64;
                        }
                    }
                }
                if let Some(get_mem) = self.device_get_mem {
                    let mut mem = NvmlMemory::default();
                    if unsafe { get_mem(handle, &mut mem) } == 0 && mem.total > 0 {
                        dev.dedicated_total_bytes = mem.total;
                        if dev.dedicated_used_bytes == 0 {
                            dev.dedicated_used_bytes = mem.used;
                            dev.memory_utilization_pct =
                                ((mem.used as f64 / mem.total as f64) * 100.0).clamp(0.0, 100.0);
                        }
                    }
                }

                let mut limit_mw = 0u32;
                if let Some(get_limit) = self.device_get_power_limit {
                    if unsafe { get_limit(handle, &mut limit_mw) } == 0 && limit_mw > 0 {
                        dev.power_limit_watts = Some(limit_mw as f64 / 1000.0);
                    }
                }
                let mut power_mw = 0u32;
                if let Some(get_power) = self.device_get_power {
                    if unsafe { get_power(handle, &mut power_mw) } == 0 && power_mw > 0 {
                        dev.power_watts = Some(power_mw as f64 / 1000.0);
                        dev.power_source = "NVIDIA NVML".to_string();
                    }
                }
                if dev.power_watts.is_none() && dev.power_source.is_empty() {
                    dev.power_source = if dev.power_limit_watts.is_some() {
                        "No board power sensor exposed (TDP limit available)".to_string()
                    } else {
                        "No board power sensor exposed".to_string()
                    };
                }
            }
        }
    }
}

impl Drop for Nvml {
    fn drop(&mut self) {
        if let Some(shutdown) = self.shutdown {
            unsafe {
                let _ = shutdown();
            }
        }
        unsafe {
            let _ = FreeLibrary(self.lib);
        }
    }
}

pub struct GpuMonitor {
    pdh: Option<PdhQuery>,
    nvml: Option<Nvml>,
}

impl GpuMonitor {
    pub fn new() -> Self {
        Self {
            pdh: PdhQuery::new(&["\\GPU Engine(*)\\Utilization Percentage"]),
            nvml: Nvml::load(),
        }
    }

    #[allow(dead_code)]
    pub fn reinit(&mut self) {
        self.pdh = PdhQuery::new(&["\\GPU Engine(*)\\Utilization Percentage"]);
    }

    pub fn sample(&mut self, out: &mut GpuSnapshot) {
        out.adapters.clear();
        out.primary_index = 0;

        // 1. Enumerate DXGI hardware adapters and live VRAM usage.
        if let Ok(factory) = unsafe { CreateDXGIFactory1::<IDXGIFactory4>() } {
            for index in 0u32.. {
                let Ok(adapter) = (unsafe { factory.EnumAdapters1(index) }) else {
                    break;
                };
                let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
                    continue;
                };
                if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
                    continue;
                }
                let end = desc.Description.iter().position(|&u| u == 0).unwrap_or(128);
                let mut name = String::from_utf16_lossy(&desc.Description[..end]);
                if name.trim().is_empty() {
                    name = "GPU".to_string();
                }
                let mut dev = GpuDeviceSnapshot {
                    name: name.trim().to_string(),
                    luid_low: desc.AdapterLuid.LowPart,
                    luid_high: desc.AdapterLuid.HighPart,
                    dedicated_total_bytes: desc.DedicatedVideoMemory as u64,
                    ..Default::default()
                };
                if let Ok(ad3) = adapter.cast::<IDXGIAdapter3>() {
                    let mut local = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
                    if unsafe {
                        ad3.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut local)
                    }
                    .is_ok()
                    {
                        dev.dedicated_used_bytes = local.CurrentUsage;
                    }
                    let mut non_local = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
                    if unsafe {
                        ad3.QueryVideoMemoryInfo(
                            0,
                            DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL,
                            &mut non_local,
                        )
                    }
                    .is_ok()
                    {
                        dev.shared_used_bytes = non_local.CurrentUsage;
                    }
                }
                if dev.dedicated_total_bytes > 0 {
                    dev.memory_utilization_pct = ((dev.dedicated_used_bytes as f64
                        / dev.dedicated_total_bytes as f64)
                        * 100.0)
                        .clamp(0.0, 100.0);
                }
                out.adapters.push(dev);
            }
        }

        // 2. Per-LUID engine utilization via PDH GPU Engine counters.
        if let Some(q) = self.pdh.as_mut() {
            if q.collect() {
                let items = q.array(0);
                let mut per_adapter_engine: HashMap<String, HashMap<String, f64>> = HashMap::new();
                for (name, value) in items {
                    let inst = name.to_lowercase();
                    let Some(lpos) = inst.find("luid_") else {
                        continue;
                    };
                    let eng_type = inst
                        .find("engtype_")
                        .map(|p| inst[p + 8..].to_string())
                        .unwrap_or_else(|| "3d".to_string());
                    let rest = &inst[lpos + 5..];
                    let Some(p1) = rest.find('_') else {
                        continue;
                    };
                    let key = match rest[p1 + 1..].find('_') {
                        Some(p2) => rest[..p1 + 1 + p2].to_string(),
                        None => rest.to_string(),
                    };
                    *per_adapter_engine
                        .entry(key)
                        .or_default()
                        .entry(eng_type)
                        .or_insert(0.0) += value;
                }
                for dev in out.adapters.iter_mut() {
                    let key = format!("0x{:08x}_0x{:08x}", dev.luid_high as u32, dev.luid_low);
                    if let Some(engines) = per_adapter_engine.get(&key) {
                        let best = engines.values().copied().fold(0.0f64, f64::max);
                        dev.utilization_pct = best.clamp(0.0, 100.0);
                    }
                }
            }
        }

        // 3. Optional NVML enrichment for NVIDIA GPUs.
        if let Some(nvml) = self.nvml.as_ref() {
            nvml.enrich(&mut out.adapters);
        }

        if let Some(best) = out
            .adapters
            .iter()
            .enumerate()
            .max_by_key(|(_, g)| g.dedicated_total_bytes)
            .map(|(i, _)| i)
        {
            out.primary_index = best;
        }
    }
}
