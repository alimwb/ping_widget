# 🦀 Ping Widget — Lightweight Taskbar Internet Monitor

An ultra-lightweight, **zero-dependency** Rust application that docks cleanly onto your Windows Taskbar (with a live terminal dashboard on Linux & macOS) so you can immediately tell whether slowness is caused by your **Wi-Fi/Modem** or your **ISP/Internet**.

## 📸 Screenshots

### History & Server Dashboard (Dark & Light Themes)
| Dark Mode | Light Mode |
| :---: | :---: |
| ![Dark Dashboard](docs/screenshots/dashboard-dark.png) | ![Light Dashboard](docs/screenshots/dashboard-light.png) |

### Taskbar Pill
| Dark Taskbar | Light Taskbar |
| :---: | :---: |
| ![Dark Taskbar Pill](docs/screenshots/taskbar-dark.png) | ![Light Taskbar Pill](docs/screenshots/taskbar-light.png) |

## ✨ Features

- **Zero External Dependencies:** Compiles offline in under 1 second into a tiny ~200 KB native binary with minimal RAM and CPU usage.
- **Taskbar-Docked Pill (Windows):** Sits neatly next to the system tray/clock without blocking any application windows.
- **Screenshot-Ready History Dashboard:** Click the taskbar bar to open a live dashboard with:
  - **AVG**, **MIN / MAX**, **JITTER**, and **PACKET LOSS %** metrics
  - **80-sample color-coded history chart** (`≤100 ms` Green, `101–180 ms` Yellow, `>180 ms / Drop` Red)
  - **One-click `Copy` button** to copy the dashboard image directly to your clipboard (`Ctrl+V` into Telegram, WhatsApp, Discord, etc.)
- **Dual-Ping Diagnostics (Router vs. Internet):** Automatically detects your default gateway/router and pings it alongside your internet target to distinguish **Wi-Fi/Modem lag** from **ISP lag**.
- **Custom Servers (ICMP & TCP Port Ping):** Add your own IP, domain, or `host:port` (e.g., `1.1.1.1:443`, `myserver.ir:22`) right from the dashboard with keyboard & `Ctrl+V` support. Saved automatically.
- **OS-Aware Theme + Manual Switcher:** Follows Windows Dark/Light mode automatically (`Auto`), or switch manually between `Dark` and `Light`.
- **Installable OR Portable (Windows):**
  - **Installer (`setup.exe`):** Standard Windows setup wizard (no Admin required) with Start Menu shortcut, Add/Remove Programs uninstaller, and an optional *"Start automatically when Windows starts"* checkbox. Config is preserved in `%APPDATA%\PingWidget\config.txt`.
  - **Portable (`portable.zip`):** Unzip and run from anywhere (USB drive, folder) with `portable.flag` — config stays next to `ping_widget.exe`. You can also click **Install on PC** right inside the dashboard anytime.
- **Run at Startup (`Startup: ON / OFF`):** Toggle automatic launch on Windows login directly from the dashboard footer pill, the right-click taskbar menu, or during installation — protected by a single-instance lock so duplicate widgets never stack.
- **Cross-Platform Core:** Builds and runs cleanly on **Windows**, **Linux**, and **macOS**.

## 🖱️ Controls (Windows)

| Action | Behavior |
|---|---|
| **Left Click** on taskbar pill | Toggle History & Server Dashboard |
| **Left Drag** on taskbar pill | Move the pill freely |
| **Right Click** on taskbar pill | Quick menu (Dashboard, Servers, Theme, Run at Startup, Snap to Taskbar, Exit) |
| **`+ Add Server`** in dashboard | Type or `Ctrl+V` an IP, domain, or `host:port`, press `Enter` |
| **`Copy`** in dashboard | Copy a clean screenshot of the dashboard to clipboard |
| **`Auto / Dark / Light`** | Switch theme mode |

## 🏗️ Architecture

```text
src/
├── main.rs                 # Entry point
├── config.rs               # Thresholds, theme palettes (Dark/Light), server models
├── storage.rs              # Persistent config & host input validation
├── ping.rs                 # Cross-platform ICMP ping, TCP port ping & gateway detection
├── state.rs                # AppState, history buffer & stats (avg/min/max/jitter/loss)
└── platform/
    ├── mod.rs              # Compile-time OS dispatch
    ├── unix.rs             # Live ANSI terminal dashboard (Linux / macOS)
    └── windows/
        ├── mod.rs          # Win32 event loops, dual-ping worker & keyboard/clipboard
        ├── ffi.rs          # Native Win32 FFI bindings (user32, gdi32, kernel32, advapi32)
        └── ui/
            ├── mod.rs      # Double-buffered GDI helpers (flicker-free)
            ├── bar.rs      # Compact taskbar pill renderer
            └── popup.rs    # History dashboard & server cards renderer
```

## 📥 Download (Pre-built Binaries)

No need to install Rust or compile anything — download the latest ready-to-run build for your OS from the **[Releases](../../releases)** page:

- **Windows Installer (64-bit, recommended):** `ping-widget-windows-x86_64-setup.exe` — installs with Start Menu shortcut, Startup option, and clean Windows uninstaller
- **Windows Portable (64-bit):** `ping-widget-windows-x86_64-portable.zip` — unzip and double-click `ping_widget.exe` (no installation required)
- **Linux (x86_64):** `ping-widget-linux-x86_64.tar.gz` — extract and run `./ping_widget`
- **macOS (Apple Silicon M1–M4):** `ping-widget-macos-arm64.tar.gz` — extract and run `./ping_widget`
- **macOS (Intel):** `ping-widget-macos-x86_64.tar.gz` — extract and run `./ping_widget`

## 🚀 Build from Source

Requires Rust (`stable`, edition 2024):

```bash
# Run unit tests
cargo test

# Build optimized release binary
cargo build --release
```

On Windows, the release binary is created at:
```text
target/release/ping_widget.exe
```

On Linux / macOS:
```bash
./target/release/ping_widget
# Or monitor a custom server / TCP port directly:
./target/release/ping_widget 1.1.1.1:443
```

## 📄 License

MIT License — see [LICENSE](LICENSE) for details.
