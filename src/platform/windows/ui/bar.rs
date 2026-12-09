use crate::config::{BAR_H, BAR_W};
use crate::platform::windows::ffi::*;
use crate::platform::windows::ui::{create_ui_font, draw_dot, draw_text, fill_round_rect};
use crate::state::{AppState, PingStatus};
use crate::updater::UpdateState;

/// Renders the compact Taskbar-docked ping pill (respects Dark / Light / System theme,
/// pause state, alert blink animation, and update notification badge).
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
    let dot_radius = if blink_on { 5 } else { 4 };

    unsafe {
        fill_round_rect(hdc, RECT::new(0, 0, BAR_W, BAR_H), 12, bg, border);
        draw_dot(hdc, 13, 19, dot_radius, accent);
    }

    let big_font = unsafe { create_ui_font(16, FW_BOLD) };
    let small_font = unsafe { create_ui_font(10, FW_NORMAL) };

    unsafe {
        draw_text(
            hdc,
            &ping_text,
            RECT::new(23, 3, 96, 23),
            big_font,
            accent,
            DT_LEFT,
        );
        draw_text(
            hdc,
            host,
            RECT::new(23, 21, 96, 34),
            small_font,
            pal.text_muted,
            DT_LEFT,
        );
    }

    let max_bars = 11usize;
    let start = state.history.len().saturating_sub(max_bars);
    let base_x = 98;
    let bottom_y = 30;
    let max_h = 20.0f32;

    for (i, sample) in state.history[start..].iter().enumerate() {
        let (h, col) = match sample {
            Some(ms) => {
                let norm = (*ms as f32 / 250.0).clamp(0.18, 1.0);
                ((max_h * norm) as i32, pal.color_for_ms(*ms))
            }
            None => (max_h as i32, pal.red),
        };
        let x = base_x + (i as i32) * 3;
        let bar_rect = RECT::new(x, bottom_y - h, x + 2, bottom_y);
        let b = unsafe { CreateSolidBrush(col) };
        unsafe {
            FillRect(hdc, &bar_rect, b);
            DeleteObject(b);
        }
    }

    if matches!(state.update_state, UpdateState::Available(_)) {
        unsafe {
            draw_dot(hdc, BAR_W - 7, 7, 3, pal.border_active);
        }
    }

    unsafe {
        DeleteObject(big_font);
        DeleteObject(small_font);
    }
}
