/// Built-in Windows per-user installer & uninstaller (no Administrator privileges required).
/// Installs into `%LOCALAPPDATA%\Programs\PingWidget`, creates Start Menu shortcuts
/// (Ping Widget + Uninstall Ping Widget), registers in Windows Installed Apps, and preserves config.

use crate::platform::windows::ffi::*;
use crate::storage::windows_install_dir;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const UNINSTALL_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\PingWidget";

fn start_menu_dir() -> Option<PathBuf> {
    let app_data = std::env::var_os("APPDATA")?;
    Some(
        PathBuf::from(app_data)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Ping Widget"),
    )
}

fn legacy_start_menu_shortcut() -> Option<PathBuf> {
    let app_data = std::env::var_os("APPDATA")?;
    Some(
        PathBuf::from(app_data)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Ping Widget.lnk"),
    )
}

fn ps_escape(s: &str) -> String {
    s.replace('\'', "''")
}

fn create_shortcut(lnk_path: &Path, target_exe: &Path, arguments: &str, description: &str) {
    if let Some(parent) = lnk_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let target_esc = ps_escape(&target_exe.display().to_string());
    let lnk_esc = ps_escape(&lnk_path.display().to_string());
    let args_esc = ps_escape(arguments);
    let desc_esc = ps_escape(description);
    let work_esc = target_exe
        .parent()
        .map(|p| ps_escape(&p.display().to_string()))
        .unwrap_or_default();

    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $s = $ws.CreateShortcut('{lnk_esc}'); \
         $s.TargetPath = '{target_esc}'; \
         $s.Arguments = '{args_esc}'; \
         $s.WorkingDirectory = '{work_esc}'; \
         $s.Description = '{desc_esc}'; \
         $s.Save()"
    );

    let _ = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
}

fn create_start_menu_shortcuts(target_exe: &Path) {
    if let Some(old_lnk) = legacy_start_menu_shortcut() {
        let _ = fs::remove_file(old_lnk);
    }
    let Some(dir) = start_menu_dir() else {
        return;
    };
    create_shortcut(
        &dir.join("Ping Widget.lnk"),
        target_exe,
        "",
        "Taskbar Internet Ping Monitor",
    );
    create_shortcut(
        &dir.join("Uninstall Ping Widget.lnk"),
        target_exe,
        "--uninstall",
        "Uninstall Ping Widget from this PC",
    );
}

fn register_in_installed_apps(install_dir: &Path, target_exe: &Path) {
    let uninstall_cmd = format!("\"{}\" --uninstall", target_exe.display());
    let version = env!("CARGO_PKG_VERSION");

    reg_write_hkcu_str(UNINSTALL_SUBKEY, "DisplayName", "Ping Widget");
    reg_write_hkcu_str(UNINSTALL_SUBKEY, "DisplayVersion", version);
    reg_write_hkcu_str(UNINSTALL_SUBKEY, "Publisher", "alimwb");
    reg_write_hkcu_str(UNINSTALL_SUBKEY, "InstallLocation", &install_dir.display().to_string());
    reg_write_hkcu_str(UNINSTALL_SUBKEY, "DisplayIcon", &target_exe.display().to_string());
    reg_write_hkcu_str(UNINSTALL_SUBKEY, "UninstallString", &uninstall_cmd);
    reg_write_hkcu_dword(UNINSTALL_SUBKEY, "NoModify", 1);
    reg_write_hkcu_dword(UNINSTALL_SUBKEY, "NoRepair", 1);
    reg_write_hkcu_dword(UNINSTALL_SUBKEY, "EstimatedSize", 512);
}

fn migrate_portable_config_if_present(src_exe: &Path) {
    let Some(src_dir) = src_exe.parent() else {
        return;
    };
    let portable_cfg = src_dir.join("ping_widget_config.txt");
    if !portable_cfg.is_file() {
        return;
    }
    if let Some(app_data) = std::env::var_os("APPDATA") {
        let dest_dir = PathBuf::from(app_data).join("PingWidget");
        let dest_cfg = dest_dir.join("config.txt");
        if !dest_cfg.exists() {
            let _ = fs::create_dir_all(&dest_dir);
            let _ = fs::copy(&portable_cfg, &dest_cfg);
        }
    }
}

/// Installs Ping Widget for the current user and optionally enables Startup.
pub fn install_to_system(enable_startup: bool) -> Result<PathBuf, String> {
    let current_exe = std::env::current_exe().map_err(|e| format!("current_exe failed: {e}"))?;
    let install_dir = windows_install_dir().ok_or_else(|| "LOCALAPPDATA is not set".to_string())?;
    let dest_exe = install_dir.join("ping_widget.exe");

    fs::create_dir_all(&install_dir)
        .map_err(|e| format!("Failed to create install folder: {e}"))?;

    if current_exe != dest_exe {
        fs::copy(&current_exe, &dest_exe)
            .map_err(|e| format!("Failed to copy executable (close any installed copy first): {e}"))?;
    }

    migrate_portable_config_if_present(&current_exe);
    create_start_menu_shortcuts(&dest_exe);
    register_in_installed_apps(&install_dir, &dest_exe);

    if enable_startup || is_startup_enabled() {
        set_startup_enabled_for_path(true, &dest_exe);
    }

    Ok(dest_exe)
}

/// Removes Startup entry, Start Menu shortcuts, Add/Remove Programs registration,
/// and schedules clean deletion of the installed directory after this process exits.
pub fn uninstall_from_system() {
    set_startup_enabled(false);

    if let Some(old_lnk) = legacy_start_menu_shortcut() {
        let _ = fs::remove_file(old_lnk);
    }
    if let Some(dir) = start_menu_dir() {
        let _ = fs::remove_dir_all(dir);
    }

    reg_delete_hkcu_tree(UNINSTALL_SUBKEY);

    if let Some(install_dir) = windows_install_dir() {
        if install_dir.exists() {
            let dir_esc = ps_escape(&install_dir.display().to_string());
            let script = format!(
                "Start-Sleep -Seconds 2; \
                 Get-Process -Name ping_widget -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue; \
                 Start-Sleep -Milliseconds 300; \
                 Remove-Item -LiteralPath '{dir_esc}' -Recurse -Force -ErrorAction SilentlyContinue"
            );
            let _ = Command::new("powershell")
                .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
    }
}

/// Launches the installed executable after a brief delay so the portable instance can exit
/// and release its single-instance mutex cleanly.
pub fn launch_installed_delayed(exe_path: &Path) {
    let exe_esc = ps_escape(&exe_path.display().to_string());
    let script = format!(
        "Start-Sleep -Seconds 1; Start-Process -FilePath '{exe_esc}'"
    );
    let _ = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}
