/// Cross-platform configuration, theme palettes, thresholds, and server models.

pub const PING_INTERVAL_MS: u64 = 1500;
pub const MAX_HISTORY: usize = 80;
pub const MAX_SERVERS: usize = 6;

pub const GREEN_MAX_MS: u32 = 100;
pub const YELLOW_MAX_MS: u32 = 180;

// Windows UI dimensions
pub const BAR_W: i32 = 138;
pub const BAR_H: i32 = 38;
pub const POPUP_W: i32 = 450;
pub const POPUP_H: i32 = 450;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerTarget {
    pub host: String,
    pub name: String,
    pub is_custom: bool,
}

impl ServerTarget {
    pub fn builtin(host: &str, name: &str) -> Self {
        Self {
            host: host.to_string(),
            name: name.to_string(),
            is_custom: false,
        }
    }

    pub fn custom(host: String, name: String) -> Self {
        Self {
            host,
            name,
            is_custom: true,
        }
    }
}

pub fn default_targets() -> Vec<ServerTarget> {
    vec![
        ServerTarget::builtin("8.8.8.8", "Google DNS"),
        ServerTarget::builtin("1.1.1.1", "Cloudflare"),
        ServerTarget::builtin("4.2.2.4", "Level3"),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Dark,
    Light,
}

impl ThemeMode {
    pub fn cycle(self) -> Self {
        match self {
            ThemeMode::System => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::System => "Auto",
            ThemeMode::Dark => "Dark",
            ThemeMode::Light => "Light",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            ThemeMode::System => "system",
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "dark" => ThemeMode::Dark,
            "light" => ThemeMode::Light,
            _ => ThemeMode::System,
        }
    }
}

pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

#[derive(Clone, Copy, Debug)]
pub struct ThemePalette {
    pub bg_main: u32,
    pub bg_alert: u32,
    pub bg_card: u32,
    pub bg_card_active: u32,
    pub bg_input: u32,
    pub border: u32,
    pub border_active: u32,
    pub grid_line: u32,
    pub text_primary: u32,
    pub text_muted: u32,
    pub green: u32,
    pub yellow: u32,
    pub red: u32,
    pub neutral: u32,
}

pub const DARK_PALETTE: ThemePalette = ThemePalette {
    bg_main: rgb(19, 21, 28),
    bg_alert: rgb(62, 18, 26),
    bg_card: rgb(28, 31, 41),
    bg_card_active: rgb(35, 46, 68),
    bg_input: rgb(14, 16, 22),
    border: rgb(52, 57, 74),
    border_active: rgb(88, 152, 255),
    grid_line: rgb(42, 46, 62),
    text_primary: rgb(238, 241, 248),
    text_muted: rgb(145, 152, 172),
    green: rgb(46, 213, 115),
    yellow: rgb(255, 195, 18),
    red: rgb(255, 71, 87),
    neutral: rgb(165, 170, 185),
};

pub const LIGHT_PALETTE: ThemePalette = ThemePalette {
    bg_main: rgb(244, 246, 250),
    bg_alert: rgb(255, 226, 230),
    bg_card: rgb(255, 255, 255),
    bg_card_active: rgb(232, 242, 255),
    bg_input: rgb(255, 255, 255),
    border: rgb(208, 214, 226),
    border_active: rgb(37, 99, 235),
    grid_line: rgb(225, 230, 238),
    text_primary: rgb(22, 26, 36),
    text_muted: rgb(98, 107, 126),
    green: rgb(16, 158, 78),
    yellow: rgb(196, 134, 0),
    red: rgb(220, 38, 56),
    neutral: rgb(115, 122, 138),
};

impl ThemePalette {
    pub fn color_for_ms(&self, ms: u32) -> u32 {
        if ms <= GREEN_MAX_MS {
            self.green
        } else if ms <= YELLOW_MAX_MS {
            self.yellow
        } else {
            self.red
        }
    }
}

pub fn resolve_palette(mode: ThemeMode, system_is_dark: bool) -> ThemePalette {
    let is_dark = match mode {
        ThemeMode::System => system_is_dark,
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
    };
    if is_dark { DARK_PALETTE } else { LIGHT_PALETTE }
}
