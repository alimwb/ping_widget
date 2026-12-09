/// Native per-user installer, uninstaller, app icon, and Startup manager for macOS and Linux
/// (no root/sudo privileges required).
///
/// - Binary install location: `~/.local/bin/ping_widget`
/// - Linux app icon:          `~/.local/share/icons/hicolor/512x512/apps/ping-widget.png`
/// - Linux app shortcut:      `~/.local/share/applications/ping-widget.desktop`
/// - Linux Startup (XDG):     `~/.config/autostart/ping-widget.desktop`
/// - macOS app bundle:        `~/Applications/Ping Widget.app` (with `AppIcon.icns`)
/// - macOS Startup:           `~/Library/LaunchAgents/com.alimwb.pingwidget.plist`

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

#[cfg(target_os = "macos")]
use std::process::Command;

#[cfg(target_os = "macos")]
const APP_ICON_ICNS: &[u8] = include_bytes!("../../../assets/icon.icns");

#[cfg(not(target_os = "macos"))]
const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/icon.png");

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

pub fn unix_install_dir() -> Option<PathBuf> {
    Some(home_dir()?.join(".local").join("bin"))
}

pub fn installed_binary_path() -> Option<PathBuf> {
    Some(unix_install_dir()?.join("ping_widget"))
}

#[cfg(target_os = "macos")]
fn startup_entry_path() -> Option<PathBuf> {
    Some(
        home_dir()?
            .join("Library")
            .join("LaunchAgents")
            .join("com.alimwb.pingwidget.plist"),
    )
}

#[cfg(not(target_os = "macos"))]
fn startup_entry_path() -> Option<PathBuf> {
    Some(
        home_dir()?
            .join(".config")
            .join("autostart")
            .join("ping-widget.desktop"),
    )
}

#[cfg(target_os = "macos")]
fn macos_app_bundle_path() -> Option<PathBuf> {
    Some(home_dir()?.join("Applications").join("Ping Widget.app"))
}

#[cfg(target_os = "macos")]
fn legacy_macos_command_path() -> Option<PathBuf> {
    Some(home_dir()?.join("Applications").join("Ping Widget.command"))
}

#[cfg(not(target_os = "macos"))]
fn linux_desktop_entry_path() -> Option<PathBuf> {
    Some(
        home_dir()?
            .join(".local")
            .join("share")
            .join("applications")
            .join("ping-widget.desktop"),
    )
}

#[cfg(not(target_os = "macos"))]
fn linux_icon_path() -> Option<PathBuf> {
    Some(
        home_dir()?
            .join(".local")
            .join("share")
            .join("icons")
            .join("hicolor")
            .join("512x512")
            .join("apps")
            .join("ping-widget.png"),
    )
}

pub fn is_startup_enabled() -> bool {
    startup_entry_path().is_some_and(|p| p.is_file())
}

#[cfg(target_os = "macos")]
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(target_os = "macos")]
pub fn set_startup_enabled_for_path(enable: bool, exe_path: &Path) -> Result<(), String> {
    let plist_path =
        startup_entry_path().ok_or_else(|| "HOME environment variable is not set".to_string())?;

    if enable {
        if let Some(parent) = plist_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create LaunchAgents folder: {e}"))?;
        }
        let exe_xml = xml_escape(&exe_path.display().to_string());
        let plist = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.alimwb.pingwidget</string>
    <key>ProgramArguments</key>
    <array>
        <string>/usr/bin/open</string>
        <string>-a</string>
        <string>Terminal</string>
        <string>{exe_xml}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <false/>
</dict>
</plist>
"#
        );
        fs::write(&plist_path, plist).map_err(|e| format!("Failed to write LaunchAgent: {e}"))?;
    } else if plist_path.exists() {
        let _ = Command::new("launchctl")
            .args(["unload", &plist_path.to_string_lossy()])
            .output();
        let _ = fs::remove_file(&plist_path);
    }

    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn set_startup_enabled_for_path(enable: bool, exe_path: &Path) -> Result<(), String> {
    let desktop_path =
        startup_entry_path().ok_or_else(|| "HOME environment variable is not set".to_string())?;

    if enable {
        if let Some(parent) = desktop_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create XDG autostart folder: {e}"))?;
        }
        let content = format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Name=Ping Widget\n\
             Comment=Lightweight Internet Ping Monitor\n\
             Icon=ping-widget\n\
             Exec=\"{}\"\n\
             Terminal=true\n\
             X-GNOME-Autostart-enabled=true\n",
            exe_path.display()
        );
        fs::write(&desktop_path, content)
            .map_err(|e| format!("Failed to write autostart entry: {e}"))?;
    } else if desktop_path.exists() {
        let _ = fs::remove_file(&desktop_path);
    }

    Ok(())
}

pub fn set_startup_enabled(enable: bool) -> Result<(), String> {
    if enable {
        let exe = std::env::current_exe()
            .map_err(|e| format!("Failed to resolve current executable: {e}"))?;
        set_startup_enabled_for_path(true, &exe)
    } else {
        set_startup_enabled_for_path(false, Path::new(""))
    }
}

fn create_launcher_shortcut(target_exe: &Path) {
    #[cfg(target_os = "macos")]
    {
        if let Some(legacy) = legacy_macos_command_path() {
            let _ = fs::remove_file(legacy);
        }
        let Some(app_dir) = macos_app_bundle_path() else {
            return;
        };
        let macos_dir = app_dir.join("Contents").join("MacOS");
        let res_dir = app_dir.join("Contents").join("Resources");
        if fs::create_dir_all(&macos_dir).is_err() || fs::create_dir_all(&res_dir).is_err() {
            return;
        }

        let version = env!("CARGO_PKG_VERSION");
        let info_plist = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>Ping Widget</string>
    <key>CFBundleDisplayName</key>
    <string>Ping Widget</string>
    <key>CFBundleIdentifier</key>
    <string>com.alimwb.pingwidget</string>
    <key>CFBundleVersion</key>
    <string>{version}</string>
    <key>CFBundleShortVersionString</key>
    <string>{version}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleExecutable</key>
    <string>ping-widget-launcher</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
</dict>
</plist>
"#
        );
        let _ = fs::write(app_dir.join("Contents").join("Info.plist"), info_plist);
        let _ = fs::write(res_dir.join("AppIcon.icns"), APP_ICON_ICNS);

        let escaped = target_exe.display().to_string().replace('"', "\\\"");
        let launcher_script = format!("#!/bin/sh\nexec /usr/bin/open -a Terminal \"{escaped}\"\n");
        let launcher_path = macos_dir.join("ping-widget-launcher");
        if fs::write(&launcher_path, launcher_script).is_ok() {
            let _ = fs::set_permissions(&launcher_path, fs::Permissions::from_mode(0o755));
        }
    }

    #[cfg(not(target_os = "macos"))]
    {
        if let Some(icon_dst) = linux_icon_path() {
            if let Some(parent) = icon_dst.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::write(&icon_dst, APP_ICON_PNG);
        }

        if let Some(shortcut) = linux_desktop_entry_path() {
            if let Some(parent) = shortcut.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let content = format!(
                "[Desktop Entry]\n\
                 Type=Application\n\
                 Name=Ping Widget\n\
                 Comment=Lightweight Internet Ping Monitor\n\
                 Icon=ping-widget\n\
                 Exec=\"{}\"\n\
                 Terminal=true\n\
                 Categories=Network;Monitor;Utility;\n",
                target_exe.display()
            );
            let _ = fs::write(&shortcut, content);
        }
    }
}

fn migrate_portable_config_if_present(src_exe: &Path) {
    let Some(src_dir) = src_exe.parent() else {
        return;
    };
    let portable_cfg = src_dir.join("ping_widget_config.txt");
    if !portable_cfg.is_file() {
        return;
    }
    if let Some(home) = home_dir() {
        let dest_dir = home.join(".config").join("ping_widget");
        let dest_cfg = dest_dir.join("config.txt");
        if !dest_cfg.exists() {
            let _ = fs::create_dir_all(&dest_dir);
            let _ = fs::copy(&portable_cfg, &dest_cfg);
        }
    }
}

pub fn install_to_system(enable_startup: bool) -> Result<(PathBuf, bool), String> {
    let current_exe =
        std::env::current_exe().map_err(|e| format!("Failed to resolve current_exe: {e}"))?;
    let install_dir =
        unix_install_dir().ok_or_else(|| "HOME environment variable is not set".to_string())?;
    let dest_exe = install_dir.join("ping_widget");

    fs::create_dir_all(&install_dir)
        .map_err(|e| format!("Failed to create {}: {e}", install_dir.display()))?;

    if current_exe != dest_exe {
        let staged = install_dir.join(".ping_widget.install.tmp");
        fs::copy(&current_exe, &staged)
            .map_err(|e| format!("Failed to copy binary to {}: {e}", dest_exe.display()))?;
        fs::set_permissions(&staged, fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("Failed to chmod installed binary: {e}"))?;
        fs::rename(&staged, &dest_exe)
            .map_err(|e| format!("Failed to place installed binary: {e}"))?;
    }

    migrate_portable_config_if_present(&current_exe);
    create_launcher_shortcut(&dest_exe);

    if enable_startup || is_startup_enabled() {
        set_startup_enabled_for_path(true, &dest_exe)?;
    }

    let in_path = std::env::var("PATH")
        .map(|p| {
            let dir_str = install_dir.to_string_lossy();
            p.split(':').any(|entry| entry == dir_str.as_ref())
        })
        .unwrap_or(false);

    Ok((dest_exe, in_path))
}

pub fn uninstall_from_system() -> Result<(), String> {
    let _ = set_startup_enabled(false);

    #[cfg(target_os = "macos")]
    {
        if let Some(app_dir) = macos_app_bundle_path() {
            let _ = fs::remove_dir_all(app_dir);
        }
        if let Some(legacy) = legacy_macos_command_path() {
            let _ = fs::remove_file(legacy);
        }
    }

    #[cfg(not(target_os = "macos"))]
    {
        if let Some(shortcut) = linux_desktop_entry_path() {
            let _ = fs::remove_file(shortcut);
        }
        if let Some(icon) = linux_icon_path() {
            let _ = fs::remove_file(icon);
        }
    }

    if let Some(bin) = installed_binary_path() {
        if bin.exists() {
            fs::remove_file(&bin)
                .map_err(|e| format!("Failed to remove {}: {e}", bin.display()))?;
        }
    }

    Ok(())
}
