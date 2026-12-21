use crate::config::{BAR_H, BAR_W, POPUP_H, POPUP_W};
use std::ffi::c_void;
use std::ptr::{null, null_mut};

// ---------------- Win32 Constants ----------------
pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const WS_EX_LAYERED: u32 = 0x0008_0000;
pub const WS_EX_NOACTIVATE: u32 = 0x0800_0000;

pub const LWA_ALPHA: u32 = 0x0000_0002;
pub const HWND_TOPMOST: isize = -1;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_SHOWWINDOW: u32 = 0x0040;
pub const SW_HIDE: i32 = 0;

pub const WM_DESTROY: u32 = 0x0002;
pub const WM_ACTIVATE: u32 = 0x0006;
pub const WA_INACTIVE: usize = 0;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_SETTINGCHANGE: u32 = 0x001A;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_CHAR: u32 = 0x0102;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_NCLBUTTONDOWN: u32 = 0x00A1;
pub const WM_APP: u32 = 0x8000;
pub const WM_PING_UPDATE: u32 = WM_APP + 1;
pub const WM_UPDATE_EXIT: u32 = WM_APP + 2;
pub const HTCAPTION: usize = 2;

pub const VK_BACK: usize = 0x08;
pub const VK_RETURN: usize = 0x0D;
pub const VK_ESCAPE: usize = 0x1B;
pub const VK_CONTROL: i32 = 0x11;
pub const VK_V: usize = 0x56;

pub const CF_DIB: u32 = 8;
pub const CF_UNICODETEXT: u32 = 13;
pub const GMEM_MOVEABLE: u32 = 0x0002;
pub const DIB_RGB_COLORS: u32 = 0;

pub const CS_HREDRAW: u32 = 0x0002;
pub const CS_VREDRAW: u32 = 0x0001;
pub const IDC_ARROW: usize = 32512;

pub const MF_STRING: u32 = 0x0000_0000;
pub const MF_CHECKED: u32 = 0x0000_0008;
pub const MF_SEPARATOR: u32 = 0x0000_0800;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_TOPALIGN: u32 = 0x0000;
pub const TPM_BOTTOMALIGN: u32 = 0x0020;

pub const TRANSPARENT: i32 = 1;
pub const FW_NORMAL: i32 = 400;
pub const FW_SEMIBOLD: i32 = 600;
pub const FW_BOLD: i32 = 700;
pub const CLEARTYPE_QUALITY: u32 = 5;
pub const DT_LEFT: u32 = 0x0000_0000;
pub const DT_CENTER: u32 = 0x0000_0001;
pub const DT_RIGHT: u32 = 0x0000_0002;
pub const DT_VCENTER: u32 = 0x0000_0004;
pub const DT_SINGLELINE: u32 = 0x0000_0020;
pub const DT_NOPREFIX: u32 = 0x0000_0800;
pub const SRCCOPY: u32 = 0x00CC_0020;

const HKEY_CURRENT_USER: usize = 0x8000_0001;
const KEY_SET_VALUE: u32 = 0x0002;
const KEY_WRITE: u32 = 0x20006;
const REG_SZ: u32 = 1;
const REG_DWORD: u32 = 4;
const RRF_RT_REG_DWORD: u32 = 0x0000_0010;
const RRF_RT_REG_SZ: u32 = 0x0000_0002;
const ERROR_ALREADY_EXISTS: u32 = 183;

pub const MB_OK: u32 = 0x0000_0000;
pub const MB_YESNO: u32 = 0x0000_0004;
pub const MB_ICONINFORMATION: u32 = 0x0000_0040;
pub const MB_ICONQUESTION: u32 = 0x0000_0020;
pub const IDYES: i32 = 6;
pub const MONITOR_DEFAULTTONEAREST: u32 = 2;
pub const MONITORINFOF_PRIMARY: u32 = 1;
pub const SMTO_ABORTIFHUNG: u32 = 0x0002;

pub const CODEX_SWITCHER_CLASS: &str = "CodexSwitcherTaskbarBarClass";
pub const TASKBAR_SYNC_MSG_NAME: &str = "AlimwbTaskbarWidgetsSync_v1";
pub const TASKBAR_QUERY_AUTODOCK_MSG_NAME: &str = "AlimwbTaskbarWidgetAutoDock_v1";
pub const WIDGET_GAP: i32 = 8;

// ---------------- Win32 Types ----------------
pub type HWND = *mut c_void;
pub type HMONITOR = *mut c_void;
pub type HDC = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HMENU = *mut c_void;
pub type HRGN = *mut c_void;
pub type HANDLE = *mut c_void;
pub type LRESULT = isize;
pub type WPARAM = usize;
pub type LPARAM = isize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl RECT {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self { left, top, right, bottom }
    }

    pub const fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x <= self.right && y >= self.top && y <= self.bottom
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
pub struct MONITORINFO {
    pub cb_size: u32,
    pub rc_monitor: RECT,
    pub rc_work: RECT,
    pub dw_flags: u32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wparam: WPARAM,
    pub lparam: LPARAM,
    pub time: u32,
    pub pt: POINT,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub f_erase: i32,
    pub rc_paint: RECT,
    pub f_restore: i32,
    pub f_inc_update: i32,
    pub rgb_reserved: [u8; 32],
}

#[repr(C)]
pub struct WNDCLASSW {
    pub style: u32,
    pub lpfn_wnd_proc: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
    pub cb_cls_extra: i32,
    pub cb_wnd_extra: i32,
    pub h_instance: HINSTANCE,
    pub h_icon: HICON,
    pub h_cursor: HCURSOR,
    pub hbr_background: HBRUSH,
    pub lpsz_menu_name: *const u16,
    pub lpsz_class_name: *const u16,
}

#[repr(C)]
pub struct BITMAPINFOHEADER {
    pub bi_size: u32,
    pub bi_width: i32,
    pub bi_height: i32,
    pub bi_planes: u16,
    pub bi_bit_count: u16,
    pub bi_compression: u32,
    pub bi_size_image: u32,
    pub bi_x_pels_per_meter: i32,
    pub bi_y_pels_per_meter: i32,
    pub bi_clr_used: u32,
    pub bi_clr_important: u32,
}

#[repr(C)]
pub struct BITMAPINFO {
    pub bmi_header: BITMAPINFOHEADER,
    pub bmi_colors: [u32; 1],
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetModuleHandleW(lp_module_name: *const u16) -> HINSTANCE;
    pub fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> HANDLE;
    pub fn GlobalFree(h_mem: HANDLE) -> HANDLE;
    pub fn GlobalSize(h_mem: HANDLE) -> usize;
    pub fn GlobalLock(h_mem: HANDLE) -> *mut c_void;
    pub fn GlobalUnlock(h_mem: HANDLE) -> i32;
    fn CreateMutexW(lp_mutex_attributes: *const c_void, b_initial_owner: i32, lp_name: *const u16) -> HANDLE;
    fn GetLastError() -> u32;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegGetValueW(
        hkey: usize,
        lp_sub_key: *const u16,
        lp_value: *const u16,
        dw_flags: u32,
        pdw_type: *mut u32,
        pv_data: *mut c_void,
        pcb_data: *mut u32,
    ) -> i32;
    fn RegOpenKeyExW(
        hkey: usize,
        lp_sub_key: *const u16,
        ul_options: u32,
        sam_desired: u32,
        phk_result: *mut usize,
    ) -> i32;
    fn RegCreateKeyExW(
        hkey: usize,
        lp_sub_key: *const u16,
        reserved: u32,
        lp_class: *const u16,
        dw_options: u32,
        sam_desired: u32,
        lp_security_attributes: *const c_void,
        phk_result: *mut usize,
        lpdw_disposition: *mut u32,
    ) -> i32;
    fn RegSetValueExW(
        hkey: usize,
        lp_value_name: *const u16,
        reserved: u32,
        dw_type: u32,
        lp_data: *const u8,
        cb_data: u32,
    ) -> i32;
    fn RegDeleteValueW(hkey: usize, lp_value_name: *const u16) -> i32;
    fn RegDeleteTreeW(hkey: usize, lp_sub_key: *const u16) -> i32;
    fn RegCloseKey(hkey: usize) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    pub fn RegisterClassW(lp_wnd_class: *const WNDCLASSW) -> u16;
    pub fn CreateWindowExW(
        dw_ex_style: u32,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: u32,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        h_wnd_parent: HWND,
        h_menu: HMENU,
        h_instance: HINSTANCE,
        lp_param: *mut c_void,
    ) -> HWND;
    pub fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> HWND;
    pub fn FindWindowExW(
        hwnd_parent: HWND,
        hwnd_child_after: HWND,
        lpsz_class: *const u16,
        lpsz_window: *const u16,
    ) -> HWND;
    pub fn GetWindowRect(hwnd: HWND, lp_rect: *mut RECT) -> i32;
    pub fn SetWindowPos(
        hwnd: HWND,
        hwnd_insert_after: HWND,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        u_flags: u32,
    ) -> i32;
    pub fn ShowWindow(hwnd: HWND, n_cmd_show: i32) -> i32;
    pub fn LoadIconW(h_instance: HINSTANCE, lp_icon_name: *const u16) -> HICON;
    pub fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
    pub fn SetLayeredWindowAttributes(hwnd: HWND, cr_key: u32, b_alpha: u8, dw_flags: u32) -> i32;
    pub fn SetWindowRgn(hwnd: HWND, hrgn: HRGN, b_redraw: i32) -> i32;
    pub fn GetMessageW(lp_msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
    pub fn TranslateMessage(lp_msg: *const MSG) -> i32;
    pub fn DispatchMessageW(lp_msg: *const MSG) -> LRESULT;
    pub fn DefWindowProcW(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    pub fn PostMessageW(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> i32;
    pub fn PostQuitMessage(n_exit_code: i32);
    pub fn DestroyWindow(hwnd: HWND) -> i32;
    pub fn InvalidateRect(hwnd: HWND, lp_rect: *const RECT, b_erase: i32) -> i32;
    pub fn BeginPaint(hwnd: HWND, lp_paint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hwnd: HWND, lp_paint: *const PAINTSTRUCT) -> i32;
    pub fn ReleaseCapture() -> i32;
    pub fn SendMessageW(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    pub fn DrawTextW(hdc: HDC, lpch_text: *const u16, cch_text: i32, lprc: *mut RECT, format: u32) -> i32;
    pub fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(hmenu: HMENU, u_flags: u32, u_id_new_item: usize, lp_new_item: *const u16) -> i32;
    pub fn TrackPopupMenu(
        hmenu: HMENU,
        u_flags: u32,
        x: i32,
        y: i32,
        n_reserved: i32,
        hwnd: HWND,
        prc_rect: *const RECT,
    ) -> i32;
    pub fn DestroyMenu(hmenu: HMENU) -> i32;
    pub fn GetCursorPos(lp_point: *mut POINT) -> i32;
    pub fn SetForegroundWindow(hwnd: HWND) -> i32;
    pub fn SetFocus(hwnd: HWND) -> HWND;
    pub fn SetTimer(hwnd: HWND, n_id_event: usize, u_elapse: u32, lp_timer_func: *const c_void) -> usize;
    pub fn KillTimer(hwnd: HWND, u_id_event: usize) -> i32;
    pub fn DragDetect(hwnd: HWND, pt: POINT) -> i32;
    pub fn GetKeyState(n_virt_key: i32) -> i16;
    pub fn OpenClipboard(hwnd_new_owner: HWND) -> i32;
    pub fn EmptyClipboard() -> i32;
    pub fn GetClipboardData(u_format: u32) -> HANDLE;
    pub fn SetClipboardData(u_format: u32, h_mem: HANDLE) -> HANDLE;
    pub fn CloseClipboard() -> i32;
    pub fn GetDC(hwnd: HWND) -> HDC;
    pub fn ReleaseDC(hwnd: HWND, hdc: HDC) -> i32;
    pub fn MessageBoxW(hwnd: HWND, lp_text: *const u16, lp_caption: *const u16, u_type: u32) -> i32;
    pub fn MonitorFromWindow(hwnd: HWND, dw_flags: u32) -> HMONITOR;
    pub fn GetMonitorInfoW(hmonitor: HMONITOR, lpmi: *mut MONITORINFO) -> i32;
    pub fn IsWindowVisible(hwnd: HWND) -> i32;
    pub fn RegisterWindowMessageW(lp_string: *const u16) -> u32;
    pub fn SendMessageTimeoutW(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        fu_flags: u32,
        u_timeout: u32,
        lpdw_result: *mut usize,
    ) -> LRESULT;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> i32;
    pub fn CreateCompatibleBitmap(hdc: HDC, cx: i32, cy: i32) -> HBITMAP;
    pub fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: u32,
        ppv_bits: *mut *mut c_void,
        h_section: *mut c_void,
        offset: u32,
    ) -> HBITMAP;
    pub fn BitBlt(
        hdc: HDC,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        hdc_src: HDC,
        x1: i32,
        y1: i32,
        rop: u32,
    ) -> i32;
    pub fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, w: i32, h: i32) -> HRGN;
    pub fn CreateSolidBrush(color: u32) -> HBRUSH;
    pub fn CreatePen(i_style: i32, c_width: i32, color: u32) -> HGDIOBJ;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> i32;
    pub fn Ellipse(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    pub fn RoundRect(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32, w: i32, h: i32) -> i32;
    pub fn MoveToEx(hdc: HDC, x: i32, y: i32, lppt: *mut POINT) -> i32;
    pub fn LineTo(hdc: HDC, x: i32, y: i32) -> i32;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetTextColor(hdc: HDC, color: u32) -> u32;
    pub fn CreateFontW(
        c_height: i32,
        c_width: i32,
        c_escapement: i32,
        c_orientation: i32,
        c_weight: i32,
        b_italic: u32,
        b_underline: u32,
        b_strike_out: u32,
        i_char_set: u32,
        i_out_precision: u32,
        i_clip_precision: u32,
        i_quality: u32,
        i_pitch_and_family: u32,
        psz_face_name: *const u16,
    ) -> HGDIOBJ;
}

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Detects whether Windows is currently using Dark mode (`AppsUseLightTheme == 0`).
pub fn detect_system_dark_mode() -> bool {
    let subkey = to_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let value = to_wide("AppsUseLightTheme");
    let mut data: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;

    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut data as *mut u32).cast::<c_void>(),
            &mut size,
        )
    };

    if status == 0 {
        data == 0
    } else {
        true // Default to dark if registry key is unavailable
    }
}

const STARTUP_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const STARTUP_VALUE_NAME: &str = "RustPingMonitor";

/// Returns whether the app is registered to launch automatically when Windows starts.
pub fn is_startup_enabled() -> bool {
    let subkey = to_wide(STARTUP_SUBKEY);
    let value = to_wide(STARTUP_VALUE_NAME);
    let mut size: u32 = 0;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            &mut size,
        )
    };
    status == 0 && size > 0
}

/// Acquires a named Windows mutex so only one instance of Ping Widget runs at a time.
/// Returns `true` if this is the first instance, `false` if another instance is already running.
pub fn acquire_single_instance() -> bool {
    let name = to_wide("Local\\RustPingWidgetSingleInstance");
    let handle = unsafe { CreateMutexW(null(), 0, name.as_ptr()) };
    if handle.is_null() {
        return true;
    }
    let err = unsafe { GetLastError() };
    err != ERROR_ALREADY_EXISTS
}

pub fn show_message_box(title: &str, text: &str, flags: u32) -> i32 {
    let t = to_wide(title);
    let m = to_wide(text);
    unsafe { MessageBoxW(null_mut(), m.as_ptr(), t.as_ptr(), flags) }
}

pub fn reg_write_hkcu_str(subkey: &str, name: &str, value: &str) -> bool {
    let subkey_w = to_wide(subkey);
    let name_w = to_wide(name);
    let val_w = to_wide(value);
    let mut hkey: usize = 0;
    let st = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey_w.as_ptr(),
            0,
            null(),
            0,
            KEY_WRITE,
            null(),
            &mut hkey,
            null_mut(),
        )
    };
    if st != 0 {
        return false;
    }
    let byte_len = (val_w.len() * std::mem::size_of::<u16>()) as u32;
    let res = unsafe {
        RegSetValueExW(
            hkey,
            name_w.as_ptr(),
            0,
            REG_SZ,
            val_w.as_ptr().cast::<u8>(),
            byte_len,
        )
    };
    unsafe { RegCloseKey(hkey) };
    res == 0
}

pub fn reg_write_hkcu_dword(subkey: &str, name: &str, value: u32) -> bool {
    let subkey_w = to_wide(subkey);
    let name_w = to_wide(name);
    let mut hkey: usize = 0;
    let st = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey_w.as_ptr(),
            0,
            null(),
            0,
            KEY_WRITE,
            null(),
            &mut hkey,
            null_mut(),
        )
    };
    if st != 0 {
        return false;
    }
    let res = unsafe {
        RegSetValueExW(
            hkey,
            name_w.as_ptr(),
            0,
            REG_DWORD,
            (&value as *const u32).cast::<u8>(),
            std::mem::size_of::<u32>() as u32,
        )
    };
    unsafe { RegCloseKey(hkey) };
    res == 0
}

pub fn reg_delete_hkcu_tree(subkey: &str) {
    let subkey_w = to_wide(subkey);
    unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, subkey_w.as_ptr()) };
}

/// Enables or disables automatic launch on Windows login for a specific executable path.
pub fn set_startup_enabled_for_path(enable: bool, exe_path: &std::path::Path) {
    let subkey = to_wide(STARTUP_SUBKEY);
    let value = to_wide(STARTUP_VALUE_NAME);
    let mut hkey: usize = 0;

    let open_status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
    };
    if open_status != 0 {
        return;
    }

    if enable {
        let quoted = format!("\"{}\"", exe_path.display());
        let wide = to_wide(&quoted);
        let byte_len = (wide.len() * std::mem::size_of::<u16>()) as u32;
        unsafe {
            RegSetValueExW(
                hkey,
                value.as_ptr(),
                0,
                REG_SZ,
                wide.as_ptr().cast::<u8>(),
                byte_len,
            );
        }
    } else {
        unsafe { RegDeleteValueW(hkey, value.as_ptr()) };
    }

    unsafe { RegCloseKey(hkey) };
}

/// Enables or disables automatic launch on Windows login (HKCU Run registry key).
pub fn set_startup_enabled(enable: bool) {
    if let Ok(exe) = std::env::current_exe() {
        set_startup_enabled_for_path(enable, &exe);
    } else if !enable {
        set_startup_enabled_for_path(false, std::path::Path::new(""));
    }
}

/// Renders `draw_fn` into an off-screen 32-bit DIB and copies it to the Windows Clipboard as CF_DIB.
pub unsafe fn copy_render_to_clipboard<F>(hwnd: HWND, width: i32, height: i32, draw_fn: F) -> bool
where
    F: FnOnce(HDC),
{
    let screen_dc = unsafe { GetDC(null_mut()) };
    let mem_dc = unsafe { CreateCompatibleDC(screen_dc) };

    let header = BITMAPINFOHEADER {
        bi_size: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        bi_width: width,
        bi_height: height, // bottom-up DIB (standard CF_DIB format)
        bi_planes: 1,
        bi_bit_count: 32,
        bi_compression: 0,
        bi_size_image: (width * height * 4) as u32,
        bi_x_pels_per_meter: 0,
        bi_y_pels_per_meter: 0,
        bi_clr_used: 0,
        bi_clr_important: 0,
    };
    let bmi = BITMAPINFO {
        bmi_header: header,
        bmi_colors: [0],
    };

    let mut bits: *mut c_void = null_mut();
    let hbm = unsafe {
        CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0)
    };
    if hbm.is_null() || bits.is_null() {
        unsafe {
            DeleteDC(mem_dc);
            ReleaseDC(null_mut(), screen_dc);
        }
        return false;
    }

    let old_bmp = unsafe { SelectObject(mem_dc, hbm) };
    draw_fn(mem_dc);

    let header_size = std::mem::size_of::<BITMAPINFOHEADER>();
    let pixels_size = (width * height * 4) as usize;
    let total_size = header_size + pixels_size;

    let mut copied = false;
    let h_global = unsafe { GlobalAlloc(GMEM_MOVEABLE, total_size) };
    if !h_global.is_null() {
        let dst = unsafe { GlobalLock(h_global) } as *mut u8;
        if !dst.is_null() {
            unsafe {
                std::ptr::copy_nonoverlapping(
                    (&bmi.bmi_header as *const BITMAPINFOHEADER).cast::<u8>(),
                    dst,
                    header_size,
                );
                std::ptr::copy_nonoverlapping(
                    bits.cast::<u8>(),
                    dst.add(header_size),
                    pixels_size,
                );
                GlobalUnlock(h_global);
            }

            if unsafe { OpenClipboard(hwnd) } != 0 {
                unsafe { EmptyClipboard() };
                if !unsafe { SetClipboardData(CF_DIB, h_global) }.is_null() {
                    copied = true;
                }
                unsafe { CloseClipboard() };
            }
        }
        if !copied {
            unsafe { GlobalFree(h_global) };
        }
    }

    unsafe {
        SelectObject(mem_dc, old_bmp);
        DeleteObject(hbm);
        DeleteDC(mem_dc);
        ReleaseDC(null_mut(), screen_dc);
    }

    copied
}

/// Renders `draw_fn` into an off-screen 32-bit DIB and saves it as a standard `.bmp` file.
pub unsafe fn render_to_bmp_file<F>(
    path: &std::path::Path,
    width: i32,
    height: i32,
    draw_fn: F,
) -> std::io::Result<()>
where
    F: FnOnce(HDC),
{
    let screen_dc = unsafe { GetDC(null_mut()) };
    let mem_dc = unsafe { CreateCompatibleDC(screen_dc) };

    let header = BITMAPINFOHEADER {
        bi_size: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        bi_width: width,
        bi_height: height,
        bi_planes: 1,
        bi_bit_count: 32,
        bi_compression: 0,
        bi_size_image: (width * height * 4) as u32,
        bi_x_pels_per_meter: 0,
        bi_y_pels_per_meter: 0,
        bi_clr_used: 0,
        bi_clr_important: 0,
    };
    let bmi = BITMAPINFO {
        bmi_header: header,
        bmi_colors: [0],
    };

    let mut bits: *mut c_void = null_mut();
    let hbm = unsafe {
        CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0)
    };
    if hbm.is_null() || bits.is_null() {
        unsafe {
            DeleteDC(mem_dc);
            ReleaseDC(null_mut(), screen_dc);
        }
        return Err(std::io::Error::other("CreateDIBSection failed"));
    }

    let old_bmp = unsafe { SelectObject(mem_dc, hbm) };
    draw_fn(mem_dc);

    let header_size = std::mem::size_of::<BITMAPINFOHEADER>();
    let pixels_size = (width * height * 4) as usize;
    let file_size = (14 + header_size + pixels_size) as u32;
    let pixel_offset = (14 + header_size) as u32;

    let mut out = Vec::with_capacity(file_size as usize);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&file_size.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&pixel_offset.to_le_bytes());
    unsafe {
        let hdr_bytes = std::slice::from_raw_parts(
            (&bmi.bmi_header as *const BITMAPINFOHEADER).cast::<u8>(),
            header_size,
        );
        let px_bytes = std::slice::from_raw_parts(bits.cast::<u8>(), pixels_size);
        out.extend_from_slice(hdr_bytes);
        out.extend_from_slice(px_bytes);

        SelectObject(mem_dc, old_bmp);
        DeleteObject(hbm);
        DeleteDC(mem_dc);
        ReleaseDC(null_mut(), screen_dc);
    }

    std::fs::write(path, out)
}

/// Reads plain UTF-16 text from the Windows clipboard (for Ctrl+V in server input).
pub unsafe fn read_clipboard_text(hwnd: HWND) -> Option<String> {
    if unsafe { OpenClipboard(hwnd) } == 0 {
        return None;
    }
    let handle = unsafe { GetClipboardData(CF_UNICODETEXT) };
    let result = if !handle.is_null() {
        let ptr = unsafe { GlobalLock(handle) } as *const u16;
        if !ptr.is_null() {
            let bytes = unsafe { GlobalSize(handle) };
            let text = unsafe { decode_clipboard_text(ptr, bytes) };
            unsafe { GlobalUnlock(handle) };
            text
        } else {
            None
        }
    } else {
        None
    };
    unsafe { CloseClipboard() };
    result
}

// The caller keeps the clipboard block locked and supplies its size in bytes.
unsafe fn decode_clipboard_text(ptr: *const u16, bytes: usize) -> Option<String> {
    let limit = (bytes / size_of::<u16>()).min(128);
    if limit == 0 {
        return None;
    }
    let mut len = 0;
    while len < limit && unsafe { *ptr.add(len) } != 0 {
        len += 1;
    }
    let text = unsafe { std::slice::from_raw_parts(ptr, len) };
    Some(String::from_utf16_lossy(text))
}

/// Returns the work area of whichever monitor `hwnd` currently resides on.
pub unsafe fn monitor_work_area(hwnd: HWND) -> RECT {
    if let Some(mi) = unsafe { get_monitor_info(hwnd) } {
        return mi.rc_work;
    }
    RECT::new(0, 0, 1920, 1040)
}

unsafe fn get_monitor_info(hwnd: HWND) -> Option<MONITORINFO> {
    let hmon = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    if hmon.is_null() {
        return None;
    }
    let mut mi = MONITORINFO {
        cb_size: std::mem::size_of::<MONITORINFO>() as u32,
        rc_monitor: RECT::new(0, 0, 0, 0),
        rc_work: RECT::new(0, 0, 0, 0),
        dw_flags: 0,
    };
    if unsafe { GetMonitorInfoW(hmon, &mut mi) } != 0 {
        Some(mi)
    } else {
        None
    }
}

fn rects_intersect(a: RECT, b: RECT) -> bool {
    a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top
}

/// Notifies a companion taskbar widget asynchronously so it re-docks without delay or flicker.
pub fn notify_peer_widget(class_name: &str, sync_msg: u32) {
    if sync_msg == 0 {
        return;
    }
    let cls = to_wide(class_name);
    let hwnd = unsafe { FindWindowW(cls.as_ptr(), null()) };
    if !hwnd.is_null() {
        unsafe { PostMessageW(hwnd, sync_msg, 0, 0) };
    }
}

/// Returns the screen rect of `codex-switcher` ONLY when it is visible AND manually pinned
/// (`auto_dock == false`, replying `2` to `TASKBAR_QUERY_AUTODOCK_MSG_NAME`).
/// When `codex-switcher` is auto-docking (`1`), `ping_widget` keeps Slot 0 (rightmost) and
/// notifies `codex-switcher` so it sits cleanly 8px to the left with zero oscillation.
pub unsafe fn find_pinned_codex_rect(query_msg: u32) -> Option<RECT> {
    if query_msg == 0 {
        return None;
    }
    let cls = to_wide(CODEX_SWITCHER_CLASS);
    let hwnd = unsafe { FindWindowW(cls.as_ptr(), null()) };
    if hwnd.is_null() || unsafe { IsWindowVisible(hwnd) } == 0 {
        return None;
    }
    let mut mode: usize = 0;
    let ok = unsafe {
        SendMessageTimeoutW(hwnd, query_msg, 0, 0, SMTO_ABORTIFHUNG, 50, &mut mode)
    };
    if ok == 0 || mode != 2 {
        return None;
    }
    let mut rc = RECT::new(0, 0, 0, 0);
    if unsafe { GetWindowRect(hwnd, &mut rc) } != 0 && rc.right > rc.left && rc.bottom > rc.top {
        Some(rc)
    } else {
        None
    }
}

/// Pure interval collision resolver: adjusts `desired_x` so `[x, x + bar_w]` never overlaps
/// `peer` (keeping at least `gap` px separation) while staying inside `[min_x, max_x]` on the
/// same horizontal taskbar band.
pub fn resolve_non_overlapping_x(
    desired_x: i32,
    bar_w: i32,
    y: i32,
    bar_h: i32,
    min_x: i32,
    max_x: i32,
    peer: Option<RECT>,
    gap: i32,
) -> i32 {
    let clamped_max = max_x.max(min_x);
    let x = desired_x.clamp(min_x, clamped_max);
    let Some(p) = peer else {
        return x;
    };

    let vert_overlap = y < p.bottom + 6 && (y + bar_h) > p.top - 6;
    if !vert_overlap {
        return x;
    }

    let horiz_conflict = x < p.right + gap && (x + bar_w + gap) > p.left;
    if !horiz_conflict {
        return x;
    }

    let left_slot = p.left - bar_w - gap;
    if left_slot >= min_x {
        left_slot.min(clamped_max)
    } else {
        (p.right + gap).clamp(min_x, clamped_max)
    }
}

pub unsafe fn compute_taskbar_pos(query_msg: u32) -> (i32, i32) {
    let tb_class = to_wide("Shell_TrayWnd");
    let tray_class = to_wide("TrayNotifyWnd");

    let tb_hwnd = unsafe { FindWindowW(tb_class.as_ptr(), null()) };
    if tb_hwnd.is_null() {
        return (100, 100);
    }

    let mut tb_rect = RECT::new(0, 0, 0, 0);
    unsafe { GetWindowRect(tb_hwnd, &mut tb_rect) };

    let tray_hwnd = unsafe { FindWindowExW(tb_hwnd, null_mut(), tray_class.as_ptr(), null()) };
    let right_anchor = if !tray_hwnd.is_null() {
        let mut tray_rect = RECT::new(0, 0, 0, 0);
        unsafe { GetWindowRect(tray_hwnd, &mut tray_rect) };
        tray_rect.left
    } else {
        tb_rect.right - 180
    };

    let min_x = tb_rect.left + WIDGET_GAP;
    let max_x = (tb_rect.right - BAR_W - WIDGET_GAP).max(min_x);
    let desired_x = (right_anchor - BAR_W - WIDGET_GAP).clamp(min_x, max_x);
    let tb_h = tb_rect.bottom - tb_rect.top;
    let y = tb_rect.top + (tb_h - BAR_H) / 2;

    let pinned_peer = unsafe { find_pinned_codex_rect(query_msg) };
    let x = resolve_non_overlapping_x(desired_x, BAR_W, y, BAR_H, min_x, max_x, pinned_peer, WIDGET_GAP);
    (x, y)
}

/// Computes the taskbar docking position on whichever monitor `bar_hwnd` currently resides on,
/// matching `codex-switcher`'s exact secondary taskbar alignment and respecting any manually
/// pinned peer widget.
pub unsafe fn compute_taskbar_pos_for(bar_hwnd: HWND, query_msg: u32) -> (i32, i32) {
    if let Some(mi) = unsafe { get_monitor_info(bar_hwnd) } {
        if (mi.dw_flags & MONITORINFOF_PRIMARY) != 0 {
            return unsafe { compute_taskbar_pos(query_msg) };
        }

        // Prefer matching `Shell_SecondaryTrayWnd` for exact vertical alignment with secondary taskbar.
        let sec_class = to_wide("Shell_SecondaryTrayWnd");
        let mut cur = unsafe { FindWindowExW(null_mut(), null_mut(), sec_class.as_ptr(), null()) };
        let mut sec_rect: Option<RECT> = None;
        while !cur.is_null() {
            let mut rc = RECT::new(0, 0, 0, 0);
            if unsafe { GetWindowRect(cur, &mut rc) } != 0 && rects_intersect(rc, mi.rc_monitor) {
                sec_rect = Some(rc);
                break;
            }
            cur = unsafe { FindWindowExW(null_mut(), cur, sec_class.as_ptr(), null()) };
        }

        let (min_x, max_x, desired_x, y) = if let Some(tb) = sec_rect {
            let tb_h = tb.bottom - tb.top;
            let y = tb.top + (tb_h - BAR_H) / 2;
            let min_x = tb.left + WIDGET_GAP;
            let max_x = (tb.right - BAR_W - WIDGET_GAP).max(min_x);
            let desired_x = (tb.right - 116 - BAR_W - WIDGET_GAP).clamp(min_x, max_x);
            (min_x, max_x, desired_x, y)
        } else {
            let bottom_tb = mi.rc_monitor.bottom - mi.rc_work.bottom;
            let top_tb = mi.rc_work.top - mi.rc_monitor.top;
            let y = if bottom_tb >= BAR_H {
                mi.rc_work.bottom + (bottom_tb - BAR_H) / 2
            } else if top_tb >= BAR_H {
                mi.rc_monitor.top + (top_tb - BAR_H) / 2
            } else {
                (mi.rc_work.bottom - BAR_H - WIDGET_GAP).max(mi.rc_work.top + WIDGET_GAP)
            };
            let min_x = mi.rc_work.left + WIDGET_GAP;
            let max_x = (mi.rc_work.right - BAR_W - WIDGET_GAP).max(min_x);
            let desired_x = if bottom_tb >= BAR_H || top_tb >= BAR_H {
                (mi.rc_work.right - 116 - BAR_W - WIDGET_GAP).clamp(min_x, max_x)
            } else {
                (mi.rc_work.right - BAR_W - 12).clamp(min_x, max_x)
            };
            (min_x, max_x, desired_x, y)
        };

        let pinned_peer = unsafe { find_pinned_codex_rect(query_msg) };
        let x = resolve_non_overlapping_x(desired_x, BAR_W, y, BAR_H, min_x, max_x, pinned_peer, WIDGET_GAP);
        return (x, y);
    }
    unsafe { compute_taskbar_pos(query_msg) }
}

/// Pure multi-monitor popup placement relative to `bar_rect` inside the monitor's `work` area.
/// Opens above the pill by default, flips below when near the top edge, and stays strictly
/// inside the active monitor's bounds (including negative coordinates on left/top monitors).
pub fn compute_popup_pos_in_work_area(bar_rect: RECT, work: RECT) -> (i32, i32) {
    let min_x = work.left + 12;
    let max_x = (work.right - POPUP_W - 12).max(min_x);
    let x = (bar_rect.right - POPUP_W).clamp(min_x, max_x);

    let min_y = work.top + 12;
    let max_y = (work.bottom - POPUP_H - 12).max(min_y);
    let above_y = bar_rect.top - POPUP_H - 10;
    let desired_y = if above_y >= work.top + 8 {
        above_y
    } else {
        bar_rect.bottom + 10
    };
    let y = desired_y.clamp(min_y, max_y);
    (x, y)
}

pub unsafe fn compute_popup_pos(bar_hwnd: HWND) -> (i32, i32) {
    let mut bar_rect = RECT::new(0, 0, 0, 0);
    unsafe { GetWindowRect(bar_hwnd, &mut bar_rect) };

    if let Some(mi) = unsafe { get_monitor_info(bar_hwnd) } {
        return compute_popup_pos_in_work_area(bar_rect, mi.rc_work);
    }

    let tb_class = to_wide("Shell_TrayWnd");
    let tb_hwnd = unsafe { FindWindowW(tb_class.as_ptr(), null()) };
    let mut work = RECT::new(0, 0, 1920, 1040);
    if !tb_hwnd.is_null() {
        let mut tb_rect = RECT::new(0, 0, 0, 0);
        unsafe { GetWindowRect(tb_hwnd, &mut tb_rect) };
        work = RECT::new(tb_rect.left, 0, tb_rect.right, tb_rect.top);
    }
    compute_popup_pos_in_work_area(bar_rect, work)
}

#[cfg(test)]
mod tests {
    use super::{
        RECT, WIDGET_GAP, compute_popup_pos_in_work_area, decode_clipboard_text,
        resolve_non_overlapping_x,
    };
    use crate::config::{BAR_H, BAR_W, POPUP_H, POPUP_W};

    #[test]
    fn clipboard_text_respects_allocation_and_paste_limit() {
        let data = [u16::from(b'x'); 130];
        let cases = [
            (0, None),
            (1, None),
            (5, Some(2)),
            (256, Some(128)),
            (260, Some(128)),
        ];
        for (bytes, expected) in cases {
            let text = unsafe { decode_clipboard_text(data.as_ptr(), bytes) };
            assert_eq!(text, expected.map(|n| "x".repeat(n)));
        }
    }

    #[test]
    fn clipboard_text_stops_at_first_nul() {
        let data = [0x03a9, 0, 0x41];
        assert_eq!(
            unsafe { decode_clipboard_text(data.as_ptr(), std::mem::size_of_val(&data)) }.as_deref(),
            Some("Ω")
        );
    }

    #[test]
    fn popup_stays_on_secondary_right_monitor() {
        let work = RECT::new(1920, 0, 3840, 1032);
        let bar = RECT::new(3500, 1037, 3500 + BAR_W, 1037 + BAR_H);
        let (x, y) = compute_popup_pos_in_work_area(bar, work);
        assert!(x >= work.left + 12 && x + POPUP_W <= work.right - 12);
        assert!(y >= work.top + 12 && y + POPUP_H <= work.bottom - 12);
    }

    #[test]
    fn popup_stays_on_secondary_left_monitor_with_negative_x() {
        let work = RECT::new(-1920, 0, 0, 1032);
        let bar = RECT::new(-300, 1037, -300 + BAR_W, 1037 + BAR_H);
        let (x, y) = compute_popup_pos_in_work_area(bar, work);
        assert!(x >= work.left + 12 && x + POPUP_W <= work.right - 12);
        assert!(y >= work.top + 12 && y + POPUP_H <= work.bottom - 12);
    }

    #[test]
    fn popup_stays_on_secondary_top_monitor_with_negative_y() {
        let work = RECT::new(0, -1080, 1920, -48);
        let bar = RECT::new(1600, -43, 1600 + BAR_W, -43 + BAR_H);
        let (x, y) = compute_popup_pos_in_work_area(bar, work);
        assert!(x >= work.left + 12 && x + POPUP_W <= work.right - 12);
        assert!(y >= work.top + 12 && y + POPUP_H <= work.bottom - 12);
    }

    #[test]
    fn popup_flips_below_pill_near_top_of_monitor() {
        let work = RECT::new(1920, 0, 3840, 1032);
        let bar = RECT::new(2400, 20, 2400 + BAR_W, 20 + BAR_H);
        let (x, y) = compute_popup_pos_in_work_area(bar, work);
        assert!(x >= work.left + 12 && x + POPUP_W <= work.right - 12);
        assert_eq!(y, bar.bottom + 10);
    }

    #[test]
    fn avoids_pinned_codex_switcher_with_exact_gap() {
        let codex_pinned = RECT::new(1584, 1040, 1712, 1072);
        let x = resolve_non_overlapping_x(
            1628,
            BAR_W,
            1040,
            BAR_H,
            8,
            1828,
            Some(codex_pinned),
            WIDGET_GAP,
        );
        assert_eq!(x, codex_pinned.left - BAR_W - WIDGET_GAP);
        assert_eq!(codex_pinned.left - (x + BAR_W), WIDGET_GAP);
    }

    #[test]
    fn ignores_peer_on_other_monitor_or_different_vertical_band() {
        let codex_other_mon = RECT::new(3500, 1040, 3628, 1072);
        assert_eq!(
            resolve_non_overlapping_x(1628, BAR_W, 1040, BAR_H, 8, 1828, Some(codex_other_mon), WIDGET_GAP),
            1628
        );
        let codex_top = RECT::new(1600, 8, 1728, 40);
        assert_eq!(
            resolve_non_overlapping_x(1628, BAR_W, 1040, BAR_H, 8, 1828, Some(codex_top), WIDGET_GAP),
            1628
        );
    }
}
