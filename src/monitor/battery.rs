use super::wide;
use crate::model::{BatterySnapshot, BatteryState};
use windows::core::PCWSTR;
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
    SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT, GUID_DEVCLASS_BATTERY,
    SETUP_DI_GET_CLASS_DEVS_FLAGS, SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W,
};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_MODE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Power::{
    GetSystemPowerStatus, BATTERY_CHARGING, BATTERY_DISCHARGING, BATTERY_INFORMATION,
    BATTERY_POWER_ON_LINE, BATTERY_QUERY_INFORMATION, BATTERY_QUERY_INFORMATION_LEVEL,
    BATTERY_STATUS, BATTERY_UNKNOWN_CAPACITY, BATTERY_UNKNOWN_RATE, BATTERY_UNKNOWN_TIME,
    BATTERY_UNKNOWN_VOLTAGE, BATTERY_WAIT_STATUS, BatteryEstimatedTime, BatteryInformation,
    BatteryManufactureName, IOCTL_BATTERY_QUERY_INFORMATION, IOCTL_BATTERY_QUERY_STATUS,
    IOCTL_BATTERY_QUERY_TAG, SYSTEM_POWER_STATUS,
};

pub fn health_and_wear(design_mwh: u32, full_charge_mwh: u32) -> Option<(f64, f64)> {
    if design_mwh == 0 || full_charge_mwh == 0 {
        return None;
    }
    let health = (full_charge_mwh as f64 / design_mwh as f64) * 100.0;
    let wear = (100.0 - health).clamp(0.0, 100.0);
    Some((health, wear))
}

fn ioctl<In, Out>(handle: HANDLE, code: u32, input: &In, output: &mut Out) -> bool {
    let mut bytes = 0u32;
    unsafe {
        DeviceIoControl(
            handle,
            code,
            Some(input as *const In as *const core::ffi::c_void),
            std::mem::size_of::<In>() as u32,
            Some(output as *mut Out as *mut core::ffi::c_void),
            std::mem::size_of::<Out>() as u32,
            Some(&mut bytes),
            None,
        )
        .is_ok()
    }
}

fn query_battery_device(out: &mut BatterySnapshot) -> bool {
    unsafe {
        let flags = SETUP_DI_GET_CLASS_DEVS_FLAGS(DIGCF_PRESENT.0 | DIGCF_DEVICEINTERFACE.0);
        let hdev = match SetupDiGetClassDevsW(
            Some(&GUID_DEVCLASS_BATTERY),
            PCWSTR::null(),
            HWND::default(),
            flags,
        ) {
            Ok(h) => h,
            Err(_) => return false,
        };

        let mut found = false;
        for index in 0u32.. {
            let mut did: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
            did.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            if SetupDiEnumDeviceInterfaces(
                hdev,
                None,
                &GUID_DEVCLASS_BATTERY,
                index,
                &mut did,
            )
            .is_err()
            {
                break;
            }
            let mut required = 0u32;
            let _ = SetupDiGetDeviceInterfaceDetailW(hdev, &did, None, 0, Some(&mut required), None);
            if required == 0 {
                continue;
            }
            let mut detail_buf = vec![0u8; required as usize];
            let cb_size = std::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
            detail_buf[..4].copy_from_slice(&cb_size.to_le_bytes());
            let detail_ptr = detail_buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
            if SetupDiGetDeviceInterfaceDetailW(
                hdev,
                &did,
                Some(detail_ptr),
                required,
                None,
                None,
            )
            .is_err()
            {
                continue;
            }

            // DevicePath starts at byte offset 4 in the variable-length structure.
            let mut path_units: Vec<u16> = detail_buf[4..]
                .chunks_exact(2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                .take_while(|u| *u != 0)
                .collect();
            if path_units.is_empty() {
                continue;
            }
            path_units.push(0);
            let Ok(handle) = CreateFileW(
                PCWSTR(path_units.as_ptr()),
                windows::Win32::Foundation::GENERIC_READ.0
                    | windows::Win32::Foundation::GENERIC_WRITE.0,
                FILE_SHARE_MODE(FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0),
                None,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                HANDLE::default(),
            ) else {
                continue;
            };

            let mut timeout: u32 = 0;
            let mut tag: u32 = 0;
            let mut bytes = 0u32;
            let tag_ok = DeviceIoControl(
                handle,
                IOCTL_BATTERY_QUERY_TAG,
                Some(&mut timeout as *const u32 as *const core::ffi::c_void),
                4,
                Some(&mut tag as *mut u32 as *mut core::ffi::c_void),
                4,
                Some(&mut bytes),
                None,
            )
            .is_ok()
                && tag != 0;
            if !tag_ok {
                let _ = CloseHandle(handle);
                continue;
            }
            found = true;

            let mut bqi = BATTERY_QUERY_INFORMATION {
                BatteryTag: tag,
                InformationLevel: BatteryInformation,
                AtRate: 0,
            };
            let mut bi = BATTERY_INFORMATION::default();
            if ioctl(handle, IOCTL_BATTERY_QUERY_INFORMATION, &bqi, &mut bi) {
                if bi.DesignedCapacity > 0 && bi.DesignedCapacity != BATTERY_UNKNOWN_CAPACITY {
                    out.design_capacity_mwh = Some(bi.DesignedCapacity);
                }
                if bi.FullChargedCapacity > 0
                    && bi.FullChargedCapacity != BATTERY_UNKNOWN_CAPACITY
                {
                    out.full_charge_capacity_mwh = Some(bi.FullChargedCapacity);
                }
                if bi.CycleCount > 0 {
                    out.cycle_count = Some(bi.CycleCount);
                }
                if let (Some(design), Some(full)) = (
                    out.design_capacity_mwh,
                    out.full_charge_capacity_mwh,
                ) {
                    if let Some((health, wear)) = health_and_wear(design, full) {
                        out.health_percent = Some(health);
                        out.wear_percent = Some(wear);
                    }
                }
            }

            bqi.InformationLevel = BatteryManufactureName;
            let mut mfg_buf = [0u16; 128];
            let mut bytes_returned = 0u32;
            if DeviceIoControl(
                handle,
                IOCTL_BATTERY_QUERY_INFORMATION,
                Some(&bqi as *const BATTERY_QUERY_INFORMATION as *const core::ffi::c_void),
                std::mem::size_of::<BATTERY_QUERY_INFORMATION>() as u32,
                Some(mfg_buf.as_mut_ptr() as *mut core::ffi::c_void),
                (mfg_buf.len() * 2) as u32,
                Some(&mut bytes_returned),
                None,
            )
            .is_ok()
            {
                let end = mfg_buf.iter().position(|&u| u == 0).unwrap_or(mfg_buf.len());
                let name = String::from_utf16_lossy(&mfg_buf[..end]);
                if !name.trim().is_empty() {
                    out.manufacturer = name.trim().to_string();
                }
            }

            let bws = BATTERY_WAIT_STATUS {
                BatteryTag: tag,
                Timeout: 0,
                PowerState: 0,
                LowCapacity: 0,
                HighCapacity: 0,
            };
            let mut bs = BATTERY_STATUS::default();
            if ioctl(handle, IOCTL_BATTERY_QUERY_STATUS, &bws, &mut bs) {
                if bs.Capacity != BATTERY_UNKNOWN_CAPACITY {
                    out.current_capacity_mwh = Some(bs.Capacity);
                }
                if bs.Voltage != BATTERY_UNKNOWN_VOLTAGE && bs.Voltage > 0 {
                    out.voltage_mv = Some(bs.Voltage);
                }
                if bs.Rate as u32 != BATTERY_UNKNOWN_RATE {
                    out.rate_mw = Some(bs.Rate);
                }
                out.ac_online = (bs.PowerState & BATTERY_POWER_ON_LINE) != 0;
                if (bs.PowerState & BATTERY_CHARGING) != 0 {
                    out.state = BatteryState::Charging;
                } else if (bs.PowerState & BATTERY_DISCHARGING) != 0 {
                    out.state = BatteryState::Discharging;
                } else if out.ac_online {
                    out.state = BatteryState::FullOnAc;
                } else {
                    out.state = BatteryState::Unknown;
                }
            }

            bqi.InformationLevel = BatteryEstimatedTime;
            let mut est_sec = 0u32;
            let mut est_bytes = 0u32;
            if DeviceIoControl(
                handle,
                IOCTL_BATTERY_QUERY_INFORMATION,
                Some(&bqi as *const BATTERY_QUERY_INFORMATION as *const core::ffi::c_void),
                std::mem::size_of::<BATTERY_QUERY_INFORMATION>() as u32,
                Some(&mut est_sec as *mut u32 as *mut core::ffi::c_void),
                4,
                Some(&mut est_bytes),
                None,
            )
            .is_ok()
                && est_sec != BATTERY_UNKNOWN_TIME
                && est_sec > 0
                && est_sec < 86_400 * 7
            {
                out.estimated_remaining_seconds = Some(est_sec as i64);
            }

            let _ = CloseHandle(handle);
            break;
        }
        let _ = SetupDiDestroyDeviceInfoList(hdev);
        found
    }
}

pub struct BatteryMonitor;

impl BatteryMonitor {
    pub fn new() -> Self {
        Self
    }

    pub fn sample(&mut self, out: &mut BatterySnapshot) {
        *out = BatterySnapshot::default();

        let mut sps = SYSTEM_POWER_STATUS::default();
        if unsafe { GetSystemPowerStatus(&mut sps) }.is_err() {
            return;
        }
        if sps.BatteryFlag == 128 {
            return;
        }
        let flag_unknown = sps.BatteryFlag == 255;
        if flag_unknown && sps.ACLineStatus == 255 && sps.BatteryLifePercent == 255 {
            return;
        }

        let found_hardware = query_battery_device(out);
        if !found_hardware && flag_unknown {
            *out = BatterySnapshot::default();
            return;
        }

        let present = found_hardware || (sps.BatteryLifePercent <= 100 && sps.BatteryFlag != 128);
        if !present {
            *out = BatterySnapshot::default();
            return;
        }
        out.present = true;

        if !found_hardware || sps.ACLineStatus != 255 {
            let ac = sps.ACLineStatus == 1;
            if !found_hardware {
                out.ac_online = ac;
                if (sps.BatteryFlag & 8) != 0 {
                    out.state = BatteryState::Charging;
                } else if !ac {
                    out.state = BatteryState::Discharging;
                } else {
                    out.state = BatteryState::FullOnAc;
                }
            }
        }

        if sps.BatteryLifePercent <= 100 {
            out.percentage = sps.BatteryLifePercent as f64;
        } else if let (Some(current), Some(full)) =
            (out.current_capacity_mwh, out.full_charge_capacity_mwh)
        {
            if full > 0 {
                out.percentage = ((current as f64 / full as f64) * 100.0).clamp(0.0, 100.0);
            }
        }

        if out.estimated_remaining_seconds.is_none()
            && sps.BatteryLifeTime != 0xFFFF_FFFF
            && sps.BatteryLifeTime > 0
        {
            out.estimated_remaining_seconds = Some(sps.BatteryLifeTime as i64);
        }
    }
}

#[allow(dead_code)]
fn _unused_level() -> BATTERY_QUERY_INFORMATION_LEVEL {
    BATTERY_QUERY_INFORMATION_LEVEL(0)
}

#[allow(dead_code)]
fn _wide_helper(s: &str) -> Vec<u16> {
    wide(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_health_and_wear() {
        let (health, wear) = health_and_wear(50_000, 45_000).unwrap();
        assert!((health - 90.0).abs() < 0.001);
        assert!((wear - 10.0).abs() < 0.001);
        assert!(health_and_wear(0, 45_000).is_none());
        assert!(health_and_wear(50_000, 0).is_none());
    }

    #[test]
    fn wear_is_clamped_when_full_capacity_exceeds_design() {
        let (health, wear) = health_and_wear(50_000, 60_000).unwrap();
        assert!((health - 120.0).abs() < 0.001);
        assert_eq!(wear, 0.0);
    }
}
