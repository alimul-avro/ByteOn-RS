use windows::core::PCWSTR;
use windows::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhGetFormattedCounterValue, PdhOpenQueryW, PDH_FMT_COUNTERVALUE, PDH_FMT_COUNTERVALUE_ITEM_W,
    PDH_FMT_DOUBLE, PDH_MORE_DATA,
};

pub struct PdhQuery {
    query: isize,
    counters: Vec<isize>,
}

impl PdhQuery {
    pub fn new(paths: &[&str]) -> Option<Self> {
        let paths_wide: Vec<Vec<u16>> = paths
            .iter()
            .map(|p| p.encode_utf16().chain(std::iter::once(0)).collect())
            .collect();
        unsafe {
            let mut query = 0isize;
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 {
                return None;
            }
            let mut counters = Vec::with_capacity(paths.len());
            for wide in &paths_wide {
                let mut counter = 0isize;
                let status =
                    PdhAddEnglishCounterW(query, PCWSTR(wide.as_ptr()), 0, &mut counter);
                if status != 0 {
                    let _ = PdhCloseQuery(query);
                    return None;
                }
                counters.push(counter);
            }
            let _ = PdhCollectQueryData(query);
            Some(Self { query, counters })
        }
    }

    pub fn collect(&mut self) -> bool {
        unsafe { PdhCollectQueryData(self.query) == 0 }
    }

    pub fn scalar(&self, index: usize) -> Option<f64> {
        let counter = *self.counters.get(index)?;
        let mut value = PDH_FMT_COUNTERVALUE::default();
        let status = unsafe {
            PdhGetFormattedCounterValue(counter, PDH_FMT_DOUBLE, None, &mut value)
        };
        if status != 0 || value.CStatus != 0 {
            return None;
        }
        let v = unsafe { value.Anonymous.doubleValue };
        v.is_finite().then_some(v)
    }

    pub fn array(&self, index: usize) -> Vec<(String, f64)> {
        let Some(&counter) = self.counters.get(index) else {
            return Vec::new();
        };
        unsafe {
            let mut buf_size = 0u32;
            let mut item_count = 0u32;
            let status = PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut buf_size,
                &mut item_count,
                None,
            );
            if status != PDH_MORE_DATA || buf_size == 0 {
                return Vec::new();
            }
            let mut buf: Vec<u8> = vec![0; buf_size as usize + 32];
            let items_ptr = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            let status = PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut buf_size,
                &mut item_count,
                Some(items_ptr),
            );
            if status != 0 {
                return Vec::new();
            }
            let items = std::slice::from_raw_parts(items_ptr, item_count as usize);
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                if item.FmtValue.CStatus != 0 || item.szName.is_null() {
                    continue;
                }
                let value = item.FmtValue.Anonymous.doubleValue;
                if !value.is_finite() {
                    continue;
                }
                out.push((item.szName.to_string().unwrap_or_default(), value));
            }
            out
        }
    }
}

impl Drop for PdhQuery {
    fn drop(&mut self) {
        unsafe {
            let _ = PdhCloseQuery(self.query);
        }
    }
}
