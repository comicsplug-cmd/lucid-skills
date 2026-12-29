//! v7 framework delivery: compile-gate, then write a self-contained skill folder.
//!
//! An installed framework folder contains exactly two files:
//!
//! ```text
//! <skills-root>/<framework-id>/
//! ├── SKILL.md      # bind command, substrate index, obligation index, retrieve commands
//! └── framework.pb  # compiled binary pack for THIS framework only
//! ```
//!
//! Two properties matter for summoning. The `SKILL.md` frontmatter description is
//! what a harness reads before deciding to load a skill, so it states the substrate
//! and the trigger conditions rather than a topic blurb. The bind command sits at
//! the top of the body, so the first thing a model reads is the step that decides
//! whether the framework applies.
//!
//! Foreign skill directories without a Lucid ownership marker are never written to.

use super::compile::compile_framework_dir;
use super::generated::{Framework, FrameworkStatus};
use super::render;
use super::store::{framework_dirs, sorted_dirs};
use crate::error::{Error, Result};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Options for one install run.
#[derive(Debug, Clone, Default)]
pub struct InstallOptions {
    /// Framework ids to install. Empty means none.
    pub frameworks: Vec<String>,
    /// Install every active framework.
    pub all: bool,
    /// Include `draft` frameworks, which are excluded by default.
    pub include_draft: bool,
    /// Also write the gateway router skill.
    pub router: bool,
    /// Write the router only; no framework folders.
    pub router_only: bool,
    /// Skip writing the updater skill.
    pub no_updater: bool,
    /// Report what would be written without writing.
    pub dry_run: bool,
    /// Source commit recorded in each pack.
    pub source_commit: String,
}

/// What an install run wrote, skipped, or refused.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeliveryReport {
    pub dry_run: bool,
    /// Framework ids installed.
    pub framework_ids: Vec<String>,
    /// Router skill written.
    pub router_written: bool,
    /// Updater skill written.
    pub updater_written: bool,
    /// Directories skipped because they belong to another skill.
    pub skipped_foreign: Vec<PathBuf>,
}

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

/// Write bytes atomically: temp file, fsync, rename. Never leaves a partial file.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
    }
    let tmp_name = format!(
        ".{}.tmp-{}",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("out"),
        std::process::id()
    );
    let tmp = path.with_file_name(tmp_name);
    {
        let mut f = fs::File::create(&tmp).map_err(|e| io(&tmp, e))?;
        f.write_all(bytes).map_err(|e| io(&tmp, e))?;
        f.sync_all().map_err(|e| io(&tmp, e))?;
    }
    if path.exists() {
        fs::remove_file(path).map_err(|e| io(path, e))?;
    }
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        io(path, e)
    })
}

/// A directory is foreign when it exists without a Lucid ownership marker, or when
/// it holds files we did not write. We never overwrite or delete those.
fn is_foreign_dir(dir: &Path) -> bool {
    if !dir.exists() {
        return false;
    }
    let skill_md = dir.join("SKILL.md");
    if skill_md.is_file() {
        return match fs::read_to_string(&skill_md) {
            Ok(text) => render::find_ownership_marker(&text).is_none(),
            Err(_) => true,
        };
    }
    fs::read_dir(dir)
        .map(|mut it| it.next().is_some())
        .unwrap_or(true)
}

/// Select which framework folders to install, honouring `--frameworks`, `--all`,
/// and the draft exclusion.
fn select_dirs(root: &Path, opts: &InstallOptions) -> Result<Vec<PathBuf>> {
    let all_dirs = framework_dirs(root)?;
    if opts.router_only {
        return Ok(Vec::new());
    }
    let known_ids: Vec<String> = all_dirs
        .iter()
        .filter_map(|d| d.file_name().and_then(|n| n.to_str()).map(str::to_string))
        .collect();

    let mut selected: Vec<PathBuf> = Vec::new();
    for dir in &all_dirs {
        let name = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let wanted = opts.all || opts.frameworks.contains(&name);
        if !wanted {
            continue;
        }
        let manifest = fs::read_to_string(dir.join("FRAMEWORK.textproto"))
            .map_err(|e| Error::Io(format!("{}: {e}", dir.display())))?;
        let is_draft = manifest.contains("FRAMEWORK_STATUS_DRAFT");
        if is_draft && !opts.include_draft {
            continue;
        }
        selected.push(dir.clone());
    }

    // An explicit --frameworks name that did not install is an error, not a silent
    // no-op, or a typo in an install script installs nothing and reports success.
    let selected_names: Vec<&str> = selected
        .iter()
        .filter_map(|d| d.file_name().and_then(|n| n.to_str()))
        .collect();
    for id in &opts.frameworks {
        if selected_names.contains(&id.as_str()) {
            continue;
        }
        if known_ids.iter().any(|n| n == id) {
            return Err(Error::Model(format!(
                "framework '{id}' exists but is draft; pass --include-draft to install it"
            )));
        }
        return Err(Error::Model(format!(
            "no framework folder '{id}' under {}",
            root.display()
        )));
    }

    selected.sort();
    Ok(selected)
}

/// Compile-gate every selected framework, then write each into every root.
pub fn install(
    source_root: &Path,
    skills_roots: &[PathBuf],
    opts: &InstallOptions,
) -> Result<DeliveryReport> {
    let selected = select_dirs(source_root, opts)?;

    // Compile and gate everything before writing any root, so a failure half-way
    // cannot leave one root updated and another stale.
    let mut packs: Vec<(Framework, Vec<u8>)> = Vec::new();
    for dir in &selected {
        let (id, bytes) = compile_framework_dir(dir, &opts.source_commit)?;
        let decoded = super::decode_pack(&bytes)?;
        if decoded.id != id {
            return Err(Error::Model(format!(
                "{id}: compiled pack id '{}' does not match source folder",
                decoded.id
            )));
        }
        packs.push((decoded, bytes));
    }

    let mut report = DeliveryReport {
        dry_run: opts.dry_run,
        ..DeliveryReport::default()
    };
    if opts.dry_run {
        report.framework_ids = packs.iter().map(|(f, _)| f.id.clone()).collect();
        report.router_written = opts.router || opts.router_only;
        report.updater_written = !opts.no_updater;
        return Ok(report);
    }

    for root in skills_roots {
        // Refuse to write over a foreign skill before touching anything.
        for (fw, _) in &packs {
            let target = root.join(&fw.id);
            if is_foreign_dir(&target) {
                report.skipped_foreign.push(target.clone());
                return Err(Error::Model(format!(
                    "refusing to overwrite foreign skill '{}' (no Lucid ownership marker)",
                    target.display()
                )));
            }
        }

        for (fw, bytes) in &packs {
            let dir = root.join(&fw.id);
            let pack_path = dir.join("framework.pb");
            let skill_md = render::render_framework_skill_md(fw, &pack_path.display().to_string());
            write_atomic(&pack_path, bytes)?;
            write_atomic(&dir.join("SKILL.md"), skill_md.as_bytes())?;
            report.framework_ids.push(fw.id.clone());
        }

        if opts.router || opts.router_only {
            let installed: Vec<String> = sorted_dirs(root)
                .unwrap_or_default()
                .iter()
                .filter_map(|d| {
                    let name = d.file_name()?.to_str()?.to_string();
                    if d.join("framework.pb").is_file() {
                        Some(name)
                    } else {
                        None
                    }
                })
                .collect();
            let router = render::render_router_skill_md(&installed, &root.display().to_string());
            let path = root.join(render::ROUTER_SKILL_NAME).join("SKILL.md");
            write_atomic(&path, router.as_bytes())?;
            report.router_written = true;
        }

        if !opts.no_updater {
            let updater = render::render_updater_skill_md();
            let path = root.join(render::UPDATER_SKILL_NAME).join("SKILL.md");
            write_atomic(&path, updater.as_bytes())?;
            report.updater_written = true;
        }
    }

    report.framework_ids.sort();
    report.framework_ids.dedup();
    Ok(report)
}

/// List installed frameworks under a skills root, by presence of `framework.pb`.
pub fn list_installed(skills_root: &Path) -> Result<Vec<Framework>> {
    let mut out = Vec::new();
    for dir in sorted_dirs(skills_root)? {
        let pack = dir.join("framework.pb");
        if !pack.is_file() {
            continue;
        }
        let bytes = fs::read(&pack).map_err(|e| io(&pack, e))?;
        out.push(super::decode_pack(&bytes)?);
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

/// Status counts for an install report line.
pub fn status_counts(frameworks: &[Framework]) -> (usize, usize) {
    let active = frameworks
        .iter()
        .filter(|f| f.status == FrameworkStatus::Active)
        .count();
    (active, frameworks.len() - active)
}
