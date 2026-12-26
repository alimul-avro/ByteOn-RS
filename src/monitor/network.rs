use crate::model::{NetworkAdapterInfo, NetworkSnapshot};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Instant;
use windows::Win32::Foundation::WIN32_ERROR;
use windows::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetIfTable2, MIB_IF_TABLE2, IF_TYPE_SOFTWARE_LOOPBACK, IF_TYPE_TUNNEL,
};
use windows::Win32::NetworkManagement::Ndis::{IfOperStatusUp, MediaConnectStateConnected};

pub fn guid_to_id(g: &windows::core::GUID) -> String {
    format!(
        "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        g.data1,
        g.data2,
        g.data3,
        g.data4[0],
        g.data4[1],
        g.data4[2],
        g.data4[3],
        g.data4[4],
        g.data4[5],
        g.data4[6],
        g.data4[7]
    )
}

fn utf16_array_to_string(units: &[u16]) -> String {
    let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
    String::from_utf16_lossy(&units[..end])
}

#[derive(Default, Clone, Copy)]
struct CounterState {
    initialized: bool,
    last_in: u64,
    last_out: u64,
}

pub struct NetworkMonitor {
    counters: HashMap<String, CounterState>,
    session_by_adapter: HashMap<String, (u64, u64)>,
    session_down: u64,
    session_up: u64,
    persisted_down_base: u64,
    persisted_up_base: u64,
    last: Instant,
    history_path: PathBuf,
}

impl NetworkMonitor {
    pub fn new(data_dir: &Path) -> Self {
        let history_path = data_dir.join("network_history.json");
        let (mut persisted_down_base, mut persisted_up_base) = (0u64, 0u64);
        if let Ok(text) = std::fs::read_to_string(&history_path) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                persisted_down_base = v.get("totalDownBytes").and_then(|x| x.as_u64()).unwrap_or(0);
                persisted_up_base = v.get("totalUpBytes").and_then(|x| x.as_u64()).unwrap_or(0);
            }
        }
        Self {
            counters: HashMap::new(),
            session_by_adapter: HashMap::new(),
            session_down: 0,
            session_up: 0,
            persisted_down_base,
            persisted_up_base,
            last: Instant::now(),
            history_path,
        }
    }

    #[allow(dead_code)]
    pub fn reinit(&mut self) {
        for c in self.counters.values_mut() {
            c.initialized = false;
        }
        self.last = Instant::now();
    }

    pub fn flush_history(&self) {
        if let Some(parent) = self.history_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let value = serde_json::json!({
            "totalDownBytes": self.persisted_down_base.saturating_add(self.session_down),
            "totalUpBytes": self.persisted_up_base.saturating_add(self.session_up),
        });
        if let Ok(text) = serde_json::to_string_pretty(&value) {
            let _ = std::fs::write(&self.history_path, text);
        }
    }

    pub fn sample(&mut self, out: &mut NetworkSnapshot, selected_adapter_id: &str) {
        out.active_adapter_id = if selected_adapter_id.is_empty() {
            "auto".to_string()
        } else {
            selected_adapter_id.to_string()
        };
        out.active_adapter_name = "All Active Adapters".to_string();
        out.adapters.clear();

        let now = Instant::now();
        let mut dt = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        if dt < 0.05 {
            dt = 1.0;
        }

        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        let status = unsafe { GetIfTable2(&mut table) };
        if status != WIN32_ERROR(0) || table.is_null() {
            return;
        }

        let table_ref = unsafe { &*table };
        let rows = unsafe { std::slice::from_raw_parts(table_ref.Table.as_ptr(), table_ref.NumEntries as usize) };
        let now_dt = dt;
        let mut alive: Vec<String> = Vec::new();

        for row in rows {
            if row.Type == IF_TYPE_SOFTWARE_LOOPBACK || row.Type == IF_TYPE_TUNNEL {
                continue;
            }
            let bits = row.InterfaceAndOperStatusFlags._bitfield;
            let hardware = (bits & 0x01) != 0;
            let filter_interface = (bits & 0x02) != 0;
            if filter_interface {
                continue;
            }
            let connected = row.MediaConnectState == MediaConnectStateConnected;
            if !hardware && !connected {
                continue;
            }

            let id = guid_to_id(&row.InterfaceGuid);
            let alias = utf16_array_to_string(&row.Alias);
            let description = utf16_array_to_string(&row.Description);
            let friendly_name = if !alias.is_empty() {
                alias
            } else if !description.is_empty() {
                description.clone()
            } else {
                id.clone()
            };
            let is_up = row.OperStatus == IfOperStatusUp && connected;
            let link_speed = row.ReceiveLinkSpeed.max(row.TransmitLinkSpeed);

            let entry = self.counters.entry(id.clone()).or_default();
            let (mut down_bps, mut up_bps) = (0.0f64, 0.0f64);
            let (mut delta_in, mut delta_out) = (0u64, 0u64);
            if entry.initialized {
                delta_in = row.InOctets.saturating_sub(entry.last_in);
                delta_out = row.OutOctets.saturating_sub(entry.last_out);
                down_bps = delta_in as f64 / now_dt;
                up_bps = delta_out as f64 / now_dt;
            }
            entry.initialized = true;
            entry.last_in = row.InOctets;
            entry.last_out = row.OutOctets;

            let session = self.session_by_adapter.entry(id.clone()).or_insert((0, 0));
            session.0 = session.0.saturating_add(delta_in);
            session.1 = session.1.saturating_add(delta_out);
            self.session_down = self.session_down.saturating_add(delta_in);
            self.session_up = self.session_up.saturating_add(delta_out);
            alive.push(id.clone());

            out.adapters.push(NetworkAdapterInfo {
                id,
                friendly_name,
                description,
                link_speed_bps: link_speed,
                down_bytes_per_sec: down_bps,
                up_bytes_per_sec: up_bps,
                session_down_bytes: session.0,
                session_up_bytes: session.1,
                is_up,
            });
        }
        unsafe { FreeMibTable(table as *const core::ffi::c_void) };

        self.counters.retain(|id, _| alive.contains(id));
        self.session_by_adapter.retain(|id, _| alive.contains(id));

        out.adapters.sort_by(|a, b| {
            b.is_up
                .cmp(&a.is_up)
                .then_with(|| a.friendly_name.to_lowercase().cmp(&b.friendly_name.to_lowercase()))
        });

        let requested = out.active_adapter_id.clone();
        if requested != "auto" {
            if let Some(found) = out
                .adapters
                .iter()
                .find(|a| a.id.eq_ignore_ascii_case(&requested))
            {
                out.active_adapter_name = found.friendly_name.clone();
                out.down_bytes_per_sec = found.down_bytes_per_sec;
                out.up_bytes_per_sec = found.up_bytes_per_sec;
            } else {
                out.active_adapter_name = "All Active Adapters".to_string();
                self.aggregate(out);
            }
        } else {
            self.aggregate(out);
        }

        out.session_down_bytes = self.session_down;
        out.session_up_bytes = self.session_up;
        out.total_down_bytes = self.persisted_down_base.saturating_add(self.session_down);
        out.total_up_bytes = self.persisted_up_base.saturating_add(self.session_up);
    }

    fn aggregate(&self, out: &mut NetworkSnapshot) {
        let mut down = 0.0;
        let mut up = 0.0;
        for a in &out.adapters {
            if a.is_up {
                down += a.down_bytes_per_sec;
                up += a.up_bytes_per_sec;
            }
        }
        out.down_bytes_per_sec = down;
        out.up_bytes_per_sec = up;
    }
}

impl Drop for NetworkMonitor {
    fn drop(&mut self) {
        self.flush_history();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_guid_as_stable_id() {
        let guid = windows::core::GUID::from_u128(0x11223344_5566_7788_99aa_bbccddeeff00);
        assert_eq!(guid_to_id(&guid), "11223344-5566-7788-99aa-bbccddeeff00");
    }

    #[test]
    fn trims_utf16_strings_at_nul() {
        let units = [0x43u16, 0x50, 0x55, 0, 0x58];
        assert_eq!(utf16_array_to_string(&units), "CPU");
    }
}
