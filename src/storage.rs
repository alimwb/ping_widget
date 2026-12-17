use crate::config::{ServerTarget, ThemeMode};
use std::fs;
use std::path::{Path, PathBuf};

pub struct SavedConfig {
    pub theme: ThemeMode,
    pub alert_blink: bool,
    pub custom_servers: Vec<ServerTarget>,
}

impl Default for SavedConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::System,
            alert_blink: false,
            custom_servers: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunMode {
    Portable,
    Installed,
}

/// Returns the canonical per-user installation directory on Windows (`%LOCALAPPDATA%\Programs\PingWidget`).
#[cfg(target_os = "windows")]
pub fn windows_install_dir() -> Option<PathBuf> {
    let local_app_data = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(local_app_data).join("Programs").join("PingWidget"))
}

/// Determines whether the current executable is running in Installed or Portable mode.
/// - If `portable.flag` exists next to the executable -> always Portable.
/// - On Windows, if running from `Programs\PingWidget` or `Program Files` -> Installed.
/// - Otherwise -> Portable.
pub fn detect_run_mode_for(exe_path: &Path) -> RunMode {
    if let Some(dir) = exe_path.parent() {
        if !dir.as_os_str().is_empty() && dir.join("portable.flag").exists() {
            return RunMode::Portable;
        }
    }

    let normalized = exe_path
        .to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase();
    let dir_str = match normalized.rfind('/') {
        Some(idx) => &normalized[..idx],
        None => "",
    };

    if dir_str.contains("/programs/pingwidget")
        || dir_str.contains("/program files/pingwidget")
        || dir_str.contains("/program files (x86)/pingwidget")
        || dir_str.ends_with("/.local/bin")
        || dir_str.contains("/.local/bin/")
        || dir_str.starts_with("/usr/")
        || dir_str.starts_with("/opt/")
        || dir_str.contains("/applications/")
    {
        return RunMode::Installed;
    }

    RunMode::Portable
}

pub fn current_run_mode() -> RunMode {
    std::env::current_exe()
        .map(|p| detect_run_mode_for(&p))
        .unwrap_or(RunMode::Portable)
}

fn config_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let mode = detect_run_mode_for(&exe);

    if mode == RunMode::Installed {
        #[cfg(target_os = "windows")]
        if let Some(app_data) = std::env::var_os("APPDATA") {
            let dir = PathBuf::from(app_data).join("PingWidget");
            let _ = fs::create_dir_all(&dir);
            return Some(dir.join("config.txt"));
        }

        #[cfg(not(target_os = "windows"))]
        if let Some(home) = std::env::var_os("HOME") {
            let dir = PathBuf::from(home).join(".config").join("ping_widget");
            let _ = fs::create_dir_all(&dir);
            return Some(dir.join("config.txt"));
        }
    }

    let dir = exe.parent()?;
    Some(dir.join("ping_widget_config.txt"))
}

pub fn load_config() -> SavedConfig {
    let Some(path) = config_path() else {
        return SavedConfig::default();
    };
    let Ok(content) = fs::read_to_string(path) else {
        return SavedConfig::default();
    };
    parse_config(&content)
}

pub fn save_config(theme: ThemeMode, alert_blink: bool, servers: &[ServerTarget]) {
    let Some(path) = config_path() else {
        return;
    };
    let content = serialize_config(theme, alert_blink, servers);
    let _ = fs::write(path, content);
}

pub fn parse_config(content: &str) -> SavedConfig {
    let mut cfg = SavedConfig::default();
    for line in content.lines() {
        let line = line.trim();
        if let Some(val) = line.strip_prefix("theme=") {
            cfg.theme = ThemeMode::from_str(val);
        } else if let Some(val) = line.strip_prefix("blink=") {
            cfg.alert_blink = matches!(val.trim().to_ascii_lowercase().as_str(), "1" | "true" | "on");
        } else if let Some(val) = line.strip_prefix("server=") {
            let mut parts = val.splitn(2, '|');
            let host = parts.next().unwrap_or("").trim();
            let name = parts.next().unwrap_or("Custom").trim();
            if is_valid_host(host) {
                cfg.custom_servers.push(ServerTarget::custom(
                    host.to_string(),
                    if name.is_empty() {
                        "Custom".to_string()
                    } else {
                        name.to_string()
                    },
                ));
            }
        }
    }
    cfg
}

pub fn serialize_config(theme: ThemeMode, alert_blink: bool, servers: &[ServerTarget]) -> String {
    let mut out = format!(
        "theme={}\nblink={}\n",
        theme.as_str(),
        if alert_blink { "on" } else { "off" }
    );
    for srv in servers.iter().filter(|s| s.is_custom) {
        out.push_str(&format!("server={}|{}\n", srv.host, srv.name));
    }
    out
}

/// Validates IP addresses (IPv4/IPv6) or hostnames safely before passing to `ping`.
pub fn is_valid_host(host: &str) -> bool {
    let h = host.trim();
    if h.is_empty() || h.len() > 64 {
        return false;
    }
    if h.starts_with('-') {
        return false;
    }
    h.chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_hosts_safely() {
        assert!(is_valid_host("8.8.8.8"));
        assert!(is_valid_host("my-server.example.com"));
        assert!(is_valid_host("2001:4860:4860::8888"));
        assert!(!is_valid_host(""));
        assert!(!is_valid_host("-n 5 8.8.8.8"));
        assert!(!is_valid_host("8.8.8.8 && calc"));
    }

    #[test]
    fn roundtrips_config_format() {
        let servers = vec![
            ServerTarget::builtin("8.8.8.8", "Google DNS"),
            ServerTarget::custom("185.10.20.30".into(), "My VPS".into()),
        ];
        assert!(!SavedConfig::default().alert_blink);
        let text = serialize_config(ThemeMode::Light, true, &servers);
        let parsed = parse_config(&text);
        assert_eq!(parsed.theme, ThemeMode::Light);
        assert!(parsed.alert_blink);
        assert_eq!(parsed.custom_servers.len(), 1);
        assert_eq!(parsed.custom_servers[0].host, "185.10.20.30");
        assert_eq!(parsed.custom_servers[0].name, "My VPS");

        let off_text = serialize_config(ThemeMode::Dark, false, &servers);
        assert!(!parse_config(&off_text).alert_blink);
    }

    #[test]
    fn detects_portable_vs_installed_paths() {
        assert_eq!(
            detect_run_mode_for(Path::new(r"E:\Rust\ping_widget\ping_widget.exe")),
            RunMode::Portable
        );
        assert_eq!(
            detect_run_mode_for(Path::new(
                r"C:\Users\demo\AppData\Local\Programs\PingWidget\ping_widget.exe"
            )),
            RunMode::Installed
        );
        assert_eq!(
            detect_run_mode_for(Path::new(r"C:\Program Files\PingWidget\ping_widget.exe")),
            RunMode::Installed
        );
        assert_eq!(
            detect_run_mode_for(Path::new("/usr/local/bin/ping_widget")),
            RunMode::Installed
        );
        assert_eq!(
            detect_run_mode_for(Path::new("/home/demo/.local/bin/ping_widget")),
            RunMode::Installed
        );
        assert_eq!(
            detect_run_mode_for(Path::new(
                "/Applications/PingWidget.app/Contents/MacOS/ping_widget"
            )),
            RunMode::Installed
        );
        assert_eq!(
            detect_run_mode_for(Path::new("/home/demo/Downloads/ping_widget")),
            RunMode::Portable
        );
    }
}
