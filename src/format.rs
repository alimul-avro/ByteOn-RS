pub fn format_bytes(bytes: u64, decimals: usize) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} B", bytes)
    } else {
        format!("{value:.decimals$} {}", UNITS[unit])
    }
}

pub fn format_speed(bytes_per_sec: f64) -> String {
    let b = bytes_per_sec.max(0.0);
    if b < 1024.0 {
        format!("{:.0} B/s", b)
    } else if b < 1024.0 * 1024.0 {
        format!("{:.1} KB/s", b / 1024.0)
    } else if b < 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1} MB/s", b / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB/s", b / (1024.0 * 1024.0 * 1024.0))
    }
}

pub fn format_link_speed(bits_per_sec: u64) -> String {
    let b = bits_per_sec as f64;
    if b <= 0.0 {
        "Unknown".to_string()
    } else if b >= 1_000_000_000.0 {
        format!("{:.1} Gbps", b / 1_000_000_000.0)
    } else if b >= 1_000_000.0 {
        format!("{:.0} Mbps", b / 1_000_000.0)
    } else {
        format!("{:.0} Kbps", b / 1000.0)
    }
}

pub fn format_percent(value: f64, decimals: usize) -> String {
    format!("{:.*}%", decimals, value.max(0.0))
}

pub fn format_frequency_mhz(mhz: f64) -> String {
    if mhz <= 0.0 {
        "N/A".to_string()
    } else if mhz >= 1000.0 {
        format!("{:.2} GHz", mhz / 1000.0)
    } else {
        format!("{:.0} MHz", mhz)
    }
}

pub fn format_watts(watts: f64, decimals: usize) -> String {
    format!("{:.*} W", decimals, watts.max(0.0))
}

pub fn format_temperature(celsius: f64) -> String {
    format!("{:.0}°C", celsius)
}

pub fn format_duration(seconds: i64) -> String {
    if seconds <= 0 {
        return "Unknown".to_string();
    }
    let h = seconds / 3600;
    let m = (seconds % 3600) / 60;
    let s = seconds % 60;
    if h > 0 {
        format!("{h}h {m:02}m")
    } else if m > 0 {
        format!("{m}m {s:02}s")
    } else {
        format!("{s}s")
    }
}

pub fn format_milliwatt_hours(mwh: u32) -> String {
    format!("{:.1} Wh", mwh as f64 / 1000.0)
}

#[allow(dead_code)]
pub fn format_uptime_seconds(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3600;
    let minutes = (secs % 3600) / 60;
    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes_and_speeds() {
        assert_eq!(format_bytes(512, 1), "512 B");
        assert_eq!(format_bytes(1536, 1), "1.5 KB");
        assert_eq!(format_bytes(10 * 1024 * 1024 * 1024, 1), "10.0 GB");
        assert_eq!(format_speed(0.0), "0 B/s");
        assert_eq!(format_speed(1536.0), "1.5 KB/s");
        assert_eq!(format_speed(2.5 * 1024.0 * 1024.0), "2.5 MB/s");
    }

    #[test]
    fn formats_frequency_and_duration() {
        assert_eq!(format_frequency_mhz(3600.0), "3.60 GHz");
        assert_eq!(format_frequency_mhz(850.0), "850 MHz");
        assert_eq!(format_duration(45), "45s");
        assert_eq!(format_duration(125), "2m 05s");
        assert_eq!(format_duration(7300), "2h 01m");
        assert_eq!(format_duration(0), "Unknown");
    }

    #[test]
    fn formats_link_speed() {
        assert_eq!(format_link_speed(1_000_000_000), "1.0 Gbps");
        assert_eq!(format_link_speed(100_000_000), "100 Mbps");
        assert_eq!(format_link_speed(0), "Unknown");
    }
}
