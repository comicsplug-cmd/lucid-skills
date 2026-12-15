//! Harness scan, umbrella skill install, legacy migration, uninstall, doctor (DELIVERY.md §4).

use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub const UMBRELLA_TEMPLATE: &str = include_str!("../templates/lucid/SKILL.md");
pub const UPDATER_TEMPLATE: &str = include_str!("../templates/lucid-updater/SKILL.md");
const HARNESSES_JSON: &str = include_str!("../harnesses.json");

#[derive(Debug, Clone, Deserialize)]
pub struct HarnessRow {
    pub id: String,
    #[serde(default)]
    pub env: Option<String>,
    pub config_dir: String,
    pub path_probe: String,
    #[serde(default)]
    pub status: String,
}

pub fn rows() -> Vec<HarnessRow> {
    serde_json::from_str(HARNESSES_JSON).expect("harnesses.json is embedded and valid")
}

pub fn home_dir() -> PathBuf {
    if let Ok(h) = std::env::var("HOME") {
        if !h.trim().is_empty() {
            return PathBuf::from(h);
        }
    }
    #[cfg(windows)]
    if let Ok(p) = std::env::var("USERPROFILE") {
        if !p.trim().is_empty() {
            return PathBuf::from(p);
        }
    }
    if let (Ok(d), Ok(p)) = (std::env::var("HOMEDRIVE"), std::env::var("HOMEPATH")) {
        if !d.trim().is_empty() && !p.trim().is_empty() {
            return PathBuf::from(format!("{}{}", d, p));
        }
    }
    PathBuf::from(".")
}

pub fn expand_tilde(s: &str) -> PathBuf {
    if s == "~" {
        return home_dir();
    }
    if let Some(rest) = s.strip_prefix("~/").or_else(|| s.strip_prefix("~\\")) {
        return home_dir().join(rest);
    }
    PathBuf::from(s)
}

/// Path with the home directory shortened to `~` and forward slashes.
pub fn display_path(p: &Path) -> String {
    let s = p.to_string_lossy().replace('\\', "/");
    let home = home_dir().to_string_lossy().replace('\\', "/");
    let home = home.trim_end_matches('/');
    if s == home {
        "~".to_string()
    } else if let Some(rest) = s.strip_prefix(&format!("{}/", home)) {
        format!("~/{}", rest)
    } else {
        s
    }
}

pub fn on_path(probe: &str) -> bool {
    let path = match std::env::var_os("PATH") {
        Some(p) => p,
        None => return false,
    };
    for dir in std::env::split_paths(&path) {
        if dir.as_os_str().is_empty() {
            continue;
        }
        if dir.join(probe).is_file() {
            return true;
        }
        #[cfg(windows)]
        {
            for ext in ["exe", "cmd", "bat", "com"] {
                if dir.join(format!("{}.{}", probe, ext)).is_file() {
                    return true;
                }
            }
        }
    }
    false
}

/// Read a `key: value` line from a SKILL.md YAML frontmatter block.
pub fn frontmatter_field(path: &Path, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let text = text.trim_start_matches('\u{feff}');
    let mut lines = text.lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    for line in lines {
        let t = line.trim();
        if t == "---" {
            break;
        }
        if let Some(rest) = t.strip_prefix(&format!("{}:", key)) {
            return Some(rest.trim().to_string());
        }
    }
    None
}

pub fn frontmatter_lucid(path: &Path) -> Option<String> {
    frontmatter_field(path, "lucid")
}

#[derive(Debug, Clone)]
pub struct ScanRow {
    pub id: String,
    pub config_dir: PathBuf,
    pub skills_root: PathBuf,
    pub found: bool,
    pub signals: Vec<String>,
    pub status: String,
}

pub fn scan() -> Vec<ScanRow> {
    rows()
        .iter()
        .map(|r| {
            let mut cfg = expand_tilde(&r.config_dir);
            let mut signals: Vec<String> = Vec::new();
            if let Some(env) = &r.env {
                if let Ok(v) = std::env::var(env) {
                    if !v.trim().is_empty() {
                        signals.push(format!("env {}", env));
                        cfg = PathBuf::from(v.trim());
                    }
                }
            }
            if cfg.is_dir() {
                signals.push("dir".to_string());
            }
            if on_path(&r.path_probe) {
                signals.push("bin".to_string());
            }
            let skills_root = cfg.join("skills");
            ScanRow {
                id: r.id.clone(),
                config_dir: cfg,
                skills_root,
                found: !signals.is_empty(),
                signals,
                status: r.status.clone(),
            }
        })
        .collect()
}

#[derive(Debug, Clone, Default)]
pub struct InstallOpts {
    pub targets: Vec<String>,
    pub dirs: Vec<String>,
    pub dry_run: bool,
    pub with_updater: bool,
}

fn resolve_roots(
    targets: &[String],
    dirs: &[String],
    scan_rows: &[ScanRow],
) -> Result<Vec<(PathBuf, String)>, (i32, String)> {
    let mut roots: Vec<(PathBuf, String)> = Vec::new();
    if !dirs.is_empty() {
        for d in dirs {
            let p = expand_tilde(d);
            roots.push((p.clone(), display_path(&p)));
        }
        return Ok(roots);
    }
    if !targets.is_empty() {
        for t in targets {
            let row = scan_rows.iter().find(|r| &r.id == t).ok_or_else(|| {
                let known: Vec<&str> = scan_rows.iter().map(|r| r.id.as_str()).collect();
                (
                    1,
                    format!(
                        "unknown harness target '{}' (known: {})",
                        t,
                        known.join(", ")
                    ),
                )
            })?;
            roots.push((row.skills_root.clone(), row.id.clone()));
        }
        return Ok(roots);
    }
    for r in scan_rows {
        if r.found {
            roots.push((r.skills_root.clone(), r.id.clone()));
        }
    }
    if roots.is_empty() {
        return Err((
            4,
            "no harness detected — nothing installed. Pass --dir <skills-root> or --target <id> (workbuddy, claude, codex, cursor, gemini).".to_string(),
        ));
    }
    Ok(roots)
}

fn scan_lines(scan_rows: &[ScanRow]) -> Vec<String> {
    let mut lines = vec!["scanning for harnesses...".to_string()];
    for r in scan_rows {
        let dir_disp = if r.found {
            display_path(&r.config_dir)
        } else {
            "-".to_string()
        };
        let what = if r.found {
            format!("found ({})", r.signals.join(" + "))
        } else {
            "not found".to_string()
        };
        lines.push(format!("  {:<10} {:<24} {}", r.id, dir_disp, what));
    }
    lines
}

fn owned_legacy(fm: Option<&str>, name: &str, with_updater: bool) -> bool {
    match fm {
        Some("domain") | Some("router") => true,
        Some("updater") if name == "lucid-updater" => !with_updater,
        _ => false,
    }
}

/// Error from install/uninstall: exit code, message, and the output lines produced so far.
#[derive(Debug, Clone)]
pub struct InstallError {
    pub code: i32,
    pub message: String,
    pub lines: Vec<String>,
}

/// Install the umbrella skill into every detected harness root and migrate legacy folders.
pub fn install(opts: &InstallOpts) -> Result<Vec<String>, InstallError> {
    let scan_rows = scan();
    let mut lines = scan_lines(&scan_rows);
    match install_inner(opts, &scan_rows, &mut lines) {
        Ok(()) => Ok(lines),
        Err((code, message)) => Err(InstallError {
            code,
            message,
            lines,
        }),
    }
}

fn install_inner(
    opts: &InstallOpts,
    scan_rows: &[ScanRow],
    lines: &mut Vec<String>,
) -> Result<(), (i32, String)> {
    let roots = resolve_roots(&opts.targets, &opts.dirs, scan_rows)?;
    let version = env!("CARGO_PKG_VERSION");
    let umbrella = UMBRELLA_TEMPLATE.replace("{{VERSION}}", version);
    let updater = UPDATER_TEMPLATE.replace("{{VERSION}}", version);

    for (root, _label) in &roots {
        let target = root.join("lucid").join("SKILL.md");
        if opts.dry_run {
            lines.push(format!(
                "would install lucid skill -> {}",
                display_path(&target)
            ));
        } else {
            let parent = target.parent().expect("target has a parent");
            std::fs::create_dir_all(parent)
                .map_err(|e| (1, format!("cannot create {}: {}", display_path(root), e)))?;
            std::fs::write(&target, &umbrella)
                .map_err(|e| (1, format!("cannot write {}: {}", display_path(&target), e)))?;
            lines.push(format!(
                "installing lucid skill -> {}",
                display_path(&target)
            ));
        }

        // migration inside this skills root: only folders whose frontmatter says lucid owns them
        let mut removed = 0usize;
        if let Ok(rd) = std::fs::read_dir(root) {
            let mut entries: Vec<PathBuf> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect();
            entries.sort();
            for entry in entries {
                let name = entry
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                if name == "lucid" {
                    continue;
                }
                let fm = frontmatter_lucid(&entry.join("SKILL.md"));
                if owned_legacy(fm.as_deref(), &name, opts.with_updater) {
                    if opts.dry_run {
                        lines.push(format!(
                            "would migrate: remove {} from {}",
                            name,
                            display_path(root)
                        ));
                    } else {
                        std::fs::remove_dir_all(&entry).map_err(|e| {
                            (1, format!("cannot remove {}: {}", display_path(&entry), e))
                        })?;
                    }
                    removed += 1;
                }
            }
        }
        if removed > 0 {
            if opts.dry_run {
                lines.push(format!(
                    "would migrate: remove {} legacy lucid skill folder(s) from {}",
                    removed,
                    display_path(root)
                ));
            } else {
                lines.push(format!(
                    "migrated: removed {} legacy lucid skill folders from {}",
                    removed,
                    display_path(root)
                ));
            }
        }

        if opts.with_updater {
            let utarget = root.join("lucid-updater").join("SKILL.md");
            if opts.dry_run {
                lines.push(format!(
                    "would install updater skill -> {}",
                    display_path(&utarget)
                ));
            } else {
                let parent = utarget.parent().expect("target has a parent");
                std::fs::create_dir_all(parent).map_err(|e| (1, e.to_string()))?;
                std::fs::write(&utarget, &updater)
                    .map_err(|e| (1, format!("cannot write {}: {}", display_path(&utarget), e)))?;
                lines.push(format!(
                    "installing updater skill -> {}",
                    display_path(&utarget)
                ));
            }
        }

        // legacy v3 index + retrieval tables under the harness config dir (root/..)
        if let Some(cfg) = root.parent() {
            let db = cfg.join("index").join("lucid.db");
            if db.is_file() {
                if opts.dry_run {
                    lines.push(format!("would migrate: remove {}", display_path(&db)));
                } else {
                    let _ = std::fs::remove_file(&db);
                    lines.push(format!(
                        "migrated: removed legacy index {}",
                        display_path(&db)
                    ));
                }
            }
            let ret = cfg.join("retrieval");
            if ret.is_dir() {
                if opts.dry_run {
                    lines.push(format!("would migrate: remove {}/", display_path(&ret)));
                } else {
                    let _ = std::fs::remove_dir_all(&ret);
                    lines.push(format!(
                        "migrated: removed legacy retrieval table {}/",
                        display_path(&ret)
                    ));
                }
            }
        }
    }

    if opts.dry_run {
        lines.push("dry run — nothing written.".to_string());
    } else {
        lines.push("done — restart the harness to reload skills.".to_string());
    }
    Ok(())
}

/// Remove only folders whose frontmatter says `lucid: router`.
pub fn uninstall(opts: &InstallOpts) -> Result<Vec<String>, InstallError> {
    let scan_rows = scan();
    let roots = match resolve_roots(&opts.targets, &opts.dirs, &scan_rows) {
        Ok(r) => r,
        Err((4, _)) => {
            return Ok(vec![
                "no harness detected — nothing to uninstall.".to_string()
            ])
        }
        Err((code, message)) => {
            return Err(InstallError {
                code,
                message,
                lines: Vec::new(),
            })
        }
    };
    let mut lines = Vec::new();
    for (root, _label) in &roots {
        let dir = root.join("lucid");
        if !dir.is_dir() {
            lines.push(format!("not installed at {}", display_path(&dir)));
            continue;
        }
        match frontmatter_lucid(&dir.join("SKILL.md")).as_deref() {
            Some("router") => {
                if opts.dry_run {
                    lines.push(format!("would remove {}", display_path(&dir)));
                } else {
                    if let Err(e) = std::fs::remove_dir_all(&dir) {
                        return Err(InstallError {
                            code: 1,
                            message: format!("cannot remove {}: {}", display_path(&dir), e),
                            lines,
                        });
                    }
                    lines.push(format!("removed {}", display_path(&dir)));
                }
            }
            _ => lines.push(format!(
                "skipped {} (not owned: no `lucid: router` frontmatter)",
                display_path(&dir)
            )),
        }
    }
    Ok(lines)
}

/// Version line, corpus summary, harness scan, install state, PATH, legacy leftovers.
pub fn doctor() -> (String, Value) {
    let c = crate::embed::corpus();
    let n_guides = c.meta.guides.len();
    let n_laws: usize = c
        .meta
        .domains
        .iter()
        .map(|d| d.components.iter().map(|x| x.laws.len()).sum::<usize>())
        .sum();
    let n_components: usize = c.meta.domains.iter().map(|d| d.components.len()).sum();
    let n_sources: usize = c.payloads.domains.values().map(|d| d.sources.len()).sum();
    let mut lines = vec![crate::embed::version_line()];
    lines.push(format!(
        "corpus: {} domains · {} components · {} laws · {} guides · {} sources",
        c.meta.domains.len(),
        n_components,
        n_laws,
        n_guides,
        n_sources
    ));
    let scan_rows = scan();
    lines.extend(scan_lines(&scan_rows));
    let mut harnesses = Vec::new();
    let mut legacy: Vec<String> = Vec::new();
    for r in &scan_rows {
        let skill_file = r.skills_root.join("lucid").join("SKILL.md");
        let installed = frontmatter_lucid(&skill_file).as_deref() == Some("router");
        let installed_version = if installed {
            frontmatter_field(&skill_file, "lucid_version")
        } else {
            None
        };
        if r.found {
            if let Ok(rd) = std::fs::read_dir(&r.skills_root) {
                for e in rd.flatten() {
                    let p = e.path();
                    let name = e.file_name().to_string_lossy().to_string();
                    if !p.is_dir() || name == "lucid" {
                        continue;
                    }
                    if let Some(fm) = frontmatter_lucid(&p.join("SKILL.md")) {
                        if fm == "domain" || fm == "router" || fm == "updater" {
                            legacy.push(format!("legacy skill {}", display_path(&p)));
                        }
                    }
                }
            }
            let db = r.config_dir.join("index").join("lucid.db");
            if db.is_file() {
                legacy.push(format!("legacy index {}", display_path(&db)));
            }
            let ret = r.config_dir.join("retrieval");
            if ret.is_dir() {
                legacy.push(format!("legacy retrieval {}", display_path(&ret)));
            }
        }
        harnesses.push(json!({
            "id": r.id,
            "config_dir": display_path(&r.config_dir),
            "found": r.found,
            "signals": r.signals,
            "skills_root": display_path(&r.skills_root),
            "installed": installed,
            "installed_version": installed_version,
            "status": r.status,
        }));
    }
    let on_path = on_path("lucid");
    lines.push(format!(
        "lucid on PATH: {}",
        if on_path { "yes" } else { "no" }
    ));
    if legacy.is_empty() {
        lines.push("legacy leftovers: none".to_string());
    } else {
        lines.push(format!("legacy leftovers ({}):", legacy.len()));
        for l in &legacy {
            lines.push(format!("  - {}", l));
        }
    }
    let data = json!({
        "version": env!("CARGO_PKG_VERSION"),
        "corpus_hash": c.hash,
        "domains": c.meta.domains.len(),
        "components": n_components,
        "laws": n_laws,
        "guides": n_guides,
        "sources": n_sources,
        "on_path": on_path,
        "harnesses": harnesses,
        "legacy": legacy,
    });
    (lines.join("\n"), data)
}
