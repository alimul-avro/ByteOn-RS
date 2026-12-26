use windows::core::PCWSTR;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ,
};

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const VALUE_NAME: &str = "ByteOn-RS";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn set_start_with_windows(enabled: bool) -> Result<(), String> {
    unsafe {
        let key_path = wide(RUN_KEY);
        if !enabled {
            let mut hkey = HKEY::default();
            let status = RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(key_path.as_ptr()),
                0,
                KEY_WRITE,
                &mut hkey,
            );
            if status == ERROR_FILE_NOT_FOUND {
                return Ok(());
            }
            if status != ERROR_SUCCESS {
                return Err(format!("open Run registry key failed ({})", status.0));
            }
            let value = wide(VALUE_NAME);
            let del = RegDeleteValueW(hkey, PCWSTR(value.as_ptr()));
            let _ = RegCloseKey(hkey);
            if del != ERROR_SUCCESS && del != ERROR_FILE_NOT_FOUND {
                return Err(format!("remove Run registry value failed ({})", del.0));
            }
            return Ok(());
        }

        let exe = std::env::current_exe().map_err(|e| format!("find executable: {e}"))?;
        let command = format!("\"{}\"", exe.display());
        let mut hkey = HKEY::default();
        let status = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(key_path.as_ptr()),
            0,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        );
        if status != ERROR_SUCCESS {
            return Err(format!("open Run registry key failed ({})", status.0));
        }
        let value = wide(VALUE_NAME);
        let data: Vec<u8> = command
            .encode_utf16()
            .chain(std::iter::once(0))
            .flat_map(|unit| unit.to_le_bytes())
            .collect();
        let set = RegSetValueExW(hkey, PCWSTR(value.as_ptr()), 0, REG_SZ, Some(&data));
        let _ = RegCloseKey(hkey);
        if set != ERROR_SUCCESS {
            return Err(format!("write Run registry value failed ({})", set.0));
        }
        Ok(())
    }
}
