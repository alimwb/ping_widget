#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod config;
mod ping;
mod platform;
mod state;
mod storage;
mod updater;

fn main() {
    platform::run();
}
