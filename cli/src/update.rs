//! Self-update (DELIVERY.md §4.3) and `lucid release-audit`.

use crate::install::{self, InstallOpts};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::time::Duration;

pub const DEFAULT_REPO: &str = "comicsplug-cmd/lucid-skills";
const UA: &str = concat!("lucid/", env!("CARGO_PKG_VERSION"));
const LEGACY: [&str; 2] = ["v3.0.0", "v3.0.1"];
const REQUIRED_ASSETS: [&str; 6] = [
    "lucid-x86_64-linux",
    "lucid-aarch64-linux",
    "lucid-x86_64-windows.exe",
    "lucid-aarch64-macos",
    "lucid-x86_64-macos",
    "SHA256SUMS",
];

#[derive(Debug, Clone, Deserialize)]
pub struct Asset {
    pub name: String,
    #[serde(default)]
    pub browser_download_url: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    pub tag_name: String,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub assets: Vec<Asset>,
}

pub fn api_base(repo: &str) -> String {
    if let Ok(b) = std::env::var("LUCID_UPDATE_API") {
        if !b.trim().is_empty() {
            return b.trim().trim_end_matches('/').to_string();
        }
    }
    format!("https://api.github.com/repos/{}", repo)
}

fn http_get(url: &str, accept: &str) -> Result<Vec<u8>, String> {
    let mut resp = ureq::get(url)
        .header("User-Agent", UA)
        .header("Accept", accept)
        .config()
        .timeout_global(Some(Duration::from_secs(60)))
        .build()
        .call()
        .map_err(|e| format!("GET {}: {}", url, e))?;
    resp.body_mut()
        .with_config()
        .limit(128 * 1024 * 1024)
        .read_to_vec()
        .map_err(|e| format!("GET {}: {}", url, e))
}

fn http_get_json(url: &str) -> Result<serde_json::Value, String> {
    let bytes = http_get(url, "application/vnd.github+json")?;
    serde_json::from_slice(&bytes).map_err(|e| format!("GET {}: bad JSON: {}", url, e))
}

/// `v1.2.3` / `1.2.3-rc1` -> (1, 2, 3). Pre-release suffixes are ignored.
pub fn parse_version(tag: &str) -> Option<(u64, u64, u64)> {
    let t = tag.trim().trim_start_matches('v');
    let core = t.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let a = parts.next()?.parse().ok()?;
    let b = parts.next()?.parse().ok()?;
    let c = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((a, b, c))
}

/// Release asset for the current target.
pub fn asset_name() -> Result<&'static str, String> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Ok("lucid-x86_64-windows.exe"),
        ("linux", "x86_64") => Ok("lucid-x86_64-linux"),
        ("linux", "aarch64") => Ok("lucid-aarch64-linux"),
        ("macos", "aarch64") => Ok("lucid-aarch64-macos"),
        ("macos", "x86_64") => Ok("lucid-x86_64-macos"),
        _ => Err(format!(
            "no prebuilt asset for {}/{}",
            std::env::consts::OS,
            std::env::consts::ARCH
        )),
    }
}

pub fn parse_sha256sums(text: &str, asset: &str) -> Option<String> {
    for line in text.lines() {
        let mut it = line.split_whitespace();
        let (hash, name) = match (it.next(), it.next()) {
            (Some(h), Some(n)) => (h, n.trim_start_matches('*')),
            _ => continue,
        };
        if name == asset && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(hash.to_lowercase());
        }
    }
    None
}

pub fn sha256_hex(data: &[u8]) -> String {
    let d = Sha256::digest(data);
    let mut s = String::with_capacity(64);
    for b in d.iter() {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

pub fn get_release(repo: &str, tag: Option<&str>) -> Result<Release, String> {
    let base = api_base(repo);
    let url = match tag {
        None => format!("{}/releases/latest", base),
        Some(t) => {
            let t = t.trim();
            let t = if t.starts_with('v') {
                t.to_string()
            } else {
                format!("v{}", t)
            };
            format!("{}/releases/tags/{}", base, t)
        }
    };
    let v = http_get_json(&url)?;
    serde_json::from_value::<Release>(v).map_err(|e| format!("release JSON: {}", e))
}

pub fn list_releases(repo: &str) -> Result<Vec<Release>, String> {
    let url = format!("{}/releases?per_page=100", api_base(repo));
    let v = http_get_json(&url)?;
    let arr = v.as_array().ok_or("releases: expected a JSON array")?;
    let mut out = Vec::new();
    for item in arr {
        if let Ok(r) = serde_json::from_value::<Release>(item.clone()) {
            out.push(r);
        }
    }
    Ok(out)
}

fn refresh_skill_files() {
    let opts = InstallOpts::default();
    let _ = install::install(&opts);
}

/// `lucid update [--check] [--version X] [--force]`. Returns (message, data JSON).
pub fn update(
    check_only: bool,
    version: Option<&str>,
    force: bool,
    repo: &str,
) -> Result<(String, Value), String> {
    let current_str = env!("CARGO_PKG_VERSION");
    let current = parse_version(current_str).ok_or("binary version is not semver")?;
    let release = get_release(repo, version)?;
    let tag = release.tag_name.clone();
    let target =
        parse_version(&tag).ok_or_else(|| format!("release tag '{}' is not semver", tag))?;
    if target < current && !force {
        return Err(format!(
            "refusing downgrade {} -> {} (use --force)",
            current_str, tag
        ));
    }
    let data = json!({
        "current": current_str,
        "latest": tag,
        "update_available": target > current,
    });
    if check_only {
        let msg = if target > current {
            format!("update available: v{} -> {}", current_str, tag)
        } else {
            format!("up to date: v{} (latest {})", current_str, tag)
        };
        return Ok((msg, data));
    }
    if target == current && !force {
        refresh_skill_files();
        return Ok((
            format!(
                "already up to date (v{}); skill files refreshed",
                current_str
            ),
            data,
        ));
    }
    let asset = asset_name()?;
    let target_asset = release
        .assets
        .iter()
        .find(|a| a.name == asset)
        .ok_or_else(|| format!("release {} has no asset {}", tag, asset))?;
    let sums_asset = release
        .assets
        .iter()
        .find(|a| a.name == "SHA256SUMS")
        .ok_or_else(|| format!("release {} has no SHA256SUMS asset", tag))?;
    let sums_text = String::from_utf8_lossy(&http_get(
        &sums_asset.browser_download_url,
        "application/octet-stream",
    )?)
    .to_string();
    let expected = parse_sha256sums(&sums_text, asset)
        .ok_or_else(|| format!("SHA256SUMS has no entry for {}", asset))?;
    let bytes = http_get(
        &target_asset.browser_download_url,
        "application/octet-stream",
    )?;
    let actual = sha256_hex(&bytes);
    if actual != expected {
        return Err(format!(
            "checksum mismatch for {}: expected {}, got {}",
            asset, expected, actual
        ));
    }
    let exe: PathBuf = std::env::current_exe().map_err(|e| format!("current_exe: {}", e))?;
    let tmp = exe.with_file_name(format!(
        "{}.new",
        exe.file_name().and_then(|s| s.to_str()).unwrap_or("lucid")
    ));
    std::fs::write(&tmp, &bytes).map_err(|e| format!("cannot write {}: {}", tmp.display(), e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755));
        std::fs::rename(&tmp, &exe)
            .map_err(|e| format!("cannot replace {}: {}", exe.display(), e))?;
        refresh_skill_files();
        Ok((format!("updated lucid {} -> {}", current_str, tag), data))
    }
    #[cfg(windows)]
    {
        // A running exe cannot be overwritten on Windows: spawn a detached helper that waits
        // for this process to exit, then moves the new binary into place.
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let cmdline = format!(
            "timeout /t 2 /nobreak >nul & move /Y \"{}\" \"{}\"",
            tmp.display(),
            exe.display()
        );
        std::process::Command::new("cmd")
            .arg("/C")
            .arg(&cmdline)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("cannot spawn update helper: {}", e))?;
        Ok((
            format!(
                "update {} -> {} staged; the binary is replaced when lucid exits",
                current_str, tag
            ),
            data,
        ))
    }
}

/// `lucid release-audit [--repo owner/name]`. Returns (ok, check lines, data JSON).
pub fn release_audit(repo: &str) -> (bool, Vec<String>, Value) {
    let mut checks: Vec<(String, bool, String)> = Vec::new();
    let latest = match get_release(repo, None) {
        Ok(r) => {
            checks.push(("latest-resolves".into(), true, r.tag_name.clone()));
            Some(r)
        }
        Err(e) => {
            checks.push(("latest-resolves".into(), false, e));
            None
        }
    };
    let all = match list_releases(repo) {
        Ok(r) => Some(r),
        Err(e) => {
            checks.push(("releases-list".into(), false, e));
            None
        }
    };
    if let (Some(latest), Some(all)) = (&latest, &all) {
        // latest tag must be the highest semver among published releases
        let latest_v = parse_version(&latest.tag_name);
        let mut highest = latest.tag_name.clone();
        let mut highest_v = latest_v;
        for r in all.iter().filter(|r| !r.draft) {
            if let Some(v) = parse_version(&r.tag_name) {
                if highest_v.map(|h| v > h).unwrap_or(true) {
                    highest_v = Some(v);
                    highest = r.tag_name.clone();
                }
            }
        }
        checks.push((
            "latest-is-highest".into(),
            latest_v.is_some() && latest.tag_name == highest,
            format!("latest {} · highest {}", latest.tag_name, highest),
        ));
        // latest carries every required asset
        let missing: Vec<&str> = REQUIRED_ASSETS
            .iter()
            .filter(|n| !latest.assets.iter().any(|a| a.name == **n))
            .copied()
            .collect();
        checks.push((
            "latest-assets".into(),
            missing.is_empty(),
            if missing.is_empty() {
                format!("{} assets present", REQUIRED_ASSETS.len())
            } else {
                format!("missing: {}", missing.join(", "))
            },
        ));
        // every published release carries assets, except the legacy allowlist
        let empty: Vec<&str> = all
            .iter()
            .filter(|r| !r.draft && !LEGACY.contains(&r.tag_name.as_str()) && r.assets.is_empty())
            .map(|r| r.tag_name.as_str())
            .collect();
        checks.push((
            "releases-have-assets".into(),
            empty.is_empty(),
            if empty.is_empty() {
                format!(
                    "{} published release(s) checked",
                    all.iter().filter(|r| !r.draft).count()
                )
            } else {
                format!("empty releases: {}", empty.join(", "))
            },
        ));
        // asset sizes non-zero
        let zero: Vec<String> = all
            .iter()
            .flat_map(|r| {
                r.assets
                    .iter()
                    .map(move |a| (r.tag_name.clone(), a.name.clone(), a.size))
            })
            .filter(|(_, _, size)| *size == 0)
            .map(|(t, n, _)| format!("{}/{}", t, n))
            .collect();
        checks.push((
            "assets-nonzero".into(),
            zero.is_empty(),
            if zero.is_empty() {
                "all asset sizes > 0".to_string()
            } else {
                format!("zero-size: {}", zero.join(", "))
            },
        ));
        // the binary must not be ahead of the latest published release
        let bin = parse_version(env!("CARGO_PKG_VERSION"));
        let ahead = match (bin, latest_v) {
            (Some(b), Some(l)) => b > l,
            _ => false,
        };
        checks.push((
            "binary-not-ahead".into(),
            !ahead,
            format!(
                "binary v{} · latest {}",
                env!("CARGO_PKG_VERSION"),
                latest.tag_name
            ),
        ));
    }
    let ok = checks.iter().all(|c| c.1);
    let mut lines = Vec::new();
    for (id, passed, detail) in &checks {
        lines.push(format!(
            "{}  {:<22} {}",
            if *passed { "ok  " } else { "FAIL" },
            id,
            detail
        ));
    }
    let passed = checks.iter().filter(|c| c.1).count();
    lines.push(format!(
        "release-audit: {} ({}/{} checks)",
        if ok { "PASS" } else { "FAIL" },
        passed,
        checks.len()
    ));
    let data = json!({
        "ok": ok,
        "checks": checks.iter().map(|(id, passed, detail)| json!({"id": id, "ok": passed, "detail": detail})).collect::<Vec<_>>(),
    });
    (ok, lines, data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(parse_version("v4.0.0"), Some((4, 0, 0)));
        assert_eq!(parse_version("3.8.1-rc1"), Some((3, 8, 1)));
        assert_eq!(parse_version("nope"), None);
        assert_eq!(parse_version("1.2"), None);
        assert!(parse_version("v4.1.0") > parse_version("v4.0.9"));
    }

    #[test]
    fn sums() {
        let text = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  lucid-x86_64-windows.exe\nbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb *lucid-x86_64-linux\n";
        assert_eq!(
            parse_sha256sums(text, "lucid-x86_64-linux").unwrap(),
            "b".repeat(64)
        );
        assert!(parse_sha256sums(text, "other").is_none());
    }
}
