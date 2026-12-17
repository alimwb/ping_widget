<p align="center">
  <img src="assets/icon.png" alt="Ping Widget Logo" width="96" height="96" />
</p>

<h1 align="center">Ping Widget — Lightweight Taskbar & Terminal Internet Monitor</h1>

An ultra-lightweight, **zero-dependency** Rust application that docks cleanly onto your **Windows Taskbar** and runs as a full-featured interactive terminal dashboard on **macOS & Linux**, so you can immediately tell whether slowness is caused by your **Wi-Fi/Modem** or your **ISP/Internet**.

## 📸 Screenshots

### History, Update & Startup Dashboard (Dark & Light Themes)
| Dark Mode (Installed + Update Available) | Light Mode (Portable + Up to Date) |
| :---: | :---: |
| ![Dark Dashboard](docs/screenshots/dashboard-dark.png) | ![Light Dashboard](docs/screenshots/dashboard-light.png) |

### Taskbar Pill
| Dark Taskbar (Update Dot) | Light Taskbar |
| :---: | :---: |
| ![Dark Taskbar Pill](docs/screenshots/taskbar-dark.png) | ![Light Taskbar Pill](docs/screenshots/taskbar-light.png) |

## ✨ Features

- **Zero External Dependencies:** Compiles offline in under 1 second into a tiny native binary with minimal RAM and CPU usage.
- **Taskbar-Docked Pill & Optional Blink Alert (Windows):** Sits neatly next to the system tray/clock without blocking any windows, optionally flashes red when internet drops (`OFFLINE`) or spikes (`>180 ms`) if enabled (`Blink: OFF` by default), and shows a blue indicator dot whenever a new update is available.
- **Screenshot-Ready History Dashboard:** Click the taskbar bar to open a live dashboard with:
  - **AVG**, **MIN / MAX**, **JITTER**, **PACKET LOSS %**, and **Drop Count + Last Drop Time** (`Drops: 1 • Last 09:42`)
  - **Live Multi-Server Comparison:** Every server card continuously shows its own live latency (`43ms`, `51ms`, `67ms`) so you can tell at a glance whether a spike affects one server or your entire connection
  - **80-sample color-coded history chart** (`≤100 ms` Green, `101–180 ms` Yellow, `>180 ms / Drop` Red) with one-click **`Pause / Resume`** to freeze the chart for screenshots
  - **One-click `Copy` button** to copy the dashboard image directly to your clipboard (`Ctrl+V` into Telegram, WhatsApp, Discord, etc.)
- **Dual-Ping Diagnostics (Router vs. Internet):** Automatically detects your default gateway/router and pings it alongside your internet target to distinguish **Wi-Fi/Modem lag** from **ISP lag**.
- **Custom Servers (ICMP & TCP Port Ping):** Add your own IP, domain, or `host:port` (e.g., `1.1.1.1:443`, `myserver.ir:22`) right from the dashboard (or `[a]` on Linux/macOS). Saved automatically.
- **OS-Aware Theme + Manual Switcher:** Follows Windows Dark/Light mode automatically (`Auto`), or switch manually between `Dark` and `Light`.
- **Automatic Update Notification & In-Place Self-Updater (Windows, macOS & Linux):**
  - Checks GitHub Releases quietly in the background on launch and every 6 hours.
  - Notifies you directly in the UI (`Update vX.Y.Z ↓` pill + taskbar dot on Windows; top banner on Linux/macOS).
  - Downloads the official release for your OS/architecture, verifies its **SHA-256 checksum** against `SHA256SUMS.txt` using a pure-Rust FIPS 180-4 implementation, updates in place, and restarts automatically.
- **Installable OR Portable (All Platforms):**
  - **Windows:** Standard Inno Setup installer (`setup.exe`, no Admin required) with Start Menu shortcuts, Add/Remove Programs uninstaller, and Startup checkbox — OR Portable ZIP (`portable.zip`) with `portable.flag` and one-click **Install on PC** / **Uninstall** right inside the dashboard.
  - **macOS:** Run portable anywhere, or install per-user (`[i]` or `--install`) to `~/.local/bin/ping_widget`, native **`~/Applications/Ping Widget.app`** bundle (with `AppIcon.icns`), and **LaunchAgent** startup (`~/Library/LaunchAgents/com.alimwb.pingwidget.plist`).
  - **Linux:** Run portable anywhere, or install per-user (`[i]` or `--install`) to `~/.local/bin/ping_widget`, desktop launcher + app icon (`~/.local/share/applications/ping-widget.desktop`), and **XDG Autostart** (`~/.config/autostart/ping-widget.desktop`).
- **Run at Startup (`Startup: ON / OFF`):** Toggle automatic launch on login directly from the UI, right-click menu, or CLI on Windows, macOS, and Linux.

## 🖱️ Controls

### Windows
| Action | Behavior |
|---|---|
| **Left Click** on taskbar pill | Toggle History & Server Dashboard |
| **Left Drag** on taskbar pill | Move the pill freely |
| **Right Click** on taskbar pill | Quick menu (Dashboard, Pause/Resume, Servers, Theme, Run at Startup, Taskbar Blink Alert, Install, Check/Install Updates, Snap to Taskbar, Exit) |
| **`Pause` / `Resume`** in dashboard | Freeze or resume the live chart & ping sampling (ideal for taking screenshots) |
| **`+ Add Server`** in dashboard | Type or `Ctrl+V` an IP, domain, or `host:port`, press `Enter` |
| **`Copy`** in dashboard | Copy a clean screenshot of the dashboard to clipboard |
| **`Blink: OFF / ON`** in dashboard | Opt-in toggle for taskbar red blink alerts on drops or high latency (`>180 ms`) — OFF by default |
| **`Install`** (Portable) | Install per-user cleanly (uninstall anytime from Windows Installed Apps or Start Menu) |
| **`Check Update` / `Update vX.Y.Z ↓`** | Check GitHub Releases or download, verify SHA-256, update & restart |
| **`Startup: ON / OFF`** | Toggle automatic launch when Windows starts |

### macOS & Linux (Interactive Terminal Dashboard)
| Key | Action |
|---|---|
| **`1` – `6`** | Switch active server (each tab displays its live latency) |
| **`p`** | Pause / Resume chart & ping monitoring |
| **`b`** | Toggle visual Alert Blink on drops / high latency |
| **`a`** | Add custom IP, domain, or `host:port` |
| **`d`** | Remove active custom server |
| **`c`** | Clear ping history & drop counter |
| **`s`** | Toggle Run at Startup (macOS LaunchAgent / Linux XDG Autostart) |
| **`i`** | Install to `~/.local/bin` with launcher (Portable mode) |
| **`u`** | Check for updates, or download, verify SHA-256, update & restart |
| **`q`** | Quit cleanly |

### CLI Flags (Windows, macOS & Linux)
```bash
ping_widget --install              # Per-user install + launcher + Run at Startup
ping_widget --install --no-startup # Per-user install without Startup
ping_widget --uninstall            # Remove installed binary, shortcuts & Startup
ping_widget --enable-startup       # Enable automatic launch on login
ping_widget --disable-startup      # Disable automatic launch on login
ping_widget --check-update         # Check GitHub Releases for a newer version
ping_widget --update               # Download, verify SHA-256, and update in place
ping_widget --version              # Print current version
```

## 🏗️ Architecture

```text
assets/
├── icon.svg                   # Master vector logo
├── icon.png                   # 512×512 PNG logo (README & Linux desktop icon)
├── icon.ico                   # Multi-resolution Windows icon (16px–256px)
└── icon.icns                  # macOS app bundle icon (128px–512px)
build.rs                       # Zero-dependency PE/COFF icon embedder for Windows
src/
├── main.rs                    # Entry point
├── config.rs                  # Thresholds, theme palettes (Dark/Light), server models
├── storage.rs                 # Portable vs Installed detection, config persistence & host validation
├── ping.rs                    # Cross-platform ICMP ping, TCP port ping & gateway detection
├── state.rs                   # AppState, history buffer & stats (avg/min/max/jitter/loss)
├── updater.rs                 # GitHub Releases checker, pure-Rust SHA-256 verifier & self-updater
└── platform/
    ├── mod.rs                 # Compile-time OS dispatch
    ├── unix/
    │   ├── mod.rs             # Interactive ANSI dashboard, hotkeys & CLI (Linux / macOS)
    │   └── install.rs         # ~/.local/bin installer, macOS LaunchAgent & Linux XDG Autostart
    └── windows/
        ├── mod.rs             # Win32 event loops, dual-ping & update workers, CLI flags
        ├── ffi.rs             # Native Win32 FFI bindings (user32, gdi32, kernel32, advapi32)
        ├── install.rs         # Built-in Windows per-user installer, shortcuts & uninstaller
        └── ui/
            ├── mod.rs         # Double-buffered GDI helpers (flicker-free)
            ├── bar.rs         # Compact taskbar pill renderer (with update badge dot)
            └── popup.rs       # History dashboard, server cards, update & startup footer
installer/
└── ping_widget.iss            # Inno Setup 6 per-user Windows installer script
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
