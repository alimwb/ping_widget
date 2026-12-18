/// Cross-platform GitHub Releases update checker, pure-Rust SHA-256 verifier,
/// and in-place self-updater (zero external Cargo dependencies).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const REPO_SLUG: &str = "alimwb/ping_widget";
const RELEASES_API_URL: &str = "https://api.github.com/repos/alimwb/ping_widget/releases/latest";
const RELEASE_DOWNLOAD_PREFIX: &str = "https://github.com/alimwb/ping_widget/releases/download/";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateInfo {
    pub version: String,
    pub tag: String,
    pub asset_name: String,
    pub asset_url: String,
    pub checksums_url: String,
    pub release_url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    Available(UpdateInfo),
    Downloading(String),
    Error(String),
}

/// Parses a semver string like `"v0.4.0"` or `"0.3.1-beta"` into `(major, minor, patch)`.
pub fn parse_semver(raw: &str) -> Option<(u32, u32, u32)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next()?.parse::<u32>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

/// Returns `true` if `latest` is strictly newer than `current`.
pub fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

/// Returns `true` if the running Windows executable was installed via Inno Setup (`unins000.exe` alongside exe).
#[cfg(target_os = "windows")]
pub fn is_inno_setup_install() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("unins000.exe").is_file()))
        .unwrap_or(false)
}

#[cfg(not(target_os = "windows"))]
pub fn is_inno_setup_install() -> bool {
    false
}

/// Returns the expected GitHub Release asset filename for the current OS, architecture, and install mode.
pub fn expected_asset_name(inno_setup: bool) -> &'static str {
    #[cfg(target_os = "windows")]
    {
        if inno_setup {
            "ping-widget-windows-x86_64-setup.exe"
        } else {
            "ping-widget-windows-x86_64-portable.zip"
        }
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        let _ = inno_setup;
        "ping-widget-macos-arm64.tar.gz"
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        let _ = inno_setup;
        "ping-widget-macos-x86_64.tar.gz"
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        let _ = inno_setup;
        "ping-widget-linux-x86_64.tar.gz"
    }
    #[cfg(not(any(
        target_os = "windows",
        all(target_os = "macos", any(target_arch = "aarch64", target_arch = "x86_64")),
        all(target_os = "linux", target_arch = "x86_64")
    )))]
    {
        let _ = inno_setup;
        "ping-widget-linux-x86_64.tar.gz"
    }
}

/// Ensures we only ever contact the official GitHub API or release download URLs for this repo.
pub fn is_trusted_release_url(url: &str) -> bool {
    url == RELEASES_API_URL || url.starts_with(RELEASE_DOWNLOAD_PREFIX)
}

/// Minimal zero-dependency JSON string field extractor (e.g. `"tag_name": "v0.4.0"`).
pub fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let mut search_from = 0;
    while let Some(pos) = json[search_from..].find(&needle) {
        let after_key = search_from + pos + needle.len();
        let rest = json[after_key..].trim_start();
        if let Some(after_colon) = rest.strip_prefix(':') {
            let val_rest = after_colon.trim_start();
            if let Some(after_quote) = val_rest.strip_prefix('"') {
                let mut out = String::new();
                let mut escaped = false;
                for ch in after_quote.chars() {
                    if escaped {
                        match ch {
                            '"' => out.push('"'),
                            '\\' => out.push('\\'),
                            '/' => out.push('/'),
                            'n' => out.push('\n'),
                            'r' => out.push('\r'),
                            't' => out.push('\t'),
                            other => out.push(other),
                        }
                        escaped = false;
                    } else if ch == '\\' {
                        escaped = true;
                    } else if ch == '"' {
                        return Some(out);
                    } else {
                        out.push(ch);
                    }
                }
            }
        }
        search_from = after_key;
    }
    None
}

/// Parses GitHub's `/releases/latest` JSON payload into `UpdateInfo` if a newer version exists.
pub fn parse_latest_release(
    json: &str,
    current_version: &str,
    asset_name: &str,
) -> Result<Option<UpdateInfo>, String> {
    let tag = extract_json_string(json, "tag_name")
        .ok_or_else(|| "Could not parse latest release tag".to_string())?;
    let clean_ver = tag.trim().trim_start_matches(['v', 'V']).to_string();

    if !is_newer_version(&clean_ver, current_version) {
        return Ok(None);
    }

    let expected_asset_url = format!("{RELEASE_DOWNLOAD_PREFIX}{tag}/{asset_name}");
    let expected_checksums_url = format!("{RELEASE_DOWNLOAD_PREFIX}{tag}/SHA256SUMS.txt");

    // Verify both the expected asset and SHA256SUMS.txt exist in the release JSON.
    if !json.contains(&expected_asset_url) {
        return Err(format!("Release {tag} does not include {asset_name} yet"));
    }
    if !json.contains(&expected_checksums_url) {
        return Err(format!("Release {tag} does not include SHA256SUMS.txt"));
    }

    let release_url = format!("https://github.com/{REPO_SLUG}/releases/tag/{tag}");

    Ok(Some(UpdateInfo {
        version: clean_ver,
        tag,
        asset_name: asset_name.to_string(),
        asset_url: expected_asset_url,
        checksums_url: expected_checksums_url,
        release_url,
    }))
}

/// Parses a `SHA256SUMS.txt` file and returns the expected 64-char lowercase hex hash for `asset_name`.
pub fn parse_sha256sums(content: &str, asset_name: &str) -> Option<String> {
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let file = parts.next()?.trim_start_matches('*');
        if file == asset_name
            && hash.len() == 64
            && hash.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// Pure-Rust FIPS 180-4 SHA-256 implementation (zero external crates).
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(((data.len() + 9 + 63) / 64) * 64);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u32; 64];
    for chunk in padded.chunks_exact(64) {
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut hex = String::with_capacity(64);
    for word in h {
        hex.push_str(&format!("{word:08x}"));
    }
    hex
}

fn http_get_text(url: &str) -> Result<String, String> {
    if !is_trusted_release_url(url) {
        return Err("Blocked untrusted URL".to_string());
    }
    let ua = format!("ping_widget/{CURRENT_VERSION}");

    #[cfg(target_os = "windows")]
    {
        let out = Command::new("curl.exe")
            .args([
                "-fsSL",
                "--connect-timeout",
                "10",
                "--max-time",
                "20",
                "-H",
                &format!("User-Agent: {ua}"),
                "-H",
                "Accept: application/vnd.github+json",
                url,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        if let Ok(output) = out {
            if output.status.success() {
                return String::from_utf8(output.stdout)
                    .map_err(|e| format!("Invalid UTF-8 response: {e}"));
            }
        }

        // Fallback to PowerShell Invoke-WebRequest
        let url_esc = url.replace('\'', "''");
        let ua_esc = ua.replace('\'', "''");
        let script = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             (Invoke-WebRequest -UseBasicParsing -TimeoutSec 20 -Headers @{{'User-Agent'='{ua_esc}'}} -Uri '{url_esc}').Content"
        );
        let ps_out = Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Network request failed: {e}"))?;

        if ps_out.status.success() {
            String::from_utf8(ps_out.stdout).map_err(|e| format!("Invalid UTF-8 response: {e}"))
        } else {
            Err("Unable to reach GitHub Releases".to_string())
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(output) = Command::new("curl")
            .args([
                "-fsSL",
                "--connect-timeout",
                "10",
                "--max-time",
                "20",
                "-H",
                &format!("User-Agent: {ua}"),
                "-H",
                "Accept: application/vnd.github+json",
                url,
            ])
            .output()
        {
            if output.status.success() {
                return String::from_utf8(output.stdout)
                    .map_err(|e| format!("Invalid UTF-8 response: {e}"));
            }
        }

        if let Ok(output) = Command::new("wget")
            .args(["-qO-", "--timeout=20", &format!("--user-agent={ua}"), url])
            .output()
        {
            if output.status.success() {
                return String::from_utf8(output.stdout)
                    .map_err(|e| format!("Invalid UTF-8 response: {e}"));
            }
        }

        Err("Unable to reach GitHub Releases (curl/wget failed)".to_string())
    }
}

fn http_download_file(url: &str, dest: &Path) -> Result<(), String> {
    if !is_trusted_release_url(url) {
        return Err("Blocked untrusted download URL".to_string());
    }
    let ua = format!("ping_widget/{CURRENT_VERSION}");
    let dest_str = dest.to_string_lossy().to_string();

    #[cfg(target_os = "windows")]
    {
        let out = Command::new("curl.exe")
            .args([
                "-fsSL",
                "--connect-timeout",
                "10",
                "--max-time",
                "120",
                "-H",
                &format!("User-Agent: {ua}"),
                "-o",
                &dest_str,
                url,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        if let Ok(output) = out {
            if output.status.success() && dest.is_file() {
                return Ok(());
            }
        }

        let url_esc = url.replace('\'', "''");
        let dest_esc = dest_str.replace('\'', "''");
        let ua_esc = ua.replace('\'', "''");
        let script = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             Invoke-WebRequest -UseBasicParsing -TimeoutSec 120 -Headers @{{'User-Agent'='{ua_esc}'}} -Uri '{url_esc}' -OutFile '{dest_esc}'"
        );
        let ps_out = Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Download failed: {e}"))?;

        if ps_out.status.success() && dest.is_file() {
            Ok(())
        } else {
            Err("Failed to download update file".to_string())
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(output) = Command::new("curl")
            .args([
                "-fsSL",
                "--connect-timeout",
                "10",
                "--max-time",
                "120",
                "-H",
                &format!("User-Agent: {ua}"),
                "-o",
                &dest_str,
                url,
            ])
            .output()
        {
            if output.status.success() && dest.is_file() {
                return Ok(());
            }
        }

        if let Ok(output) = Command::new("wget")
            .args([
                "-q",
                "--timeout=120",
                &format!("--user-agent={ua}"),
                "-O",
                &dest_str,
                url,
            ])
            .output()
        {
            if output.status.success() && dest.is_file() {
                return Ok(());
            }
        }

        Err("Failed to download update file (curl/wget failed)".to_string())
    }
}

/// Checks GitHub Releases for a newer version matching this OS/architecture/mode.
pub fn check_for_update() -> Result<Option<UpdateInfo>, String> {
    let json = http_get_text(RELEASES_API_URL)?;
    let asset = expected_asset_name(is_inno_setup_install());
    parse_latest_release(&json, CURRENT_VERSION, asset)
}

/// Downloads the release asset and `SHA256SUMS.txt`, cryptographically verifies SHA-256,
/// and returns the path to the verified downloaded file inside a clean staging directory.
pub fn download_and_verify_asset(info: &UpdateInfo) -> Result<(PathBuf, PathBuf), String> {
    let staging_dir = std::env::temp_dir().join(format!("ping_widget_update_{}", info.version));
    let _ = fs::remove_dir_all(&staging_dir);
    fs::create_dir_all(&staging_dir)
        .map_err(|e| format!("Failed to create temp update folder: {e}"))?;

    let checksums_text = http_get_text(&info.checksums_url)?;
    let expected_hash = parse_sha256sums(&checksums_text, &info.asset_name)
        .ok_or_else(|| format!("SHA256 entry missing for {}", info.asset_name))?;

    let asset_path = staging_dir.join(&info.asset_name);
    http_download_file(&info.asset_url, &asset_path)?;

    let bytes = fs::read(&asset_path)
        .map_err(|e| format!("Failed to read downloaded update: {e}"))?;
    let actual_hash = sha256_hex(&bytes);
    if actual_hash != expected_hash {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err("SHA-256 verification failed! Update aborted for safety.".to_string());
    }

    Ok((staging_dir, asset_path))
}

/// Downloads, verifies, and launches the Windows update installer/swapper.
/// Caller should exit the current process right after receiving `Ok(())`.
#[cfg(target_os = "windows")]
pub fn download_and_apply_windows_update(info: &UpdateInfo) -> Result<(), String> {
    let (staging_dir, asset_path) = download_and_verify_asset(info)?;
    let ps_esc = |s: &str| s.replace('\'', "''");
    let pid = std::process::id();
    let current_exe =
        std::env::current_exe().map_err(|e| format!("Cannot locate running executable: {e}"))?;
    let cur_esc = ps_esc(&current_exe.display().to_string());
    let work_esc = current_exe
        .parent()
        .map(|p| ps_esc(&p.display().to_string()))
        .unwrap_or_default();
    let stage_esc = ps_esc(&staging_dir.display().to_string());

    if info.asset_name.ends_with("-setup.exe") {
        // Wait for the running app to exit cleanly, run Inno Setup silently, then ensure relaunch.
        let setup_esc = ps_esc(&asset_path.display().to_string());
        let script = format!(
            "Wait-Process -Id {pid} -Timeout 15 -ErrorAction SilentlyContinue; \
             Start-Sleep -Milliseconds 300; \
             Start-Process -FilePath '{setup_esc}' -ArgumentList '/SILENT','/NORESTART','/CLOSEAPPLICATIONS' -Wait; \
             Start-Sleep -Milliseconds 500; \
             if (-not (Get-Process -Name ping_widget -ErrorAction SilentlyContinue)) {{ \
               Start-Process -FilePath '{cur_esc}' -WorkingDirectory '{work_esc}' \
             }}; \
             Start-Sleep -Seconds 2; \
             Remove-Item -LiteralPath '{stage_esc}' -Recurse -Force -ErrorAction SilentlyContinue"
        );
        Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Failed to launch setup updater: {e}"))?;
        return Ok(());
    }

    // Portable ZIP or built-in self-installed copy: extract ping_widget.exe and swap cleanly.
    let extract_dir = staging_dir.join("extracted");
    let zip_esc = ps_esc(&asset_path.display().to_string());
    let ext_esc = ps_esc(&extract_dir.display().to_string());
    let extract_cmd = format!(
        "Expand-Archive -LiteralPath '{zip_esc}' -DestinationPath '{ext_esc}' -Force"
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &extract_cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to extract update zip: {e}"))?;
    if !out.status.success() {
        return Err("Failed to extract update archive".to_string());
    }

    let new_exe = extract_dir.join("ping_widget.exe");
    if !new_exe.is_file() {
        return Err("Updated ping_widget.exe was not found in archive".to_string());
    }

    let new_esc = ps_esc(&new_exe.display().to_string());
    let ver_esc = ps_esc(&info.version);

    let swap_script = format!(
        "Wait-Process -Id {pid} -Timeout 15 -ErrorAction SilentlyContinue; \
         Start-Sleep -Milliseconds 300; \
         for ($i = 0; $i -lt 30; $i++) {{ \
           try {{ Copy-Item -LiteralPath '{new_esc}' -Destination '{cur_esc}' -Force -ErrorAction Stop; break }} \
           catch {{ Start-Sleep -Milliseconds 250 }} \
         }}; \
         $regPath = 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\PingWidget'; \
         if (Test-Path $regPath) {{ Set-ItemProperty -Path $regPath -Name 'DisplayVersion' -Value '{ver_esc}' -ErrorAction SilentlyContinue }}; \
         Start-Process -FilePath '{cur_esc}' -WorkingDirectory '{work_esc}'; \
         Start-Sleep -Seconds 2; \
         Remove-Item -LiteralPath '{stage_esc}' -Recurse -Force -ErrorAction SilentlyContinue"
    );

    Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &swap_script])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Failed to spawn updater helper: {e}"))?;

    Ok(())
}

/// Downloads, verifies SHA-256, extracts, and atomically replaces the running Unix binary.
/// Returns the path of the updated executable so the caller can `exec` into it cleanly.
#[cfg(not(target_os = "windows"))]
pub fn download_and_apply_unix_update(info: &UpdateInfo) -> Result<PathBuf, String> {
    use std::os::unix::fs::PermissionsExt;

    let (staging_dir, archive_path) = download_and_verify_asset(info)?;
    let extract_dir = staging_dir.join("extracted");
    fs::create_dir_all(&extract_dir)
        .map_err(|e| format!("Failed to create extract dir: {e}"))?;

    let status = Command::new("tar")
        .args([
            "-xzf",
            &archive_path.to_string_lossy(),
            "-C",
            &extract_dir.to_string_lossy(),
        ])
        .status()
        .map_err(|e| format!("Failed to run tar: {e}"))?;

    if !status.success() {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err("Failed to extract update tarball".to_string());
    }

    let extracted_bin = extract_dir.join("ping_widget");
    if !extracted_bin.is_file() {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err("Updated ping_widget binary missing from tarball".to_string());
    }

    let current_exe =
        std::env::current_exe().map_err(|e| format!("Cannot locate running binary: {e}"))?;
    let parent = current_exe
        .parent()
        .ok_or_else(|| "Executable has no parent directory".to_string())?;

    // Copy to a sibling temp file first so rename() is atomic on the same filesystem.
    let staged_target = parent.join(".ping_widget.update.tmp");
    fs::copy(&extracted_bin, &staged_target)
        .map_err(|e| format!("Failed to write updated binary (check permissions): {e}"))?;
    fs::set_permissions(&staged_target, fs::Permissions::from_mode(0o755))
        .map_err(|e| format!("Failed to chmod updated binary: {e}"))?;
    fs::rename(&staged_target, &current_exe)
        .map_err(|e| format!("Failed to replace binary atomically: {e}"))?;

    let _ = fs::remove_dir_all(&staging_dir);
    Ok(current_exe)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions_correctly() {
        assert!(is_newer_version("v0.4.0", "0.3.0"));
        assert!(is_newer_version("1.0.0", "0.9.9"));
        assert!(is_newer_version("0.3.1", "0.3.0"));
        assert!(!is_newer_version("v0.3.0", "0.3.0"));
        assert!(!is_newer_version("v0.2.9", "0.3.0"));
        assert!(!is_newer_version("not-a-version", "0.3.0"));
    }

    #[test]
    fn verifies_nist_sha256_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn parses_sha256sums_lines() {
        let txt = "\
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  ping-widget-windows-x86_64-portable.zip
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 *ping-widget-linux-x86_64.tar.gz
";
        assert_eq!(
            parse_sha256sums(txt, "ping-widget-windows-x86_64-portable.zip").as_deref(),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
        assert_eq!(
            parse_sha256sums(txt, "ping-widget-linux-x86_64.tar.gz").as_deref(),
            Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
        );
        assert_eq!(parse_sha256sums(txt, "missing.zip"), None);
    }

    #[test]
    fn parses_github_latest_release_json() {
        let json = r#"{
            "tag_name": "v0.4.0",
            "assets": [
                {"browser_download_url": "https://github.com/alimwb/ping_widget/releases/download/v0.4.0/ping-widget-windows-x86_64-portable.zip"},
                {"browser_download_url": "https://github.com/alimwb/ping_widget/releases/download/v0.4.0/SHA256SUMS.txt"}
            ]
        }"#;

        let info = parse_latest_release(
            json,
            "0.3.0",
            "ping-widget-windows-x86_64-portable.zip",
        )
        .unwrap()
        .expect("should detect v0.4.0 update");
        assert_eq!(info.version, "0.4.0");
        assert_eq!(info.tag, "v0.4.0");
        assert!(is_trusted_release_url(&info.asset_url));
        assert!(is_trusted_release_url(&info.checksums_url));

        let same = parse_latest_release(
            json,
            "0.4.0",
            "ping-widget-windows-x86_64-portable.zip",
        )
        .unwrap();
        assert!(same.is_none());
    }

    #[test]
    fn blocks_untrusted_urls() {
        assert!(is_trusted_release_url(RELEASES_API_URL));
        assert!(is_trusted_release_url(
            "https://github.com/alimwb/ping_widget/releases/download/v0.4.0/SHA256SUMS.txt"
        ));
        assert!(!is_trusted_release_url("https://evil.example.com/payload.exe"));
    }
}
