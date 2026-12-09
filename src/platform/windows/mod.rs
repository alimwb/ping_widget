pub mod ffi;
pub mod install;
pub mod ui;

use crate::config::{BAR_H, BAR_W, PING_INTERVAL_MS, POPUP_H, POPUP_W, ThemeMode};
use crate::ping;
use crate::state::AppState;
use crate::storage::{RunMode, current_run_mode};
use ffi::*;
use std::ptr::{null, null_mut};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;
use ui::popup::PopupAction;

const TIMER_ZORDER: usize = 1;
const CMD_TOGGLE_POPUP: usize = 1800;
const CMD_THEME_SYSTEM: usize = 1810;
const CMD_THEME_DARK: usize = 1811;
const CMD_THEME_LIGHT: usize = 1812;
const CMD_STARTUP: usize = 1850;
const CMD_INSTALL: usize = 1860;
const CMD_UNINSTALL: usize = 1861;
const CMD_SNAP: usize = 1900;
const CMD_EXIT: usize = 2000;
const CMD_SERVER_BASE: usize = 1000;

struct AppRuntime {
    state: Arc<Mutex<AppState>>,
    bar_hwnd: usize,
    popup_hwnd: usize,
}

static RUNTIME: OnceLock<AppRuntime> = OnceLock::new();

fn runtime() -> &'static AppRuntime {
    RUNTIME.get().expect("runtime initialized")
}

unsafe fn keep_on_taskbar(hwnd: HWND) {
    let auto_dock = runtime().state.lock().unwrap().auto_dock;
    if auto_dock {
        let (x, y) = unsafe { compute_taskbar_pos() };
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
    let (active_idx, popup_visible, theme_mode, targets) = {
        let st = runtime().state.lock().unwrap();
        (
            st.target_idx,
            st.popup_visible,
            st.theme_mode,
            st.targets.clone(),
        )
    };

    let menu = unsafe { CreatePopupMenu() };

    let toggle_label = to_wide(if popup_visible {
        "Hide History Dashboard"
    } else {
        "Open History Dashboard"
    });
    unsafe { AppendMenuW(menu, MF_STRING, CMD_TOGGLE_POPUP, toggle_label.as_ptr()) };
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

    match current_run_mode() {
        RunMode::Portable => {
            let inst_w = to_wide("Install on this PC...");
            unsafe { AppendMenuW(menu, MF_STRING, CMD_INSTALL, inst_w.as_ptr()) };
        }
        RunMode::Installed => {
            let uninst_w = to_wide("Uninstall Ping Widget...");
            unsafe { AppendMenuW(menu, MF_STRING, CMD_UNINSTALL, uninst_w.as_ptr()) };
        }
    }

    let snap_w = to_wide("Snap to Taskbar");
    unsafe { AppendMenuW(menu, MF_STRING, CMD_SNAP, snap_w.as_ptr()) };
    let exit_w = to_wide("Exit");
    unsafe { AppendMenuW(menu, MF_STRING, CMD_EXIT, exit_w.as_ptr()) };

    let mut pt = POINT { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            null(),
        );
        DestroyMenu(menu);
    }
}

unsafe extern "system" fn bar_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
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
            } else {
                let next_visible = !runtime().state.lock().unwrap().popup_visible;
                unsafe { set_popup_visible(next_visible) };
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
            } else if cmd == CMD_INSTALL {
                trigger_interactive_install(hwnd);
            } else if cmd == CMD_UNINSTALL {
                trigger_interactive_uninstall(hwnd);
            } else if cmd == CMD_SNAP {
                runtime().state.lock().unwrap().auto_dock = true;
                unsafe { keep_on_taskbar(hwnd) };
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
                Some(PopupAction::ClearHistory) => {
                    runtime().state.lock().unwrap().clear_history();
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
                Some(PopupAction::UninstallFromSystem) => {
                    let bar_hwnd = runtime().bar_hwnd as HWND;
                    trigger_interactive_uninstall(bar_hwnd);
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
    let ans = show_message_box(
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
            show_message_box(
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
            show_message_box("Install Failed", &err, MB_OK | MB_ICONINFORMATION);
        }
    }
}

fn trigger_interactive_uninstall(bar_hwnd: HWND) {
    let ans = show_message_box(
        "Uninstall Ping Widget",
        "Remove Ping Widget from this PC, delete its Start Menu shortcut, and disable Run at Startup?",
        MB_YESNO | MB_ICONQUESTION,
    );
    if ans != IDYES {
        return;
    }
    install::uninstall_from_system();
    show_message_box(
        "Ping Widget Uninstalled",
        "Ping Widget has been removed cleanly.",
        MB_OK | MB_ICONINFORMATION,
    );
    unsafe { DestroyWindow(bar_hwnd) };
}

fn handle_cli_flags() -> bool {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return false;
    }

    match args[0].as_str() {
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
        let cursor = LoadCursorW(null_mut(), IDC_ARROW as *const u16);

        let bar_class = to_wide("RustPingTaskbarBarClass");
        let popup_class = to_wide("RustPingHistoryPopupClass");

        RegisterClassW(&WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfn_wnd_proc: Some(bar_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance,
            h_icon: null_mut(),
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
            h_icon: null_mut(),
            h_cursor: cursor,
            hbr_background: null_mut(),
            lpsz_menu_name: null(),
            lpsz_class_name: popup_class.as_ptr(),
        });

        let (bar_x, bar_y) = compute_taskbar_pos();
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

        let bar_rgn = CreateRoundRectRgn(0, 0, BAR_W + 1, BAR_H + 1, 12, 12);
        SetWindowRgn(bar_hwnd, bar_rgn, 1);
        SetLayeredWindowAttributes(bar_hwnd, 0, 244, LWA_ALPHA);
        SetTimer(bar_hwnd, TIMER_ZORDER, 200, null());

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
        });

        // Background dual-ping worker thread (selected internet server + local router)
        let bar_addr = bar_hwnd as usize;
        let bg_state = Arc::clone(&state);
        thread::spawn(move || loop {
            let (host, router_host) = {
                let guard = bg_state.lock().unwrap();
                (guard.current_target().host.clone(), guard.router_host.clone())
            };

            let result = ping::measure_ping(&host);
            let router_res = router_host.as_deref().map(ping::measure_ping);

            {
                let mut guard = bg_state.lock().unwrap();
                if guard.current_target().host == host {
                    guard.record_result(result);
                }
                if let Some(r) = router_res {
                    guard.router_status = r;
                }
            }

            PostMessageW(bar_addr as HWND, WM_PING_UPDATE, 0, 0);
            thread::sleep(Duration::from_millis(PING_INTERVAL_MS));
        });

        let mut msg = std::mem::zeroed::<MSG>();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
