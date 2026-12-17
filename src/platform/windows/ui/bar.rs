use crate::config::{BAR_H, BAR_W};
use crate::platform::windows::ffi::*;
use crate::platform::windows::ui::{create_ui_font, draw_dot, draw_text, fill_round_rect};
use crate::state::{AppState, PingStatus};
use crate::updater::UpdateState;

/// Renders the ultra-compact Taskbar-docked ping pill (status dot + latency + host,
/// no histogram bars so it stays minimal; click to open the full history dashboard).
pub unsafe fn draw_bar(hdc: HDC, state: &AppState) {
    let pal = state.palette();
    let host = &state.current_target().host;
    let (accent, ping_text) = if state.paused {
        (pal.yellow, "PAUSED".to_string())
    } else {
        match state.status {
            PingStatus::Checking => (pal.neutral, "...".to_string()),
            PingStatus::Online(ms) => (pal.color_for_ms(ms), format!("{ms} ms")),
            PingStatus::Offline => (pal.red, "OFFLINE".to_string()),
        }
    };

    let blink_on = state.is_alert_active() && state.blink_phase;
    let bg = if blink_on { pal.bg_alert } else { pal.bg_main };
    let border = if blink_on {
        pal.red
    } else if state.popup_visible {
        pal.border_active
    } else {
        pal.border
    };
    let dot_radius = if blink_on { 4 } else { 3 };

    unsafe {
        fill_round_rect(hdc, RECT::new(0, 0, BAR_W, BAR_H), 10, bg, border);
        draw_dot(hdc, 11, BAR_H / 2, dot_radius, accent);
    }

    let big_font = unsafe { create_ui_font(13, FW_BOLD) };
    let small_font = unsafe { create_ui_font(9, FW_NORMAL) };

    unsafe {
        draw_text(
            hdc,
            &ping_text,
            RECT::new(19, 2, BAR_W - 6, 18),
            big_font,
            accent,
            DT_LEFT,
        );
        draw_text(
            hdc,
            host,
            RECT::new(19, 17, BAR_W - 6, BAR_H - 3),
            small_font,
            pal.text_muted,
            DT_LEFT,
        );
    }

    if matches!(state.update_state, UpdateState::Available(_)) {
        unsafe {
            draw_dot(hdc, BAR_W - 6, 6, 2, pal.border_active);
        }
    }

    unsafe {
        DeleteObject(big_font);
        DeleteObject(small_font);
    }
}
