use eframe::egui::Color32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeCategory {
    Light,
    Dark,
    Colorful,
    Special,
}

impl ThemeCategory {
    pub const ALL: [ThemeCategory; 4] = [
        ThemeCategory::Light,
        ThemeCategory::Dark,
        ThemeCategory::Colorful,
        ThemeCategory::Special,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemeCategory::Light => "Light",
            ThemeCategory::Dark => "Dark",
            ThemeCategory::Colorful => "Colorful",
            ThemeCategory::Special => "Special",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ThemePalette {
    pub background: Color32,
    pub surface: Color32,
    pub surface_alt: Color32,
    pub foreground: Color32,
    pub secondary_text: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub border: Color32,
    pub hover: Color32,
    pub active: Color32,
    pub selection: Color32,
    pub status_good: Color32,
    pub status_warn: Color32,
    pub status_critical: Color32,
    pub cpu_graph: Color32,
    pub ram_graph: Color32,
    pub gpu_graph: Color32,
    pub net_down_graph: Color32,
    pub net_up_graph: Color32,
    pub battery_graph: Color32,
    pub storage_graph: Color32,
}

#[derive(Clone, Debug)]
pub struct ThemeDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub category: ThemeCategory,
    pub is_dark: bool,
    pub radius: u8,
    #[allow(dead_code)]
    pub opacity: f32,
    pub border_thickness: f32,
    pub palette: ThemePalette,
}

impl ThemeDefinition {
    #[allow(dead_code)]
    pub fn with_alpha(&self, color: Color32, alpha: u8) -> Color32 {
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
    }

    pub fn mix(&self, a: Color32, b: Color32, t: f32) -> Color32 {
        let t = t.clamp(0.0, 1.0);
        let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
        Color32::from_rgba_unmultiplied(
            lerp(a.r(), b.r()),
            lerp(a.g(), b.g()),
            lerp(a.b(), b.b()),
            lerp(a.a(), b.a()),
        )
    }
}

fn c(hex: &str) -> Color32 {
    let s = hex.trim_start_matches('#');
    if s.len() < 6 {
        return Color32::WHITE;
    }
    let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(255);
    let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(255);
    let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(255);
    Color32::from_rgb(r, g, b)
}

struct RawTheme {
    id: &'static str,
    name: &'static str,
    category: ThemeCategory,
    is_dark: bool,
    radius: u8,
    opacity: f32,
    /// background, surface, surface_alt, foreground, secondary, accent,
    /// accent_hover, border, hover, active, cpu, ram, gpu, net_down, net_up, battery, storage
    colors: [&'static str; 17],
}

const RAW_THEMES: &[RawTheme] = &[
    // ---- Light (7) ----
    RawTheme {
        id: "pure_white",
        name: "Pure White",
        category: ThemeCategory::Light,
        is_dark: false,
        radius: 8,
        opacity: 0.94,
        colors: [
            "#FFFFFF", "#F8FAFC", "#F1F5F9", "#0F172A", "#64748B", "#2563EB", "#1D4ED8",
            "#E2E8F0", "#EFF6FF", "#DBEAFE", "#2563EB", "#7C3AED", "#0891B2", "#16A34A",
            "#EA580C", "#059669", "#DB2777",
        ],
    },
    RawTheme {
        id: "soft_light",
        name: "Soft Light",
        category: ThemeCategory::Light,
        is_dark: false,
        radius: 8,
        opacity: 0.94,
        colors: [
            "#F6F8FB", "#FFFFFF", "#EEF2F7", "#1E293B", "#64748B", "#3B82F6", "#2563EB",
            "#DCE4EE", "#E8F0FE", "#D4E4FC", "#2563EB", "#8B5CF6", "#06B6D4", "#10B981",
            "#F97316", "#14B8A6", "#EC4899",
        ],
    },
    RawTheme {
        id: "minimal_gray",
        name: "Minimal Gray",
        category: ThemeCategory::Light,
        is_dark: false,
        radius: 6,
        opacity: 0.94,
        colors: [
            "#F2F3F5", "#FAFAFA", "#E6E8EC", "#18181B", "#71717A", "#3F3F46", "#27272A",
            "#D4D4D8", "#E4E4E7", "#D4D4D8", "#2563EB", "#6366F1", "#0EA5E9", "#16A34A",
            "#F59E0B", "#10B981", "#8B5CF6",
        ],
    },
    RawTheme {
        id: "arctic_blue",
        name: "Arctic Blue",
        category: ThemeCategory::Light,
        is_dark: false,
        radius: 8,
        opacity: 0.94,
        colors: [
            "#EFF6FF", "#F8FBFF", "#E0EEFF", "#0C1E3C", "#476A96", "#0284C7", "#0369A1",
            "#BFDBFE", "#DCEEFF", "#BAE6FD", "#0284C7", "#4F46E5", "#06B6D4", "#059669",
            "#EA580C", "#0D9488", "#9333EA",
        ],
    },
    RawTheme {
        id: "clean_silver",
        name: "Clean Silver",
        category: ThemeCategory::Light,
        is_dark: false,
        radius: 6,
        opacity: 0.94,
        colors: [
            "#EAECEF", "#F5F7FA", "#DFE3E8", "#111827", "#6B7280", "#2563EB", "#1E40AF",
            "#CBD5E1", "#E2E8F0", "#CBD5E1", "#1D4ED8", "#7C3AED", "#0284C7", "#15803D",
            "#D97706", "#059669", "#BE185D",
        ],
    },
    RawTheme {
        id: "frost",
        name: "Frost",
        category: ThemeCategory::Light,
        is_dark: false,
        radius: 10,
        opacity: 0.88,
        colors: [
            "#F0F7FA", "#FAFCFE", "#E2EFF5", "#0F293A", "#52788D", "#0EA5E9", "#0284C7",
            "#CFE5F0", "#E0F2FE", "#BAE6FD", "#0EA5E9", "#6366F1", "#14B8A6", "#10B981",
            "#F59E0B", "#06B6D4", "#8B5CF6",
        ],
    },
    RawTheme {
        id: "cloud",
        name: "Cloud",
        category: ThemeCategory::Light,
        is_dark: false,
        radius: 10,
        opacity: 0.94,
        colors: [
            "#F9FAFB", "#FFFFFF", "#F3F4F6", "#111827", "#6B7280", "#4F46E5", "#4338CA",
            "#E5E7EB", "#EEF2FF", "#E0E7FF", "#4F46E5", "#7C3AED", "#0EA5E9", "#10B981",
            "#F59E0B", "#14B8A6", "#EC4899",
        ],
    },
    // ---- Dark (7) ----
    RawTheme {
        id: "midnight",
        name: "Midnight",
        category: ThemeCategory::Dark,
        is_dark: true,
        radius: 8,
        opacity: 0.92,
        colors: [
            "#0B1120", "#111B33", "#182442", "#F8FAFC", "#94A3B8", "#2563EB", "#3B82F6",
            "#233252", "#1D2C4D", "#283B66", "#38BDF8", "#A78BFA", "#22D3EE", "#22C55E",
            "#FB923C", "#34D399", "#F472B6",
        ],
    },
    RawTheme {
        id: "deep_graphite",
        name: "Deep Graphite",
        category: ThemeCategory::Dark,
        is_dark: true,
        radius: 8,
        opacity: 0.92,
        colors: [
            "#141619", "#1C1F24", "#242830", "#F3F4F6", "#9CA3AF", "#3B82F6", "#60A5FA",
            "#2F3540", "#2A2F3A", "#353C4A", "#38BDF8", "#C084FC", "#06B6D4", "#4ADE80",
            "#FB923C", "#34D399", "#F472B6",
        ],
    },
    RawTheme {
        id: "amoled_black",
        name: "AMOLED Black",
        category: ThemeCategory::Dark,
        is_dark: true,
        radius: 6,
        opacity: 0.96,
        colors: [
            "#000000", "#08090C", "#12141A", "#FFFFFF", "#A1A1AA", "#06B6D4", "#22D3EE",
            "#27272A", "#18181B", "#27272A", "#22D3EE", "#C084FC", "#38BDF8", "#4ADE80",
            "#FBBF24", "#34D399", "#FB7185",
        ],
    },
    RawTheme {
        id: "dark_slate",
        name: "Dark Slate",
        category: ThemeCategory::Dark,
        is_dark: true,
        radius: 8,
        opacity: 0.92,
        colors: [
            "#0F172A", "#1E293B", "#283548", "#F1F5F9", "#94A3B8", "#0EA5E9", "#38BDF8",
            "#334155", "#293548", "#334155", "#38BDF8", "#A855F7", "#22D3EE", "#22C55E",
            "#F97316", "#2DD4BF", "#EC4899",
        ],
    },
    RawTheme {
        id: "carbon",
        name: "Carbon",
        category: ThemeCategory::Dark,
        is_dark: true,
        radius: 6,
        opacity: 0.92,
        colors: [
            "#18181B", "#222226", "#2C2C32", "#FAFAFA", "#A1A1AA", "#E11D48", "#F43F5E",
            "#3F3F46", "#2E2E35", "#3B3B44", "#60A5FA", "#A78BFA", "#22D3EE", "#4ADE80",
            "#FB923C", "#34D399", "#F43F5E",
        ],
    },
    RawTheme {
        id: "obsidian",
        name: "Obsidian",
        category: ThemeCategory::Dark,
        is_dark: true,
        radius: 8,
        opacity: 0.92,
        colors: [
            "#0C0A14", "#151224", "#1F1A33", "#F5F3FF", "#A79DC9", "#8B5CF6", "#A78BFA",
            "#2E264D", "#261F42", "#342A59", "#60A5FA", "#C084FC", "#22D3EE", "#34D399",
            "#FB923C", "#4ADE80", "#F472B6",
        ],
    },
    RawTheme {
        id: "night_blue",
        name: "Night Blue",
        category: ThemeCategory::Dark,
        is_dark: true,
        radius: 8,
        opacity: 0.92,
        colors: [
            "#091326", "#10203D", "#172D54", "#EFF6FF", "#93C5FD", "#38BDF8", "#7DD3FC",
            "#1E3A66", "#1B335C", "#254478", "#38BDF8", "#818CF8", "#22D3EE", "#4ADE80",
            "#FBBF24", "#34D399", "#F472B6",
        ],
    },
    // ---- Colorful (8) ----
    RawTheme {
        id: "ocean_blue",
        name: "Ocean Blue",
        category: ThemeCategory::Colorful,
        is_dark: true,
        radius: 8,
        opacity: 0.92,
        colors: [
            "#061D2E", "#0B2C45", "#113D5E", "#ECFEFF", "#7DD3FC", "#0EA5E9", "#38BDF8",
            "#164E75", "#124263", "#195882", "#38BDF8", "#A5B4FC", "#2DD4BF", "#34D399",
            "#FBBF24", "#22D3EE", "#F472B6",
        ],
    },
    RawTheme {
        id: "cyber_cyan",
        name: "Cyber Cyan",
        category: ThemeCategory::Colorful,
        is_dark: true,
        radius: 8,
        opacity: 0.92,
        colors: [
            "#051018", "#0A1C29", "#10293B", "#E0F9FF", "#67E8F9", "#06B6D4", "#22D3EE",
            "#155E75", "#123D4F", "#164E63", "#22D3EE", "#A78BFA", "#38BDF8", "#4ADE80",
            "#F59E0B", "#2DD4BF", "#F472B6",
        ],
    },
    RawTheme {
        id: "purple_haze",
        name: "Purple Haze",
        category: ThemeCategory::Colorful,
        is_dark: true,
        radius: 8,
        opacity: 0.92,
        colors: [
            "#150B24", "#211238", "#2E1A4D", "#FAF5FF", "#C4B5FD", "#A855F7", "#C084FC",
            "#4C1D95", "#3B1B66", "#4E2485", "#38BDF8", "#D946EF", "#22D3EE", "#4ADE80",
            "#FB923C", "#34D399", "#F472B6",
        ],
    },
    RawTheme {
        id: "emerald",
        name: "Emerald",
        category: ThemeCategory::Colorful,
        is_dark: true,
        radius: 8,
        opacity: 0.92,
        colors: [
            "#051B14", "#0A2A20", "#103B2D", "#ECFDF5", "#6EE7B7", "#10B981", "#34D399",
            "#065F46", "#0D4735", "#125E47", "#34D399", "#38BDF8", "#2DD4BF", "#4ADE80",
            "#FBBF24", "#10B981", "#A78BFA",
        ],
    },
    RawTheme {
        id: "sunset",
        name: "Sunset",
        category: ThemeCategory::Colorful,
        is_dark: true,
        radius: 8,
        opacity: 0.92,
        colors: [
            "#1D1014", "#2B171D", "#3B2028", "#FFF1F2", "#FDA4AF", "#F97316", "#FB923C",
            "#6B2737", "#4A1E29", "#612736", "#FB923C", "#F472B6", "#FBBF24", "#34D399",
            "#FB7185", "#FACC15", "#C084FC",
        ],
    },
    RawTheme {
        id: "neon",
        name: "Neon",
        category: ThemeCategory::Colorful,
        is_dark: true,
        radius: 8,
        opacity: 0.92,
        colors: [
            "#090910", "#111122", "#191933", "#FFFFFF", "#A5B4FC", "#EC4899", "#F472B6",
            "#3730A3", "#241E4A", "#312966", "#00F5D4", "#F72585", "#4CC9F0", "#38B000",
            "#FEE440", "#72EFDD", "#B5179E",
        ],
    },
    RawTheme {
        id: "aurora",
        name: "Aurora",
        category: ThemeCategory::Colorful,
        is_dark: true,
        radius: 8,
        opacity: 0.92,
        colors: [
            "#07151E", "#0C212E", "#122F40", "#F0FDFA", "#81E6D9", "#14B8A6", "#2DD4BF",
            "#1E4D5C", "#163B47", "#1D4F5E", "#2DD4BF", "#A78BFA", "#38BDF8", "#4ADE80",
            "#FBBF24", "#34D399", "#F472B6",
        ],
    },
    RawTheme {
        id: "retro_terminal",
        name: "Retro Terminal",
        category: ThemeCategory::Colorful,
        is_dark: true,
        radius: 2,
        opacity: 0.96,
        colors: [
            "#050C07", "#0A170E", "#102416", "#4ADE80", "#22C55E", "#22C55E", "#4ADE80",
            "#14532D", "#12381F", "#164A29", "#4ADE80", "#86EFAC", "#22C55E", "#4ADE80",
            "#A3E635", "#22C55E", "#34D399",
        ],
    },
    // ---- Special (5) ----
    RawTheme {
        id: "win11_inspired",
        name: "Windows 11 Inspired",
        category: ThemeCategory::Special,
        is_dark: true,
        radius: 8,
        opacity: 0.90,
        colors: [
            "#1C1C1E", "#262629", "#303034", "#FFFFFF", "#B4B4BA", "#60CDFF", "#7DD8FF",
            "#3A3A3F", "#333338", "#3F3F46", "#60CDFF", "#B4A0FF", "#4CC2FF", "#6CCB5F",
            "#FCE100", "#6CCB5F", "#F7630C",
        ],
    },
    RawTheme {
        id: "minimal_monochrome",
        name: "Minimal Monochrome",
        category: ThemeCategory::Special,
        is_dark: true,
        radius: 4,
        opacity: 0.92,
        colors: [
            "#111111", "#1B1B1B", "#252525", "#F5F5F5", "#A3A3A3", "#E5E5E5", "#FFFFFF",
            "#333333", "#2B2B2B", "#3A3A3A", "#E5E5E5", "#C4C4C4", "#A3A3A3", "#D4D4D4",
            "#9CA3AF", "#E5E5E5", "#737373",
        ],
    },
    RawTheme {
        id: "professional",
        name: "Professional",
        category: ThemeCategory::Special,
        is_dark: true,
        radius: 6,
        opacity: 0.92,
        colors: [
            "#131A24", "#1A2332", "#222E40", "#EDF2F7", "#94A3B8", "#3B82F6", "#60A5FA",
            "#2D3B50", "#263447", "#314259", "#60A5FA", "#A78BFA", "#38BDF8", "#34D399",
            "#F59E0B", "#2DD4BF", "#F472B6",
        ],
    },
    RawTheme {
        id: "high_contrast",
        name: "High Contrast",
        category: ThemeCategory::Special,
        is_dark: true,
        radius: 0,
        opacity: 1.0,
        colors: [
            "#000000", "#000000", "#111111", "#FFFFFF", "#FFFF00", "#00FFFF", "#FFFF00",
            "#FFFFFF", "#1A1A1A", "#333333", "#00FFFF", "#FF00FF", "#00FF00", "#00FF00",
            "#FFFF00", "#00FF00", "#FFFFFF",
        ],
    },
    RawTheme {
        id: "battery_saver",
        name: "Battery Saver",
        category: ThemeCategory::Special,
        is_dark: true,
        radius: 6,
        opacity: 0.96,
        colors: [
            "#0D1412", "#141F1B", "#1B2A25", "#E2F1EA", "#86A89B", "#10B981", "#34D399",
            "#243D33", "#1C3029", "#243E35", "#34D399", "#6EE7B7", "#2DD4BF", "#10B981",
            "#F59E0B", "#22C55E", "#A7F3D0",
        ],
    },
];

fn resolve(raw: &RawTheme) -> ThemeDefinition {
    let col = |i: usize| c(raw.colors[i]);
    let (status_good, status_warn, status_critical) = if raw.is_dark {
        ("#22C55E", "#F59E0B", "#EF4444")
    } else {
        ("#16A34A", "#D97706", "#DC2626")
    };
    let (status_good, status_warn, status_critical) = if raw.id == "high_contrast" {
        ("#00FF00", "#FFFF00", "#FF3333")
    } else {
        (status_good, status_warn, status_critical)
    };
    let accent = col(5);
    let selection = if raw.is_dark {
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 68)
    } else {
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 42)
    };
    ThemeDefinition {
        id: raw.id,
        name: raw.name,
        category: raw.category,
        is_dark: raw.is_dark,
        radius: raw.radius,
        opacity: raw.opacity,
        border_thickness: if raw.id == "high_contrast" { 2.0 } else { 1.0 },
        palette: ThemePalette {
            background: col(0),
            surface: col(1),
            surface_alt: col(2),
            foreground: col(3),
            secondary_text: col(4),
            accent,
            accent_hover: col(6),
            border: col(7),
            hover: col(8),
            active: col(9),
            selection,
            status_good: c(status_good),
            status_warn: c(status_warn),
            status_critical: c(status_critical),
            cpu_graph: col(10),
            ram_graph: col(11),
            gpu_graph: col(12),
            net_down_graph: col(13),
            net_up_graph: col(14),
            battery_graph: col(15),
            storage_graph: col(16),
        },
    }
}

pub fn builtin_themes() -> Vec<ThemeDefinition> {
    RAW_THEMES.iter().map(resolve).collect()
}

pub fn theme_by_id(id: &str) -> ThemeDefinition {
    RAW_THEMES
        .iter()
        .find(|t| t.id == id)
        .map(resolve)
        .unwrap_or_else(|| resolve(&RAW_THEMES[7]))
}

pub fn metric_color(theme: &ThemeDefinition, kind: crate::model::MetricKind) -> Color32 {
    use crate::model::MetricKind as M;
    match kind {
        M::Cpu => theme.palette.cpu_graph,
        M::Ram => theme.palette.ram_graph,
        M::Gpu => theme.palette.gpu_graph,
        M::Network => theme.palette.net_down_graph,
        M::Battery => theme.palette.battery_graph,
        M::Storage => theme.palette.storage_graph,
        M::Power => theme.palette.status_warn,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_twenty_seven_unique_themes() {
        let themes = builtin_themes();
        assert_eq!(themes.len(), 27);
        let mut ids: Vec<&str> = themes.iter().map(|t| t.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 27);
    }

    #[test]
    fn category_counts_match_byteon() {
        let themes = builtin_themes();
        let count = |cat| themes.iter().filter(|t| t.category == cat).count();
        assert_eq!(count(ThemeCategory::Light), 7);
        assert_eq!(count(ThemeCategory::Dark), 7);
        assert_eq!(count(ThemeCategory::Colorful), 8);
        assert_eq!(count(ThemeCategory::Special), 5);
    }

    #[test]
    fn midnight_and_high_contrast_resolve() {
        let midnight = theme_by_id("midnight");
        assert_eq!(midnight.palette.background, Color32::from_rgb(0x0B, 0x11, 0x20));
        assert_eq!(midnight.palette.cpu_graph, Color32::from_rgb(0x38, 0xBD, 0xF8));
        let hc = theme_by_id("high_contrast");
        assert_eq!(hc.border_thickness, 2.0);
        assert_eq!(hc.palette.status_critical, Color32::from_rgb(0xFF, 0x33, 0x33));
        assert_eq!(theme_by_id("does_not_exist").id, "midnight");
    }
}
