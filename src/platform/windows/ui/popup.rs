use crate::config::{GREEN_MAX_MS, MAX_HISTORY, MAX_SERVERS, POPUP_H, POPUP_W, YELLOW_MAX_MS};
use crate::platform::windows::ffi::*;
use crate::platform::windows::ui::{create_ui_font, draw_dot, draw_line, draw_text, fill_round_rect};
use crate::state::{AppState, PingStatus};
use crate::storage::{RunMode, current_run_mode};
use crate::updater::{CURRENT_VERSION, UpdateState};

pub enum PopupAction {
    SelectServer(usize),
    RemoveServer(usize),
    StartAddServer,
    SubmitAddServer,
    CancelAddServer,
    CycleTheme,
    CopyScreenshot,
    TogglePause,
    ClearHistory,
    ToggleBlink,
    ToggleStartup,
    InstallToSystem,
    UpdateAction,
    Close,
}

const fn startup_toggle_rect() -> RECT {
    RECT::new(POPUP_W - 118, POPUP_H - 36, POPUP_W - 16, POPUP_H - 12)
}

const fn update_btn_rect() -> RECT {
    RECT::new(224, POPUP_H - 36, 326, POPUP_H - 12)
}

const fn blink_toggle_rect() -> RECT {
    RECT::new(140, POPUP_H - 36, 218, POPUP_H - 12)
}

const fn install_btn_rect() -> RECT {
    RECT::new(72, POPUP_H - 36, 134, POPUP_H - 12)
}

const fn pause_button_rect() -> RECT {
    RECT::new(POPUP_W - 224, 16, POPUP_W - 178, 40)
}

const fn copy_button_rect() -> RECT {
    RECT::new(POPUP_W - 174, 16, POPUP_W - 128, 40)
}

const fn theme_button_rect() -> RECT {
    RECT::new(POPUP_W - 124, 16, POPUP_W - 82, 40)
}

const fn clear_button_rect() -> RECT {
    RECT::new(POPUP_W - 78, 16, POPUP_W - 40, 40)
}

const fn close_button_rect() -> RECT {
    RECT::new(POPUP_W - 36, 16, POPUP_W - 14, 40)
}

/// Computes card rect in a 3-column grid (up to 6 slots: servers + optional "+ Add" card).
fn slot_card_rect(slot: usize) -> RECT {
    let margin = 16;
    let gap_x = 8;
    let gap_y = 8;
    let cols = 3;
    let card_w = (POPUP_W - margin * 2 - gap_x * (cols - 1)) / cols;
    let card_h = 42;
    let row = (slot / cols as usize) as i32;
    let col = (slot % cols as usize) as i32;
    let left = margin + col * (card_w + gap_x);
    let top = 58 + row * (card_h + gap_y);
    RECT::new(left, top, left + card_w, top + card_h)
}

fn remove_badge_rect(card: RECT) -> RECT {
    RECT::new(card.right - 18, card.top + 2, card.right - 2, card.top + 18)
}

const fn add_input_bar_rect() -> RECT {
    RECT::new(16, 110, POPUP_W - 134, 142)
}

const fn add_submit_btn_rect() -> RECT {
    RECT::new(POPUP_W - 128, 110, POPUP_W - 74, 142)
}

const fn add_cancel_btn_rect() -> RECT {
    RECT::new(POPUP_W - 68, 110, POPUP_W - 16, 142)
}

pub fn hit_test(x: i32, y: i32, state: &AppState) -> Option<PopupAction> {
    if close_button_rect().contains(x, y) {
        return Some(PopupAction::Close);
    }
    if clear_button_rect().contains(x, y) {
        return Some(PopupAction::ClearHistory);
    }
    if theme_button_rect().contains(x, y) {
        return Some(PopupAction::CycleTheme);
    }
    if copy_button_rect().contains(x, y) {
        return Some(PopupAction::CopyScreenshot);
    }
    if pause_button_rect().contains(x, y) {
        return Some(PopupAction::TogglePause);
    }
    if startup_toggle_rect().contains(x, y) {
        return Some(PopupAction::ToggleStartup);
    }
    if update_btn_rect().contains(x, y) {
        return Some(PopupAction::UpdateAction);
    }
    if blink_toggle_rect().contains(x, y) {
        return Some(PopupAction::ToggleBlink);
    }
    if current_run_mode() == RunMode::Portable && install_btn_rect().contains(x, y) {
        return Some(PopupAction::InstallToSystem);
    }

    if state.adding_server {
        if add_submit_btn_rect().contains(x, y) {
            return Some(PopupAction::SubmitAddServer);
        }
        if add_cancel_btn_rect().contains(x, y) {
            return Some(PopupAction::CancelAddServer);
        }
        if add_input_bar_rect().contains(x, y) {
            return None;
        }
    }

    for (i, srv) in state.targets.iter().enumerate() {
        let card = slot_card_rect(i);
        if srv.is_custom && remove_badge_rect(card).contains(x, y) {
            return Some(PopupAction::RemoveServer(i));
        }
        if card.contains(x, y) {
            return Some(PopupAction::SelectServer(i));
        }
    }

    if !state.adding_server && state.targets.len() < MAX_SERVERS {
        let add_card = slot_card_rect(state.targets.len());
        if add_card.contains(x, y) {
            return Some(PopupAction::StartAddServer);
        }
    }

    None
}

/// Renders the full theme-aware History & Server Selector Dashboard.
pub unsafe fn draw_popup(hdc: HDC, state: &AppState) {
    unsafe {
        draw_popup_ex(hdc, state, current_run_mode(), is_startup_enabled());
    }
}

/// Renders the dashboard with explicit `mode` and `startup_on` values (also used for screenshot exports).
pub unsafe fn draw_popup_ex(hdc: HDC, state: &AppState, mode: RunMode, startup_on: bool) {
    let pal = state.palette();
    let target = state.current_target();
    let stats = state.stats();

    let (status_color, status_text) = if state.paused {
        (pal.yellow, "PAUSED".to_string())
    } else {
        match state.status {
            PingStatus::Checking => (pal.neutral, "Checking...".to_string()),
            PingStatus::Online(ms) => (pal.color_for_ms(ms), format!("{ms} ms")),
            PingStatus::Offline => (pal.red, "OFFLINE".to_string()),
        }
    };

    unsafe {
        fill_round_rect(
            hdc,
            RECT::new(0, 0, POPUP_W, POPUP_H),
            16,
            pal.bg_main,
            pal.border,
        );
    }

    let title_font = unsafe { create_ui_font(15, FW_BOLD) };
    let value_font = unsafe { create_ui_font(15, FW_BOLD) };
    let label_font = unsafe { create_ui_font(11, FW_SEMIBOLD) };
    let small_font = unsafe { create_ui_font(10, FW_NORMAL) };

    // ---------------- 1. Header ----------------
    unsafe {
        draw_dot(hdc, 24, 28, 5, status_color);
        draw_text(
            hdc,
            "Ping Monitor",
            RECT::new(36, 12, 164, 30),
            title_font,
            pal.text_primary,
            DT_LEFT,
        );
        let subtitle = format!("{}  •  {}", target.host, target.name);
        draw_text(
            hdc,
            &subtitle,
            RECT::new(36, 30, 164, 46),
            small_font,
            pal.text_muted,
            DT_LEFT,
        );

        // Live status pill
        fill_round_rect(
            hdc,
            RECT::new(166, 16, 222, 40),
            10,
            pal.bg_card,
            status_color,
        );
        draw_text(
            hdc,
            &status_text,
            RECT::new(166, 16, 222, 40),
            label_font,
            status_color,
            DT_CENTER,
        );

        // Pause / Resume button
        let pause_r = pause_button_rect();
        let (pause_border, pause_col, pause_lbl) = if state.paused {
            (pal.yellow, pal.yellow, "Resume")
        } else {
            (pal.border, pal.text_primary, "Pause")
        };
        fill_round_rect(hdc, pause_r, 8, pal.bg_card, pause_border);
        draw_text(hdc, pause_lbl, pause_r, small_font, pause_col, DT_CENTER);

        // Copy Screenshot button
        let copy_r = copy_button_rect();
        let copied = state.is_copied_active();
        let copy_border = if copied { pal.green } else { pal.border };
        let copy_col = if copied { pal.green } else { pal.text_primary };
        let copy_lbl = if copied { "Copied!" } else { "Copy" };
        fill_round_rect(hdc, copy_r, 8, pal.bg_card, copy_border);
        draw_text(hdc, copy_lbl, copy_r, small_font, copy_col, DT_CENTER);

        // Theme toggle button (Auto / Dark / Light)
        let theme_r = theme_button_rect();
        fill_round_rect(hdc, theme_r, 8, pal.bg_card, pal.border);
        draw_text(
            hdc,
            state.theme_mode.label(),
            theme_r,
            small_font,
            pal.text_primary,
            DT_CENTER,
        );

        // Clear button
        let clear_r = clear_button_rect();
        fill_round_rect(hdc, clear_r, 8, pal.bg_card, pal.border);
        draw_text(hdc, "Clear", clear_r, small_font, pal.text_muted, DT_CENTER);

        // Close button
        let close_r = close_button_rect();
        fill_round_rect(hdc, close_r, 8, pal.bg_card, pal.border);
        draw_text(hdc, "×", close_r, value_font, pal.text_muted, DT_CENTER);
    }

    // ---------------- 2. Server Cards Grid (up to 2 rows x 3 cols) ----------------
    for (i, srv) in state.targets.iter().enumerate() {
        let r = slot_card_rect(i);
        let active = i == state.target_idx;
        let (bg, border, dot_col, text_col) = if active {
            (
                pal.bg_card_active,
                pal.border_active,
                status_color,
                pal.text_primary,
            )
        } else {
            (pal.bg_card, pal.border, pal.border, pal.text_muted)
        };

        unsafe {
            fill_round_rect(hdc, r, 10, bg, border);
            draw_dot(hdc, r.left + 11, r.top + 15, 3, dot_col);
            let right_pad = if srv.is_custom { 18 } else { 6 };
            draw_text(
                hdc,
                &srv.host,
                RECT::new(r.left + 19, r.top + 5, r.right - right_pad, r.top + 22),
                label_font,
                text_col,
                DT_LEFT,
            );
            draw_text(
                hdc,
                &srv.name,
                RECT::new(r.left + 19, r.top + 22, r.right - 46, r.bottom - 4),
                small_font,
                pal.text_muted,
                DT_LEFT,
            );
            let (srv_ping_txt, srv_ping_col) = match state.server_pings.get(i) {
                Some(PingStatus::Online(ms)) => (format!("{ms}ms"), pal.color_for_ms(*ms)),
                Some(PingStatus::Offline) => ("OFF".to_string(), pal.red),
                _ => ("...".to_string(), pal.text_muted),
            };
            draw_text(
                hdc,
                &srv_ping_txt,
                RECT::new(r.right - 46, r.top + 22, r.right - 6, r.bottom - 4),
                small_font,
                srv_ping_col,
                DT_RIGHT,
            );
            if srv.is_custom {
                draw_text(
                    hdc,
                    "×",
                    remove_badge_rect(r),
                    label_font,
                    pal.text_muted,
                    DT_CENTER,
                );
            }
        }
    }

    // "+ Add Server" card or inline input bar
    if state.adding_server {
        let input_r = add_input_bar_rect();
        let submit_r = add_submit_btn_rect();
        let cancel_r = add_cancel_btn_rect();
        unsafe {
            fill_round_rect(hdc, input_r, 8, pal.bg_input, pal.border_active);
            let display = if state.input_buffer.is_empty() {
                "IP, domain, or host:port (e.g. 1.1.1.1:443)...".to_string()
            } else {
                format!("{}|", state.input_buffer)
            };
            let txt_col = if state.input_buffer.is_empty() {
                pal.text_muted
            } else {
                pal.text_primary
            };
            draw_text(
                hdc,
                &display,
                RECT::new(input_r.left + 8, input_r.top, input_r.right - 6, input_r.bottom),
                label_font,
                txt_col,
                DT_LEFT,
            );

            fill_round_rect(hdc, submit_r, 8, pal.bg_card_active, pal.border_active);
            draw_text(hdc, "Add", submit_r, label_font, pal.text_primary, DT_CENTER);

            fill_round_rect(hdc, cancel_r, 8, pal.bg_card, pal.border);
            draw_text(hdc, "Cancel", cancel_r, small_font, pal.text_muted, DT_CENTER);

            if let Some(err) = &state.input_error {
                draw_text(
                    hdc,
                    err,
                    RECT::new(18, 143, POPUP_W - 18, 157),
                    small_font,
                    pal.red,
                    DT_LEFT,
                );
            }
        }
    } else if state.targets.len() < MAX_SERVERS {
        let add_r = slot_card_rect(state.targets.len());
        unsafe {
            fill_round_rect(hdc, add_r, 10, pal.bg_card, pal.border);
            draw_text(
                hdc,
                "+ Add Server",
                add_r,
                label_font,
                pal.border_active,
                DT_CENTER,
            );
        }
    }

    // ---------------- 3. Statistics Summary Cards ----------------
    let stats_top = 160;
    let avg_str = stats
        .avg_ms
        .map(|v| format!("{v} ms"))
        .unwrap_or_else(|| "--".to_string());
    let avg_col = stats.avg_ms.map(|v| pal.color_for_ms(v)).unwrap_or(pal.neutral);

    let minmax_str = match (stats.min_ms, stats.max_ms) {
        (Some(mn), Some(mx)) => format!("{mn} / {mx}"),
        _ => "-- / --".to_string(),
    };

    let jitter_str = stats
        .jitter_ms
        .map(|v| format!("±{v} ms"))
        .unwrap_or_else(|| "--".to_string());
    let jitter_col = match stats.jitter_ms {
        Some(j) if j <= 15 => pal.green,
        Some(j) if j <= 40 => pal.yellow,
        Some(_) => pal.red,
        None => pal.neutral,
    };

    let loss_str = format!("{:.1}%", stats.loss_pct);
    let loss_col = if stats.loss_pct == 0.0 {
        pal.green
    } else if stats.loss_pct < 5.0 {
        pal.yellow
    } else {
        pal.red
    };

    let metrics: [(&str, &str, u32); 4] = [
        ("AVG PING", &avg_str, avg_col),
        ("MIN / MAX", &minmax_str, pal.text_primary),
        ("JITTER", &jitter_str, jitter_col),
        ("PACKET LOSS", &loss_str, loss_col),
    ];

    let margin = 16;
    let gap = 8;
    let card_w = (POPUP_W - margin * 2 - gap * 3) / 4;
    for (i, (title, val, col)) in metrics.iter().enumerate() {
        let left = margin + (i as i32) * (card_w + gap);
        let r = RECT::new(left, stats_top, left + card_w, stats_top + 48);
        unsafe {
            fill_round_rect(hdc, r, 10, pal.bg_card, pal.border);
            draw_text(
                hdc,
                title,
                RECT::new(r.left + 8, r.top + 5, r.right - 8, r.top + 20),
                small_font,
                pal.text_muted,
                DT_LEFT,
            );
            draw_text(
                hdc,
                val,
                RECT::new(r.left + 8, r.top + 21, r.right - 8, r.bottom - 5),
                value_font,
                *col,
                DT_LEFT,
            );
        }
    }

    // ---------------- 4. History Graph Card ----------------
    let graph_card = RECT::new(16, 218, POPUP_W - 16, POPUP_H - 78);
    unsafe {
        fill_round_rect(hdc, graph_card, 12, pal.bg_card, pal.border);
    }

    let max_scale = stats.max_ms.unwrap_or(200).max(220).min(600);
    let header_left = if state.paused {
        format!("PAUSED ({} / {})", stats.count, MAX_HISTORY)
    } else {
        format!("Ping History ({} / {})", stats.count, MAX_HISTORY)
    };
    let header_left_col = if state.paused {
        pal.yellow
    } else {
        pal.text_primary
    };
    let (drop_label, drop_col) = if state.drop_count > 0 {
        let when = state.last_drop_time.as_deref().unwrap_or("--:--");
        (format!("Drops: {} • Last {when}", state.drop_count), pal.yellow)
    } else {
        ("No drops".to_string(), pal.green)
    };
    let scale_label = format!("0–{max_scale} ms");

    unsafe {
        draw_text(
            hdc,
            &header_left,
            RECT::new(
                graph_card.left + 12,
                graph_card.top + 6,
                graph_card.left + 178,
                graph_card.top + 24,
            ),
            label_font,
            header_left_col,
            DT_LEFT,
        );
        draw_text(
            hdc,
            &drop_label,
            RECT::new(
                graph_card.left + 178,
                graph_card.top + 6,
                graph_card.right - 72,
                graph_card.top + 24,
            ),
            small_font,
            drop_col,
            DT_CENTER,
        );
        draw_text(
            hdc,
            &scale_label,
            RECT::new(
                graph_card.right - 72,
                graph_card.top + 6,
                graph_card.right - 12,
                graph_card.top + 24,
            ),
            small_font,
            pal.text_muted,
            DT_RIGHT,
        );
    }

    let plot_l = graph_card.left + 12;
    let plot_r = graph_card.right - 46;
    let plot_t = graph_card.top + 30;
    let plot_b = graph_card.bottom - 26;
    let plot_w = plot_r - plot_l;
    let plot_h = plot_b - plot_t;

    for &(ms_mark, col, text) in &[
        (GREEN_MAX_MS, pal.green, "100ms"),
        (YELLOW_MAX_MS, pal.yellow, "180ms"),
    ] {
        if ms_mark < max_scale {
            let y = plot_b - ((ms_mark as f32 / max_scale as f32) * plot_h as f32) as i32;
            unsafe {
                draw_line(hdc, plot_l, y, plot_r, y, pal.grid_line);
                draw_text(
                    hdc,
                    text,
                    RECT::new(plot_r + 4, y - 7, graph_card.right - 4, y + 7),
                    small_font,
                    col,
                    DT_LEFT,
                );
            }
        }
    }
    unsafe {
        draw_line(hdc, plot_l, plot_b, plot_r, plot_b, pal.border);
    }

    if !state.history.is_empty() {
        let slot_w = (plot_w as f32) / (MAX_HISTORY as f32);
        let bar_w = (slot_w - 1.0).max(2.0) as i32;
        let offset = MAX_HISTORY - state.history.len();

        for (i, sample) in state.history.iter().enumerate() {
            let x = plot_l + ((offset + i) as f32 * slot_w) as i32;
            let (h, col) = match sample {
                Some(ms) => {
                    let norm = (*ms as f32 / max_scale as f32).clamp(0.06, 1.0);
                    ((plot_h as f32 * norm) as i32, pal.color_for_ms(*ms))
                }
                None => (plot_h, pal.red),
            };
            let r = RECT::new(x, plot_b - h, (x + bar_w).min(plot_r), plot_b);
            let brush = unsafe { CreateSolidBrush(col) };
            unsafe {
                FillRect(hdc, &r, brush);
                DeleteObject(brush);
            }
        }
    }

    let leg_y = graph_card.bottom - 14;
    unsafe {
        draw_dot(hdc, graph_card.left + 16, leg_y, 3, pal.green);
        draw_text(
            hdc,
            "≤100ms Good",
            RECT::new(graph_card.left + 23, leg_y - 8, graph_card.left + 115, leg_y + 8),
            small_font,
            pal.text_muted,
            DT_LEFT,
        );
        draw_dot(hdc, graph_card.left + 122, leg_y, 3, pal.yellow);
        draw_text(
            hdc,
            "101–180ms Fair",
            RECT::new(graph_card.left + 129, leg_y - 8, graph_card.left + 232, leg_y + 8),
            small_font,
            pal.text_muted,
            DT_LEFT,
        );
        draw_dot(hdc, graph_card.left + 238, leg_y, 3, pal.red);
        draw_text(
            hdc,
            ">180ms / Drop",
            RECT::new(graph_card.left + 245, leg_y - 8, graph_card.right - 10, leg_y + 8),
            small_font,
            pal.text_muted,
            DT_LEFT,
        );
    }

    // ---------------- 5. Dual-Ping Router vs Internet Diagnostic Strip ----------------
    let router_bar = RECT::new(16, POPUP_H - 70, POPUP_W - 16, POPUP_H - 44);
    let gw_label = state.router_host.as_deref().unwrap_or("Gateway");
    let (r_col, r_text, verdict) = match (&state.router_status, &state.status) {
        (PingStatus::Online(r_ms), PingStatus::Online(i_ms)) if *r_ms <= 20 && *i_ms <= GREEN_MAX_MS => (
            pal.green,
            format!("Router ({gw_label}): {r_ms} ms"),
            "Wi-Fi & Internet OK",
        ),
        (PingStatus::Online(r_ms), _) if *r_ms > 30 => (
            pal.yellow,
            format!("Router ({gw_label}): {r_ms} ms"),
            "High Wi-Fi / Modem lag!",
        ),
        (PingStatus::Online(r_ms), PingStatus::Online(_)) => (
            pal.green,
            format!("Router ({gw_label}): {r_ms} ms"),
            "Wi-Fi OK • ISP lag",
        ),
        (PingStatus::Online(r_ms), PingStatus::Offline) => (
            pal.yellow,
            format!("Router ({gw_label}): {r_ms} ms"),
            "Wi-Fi OK • Internet DOWN",
        ),
        (PingStatus::Offline, _) => (
            pal.red,
            format!("Router ({gw_label}): OFFLINE"),
            "Check Wi-Fi / Modem!",
        ),
        _ => (
            pal.neutral,
            format!("Router ({gw_label}): ..."),
            "Checking local link...",
        ),
    };

    unsafe {
        fill_round_rect(hdc, router_bar, 8, pal.bg_card, pal.border);
        draw_dot(hdc, router_bar.left + 12, (router_bar.top + router_bar.bottom) / 2, 3, r_col);
        draw_text(
            hdc,
            &r_text,
            RECT::new(router_bar.left + 21, router_bar.top, router_bar.left + 215, router_bar.bottom),
            small_font,
            pal.text_primary,
            DT_LEFT,
        );
        draw_text(
            hdc,
            verdict,
            RECT::new(router_bar.left + 215, router_bar.top, router_bar.right - 10, router_bar.bottom),
            small_font,
            r_col,
            DT_RIGHT,
        );
    }

    // ---------------- 6. Version, Mode, Blink, Update & Startup Footer Strip ----------------
    let mode_lbl = match mode {
        RunMode::Installed => format!("v{CURRENT_VERSION} • Installed"),
        RunMode::Portable => format!("v{CURRENT_VERSION}"),
    };

    unsafe {
        let mode_right = if mode == RunMode::Portable { 68 } else { 134 };
        draw_text(
            hdc,
            &mode_lbl,
            RECT::new(16, POPUP_H - 36, mode_right, POPUP_H - 12),
            small_font,
            pal.text_muted,
            DT_LEFT,
        );

        if mode == RunMode::Portable {
            let inst_r = install_btn_rect();
            fill_round_rect(hdc, inst_r, 8, pal.bg_card, pal.border_active);
            draw_text(
                hdc,
                "Install",
                inst_r,
                small_font,
                pal.border_active,
                DT_CENTER,
            );
        }

        let blk_r = blink_toggle_rect();
        let (blk_border, blk_col, blk_lbl) = if state.alert_blink_enabled {
            (pal.yellow, pal.yellow, "Blink: ON")
        } else {
            (pal.border, pal.text_muted, "Blink: OFF")
        };
        fill_round_rect(hdc, blk_r, 8, pal.bg_card, blk_border);
        draw_dot(hdc, blk_r.left + 10, (blk_r.top + blk_r.bottom) / 2, 3, blk_col);
        draw_text(
            hdc,
            blk_lbl,
            RECT::new(blk_r.left + 15, blk_r.top, blk_r.right - 4, blk_r.bottom),
            small_font,
            blk_col,
            DT_CENTER,
        );

        let upd_r = update_btn_rect();
        let (upd_bg, upd_border, upd_col, upd_font, upd_lbl) = match &state.update_state {
            UpdateState::Idle => (
                pal.bg_card,
                pal.border,
                pal.text_muted,
                small_font,
                "Check Update".to_string(),
            ),
            UpdateState::Checking => (
                pal.bg_card,
                pal.border,
                pal.text_muted,
                small_font,
                "Checking...".to_string(),
            ),
            UpdateState::UpToDate => (
                pal.bg_card,
                pal.green,
                pal.green,
                small_font,
                "Up to date".to_string(),
            ),
            UpdateState::Available(info) => (
                pal.bg_card_active,
                pal.border_active,
                pal.border_active,
                label_font,
                format!("Update v{} ↓", info.version),
            ),
            UpdateState::Downloading(_) => (
                pal.bg_card,
                pal.yellow,
                pal.yellow,
                small_font,
                "Updating...".to_string(),
            ),
            UpdateState::Error(_) => (
                pal.bg_card,
                pal.red,
                pal.red,
                small_font,
                "Retry Update".to_string(),
            ),
        };
        fill_round_rect(hdc, upd_r, 8, upd_bg, upd_border);
        draw_text(hdc, &upd_lbl, upd_r, upd_font, upd_col, DT_CENTER);

        let st_r = startup_toggle_rect();
        let (st_border, st_col, st_lbl) = if startup_on {
            (pal.green, pal.green, "Startup: ON")
        } else {
            (pal.border, pal.text_muted, "Startup: OFF")
        };
        fill_round_rect(hdc, st_r, 8, pal.bg_card, st_border);
        draw_dot(hdc, st_r.left + 12, (st_r.top + st_r.bottom) / 2, 3, st_col);
        draw_text(
            hdc,
            st_lbl,
            RECT::new(st_r.left + 18, st_r.top, st_r.right - 6, st_r.bottom),
            small_font,
            st_col,
            DT_CENTER,
        );
    }

    unsafe {
        DeleteObject(title_font);
        DeleteObject(value_font);
        DeleteObject(label_font);
        DeleteObject(small_font);
    }
}
