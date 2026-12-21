pub mod ffi;
pub mod install;
pub mod ui;

use crate::config::{BAR_H, BAR_W, PING_INTERVAL_MS, POPUP_H, POPUP_W, ServerTarget, ThemeMode};
use crate::ping;
use crate::state::{AppState, PingStatus};
use crate::storage::{RunMode, current_run_mode};
use crate::updater::{self, CURRENT_VERSION, UpdateInfo, UpdateState};
use ffi::*;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};
use ui::popup::PopupAction;

static MENU_OPEN: AtomicBool = AtomicBool::new(false);
static MODAL_OPEN: AtomicBool = AtomicBool::new(false);

fn show_modal_box(title: &str, text: &str, flags: u32) -> i32 {
    MODAL_OPEN.store(true, Ordering::Relaxed);
    let res = show_message_box(title, text, flags);
    MODAL_OPEN.store(false, Ordering::Relaxed);
    res
}

const TIMER_ZORDER: usize = 1;
const TIMER_BLINK: usize = 2;
const CMD_TOGGLE_POPUP: usize = 1800;
const CMD_PAUSE: usize = 1801;
const CMD_THEME_SYSTEM: usize = 1810;
const CMD_THEME_DARK: usize = 1811;
const CMD_THEME_LIGHT: usize = 1812;
const CMD_STARTUP: usize = 1850;
const CMD_BLINK_ALERT: usize = 1851;
const CMD_INSTALL: usize = 1860;
const CMD_UPDATE: usize = 1870;
const CMD_SNAP: usize = 1900;
const CMD_EXIT: usize = 2000;
const CMD_SERVER_BASE: usize = 1000;

struct AppRuntime {
    state: Arc<Mutex<AppState>>,
    bar_hwnd: usize,
    popup_hwnd: usize,
    sync_msg: u32,
    query_autodock_msg: u32,
    popup_closed_at: Mutex<Option<Instant>>,
}

static RUNTIME: OnceLock<AppRuntime> = OnceLock::new();

fn runtime() -> &'static AppRuntime {
    RUNTIME.get().expect("runtime initialized")
}

unsafe fn keep_on_taskbar(hwnd: HWND) {
    if MENU_OPEN.load(Ordering::Relaxed) {
        return;
    }
    let rt = runtime();
    let auto_dock = rt.state.lock().unwrap().auto_dock;
    if auto_dock {
        let mut cur = RECT::new(0, 0, 0, 0);
        let has_cur = unsafe { GetWindowRect(hwnd, &mut cur) } != 0;
        let (x, y) = unsafe { compute_taskbar_pos_for(hwnd, rt.query_autodock_msg) };
        let unchanged = has_cur
            && cur.left == x
            && cur.top == y
            && (cur.right - cur.left) == BAR_W
            && (cur.bottom - cur.top) == BAR_H;
        if unchanged {
            unsafe {
                SetWindowPos(
                    hwnd,
                    HWND_TOPMOST as HWND,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        } else {
            unsafe {
                SetWindowPos(
                    hwnd,
                    HWND_TOPMOST as HWND,
                    x,
                    y,
                    BAR_W,
                    BAR_H,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
            if rt.state.lock().unwrap().popup_visible {
                unsafe { set_popup_visible(true) };
            }
            notify_peer_widget(CODEX_SWITCHER_CLASS, rt.sync_msg);
        }
    } else {
        unsafe {
            SetWindowPos(
                hwnd,
                HWND_TOPMOST as HWND,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
}

unsafe fn set_popup_visible(visible: bool) {
    let rt = runtime();
    {
        let mut st = rt.state.lock().unwrap();
        st.popup_visible = visible;
        if !visible {
            st.adding_server = false;
            st.input_error = None;
        }
    }

    let bar_hwnd = rt.bar_hwnd as HWND;
    let popup_hwnd = rt.popup_hwnd as HWND;

    if visible {
        let (x, y) = unsafe { compute_popup_pos(bar_hwnd) };
        unsafe {
            SetWindowPos(
                popup_hwnd,
                HWND_TOPMOST as HWND,
                x,
                y,
                POPUP_W,
                POPUP_H,
                SWP_SHOWWINDOW,
            );
            SetForegroundWindow(popup_hwnd);
            InvalidateRect(popup_hwnd, null(), 0);
        }
    } else {
        unsafe { ShowWindow(popup_hwnd, SW_HIDE) };
    }

    unsafe { InvalidateRect(bar_hwnd, null(), 0) };
}

unsafe fn repaint_all() {
    let rt = runtime();
    let popup_visible = rt.state.lock().unwrap().popup_visible;
    unsafe { InvalidateRect(rt.bar_hwnd as HWND, null(), 0) };
    if popup_visible {
        unsafe { InvalidateRect(rt.popup_hwnd as HWND, null(), 0) };
    }
}

unsafe fn show_bar_context_menu(hwnd: HWND) {
    let (active_idx, popup_visible, paused, alert_blink, theme_mode, targets, update_state) = {
        let st = runtime().state.lock().unwrap();
        (
            st.target_idx,
            st.popup_visible,
            st.paused,
            st.alert_blink_enabled,
            st.theme_mode,
            st.targets.clone(),
            st.update_state.clone(),
        )
    };

    let menu = unsafe { CreatePopupMenu() };

    let toggle_label = to_wide(if popup_visible {
        "Hide History Dashboard"
    } else {
        "Open History Dashboard"
    });
    unsafe { AppendMenuW(menu, MF_STRING, CMD_TOGGLE_POPUP, toggle_label.as_ptr()) };

    let pause_label = to_wide(if paused {
        "Resume Monitoring"
    } else {
        "Pause Monitoring"
    });
    unsafe { AppendMenuW(menu, MF_STRING, CMD_PAUSE, pause_label.as_ptr()) };
    unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, null()) };

    for (i, srv) in targets.iter().enumerate() {
        let flags = if i == active_idx {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let label = to_wide(&format!("{} ({})", srv.host, srv.name));
        unsafe { AppendMenuW(menu, flags, CMD_SERVER_BASE + i, label.as_ptr()) };
    }

    unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, null()) };

    for (mode, cmd, label) in [
        (ThemeMode::System, CMD_THEME_SYSTEM, "Theme: System (Auto)"),
        (ThemeMode::Dark, CMD_THEME_DARK, "Theme: Dark"),
        (ThemeMode::Light, CMD_THEME_LIGHT, "Theme: Light"),
    ] {
        let flags = if theme_mode == mode {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let w = to_wide(label);
        unsafe { AppendMenuW(menu, flags, cmd, w.as_ptr()) };
    }

    unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, null()) };
    let startup_flags = if is_startup_enabled() {
        MF_STRING | MF_CHECKED
    } else {
        MF_STRING
    };
    let startup_w = to_wide("Run at Startup");
    unsafe { AppendMenuW(menu, startup_flags, CMD_STARTUP, startup_w.as_ptr()) };

    let blink_flags = if alert_blink {
        MF_STRING | MF_CHECKED
    } else {
        MF_STRING
    };
    let blink_w = to_wide("Taskbar Blink Alert");
    unsafe { AppendMenuW(menu, blink_flags, CMD_BLINK_ALERT, blink_w.as_ptr()) };

    if current_run_mode() == RunMode::Portable {
        let inst_w = to_wide("Install on this PC...");
        unsafe { AppendMenuW(menu, MF_STRING, CMD_INSTALL, inst_w.as_ptr()) };
    }

    let update_label = match &update_state {
        UpdateState::Available(info) => format!("Update Available: v{} — Install Now", info.version),
        UpdateState::Downloading(_) => "Updating Ping Widget...".to_string(),
        UpdateState::Checking => "Checking for Updates...".to_string(),
        _ => format!("Check for Updates (v{CURRENT_VERSION})"),
    };
    let update_w = to_wide(&update_label);
    unsafe { AppendMenuW(menu, MF_STRING, CMD_UPDATE, update_w.as_ptr()) };

    let snap_w = to_wide("Snap to Taskbar");
    unsafe { AppendMenuW(menu, MF_STRING, CMD_SNAP, snap_w.as_ptr()) };
    let exit_w = to_wide("Exit");
    unsafe { AppendMenuW(menu, MF_STRING, CMD_EXIT, exit_w.as_ptr()) };

    let mut pt = POINT { x: 0, y: 0 };
    let mut bar_rect = RECT::new(0, 0, 0, 0);
    unsafe {
        if popup_visible {
            set_popup_visible(false);
        }
        GetCursorPos(&mut pt);
        GetWindowRect(hwnd, &mut bar_rect);

        // Anchor the menu cleanly above the pill (or below if near the top edge of its monitor)
        // and pause the TOPMOST z-order timer so the bar never covers the menu.
        let work = monitor_work_area(hwnd);
        let (menu_y, align_flag) = if bar_rect.top - work.top > 240 {
            (bar_rect.top - 4, TPM_BOTTOMALIGN)
        } else {
            (bar_rect.bottom + 4, TPM_TOPALIGN)
        };

        MENU_OPEN.store(true, Ordering::Relaxed);
        KillTimer(hwnd, TIMER_ZORDER);
        SetForegroundWindow(hwnd);
        TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | align_flag,
            pt.x,
            menu_y,
            0,
            hwnd,
            null(),
        );
        DestroyMenu(menu);
        MENU_OPEN.store(false, Ordering::Relaxed);
        SetTimer(hwnd, TIMER_ZORDER, 200, null());
    }
}

unsafe extern "system" fn bar_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(rt) = RUNTIME.get() {
        if msg == rt.query_autodock_msg && rt.query_autodock_msg != 0 {
            let auto = rt.state.lock().unwrap().auto_dock;
            return if auto { 1 } else { 2 };
        }
        if msg == rt.sync_msg && rt.sync_msg != 0 {
            unsafe { keep_on_taskbar(hwnd) };
            return 0;
        }
    }

    match msg {
        WM_ERASEBKGND => 1,
        WM_SETTINGCHANGE => {
            let sys_dark = detect_system_dark_mode();
            runtime().state.lock().unwrap().system_is_dark = sys_dark;
            unsafe { repaint_all() };
            0
        }
        WM_TIMER => {
            if wparam == TIMER_ZORDER {
                unsafe { keep_on_taskbar(hwnd) };
            } else if wparam == TIMER_BLINK {
                let needs_repaint = {
                    let mut st = runtime().state.lock().unwrap();
                    if st.is_alert_active() {
                        st.blink_phase = !st.blink_phase;
                        true
                    } else if st.blink_phase {
                        st.blink_phase = false;
                        true
                    } else {
                        false
                    }
                };
                if needs_repaint {
                    unsafe { InvalidateRect(hwnd, null(), 0) };
                }
            }
            0
        }
        WM_PING_UPDATE => {
            unsafe {
                keep_on_taskbar(hwnd);
                repaint_all();
            }
            0
        }
        WM_UPDATE_EXIT => {
            unsafe { DestroyWindow(hwnd) };
            0
        }
        WM_PAINT => {
            unsafe {
                ui::paint_double_buffered(hwnd, BAR_W, BAR_H, |hdc| {
                    let st = runtime().state.lock().unwrap();
                    ui::bar::draw_bar(hdc, &st);
                });
            }
            0
        }
        WM_LBUTTONDOWN => {
            let mut pt = POINT { x: 0, y: 0 };
            unsafe { GetCursorPos(&mut pt) };
            let dragged = unsafe { DragDetect(hwnd, pt) } != 0;
            if dragged {
                runtime().state.lock().unwrap().auto_dock = false;
                unsafe {
                    ReleaseCapture();
                    SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION, 0);
                }
                if runtime().state.lock().unwrap().popup_visible {
                    unsafe { set_popup_visible(true) };
                }
                notify_peer_widget(CODEX_SWITCHER_CLASS, runtime().sync_msg);
            } else {
                let recently_closed = runtime()
                    .popup_closed_at
                    .lock()
                    .unwrap()
                    .is_some_and(|t| t.elapsed() < Duration::from_millis(200));
                if !recently_closed {
                    let next_visible = !runtime().state.lock().unwrap().popup_visible;
                    unsafe { set_popup_visible(next_visible) };
                }
            }
            0
        }
        WM_RBUTTONUP => {
            unsafe {
                show_bar_context_menu(hwnd);
                keep_on_taskbar(hwnd);
            }
            0
        }
        WM_COMMAND => {
            let cmd = wparam & 0xFFFF;
            if cmd == CMD_EXIT {
                unsafe { DestroyWindow(hwnd) };
            } else if cmd == CMD_TOGGLE_POPUP {
                let next_visible = !runtime().state.lock().unwrap().popup_visible;
                unsafe { set_popup_visible(next_visible) };
            } else if cmd == CMD_PAUSE {
                runtime().state.lock().unwrap().toggle_pause();
                unsafe { repaint_all() };
            } else if cmd == CMD_THEME_SYSTEM {
                runtime().state.lock().unwrap().set_theme_mode(ThemeMode::System);
                unsafe { repaint_all() };
            } else if cmd == CMD_THEME_DARK {
                runtime().state.lock().unwrap().set_theme_mode(ThemeMode::Dark);
                unsafe { repaint_all() };
            } else if cmd == CMD_THEME_LIGHT {
                runtime().state.lock().unwrap().set_theme_mode(ThemeMode::Light);
                unsafe { repaint_all() };
            } else if cmd == CMD_STARTUP {
                let currently_on = is_startup_enabled();
                set_startup_enabled(!currently_on);
                unsafe { repaint_all() };
            } else if cmd == CMD_BLINK_ALERT {
                runtime().state.lock().unwrap().toggle_alert_blink();
                unsafe { repaint_all() };
            } else if cmd == CMD_INSTALL {
                trigger_interactive_install(hwnd);
            } else if cmd == CMD_UPDATE {
                trigger_update_action(hwnd);
            } else if cmd == CMD_SNAP {
                runtime().state.lock().unwrap().auto_dock = true;
                unsafe { keep_on_taskbar(hwnd) };
                notify_peer_widget(CODEX_SWITCHER_CLASS, runtime().sync_msg);
            } else if cmd >= CMD_SERVER_BASE {
                let idx = cmd - CMD_SERVER_BASE;
                runtime().state.lock().unwrap().switch_target(idx);
                unsafe { repaint_all() };
            }
            0
        }
        WM_DESTROY => {
            unsafe {
                KillTimer(hwnd, TIMER_ZORDER);
                KillTimer(hwnd, TIMER_BLINK);
                ShowWindow(hwnd, SW_HIDE);
                notify_peer_widget(CODEX_SWITCHER_CLASS, runtime().sync_msg);
                DestroyWindow(runtime().popup_hwnd as HWND);
                PostQuitMessage(0);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

unsafe extern "system" fn popup_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_ACTIVATE => {
            if (wparam & 0xFFFF) == WA_INACTIVE
                && !MODAL_OPEN.load(Ordering::Relaxed)
                && runtime().state.lock().unwrap().popup_visible
            {
                *runtime().popup_closed_at.lock().unwrap() = Some(Instant::now());
                unsafe { set_popup_visible(false) };
            }
            0
        }
        WM_PAINT => {
            unsafe {
                ui::paint_double_buffered(hwnd, POPUP_W, POPUP_H, |hdc| {
                    let st = runtime().state.lock().unwrap();
                    ui::popup::draw_popup(hdc, &st);
                });
            }
            0
        }
        WM_LBUTTONDOWN => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;

            let action = {
                let st = runtime().state.lock().unwrap();
                ui::popup::hit_test(x, y, &st)
            };

            match action {
                Some(PopupAction::SelectServer(idx)) => {
                    let mut st = runtime().state.lock().unwrap();
                    st.adding_server = false;
                    st.input_error = None;
                    st.switch_target(idx);
                    drop(st);
                    unsafe { repaint_all() };
                }
                Some(PopupAction::RemoveServer(idx)) => {
                    runtime().state.lock().unwrap().remove_custom_server(idx);
                    unsafe { repaint_all() };
                }
                Some(PopupAction::StartAddServer) => {
                    {
                        let mut st = runtime().state.lock().unwrap();
                        st.adding_server = true;
                        st.input_buffer.clear();
                        st.input_error = None;
                    }
                    unsafe {
                        SetForegroundWindow(hwnd);
                        SetFocus(hwnd);
                        repaint_all();
                    }
                }
                Some(PopupAction::SubmitAddServer) => {
                    let text = runtime().state.lock().unwrap().input_buffer.clone();
                    runtime().state.lock().unwrap().add_custom_server(&text);
                    unsafe { repaint_all() };
                }
                Some(PopupAction::CancelAddServer) => {
                    {
                        let mut st = runtime().state.lock().unwrap();
                        st.adding_server = false;
                        st.input_buffer.clear();
                        st.input_error = None;
                    }
                    unsafe { repaint_all() };
                }
                Some(PopupAction::CycleTheme) => {
                    runtime().state.lock().unwrap().cycle_theme();
                    unsafe { repaint_all() };
                }
                Some(PopupAction::CopyScreenshot) => {
                    let ok = unsafe {
                        copy_render_to_clipboard(hwnd, POPUP_W, POPUP_H, |hdc| {
                            let st = runtime().state.lock().unwrap();
                            ui::popup::draw_popup(hdc, &st);
                        })
                    };
                    if ok {
                        runtime().state.lock().unwrap().mark_copied();
                        unsafe { repaint_all() };
                    }
                }
                Some(PopupAction::TogglePause) => {
                    runtime().state.lock().unwrap().toggle_pause();
                    unsafe { repaint_all() };
                }
                Some(PopupAction::ClearHistory) => {
                    runtime().state.lock().unwrap().clear_history();
                    unsafe { repaint_all() };
                }
                Some(PopupAction::ToggleBlink) => {
                    runtime().state.lock().unwrap().toggle_alert_blink();
                    unsafe { repaint_all() };
                }
                Some(PopupAction::ToggleStartup) => {
                    let currently_on = is_startup_enabled();
                    set_startup_enabled(!currently_on);
                    unsafe { repaint_all() };
                }
                Some(PopupAction::InstallToSystem) => {
                    let bar_hwnd = runtime().bar_hwnd as HWND;
                    trigger_interactive_install(bar_hwnd);
                }
                Some(PopupAction::UpdateAction) => {
                    let bar_hwnd = runtime().bar_hwnd as HWND;
                    trigger_update_action(bar_hwnd);
                }
                Some(PopupAction::Close) => {
                    unsafe { set_popup_visible(false) };
                }
                None => {
                    let adding = runtime().state.lock().unwrap().adding_server;
                    if !adding {
                        unsafe {
                            ReleaseCapture();
                            SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION, 0);
                        }
                    } else {
                        unsafe { SetFocus(hwnd) };
                    }
                }
            }
            0
        }
        WM_KEYDOWN => {
            let adding = runtime().state.lock().unwrap().adding_server;
            if adding {
                let ctrl_down = (unsafe { GetKeyState(VK_CONTROL) } as u16 & 0x8000) != 0;
                if ctrl_down && wparam == VK_V {
                    if let Some(clip) = unsafe { read_clipboard_text(hwnd) } {
                        let mut st = runtime().state.lock().unwrap();
                        for ch in clip.trim().chars() {
                            if st.input_buffer.len() < 48
                                && (ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | ':'))
                            {
                                st.input_buffer.push(ch);
                            }
                        }
                        st.input_error = None;
                    }
                    unsafe { repaint_all() };
                    return 0;
                }

                match wparam {
                    VK_BACK => {
                        let mut st = runtime().state.lock().unwrap();
                        st.input_buffer.pop();
                        st.input_error = None;
                        drop(st);
                        unsafe { repaint_all() };
                    }
                    VK_RETURN => {
                        let text = runtime().state.lock().unwrap().input_buffer.clone();
                        runtime().state.lock().unwrap().add_custom_server(&text);
                        unsafe { repaint_all() };
                    }
                    VK_ESCAPE => {
                        let mut st = runtime().state.lock().unwrap();
                        st.adding_server = false;
                        st.input_buffer.clear();
                        st.input_error = None;
                        drop(st);
                        unsafe { repaint_all() };
                    }
                    _ => {}
                }
            } else if wparam == VK_ESCAPE {
                unsafe { set_popup_visible(false) };
            }
            0
        }
        WM_CHAR => {
            let adding = runtime().state.lock().unwrap().adding_server;
            if adding {
                if let Some(ch) = char::from_u32(wparam as u32) {
                    if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | ':') {
                        let mut st = runtime().state.lock().unwrap();
                        if st.input_buffer.len() < 48 {
                            st.input_buffer.push(ch);
                            st.input_error = None;
                        }
                        drop(st);
                        unsafe { repaint_all() };
                    }
                }
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn trigger_interactive_install(bar_hwnd: HWND) {
    let ans = show_modal_box(
        "Install Ping Widget",
        "Install Ping Widget for your Windows account?\n\n\
         - Copies to AppData\\Local\\Programs\\PingWidget\n\
         - Adds a Start Menu shortcut & Add/Remove Programs entry\n\
         - Enables Run at Startup automatically\n\n\
         Continue?",
        MB_YESNO | MB_ICONQUESTION,
    );
    if ans != IDYES {
        return;
    }
    match install::install_to_system(true) {
        Ok(dest_exe) => {
            show_modal_box(
                "Ping Widget Installed",
                &format!(
                    "Ping Widget has been installed successfully!\n\nLocation: {}\nRun at Startup: Enabled\n\nLaunching the installed copy now...",
                    dest_exe.display()
                ),
                MB_OK | MB_ICONINFORMATION,
            );
            install::launch_installed_delayed(&dest_exe);
            unsafe { DestroyWindow(bar_hwnd) };
        }
        Err(err) => {
            show_modal_box("Install Failed", &err, MB_OK | MB_ICONINFORMATION);
        }
    }
}

fn spawn_update_check(notify_result: bool) {
    let rt = runtime();
    {
        let mut st = rt.state.lock().unwrap();
        if matches!(st.update_state, UpdateState::Checking | UpdateState::Downloading(_)) {
            return;
        }
        st.update_state = UpdateState::Checking;
    }
    let bar_addr = rt.bar_hwnd;
    let state = Arc::clone(&rt.state);
    unsafe { PostMessageW(bar_addr as HWND, WM_PING_UPDATE, 0, 0) };

    thread::spawn(move || {
        match updater::check_for_update() {
            Ok(Some(info)) => {
                let ver = info.version.clone();
                state.lock().unwrap().update_state = UpdateState::Available(info);
                unsafe { PostMessageW(bar_addr as HWND, WM_PING_UPDATE, 0, 0) };
                if notify_result {
                    show_modal_box(
                        "Update Available",
                        &format!(
                            "Ping Widget v{ver} is available (you have v{CURRENT_VERSION}).\n\nClick \"Update v{ver}\" in the dashboard or right-click menu to install it now."
                        ),
                        MB_OK | MB_ICONINFORMATION,
                    );
                }
            }
            Ok(None) => {
                state.lock().unwrap().update_state = UpdateState::UpToDate;
                unsafe { PostMessageW(bar_addr as HWND, WM_PING_UPDATE, 0, 0) };
                if notify_result {
                    show_modal_box(
                        "Up to Date",
                        &format!("You are already running the latest version (v{CURRENT_VERSION})."),
                        MB_OK | MB_ICONINFORMATION,
                    );
                }
            }
            Err(err) => {
                state.lock().unwrap().update_state = UpdateState::Error(err.clone());
                unsafe { PostMessageW(bar_addr as HWND, WM_PING_UPDATE, 0, 0) };
                if notify_result {
                    show_modal_box(
                        "Update Check Failed",
                        &format!("Could not check for updates:\n{err}"),
                        MB_OK | MB_ICONINFORMATION,
                    );
                }
            }
        }
    });
}

fn trigger_update_action(bar_hwnd: HWND) {
    let rt = runtime();
    let current_state = rt.state.lock().unwrap().update_state.clone();

    match current_state {
        UpdateState::Checking | UpdateState::Downloading(_) => {}
        UpdateState::Available(info) => {
            let ans = show_modal_box(
                "Update Ping Widget",
                &format!(
                    "Update Ping Widget from v{CURRENT_VERSION} to v{}?\n\n\
                     - Downloads the official release from GitHub\n\
                     - Verifies SHA-256 checksum automatically\n\
                     - Updates in place and restarts Ping Widget\n\n\
                     Update now?",
                    info.version
                ),
                MB_YESNO | MB_ICONQUESTION,
            );
            if ans != IDYES {
                return;
            }

            {
                let mut st = rt.state.lock().unwrap();
                st.update_state = UpdateState::Downloading(info.version.clone());
            }
            let bar_addr = bar_hwnd as usize;
            let state = Arc::clone(&rt.state);
            unsafe { PostMessageW(bar_addr as HWND, WM_PING_UPDATE, 0, 0) };

            thread::spawn(move || match updater::download_and_apply_windows_update(&info) {
                Ok(()) => {
                    unsafe { PostMessageW(bar_addr as HWND, WM_UPDATE_EXIT, 0, 0) };
                }
                Err(err) => {
                    state.lock().unwrap().update_state = UpdateState::Error(err.clone());
                    unsafe { PostMessageW(bar_addr as HWND, WM_PING_UPDATE, 0, 0) };
                    show_modal_box(
                        "Update Failed",
                        &format!("Could not install update v{}:\n\n{err}", info.version),
                        MB_OK | MB_ICONINFORMATION,
                    );
                }
            });
        }
        UpdateState::Idle | UpdateState::UpToDate | UpdateState::Error(_) => {
            spawn_update_check(true);
        }
    }
}

fn render_demo_screenshots(out_dir: &std::path::Path) -> Result<(), String> {
    let _ = std::fs::create_dir_all(out_dir);

    let mut demo = AppState::new(true, Some("192.168.1.1".to_string()));
    demo.targets = vec![
        ServerTarget::builtin("8.8.8.8", "Google DNS"),
        ServerTarget::builtin("1.1.1.1", "Cloudflare"),
        ServerTarget::builtin("4.2.2.4", "Level3"),
        ServerTarget::custom("1.1.1.1:443".to_string(), "TCP Port".to_string()),
    ];
    demo.server_pings = vec![
        PingStatus::Online(43),
        PingStatus::Online(51),
        PingStatus::Online(67),
        PingStatus::Online(38),
    ];
    demo.target_idx = 0;
    demo.router_status = PingStatus::Online(2);
    demo.drop_count = 1;
    demo.last_drop_time = Some("09:42".to_string());

    let samples: &[Option<u32>] = &[
        Some(42), Some(46), Some(44), Some(49), Some(53), Some(45), Some(48), Some(51),
        Some(56), Some(62), Some(49), Some(44), Some(47), Some(52), Some(59), Some(64),
        Some(51), Some(47), Some(45), Some(118), Some(136), Some(148), Some(125), Some(96),
        Some(71), Some(58), Some(49), Some(44), Some(46), Some(51), Some(49), Some(48),
        Some(43), Some(47), Some(45), Some(192), None, Some(165), Some(112), Some(74),
        Some(55), Some(48), Some(44), Some(43), Some(46), Some(45), Some(47), Some(44),
        Some(43), Some(48), Some(46), Some(45), Some(42), Some(44), Some(49), Some(45),
        Some(43), Some(46), Some(44), Some(47), Some(45), Some(43), Some(44), Some(43),
    ];
    demo.history = samples.to_vec();
    demo.status = PingStatus::Online(43);

    let update_preview = UpdateInfo {
        version: "0.4.6".to_string(),
        tag: "v0.4.6".to_string(),
        asset_name: "ping-widget-windows-x86_64-portable.zip".to_string(),
        asset_url: String::new(),
        checksums_url: String::new(),
        release_url: String::new(),
    };

    // Dark dashboard (Installed + Blink OFF + Update Available + Startup ON)
    demo.theme_mode = ThemeMode::Dark;
    demo.alert_blink_enabled = false;
    demo.update_state = UpdateState::Available(update_preview.clone());
    unsafe {
        render_to_bmp_file(&out_dir.join("dashboard-dark.bmp"), POPUP_W, POPUP_H, |hdc| {
            ui::popup::draw_popup_ex(hdc, &demo, RunMode::Installed, true);
        })
        .map_err(|e| format!("dashboard-dark failed: {e}"))?;
        render_to_bmp_file(&out_dir.join("taskbar-dark.bmp"), BAR_W, BAR_H, |hdc| {
            ui::bar::draw_bar(hdc, &demo);
        })
        .map_err(|e| format!("taskbar-dark failed: {e}"))?;
    }

    // Light dashboard (Portable + Blink ON + Up to date + Startup ON)
    demo.theme_mode = ThemeMode::Light;
    demo.alert_blink_enabled = true;
    demo.update_state = UpdateState::UpToDate;
    unsafe {
        render_to_bmp_file(&out_dir.join("dashboard-light.bmp"), POPUP_W, POPUP_H, |hdc| {
            ui::popup::draw_popup_ex(hdc, &demo, RunMode::Portable, true);
        })
        .map_err(|e| format!("dashboard-light failed: {e}"))?;
        render_to_bmp_file(&out_dir.join("taskbar-light.bmp"), BAR_W, BAR_H, |hdc| {
            ui::bar::draw_bar(hdc, &demo);
        })
        .map_err(|e| format!("taskbar-light failed: {e}"))?;
    }

    Ok(())
}

fn handle_cli_flags() -> bool {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return false;
    }

    match args[0].as_str() {
        "--version" | "-V" => {
            show_message_box(
                "Ping Widget",
                &format!("Ping Widget v{CURRENT_VERSION}"),
                MB_OK | MB_ICONINFORMATION,
            );
            true
        }
        "--check-update" => {
            match updater::check_for_update() {
                Ok(Some(info)) => {
                    show_message_box(
                        "Update Available",
                        &format!(
                            "Ping Widget v{} is available (current: v{CURRENT_VERSION}).\nRun with --update or click Update inside the app.",
                            info.version
                        ),
                        MB_OK | MB_ICONINFORMATION,
                    );
                }
                Ok(None) => {
                    show_message_box(
                        "Up to Date",
                        &format!("Ping Widget v{CURRENT_VERSION} is up to date."),
                        MB_OK | MB_ICONINFORMATION,
                    );
                }
                Err(err) => {
                    show_message_box("Update Check Failed", &err, MB_OK | MB_ICONINFORMATION);
                }
            }
            true
        }
        "--update" => {
            match updater::check_for_update() {
                Ok(Some(info)) => match updater::download_and_apply_windows_update(&info) {
                    Ok(()) => {}
                    Err(err) => {
                        show_message_box("Update Failed", &err, MB_OK | MB_ICONINFORMATION);
                    }
                },
                Ok(None) => {
                    show_message_box(
                        "Up to Date",
                        &format!("Ping Widget v{CURRENT_VERSION} is already the latest version."),
                        MB_OK | MB_ICONINFORMATION,
                    );
                }
                Err(err) => {
                    show_message_box("Update Check Failed", &err, MB_OK | MB_ICONINFORMATION);
                }
            }
            true
        }
        "--render-screenshots" => {
            let dir = args
                .get(1)
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| std::path::PathBuf::from("docs/screenshots"));
            let _ = render_demo_screenshots(&dir);
            true
        }
        "--install" => {
            let enable_startup = !args.iter().any(|a| a == "--no-startup");
            match install::install_to_system(enable_startup) {
                Ok(dest_exe) => {
                    show_message_box(
                        "Ping Widget Installed",
                        &format!(
                            "Installed to:\n{}\n\nYou can launch it anytime from the Start Menu.",
                            dest_exe.display()
                        ),
                        MB_OK | MB_ICONINFORMATION,
                    );
                }
                Err(err) => {
                    show_message_box("Install Failed", &err, MB_OK | MB_ICONINFORMATION);
                }
            }
            true
        }
        "--uninstall" => {
            let silent = args.iter().any(|a| a == "--silent");
            if silent
                || show_message_box(
                    "Uninstall Ping Widget",
                    "Uninstall Ping Widget and remove it from Windows Startup?",
                    MB_YESNO | MB_ICONQUESTION,
                ) == IDYES
            {
                install::uninstall_from_system();
                if !silent {
                    show_message_box(
                        "Ping Widget Uninstalled",
                        "Ping Widget has been uninstalled.",
                        MB_OK | MB_ICONINFORMATION,
                    );
                }
            }
            true
        }
        "--enable-startup" => {
            set_startup_enabled(true);
            true
        }
        "--disable-startup" => {
            set_startup_enabled(false);
            true
        }
        _ => false,
    }
}

pub fn run() {
    if handle_cli_flags() {
        return;
    }

    if !acquire_single_instance() {
        return;
    }

    let sys_dark = detect_system_dark_mode();
    let router_host = ping::detect_default_gateway();
    let state = Arc::new(Mutex::new(AppState::new(sys_dark, router_host)));

    unsafe {
        let h_instance = GetModuleHandleW(null());
        let app_icon = LoadIconW(h_instance, 1usize as *const u16);
        let cursor = LoadCursorW(null_mut(), IDC_ARROW as *const u16);

        let bar_class = to_wide("RustPingTaskbarBarClass");
        let popup_class = to_wide("RustPingHistoryPopupClass");

        RegisterClassW(&WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfn_wnd_proc: Some(bar_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance,
            h_icon: app_icon,
            h_cursor: cursor,
            hbr_background: null_mut(),
            lpsz_menu_name: null(),
            lpsz_class_name: bar_class.as_ptr(),
        });

        RegisterClassW(&WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfn_wnd_proc: Some(popup_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance,
            h_icon: app_icon,
            h_cursor: cursor,
            hbr_background: null_mut(),
            lpsz_menu_name: null(),
            lpsz_class_name: popup_class.as_ptr(),
        });

        let sync_msg_w = to_wide(TASKBAR_SYNC_MSG_NAME);
        let sync_msg = RegisterWindowMessageW(sync_msg_w.as_ptr());
        let query_msg_w = to_wide(TASKBAR_QUERY_AUTODOCK_MSG_NAME);
        let query_autodock_msg = RegisterWindowMessageW(query_msg_w.as_ptr());

        let (bar_x, bar_y) = compute_taskbar_pos(query_autodock_msg);
        let bar_title = to_wide("Ping Monitor");
        let bar_hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE,
            bar_class.as_ptr(),
            bar_title.as_ptr(),
            WS_POPUP | WS_VISIBLE,
            bar_x,
            bar_y,
            BAR_W,
            BAR_H,
            null_mut(),
            null_mut(),
            h_instance,
            null_mut(),
        );

        let bar_rgn = CreateRoundRectRgn(0, 0, BAR_W + 1, BAR_H + 1, 10, 10);
        SetWindowRgn(bar_hwnd, bar_rgn, 1);
        SetLayeredWindowAttributes(bar_hwnd, 0, 244, LWA_ALPHA);
        SetTimer(bar_hwnd, TIMER_ZORDER, 200, null());
        SetTimer(bar_hwnd, TIMER_BLINK, 450, null());

        let (pop_x, pop_y) = compute_popup_pos(bar_hwnd);
        let pop_title = to_wide("Internet Ping History");
        let popup_hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
            popup_class.as_ptr(),
            pop_title.as_ptr(),
            WS_POPUP,
            pop_x,
            pop_y,
            POPUP_W,
            POPUP_H,
            null_mut(),
            null_mut(),
            h_instance,
            null_mut(),
        );

        let pop_rgn = CreateRoundRectRgn(0, 0, POPUP_W + 1, POPUP_H + 1, 16, 16);
        SetWindowRgn(popup_hwnd, pop_rgn, 1);
        SetLayeredWindowAttributes(popup_hwnd, 0, 250, LWA_ALPHA);

        let _ = RUNTIME.set(AppRuntime {
            state: Arc::clone(&state),
            bar_hwnd: bar_hwnd as usize,
            popup_hwnd: popup_hwnd as usize,
            sync_msg,
            query_autodock_msg,
            popup_closed_at: Mutex::new(None),
        });

        // Immediately inform Codex Switcher (if open) so it slides beside us with zero overlap flash.
        notify_peer_widget(CODEX_SWITCHER_CLASS, sync_msg);

        // Background dual-ping + multi-server worker thread
        let bar_addr = bar_hwnd as usize;
        let bg_state = Arc::clone(&state);
        thread::spawn(move || {
            let mut secondary_cursor: usize = 0;
            loop {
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

                PostMessageW(bar_addr as HWND, WM_PING_UPDATE, 0, 0);
                thread::sleep(Duration::from_millis(PING_INTERVAL_MS));
            }
        });

        // Background automatic update checker (checks 3s after launch, then every 6 hours)
        let upd_bar_addr = bar_hwnd as usize;
        let upd_state = Arc::clone(&state);
        thread::spawn(move || {
            thread::sleep(Duration::from_secs(3));
            loop {
                if let Ok(Some(info)) = updater::check_for_update() {
                    let mut guard = upd_state.lock().unwrap();
                    if !matches!(guard.update_state, UpdateState::Downloading(_)) {
                        guard.update_state = UpdateState::Available(info);
                    }
                    drop(guard);
                    PostMessageW(upd_bar_addr as HWND, WM_PING_UPDATE, 0, 0);
                }
                thread::sleep(Duration::from_secs(6 * 60 * 60));
            }
        });

        let mut msg = std::mem::zeroed::<MSG>();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
