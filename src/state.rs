use crate::config::{
    MAX_HISTORY, MAX_SERVERS, ServerTarget, ThemeMode, ThemePalette, YELLOW_MAX_MS,
    default_targets, resolve_palette,
};
use crate::ping::parse_tcp_target;
use crate::storage::{is_valid_host, load_config, save_config};
use crate::updater::UpdateState;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PingStatus {
    Checking,
    Online(u32),
    Offline,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PingStats {
    pub count: usize,
    pub avg_ms: Option<u32>,
    pub min_ms: Option<u32>,
    pub max_ms: Option<u32>,
    pub jitter_ms: Option<u32>,
    pub loss_pct: f32,
}

pub struct AppState {
    pub status: PingStatus,
    pub router_host: Option<String>,
    pub router_status: PingStatus,
    pub targets: Vec<ServerTarget>,
    pub server_pings: Vec<PingStatus>,
    pub target_idx: usize,
    pub history: Vec<Option<u32>>,
    pub drop_count: u32,
    pub last_drop_time: Option<String>,
    pub paused: bool,
    pub alert_blink_enabled: bool,
    pub blink_phase: bool,
    pub theme_mode: ThemeMode,
    pub system_is_dark: bool,
    pub auto_dock: bool,
    pub popup_visible: bool,
    pub adding_server: bool,
    pub input_buffer: String,
    pub input_error: Option<String>,
    pub copied_until: Option<Instant>,
    pub update_state: UpdateState,
}

/// Returns the current local time formatted as `"HH:MM"` with zero external dependencies.
pub fn current_local_hhmm() -> String {
    #[cfg(target_os = "windows")]
    {
        #[repr(C)]
        struct SystemTime {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milliseconds: u16,
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetLocalTime(lp_system_time: *mut SystemTime);
        }
        let mut st = SystemTime {
            year: 0,
            month: 0,
            day_of_week: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            milliseconds: 0,
        };
        unsafe { GetLocalTime(&mut st) };
        format!("{:02}:{:02}", st.hour, st.minute)
    }

    #[cfg(not(target_os = "windows"))]
    {
        std::process::Command::new("date")
            .arg("+%H:%M")
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "--:--".to_string())
    }
}

impl AppState {
    pub fn new(system_is_dark: bool, router_host: Option<String>) -> Self {
        let saved = load_config();
        let mut targets = default_targets();
        for custom in saved.custom_servers {
            if targets.len() < MAX_SERVERS && !targets.iter().any(|t| t.host == custom.host) {
                targets.push(custom);
            }
        }
        let server_pings = vec![PingStatus::Checking; targets.len()];

        Self {
            status: PingStatus::Checking,
            router_host,
            router_status: PingStatus::Checking,
            targets,
            server_pings,
            target_idx: 0,
            history: Vec::with_capacity(MAX_HISTORY),
            drop_count: 0,
            last_drop_time: None,
            paused: false,
            alert_blink_enabled: saved.alert_blink,
            blink_phase: false,
            theme_mode: saved.theme,
            system_is_dark,
            auto_dock: true,
            popup_visible: false,
            adding_server: false,
            input_buffer: String::new(),
            input_error: None,
            copied_until: None,
            update_state: UpdateState::Idle,
        }
    }

    pub fn current_target(&self) -> &ServerTarget {
        &self.targets[self.target_idx]
    }

    pub fn palette(&self) -> ThemePalette {
        resolve_palette(self.theme_mode, self.system_is_dark)
    }

    pub fn is_copied_active(&self) -> bool {
        self.copied_until
            .is_some_and(|until| Instant::now() < until)
    }

    pub fn mark_copied(&mut self) {
        self.copied_until = Some(Instant::now() + Duration::from_secs(2));
    }

    /// Returns `true` when the visual alert blink should be active (Offline or latency > 180 ms).
    pub fn is_alert_active(&self) -> bool {
        if !self.alert_blink_enabled || self.paused {
            return false;
        }
        match self.status {
            PingStatus::Offline => true,
            PingStatus::Online(ms) => ms > YELLOW_MAX_MS,
            PingStatus::Checking => false,
        }
    }

    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
        if self.paused {
            self.blink_phase = false;
        }
    }

    pub fn toggle_alert_blink(&mut self) {
        self.alert_blink_enabled = !self.alert_blink_enabled;
        if !self.alert_blink_enabled {
            self.blink_phase = false;
        }
        save_config(self.theme_mode, self.alert_blink_enabled, &self.targets);
    }

    pub fn record_server_ping(&mut self, host: &str, result: PingStatus) {
        if let Some(idx) = self.targets.iter().position(|t| t.host == host) {
            if idx < self.server_pings.len() {
                self.server_pings[idx] = result;
            }
        }
    }

    pub fn record_result(&mut self, result: PingStatus) {
        if self.paused {
            return;
        }
        let sample = match result {
            PingStatus::Online(ms) => Some(ms),
            PingStatus::Offline => {
                self.drop_count = self.drop_count.saturating_add(1);
                self.last_drop_time = Some(current_local_hhmm());
                None
            }
            PingStatus::Checking => None,
        };
        if self.history.len() >= MAX_HISTORY {
            self.history.remove(0);
        }
        self.history.push(sample);
        self.status = result.clone();
        if self.target_idx < self.server_pings.len() {
            self.server_pings[self.target_idx] = result;
        }
    }

    pub fn switch_target(&mut self, idx: usize) {
        if idx < self.targets.len() && idx != self.target_idx {
            self.target_idx = idx;
            self.status = self
                .server_pings
                .get(idx)
                .cloned()
                .unwrap_or(PingStatus::Checking);
            self.history.clear();
            self.drop_count = 0;
            self.last_drop_time = None;
        }
    }

    pub fn add_custom_server(&mut self, raw_host: &str) -> bool {
        let host = raw_host.trim();
        if !is_valid_host(host) {
            self.input_error = Some("Invalid IP, domain, or host:port".to_string());
            return false;
        }
        if let Some(existing_idx) = self.targets.iter().position(|t| t.host == host) {
            self.switch_target(existing_idx);
            self.adding_server = false;
            self.input_buffer.clear();
            self.input_error = None;
            return true;
        }
        if self.targets.len() >= MAX_SERVERS {
            self.input_error = Some("Max 6 servers reached".to_string());
            return false;
        }

        let label = if parse_tcp_target(host).is_some() {
            "TCP Port"
        } else {
            "Custom"
        };

        self.targets
            .push(ServerTarget::custom(host.to_string(), label.to_string()));
        self.server_pings.push(PingStatus::Checking);
        let new_idx = self.targets.len() - 1;
        self.switch_target(new_idx);
        self.adding_server = false;
        self.input_buffer.clear();
        self.input_error = None;
        save_config(self.theme_mode, self.alert_blink_enabled, &self.targets);
        true
    }

    pub fn remove_custom_server(&mut self, idx: usize) {
        if idx < self.targets.len() && self.targets[idx].is_custom {
            self.targets.remove(idx);
            if idx < self.server_pings.len() {
                self.server_pings.remove(idx);
            }
            if self.target_idx == idx {
                self.target_idx = 0;
                self.status = self
                    .server_pings
                    .first()
                    .cloned()
                    .unwrap_or(PingStatus::Checking);
                self.history.clear();
                self.drop_count = 0;
                self.last_drop_time = None;
            } else if self.target_idx > idx {
                self.target_idx -= 1;
            }
            save_config(self.theme_mode, self.alert_blink_enabled, &self.targets);
        }
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode) {
        self.theme_mode = mode;
        save_config(self.theme_mode, self.alert_blink_enabled, &self.targets);
    }

    pub fn cycle_theme(&mut self) {
        self.set_theme_mode(self.theme_mode.cycle());
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
        self.drop_count = 0;
        self.last_drop_time = None;
    }

    pub fn stats(&self) -> PingStats {
        compute_stats(&self.history)
    }
}

pub fn compute_stats(history: &[Option<u32>]) -> PingStats {
    let count = history.len();
    if count == 0 {
        return PingStats::default();
    }

    let mut sum: u64 = 0;
    let mut online_count: usize = 0;
    let mut min_v = u32::MAX;
    let mut max_v = 0u32;

    let mut prev_online: Option<u32> = None;
    let mut jitter_sum: u64 = 0;
    let mut jitter_pairs: usize = 0;

    for sample in history {
        if let Some(ms) = *sample {
            sum += ms as u64;
            online_count += 1;
            min_v = min_v.min(ms);
            max_v = max_v.max(ms);

            if let Some(prev) = prev_online {
                jitter_sum += ms.abs_diff(prev) as u64;
                jitter_pairs += 1;
            }
            prev_online = Some(ms);
        } else {
            prev_online = None;
        }
    }

    let lost = count - online_count;
    let loss_pct = (lost as f32 / count as f32) * 100.0;

    if online_count == 0 {
        return PingStats {
            count,
            loss_pct,
            ..Default::default()
        };
    }

    PingStats {
        count,
        avg_ms: Some((sum / online_count as u64) as u32),
        min_ms: Some(min_v),
        max_ms: Some(max_v),
        jitter_ms: if jitter_pairs > 0 {
            Some((jitter_sum / jitter_pairs as u64) as u32)
        } else {
            Some(0)
        },
        loss_pct,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_calculate_avg_min_max_jitter_and_loss() {
        let samples = vec![Some(40), Some(60), None, Some(80)];
        let s = compute_stats(&samples);
        assert_eq!(s.count, 4);
        assert_eq!(s.avg_ms, Some(60));
        assert_eq!(s.min_ms, Some(40));
        assert_eq!(s.max_ms, Some(80));
        assert_eq!(s.jitter_ms, Some(20));
        assert!((s.loss_pct - 25.0).abs() < 0.01);
    }

    #[test]
    fn pause_freezes_recording_and_tracks_drops_and_alerts() {
        let mut st = AppState::new(true, None);
        st.alert_blink_enabled = true;
        st.record_result(PingStatus::Online(45));
        assert_eq!(st.history.len(), 1);
        assert_eq!(st.drop_count, 0);
        assert!(!st.is_alert_active());

        st.record_result(PingStatus::Offline);
        assert_eq!(st.history.len(), 2);
        assert_eq!(st.drop_count, 1);
        assert!(st.last_drop_time.is_some());
        assert!(st.is_alert_active());

        st.toggle_pause();
        assert!(st.paused);
        assert!(!st.is_alert_active());
        st.record_result(PingStatus::Online(30));
        assert_eq!(st.history.len(), 2); // frozen while paused!
    }
}
