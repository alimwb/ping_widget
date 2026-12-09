pub mod install;

use crate::config::{GREEN_MAX_MS, MAX_SERVERS, PING_INTERVAL_MS, YELLOW_MAX_MS};
use crate::ping;
use crate::state::{AppState, PingStatus};
use crate::storage::{RunMode, current_run_mode};
use crate::updater::{self, CURRENT_VERSION, UpdateState};
use std::io::{self, Read, Write};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

struct TerminalModeGuard {
    saved_stty: Option<String>,
}

impl TerminalModeGuard {
    fn enter_raw() -> Self {
        let is_tty = Command::new("test")
            .args(["-t", "0"])
            .stdin(Stdio::inherit())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);

        if !is_tty {
            return Self { saved_stty: None };
        }

        let saved = Command::new("stty")
            .arg("-g")
            .stdin(Stdio::inherit())
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        if saved.is_some() {
            let _ = Command::new("stty")
                .args(["-icanon", "-echo", "min", "0", "time", "0"])
                .stdin(Stdio::inherit())
                .status();
        }

        Self { saved_stty: saved }
    }

    fn suspend(&self) {
        if let Some(saved) = &self.saved_stty {
            let _ = Command::new("stty")
                .arg(saved)
                .stdin(Stdio::inherit())
                .status();
        }
    }

    fn resume(&self) {
        if self.saved_stty.is_some() {
            let _ = Command::new("stty")
                .args(["-icanon", "-echo", "min", "0", "time", "0"])
                .stdin(Stdio::inherit())
                .status();
        }
    }
}

impl Drop for TerminalModeGuard {
    fn drop(&mut self) {
        self.suspend();
    }
}

fn print_help() {
    println!("Ping Widget v{CURRENT_VERSION} — Lightweight Cross-Platform Internet Monitor");
    println!();
    println!("Usage:");
    println!("  ping_widget [HOST|HOST:PORT]   Launch interactive ping dashboard");
    println!("  ping_widget --install          Install to ~/.local/bin + launcher + Startup");
    println!("  ping_widget --install --no-startup");
    println!("  ping_widget --uninstall        Remove installed binary, launcher & Startup");
    println!("  ping_widget --enable-startup   Enable automatic launch on login");
    println!("  ping_widget --disable-startup  Disable automatic launch on login");
    println!("  ping_widget --check-update     Check GitHub Releases for a newer version");
    println!("  ping_widget --update           Download, verify SHA-256, and update in place");
    println!("  ping_widget --version          Show current version");
}

fn handle_cli_flags() -> Option<Option<String>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return Some(None);
    }

    match args[0].as_str() {
        "--help" | "-h" => {
            print_help();
            None
        }
        "--version" | "-V" => {
            println!("Ping Widget v{CURRENT_VERSION}");
            None
        }
        "--install" => {
            let enable_startup = !args.iter().any(|a| a == "--no-startup");
            match install::install_to_system(enable_startup) {
                Ok((dest, in_path)) => {
                    println!("Installed Ping Widget to {}", dest.display());
                    println!(
                        "Startup on login: {}",
                        if install::is_startup_enabled() {
                            "Enabled"
                        } else {
                            "Disabled"
                        }
                    );
                    if !in_path {
                        println!(
                            "Tip: Add ~/.local/bin to your PATH to run `ping_widget` from anywhere."
                        );
                    }
                }
                Err(err) => {
                    eprintln!("Install failed: {err}");
                    std::process::exit(1);
                }
            }
            None
        }
        "--uninstall" => {
            match install::uninstall_from_system() {
                Ok(()) => println!("Ping Widget uninstalled cleanly."),
                Err(err) => {
                    eprintln!("Uninstall failed: {err}");
                    std::process::exit(1);
                }
            }
            None
        }
        "--enable-startup" => {
            match install::set_startup_enabled(true) {
                Ok(()) => println!("Run at Startup enabled."),
                Err(err) => {
                    eprintln!("Failed to enable Startup: {err}");
                    std::process::exit(1);
                }
            }
            None
        }
        "--disable-startup" => {
            match install::set_startup_enabled(false) {
                Ok(()) => println!("Run at Startup disabled."),
                Err(err) => {
                    eprintln!("Failed to disable Startup: {err}");
                    std::process::exit(1);
                }
            }
            None
        }
        "--check-update" => {
            match updater::check_for_update() {
                Ok(Some(info)) => {
                    println!(
                        "Update available: v{} (current: v{CURRENT_VERSION})",
                        info.version
                    );
                    println!("Run `ping_widget --update` to download, verify SHA-256, and update.");
                }
                Ok(None) => {
                    println!("Ping Widget v{CURRENT_VERSION} is up to date.");
                }
                Err(err) => {
                    eprintln!("Update check failed: {err}");
                    std::process::exit(1);
                }
            }
            None
        }
        "--update" => {
            println!("Checking GitHub Releases for updates...");
            match updater::check_for_update() {
                Ok(Some(info)) => {
                    println!("Downloading {} (v{}) and verifying SHA-256...", info.asset_name, info.version);
                    match updater::download_and_apply_unix_update(&info) {
                        Ok(bin) => {
                            println!(
                                "Successfully updated Ping Widget to v{} at {}",
                                info.version,
                                bin.display()
                            );
                        }
                        Err(err) => {
                            eprintln!("Update failed: {err}");
                            std::process::exit(1);
                        }
                    }
                }
                Ok(None) => {
                    println!("Ping Widget v{CURRENT_VERSION} is already the latest version.");
                }
                Err(err) => {
                    eprintln!("Update check failed: {err}");
                    std::process::exit(1);
                }
            }
            None
        }
        arg if arg.starts_with('-') => {
            eprintln!("Unknown option: {arg}");
            print_help();
            std::process::exit(2);
        }
        custom_host => Some(Some(custom_host.to_string())),
    }
}

fn render_dashboard(state: &AppState, notice: Option<&str>) {
    let target = state.current_target();
    let stats = state.stats();
    let mode_lbl = match current_run_mode() {
        RunMode::Installed => "Installed",
        RunMode::Portable => "Portable",
    };
    let startup_lbl = if install::is_startup_enabled() {
        "\x1b[32mON\x1b[0m"
    } else {
        "\x1b[90mOFF\x1b[0m"
    };

    let (color_code, status_str) = if state.paused {
        ("\x1b[33m", "PAUSED".to_string())
    } else {
        match state.status {
            PingStatus::Online(ms) if ms <= GREEN_MAX_MS => ("\x1b[32m", format!("{ms} ms")),
            PingStatus::Online(ms) if ms <= YELLOW_MAX_MS => ("\x1b[33m", format!("{ms} ms")),
            PingStatus::Online(ms) => ("\x1b[31m", format!("{ms} ms")),
            PingStatus::Offline => ("\x1b[31m", "OFFLINE".to_string()),
            PingStatus::Checking => ("\x1b[37m", "...".to_string()),
        }
    };

    let spark: String = state
        .history
        .iter()
        .rev()
        .take(48)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .map(|s| match s {
            Some(ms) if *ms <= 40 => "\x1b[32m▁\x1b[0m",
            Some(ms) if *ms <= 80 => "\x1b[32m▂\x1b[0m",
            Some(ms) if *ms <= GREEN_MAX_MS => "\x1b[32m▄\x1b[0m",
            Some(ms) if *ms <= YELLOW_MAX_MS => "\x1b[33m▆\x1b[0m",
            Some(_) => "\x1b[31m▇\x1b[0m",
            None => "\x1b[31m×\x1b[0m",
        })
        .collect();

    let gw_label = state.router_host.as_deref().unwrap_or("Gateway");
    let (r_col, r_str, verdict) = match (&state.router_status, &state.status) {
        (PingStatus::Online(r_ms), PingStatus::Online(i_ms))
            if *r_ms <= 20 && *i_ms <= GREEN_MAX_MS =>
        {
            ("\x1b[32m", format!("{r_ms} ms"), "Wi-Fi & Internet OK")
        }
        (PingStatus::Online(r_ms), _) if *r_ms > 30 => (
            "\x1b[33m",
            format!("{r_ms} ms"),
            "High Wi-Fi / Modem lag!",
        ),
        (PingStatus::Online(r_ms), PingStatus::Online(_)) => {
            ("\x1b[32m", format!("{r_ms} ms"), "Wi-Fi OK • ISP lag")
        }
        (PingStatus::Online(r_ms), PingStatus::Offline) => {
            ("\x1b[33m", format!("{r_ms} ms"), "Wi-Fi OK • Internet DOWN")
        }
        (PingStatus::Offline, _) => ("\x1b[31m", "OFFLINE".to_string(), "Check Wi-Fi / Modem!"),
        _ => ("\x1b[90m", "...".to_string(), "Checking local link..."),
    };

    let mut servers_line = String::new();
    for (i, srv) in state.targets.iter().enumerate() {
        let num = i + 1;
        let ping_badge = match state.server_pings.get(i) {
            Some(PingStatus::Online(ms)) => format!("{ms}ms"),
            Some(PingStatus::Offline) => "OFF".to_string(),
            _ => "...".to_string(),
        };
        if i == state.target_idx {
            servers_line.push_str(&format!("\x1b[1;36m[{num}] {} ({ping_badge})\x1b[0m  ", srv.host));
        } else {
            servers_line.push_str(&format!("\x1b[90m[{num}] {} ({ping_badge})\x1b[0m  ", srv.host));
        }
    }

    let alert_lbl = if state.alert_blink_enabled {
        "\x1b[32mON\x1b[0m"
    } else {
        "\x1b[90mOFF\x1b[0m"
    };

    print!("\x1b[2J\x1b[H");
    if state.is_alert_active() && state.blink_phase {
        println!(
            "\x1b[1;41;97m ⚠ ALERT: {} — Ping Widget v{CURRENT_VERSION} \x1b[0m",
            status_str
        );
    } else {
        println!(
            "\x1b[1m=== Ping Widget v{CURRENT_VERSION} ===\x1b[0m   Mode: {mode_lbl}  |  Startup: {startup_lbl}  |  Alert: {alert_lbl}"
        );
    }

    match &state.update_state {
        UpdateState::Available(info) => {
            println!(
                "\x1b[1;36m⬆ Update available: v{} — press [u] to download, verify SHA-256 & restart!\x1b[0m",
                info.version
            );
        }
        UpdateState::Checking => {
            println!("\x1b[90mChecking GitHub Releases for updates...\x1b[0m");
        }
        UpdateState::Downloading(ver) => {
            println!("\x1b[33mDownloading & verifying Ping Widget v{ver}...\x1b[0m");
        }
        UpdateState::UpToDate => {
            println!("\x1b[32m✓ Up to date (v{CURRENT_VERSION})\x1b[0m");
        }
        UpdateState::Error(err) => {
            println!("\x1b[31mUpdate check error: {err}\x1b[0m");
        }
        UpdateState::Idle => {}
    }

    println!("Servers : {servers_line}");
    println!(
        "Target  : \x1b[1m{}\x1b[0m ({})  →  {color_code}\x1b[1m{status_str}\x1b[0m",
        target.host, target.name
    );
    println!(
        "Stats   : AVG {} ms | MIN {} | MAX {} | JITTER ±{} ms | LOSS {:.1}%",
        stats.avg_ms.map(|v| v.to_string()).unwrap_or_else(|| "--".into()),
        stats.min_ms.map(|v| v.to_string()).unwrap_or_else(|| "--".into()),
        stats.max_ms.map(|v| v.to_string()).unwrap_or_else(|| "--".into()),
        stats.jitter_ms.map(|v| v.to_string()).unwrap_or_else(|| "--".into()),
        stats.loss_pct
    );
    let drop_summary = if state.drop_count > 0 {
        format!(
            "\x1b[33mDrops: {} (Last {})\x1b[0m",
            state.drop_count,
            state.last_drop_time.as_deref().unwrap_or("--:--")
        )
    } else {
        "\x1b[32mNo drops\x1b[0m".to_string()
    };
    println!("History : [{spark}] ({} samples)  |  {drop_summary}", stats.count);
    println!("Router  : {gw_label} ({r_col}{r_str}\x1b[0m)  →  {r_col}{verdict}\x1b[0m");

    if let Some(msg) = notice {
        println!("\n\x1b[36mℹ {msg}\x1b[0m");
    } else {
        println!();
    }

    let inst_hint = if current_run_mode() == RunMode::Portable {
        "  [i] Install"
    } else {
        ""
    };
    let pause_hint = if state.paused { "[p] Resume" } else { "[p] Pause" };
    let upd_hint = match &state.update_state {
        UpdateState::Available(info) => format!("[u] Update v{}", info.version),
        _ => "[u] Update".to_string(),
    };

    println!(
        "\x1b[90mKeys: [1-{}] Server  {pause_hint}  [a] Add  [d] Del  [c] Clear  [b] Blink  [s] Startup{inst_hint}  {upd_hint}  [q] Quit\x1b[0m",
        MAX_SERVERS
    );
    let _ = io::stdout().flush();
}

/// Full-featured interactive terminal dashboard for Linux and macOS.
pub fn run() {
    let Some(initial_host) = handle_cli_flags() else {
        return;
    };

    let router = ping::detect_default_gateway();
    let state = Arc::new(Mutex::new(AppState::new(true, router)));
    if let Some(host) = initial_host {
        state.lock().unwrap().add_custom_server(&host);
    }

    let running = Arc::new(AtomicBool::new(true));

    // Background dual-ping + multi-server worker thread
    {
        let bg_state = Arc::clone(&state);
        let bg_running = Arc::clone(&running);
        thread::spawn(move || {
            let mut secondary_cursor: usize = 0;
            while bg_running.load(Ordering::Relaxed) {
                let (paused, host, router_host, secondary_host) = {
                    let guard = bg_state.lock().unwrap();
                    let active = guard.current_target().host.clone();
                    let other = if guard.targets.len() > 1 {
                        let mut picked = None;
                        for step in 0..guard.targets.len() {
                            let idx = (secondary_cursor + step) % guard.targets.len();
                            if idx != guard.target_idx {
                                secondary_cursor = (idx + 1) % guard.targets.len();
                                picked = Some(guard.targets[idx].host.clone());
                                break;
                            }
                        }
                        picked
                    } else {
                        None
                    };
                    (guard.paused, active, guard.router_host.clone(), other)
                };

                if paused {
                    thread::sleep(Duration::from_millis(250));
                    continue;
                }

                let result = ping::measure_ping(&host);
                let router_res = router_host.as_deref().map(ping::measure_ping);
                let secondary_res = secondary_host.as_deref().map(ping::measure_ping);

                {
                    let mut guard = bg_state.lock().unwrap();
                    if !guard.paused && guard.current_target().host == host {
                        guard.record_result(result);
                    }
                    if let Some(r) = router_res {
                        guard.router_status = r;
                    }
                    if let (Some(sec_host), Some(sec_ping)) = (secondary_host, secondary_res) {
                        guard.record_server_ping(&sec_host, sec_ping);
                    }
                }

                thread::sleep(Duration::from_millis(PING_INTERVAL_MS));
            }
        });
    }

    // Background automatic update checker (checks 3s after start, then every 6 hours)
    {
        let upd_state = Arc::clone(&state);
        let upd_running = Arc::clone(&running);
        thread::spawn(move || {
            thread::sleep(Duration::from_secs(3));
            while upd_running.load(Ordering::Relaxed) {
                if let Ok(Some(info)) = updater::check_for_update() {
                    let mut guard = upd_state.lock().unwrap();
                    if !matches!(guard.update_state, UpdateState::Downloading(_)) {
                        guard.update_state = UpdateState::Available(info);
                    }
                }
                for _ in 0..(6 * 60 * 60) {
                    if !upd_running.load(Ordering::Relaxed) {
                        return;
                    }
                    thread::sleep(Duration::from_secs(1));
                }
            }
        });
    }

    let term_guard = TerminalModeGuard::enter_raw();
    let mut notice: Option<(String, Instant)> = None;
    let mut last_draw = Instant::now() - Duration::from_secs(10);
    let mut key_buf = [0u8; 1];
    let mut restart_binary: Option<std::path::PathBuf> = None;

    while running.load(Ordering::Relaxed) {
        if let Some((_, until)) = &notice {
            if Instant::now() >= *until {
                notice = None;
            }
        }

        if last_draw.elapsed() >= Duration::from_millis(400) {
            let mut guard = state.lock().unwrap();
            if guard.is_alert_active() {
                guard.blink_phase = !guard.blink_phase;
            } else {
                guard.blink_phase = false;
            }
            render_dashboard(&guard, notice.as_ref().map(|(m, _)| m.as_str()));
            last_draw = Instant::now();
        }

        let read_bytes = if term_guard.saved_stty.is_some() {
            io::stdin().read(&mut key_buf).unwrap_or(0)
        } else {
            thread::sleep(Duration::from_millis(250));
            0
        };

        if read_bytes == 0 {
            thread::sleep(Duration::from_millis(50));
            continue;
        }

        let ch = key_buf[0] as char;
        let mut set_notice = |msg: String| {
            notice = Some((msg, Instant::now() + Duration::from_secs(5)));
            last_draw = Instant::now() - Duration::from_secs(10);
        };

        match ch {
            'q' | 'Q' | '\x03' => {
                running.store(false, Ordering::Relaxed);
            }
            '1'..='6' => {
                let idx = (ch as u8 - b'1') as usize;
                state.lock().unwrap().switch_target(idx);
                last_draw = Instant::now() - Duration::from_secs(10);
            }
            'p' | 'P' => {
                let now_paused = {
                    let mut guard = state.lock().unwrap();
                    guard.toggle_pause();
                    guard.paused
                };
                set_notice(if now_paused {
                    "Chart paused (press [p] to resume).".to_string()
                } else {
                    "Monitoring resumed.".to_string()
                });
            }
            'b' | 'B' => {
                let enabled = {
                    let mut guard = state.lock().unwrap();
                    guard.toggle_alert_blink();
                    guard.alert_blink_enabled
                };
                set_notice(if enabled {
                    "Alert blink enabled.".to_string()
                } else {
                    "Alert blink disabled.".to_string()
                });
            }
            'c' | 'C' => {
                state.lock().unwrap().clear_history();
                set_notice("Ping history cleared.".to_string());
            }
            'd' | 'D' => {
                let mut guard = state.lock().unwrap();
                let idx = guard.target_idx;
                if guard.targets[idx].is_custom {
                    let removed = guard.targets[idx].host.clone();
                    guard.remove_custom_server(idx);
                    drop(guard);
                    set_notice(format!("Removed custom server {removed}."));
                } else {
                    drop(guard);
                    set_notice("Only custom servers can be deleted.".to_string());
                }
            }
            'a' | 'A' => {
                term_guard.suspend();
                print!("\nEnter IP, domain, or host:port (empty to cancel): ");
                let _ = io::stdout().flush();
                let mut line = String::new();
                let _ = io::stdin().read_line(&mut line);
                term_guard.resume();

                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    let mut guard = state.lock().unwrap();
                    if guard.add_custom_server(trimmed) {
                        drop(guard);
                        set_notice(format!("Added and switched to {trimmed}."));
                    } else {
                        let err = guard
                            .input_error
                            .clone()
                            .unwrap_or_else(|| "Invalid host".to_string());
                        drop(guard);
                        set_notice(err);
                    }
                } else {
                    last_draw = Instant::now() - Duration::from_secs(10);
                }
            }
            's' | 'S' => {
                let next = !install::is_startup_enabled();
                match install::set_startup_enabled(next) {
                    Ok(()) => set_notice(if next {
                        "Run at Startup enabled.".to_string()
                    } else {
                        "Run at Startup disabled.".to_string()
                    }),
                    Err(err) => set_notice(format!("Startup toggle failed: {err}")),
                }
            }
            'i' | 'I' => {
                if current_run_mode() == RunMode::Portable {
                    match install::install_to_system(true) {
                        Ok((dest, in_path)) => {
                            let extra = if in_path {
                                ""
                            } else {
                                " (add ~/.local/bin to PATH)"
                            };
                            set_notice(format!(
                                "Installed to {} & enabled Startup!{extra}",
                                dest.display()
                            ));
                        }
                        Err(err) => set_notice(format!("Install failed: {err}")),
                    }
                }
            }
            'u' | 'U' => {
                let upd = state.lock().unwrap().update_state.clone();
                match upd {
                    UpdateState::Available(info) => {
                        {
                            let mut guard = state.lock().unwrap();
                            guard.update_state = UpdateState::Downloading(info.version.clone());
                            render_dashboard(&guard, Some("Downloading & verifying SHA-256..."));
                        }
                        match updater::download_and_apply_unix_update(&info) {
                            Ok(updated_bin) => {
                                restart_binary = Some(updated_bin);
                                running.store(false, Ordering::Relaxed);
                            }
                            Err(err) => {
                                state.lock().unwrap().update_state = UpdateState::Error(err.clone());
                                set_notice(format!("Update failed: {err}"));
                            }
                        }
                    }
                    UpdateState::Checking | UpdateState::Downloading(_) => {}
                    _ => {
                        state.lock().unwrap().update_state = UpdateState::Checking;
                        last_draw = Instant::now() - Duration::from_secs(10);
                        let st_clone = Arc::clone(&state);
                        thread::spawn(move || {
                            let next = match updater::check_for_update() {
                                Ok(Some(info)) => UpdateState::Available(info),
                                Ok(None) => UpdateState::UpToDate,
                                Err(err) => UpdateState::Error(err),
                            };
                            st_clone.lock().unwrap().update_state = next;
                        });
                    }
                }
            }
            _ => {}
        }
    }

    drop(term_guard);

    if let Some(bin) = restart_binary {
        println!("\nUpdated cleanly! Restarting Ping Widget...");
        let err = Command::new(&bin).exec();
        eprintln!("Restart failed ({err}); please launch {} manually.", bin.display());
    } else {
        println!();
    }
}
