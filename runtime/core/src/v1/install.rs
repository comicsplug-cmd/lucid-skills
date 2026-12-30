//! v1 delivery: machine-readable artifacts only.
//!
//! Installed layout:
//! ```text
//! <skills-root>/
//! ├── lucid-router/
//! │   ├── ROUTE.textproto   # compact router index (the entire router skill)
//! │   └── router.pb         # binary RouteIndex envelope
//! └── <framework-id>/
//!     ├── framework.pb      # compiled FrameworkPack for this framework only
//!     └── OWNERSHIP.textproto  # Lucid ownership marker
//! ```
//!
//! No prose, no Markdown, no `SKILL.md`. Foreign skill directories are refused.

use super::compile::{build_router_index, compile_framework_dir};
use super::generated::{DeliveryReport, FrameworkStatus, RouteIndex};
use super::router::verify_index;
use super::store::{framework_dirs, sorted_dirs};
use super::DELIVERYREPORT_MAGIC;
use crate::error::{Error, Result};
use std::fs;
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct InstallOptions {
    pub frameworks: Vec<String>,
    pub all: bool,
    pub include_draft: bool,
    pub router: bool,
    pub dry_run: bool,
    pub source_commit: String,
}

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

fn write_atomic(path: &Path, bytes: &[u8], dry_run: bool) -> Result<()> {
    if dry_run {
        return Ok(());
    }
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

/// A directory is foreign when it exists without a Lucid ownership marker.
fn is_foreign_dir(dir: &Path) -> bool {
    if !dir.exists() {
        return false;
    }
    !dir.join("OWNERSHIP.textproto").is_file()
}

const OWNERSHIP: &str = "owner: \"lucid-skills\"\nversion: 1\n";

/// Run one install. Returns a machine-readable `DeliveryReport`.
pub fn install(root: &Path, source: &Path, opts: &InstallOptions) -> Result<DeliveryReport> {
    let mut report = DeliveryReport {
        magic: DELIVERYREPORT_MAGIC.to_string(),
        ..Default::default()
    };

    if opts.router {
        let index: RouteIndex = build_router_index(source)?;
        verify_index(&index)?;
        let router_dir = root.join("lucid-router");
        if is_foreign_dir(&router_dir) {
            report
                .skipped_foreign
                .push(router_dir.display().to_string());
        } else {
            let text = index.to_textproto();
            let text_path = router_dir.join("ROUTE.textproto");
            let bin_path = router_dir.join("router.pb");
            write_atomic(&text_path, text.as_bytes(), opts.dry_run)?;
            write_atomic(&bin_path, &index.encode_to_vec(), opts.dry_run)?;
            write_atomic(
                &router_dir.join("OWNERSHIP.textproto"),
                OWNERSHIP.as_bytes(),
                opts.dry_run,
            )?;
            report.router_written = true;
            report.written_files.push(text_path.display().to_string());
            report.written_files.push(bin_path.display().to_string());
        }
    }

    let mut selected: Vec<String> = if opts.all {
        framework_dirs(source)?
            .iter()
            .map(|d| {
                d.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string()
            })
            .filter(|id| {
                if opts.include_draft {
                    true
                } else {
                    // Active only unless --include-draft.
                    let fw = super::store::load_framework_by_id(source, id);
                    matches!(fw, Ok(f) if f.status == FrameworkStatus::Active)
                }
            })
            .collect()
    } else {
        opts.frameworks.clone()
    };
    selected.sort();
    selected.dedup();

    for id in &selected {
        let dir = source.join(id);
        if !dir.is_dir() {
            return Err(Error::Model(format!(
                "no framework folder '{}'",
                dir.display()
            )));
        }
        let dest = root.join(id);
        if is_foreign_dir(&dest) {
            report.skipped_foreign.push(dest.display().to_string());
            continue;
        }
        let (_, bytes) = compile_framework_dir(&dir, &opts.source_commit)?;
        let pack_path = dest.join("framework.pb");
        write_atomic(&pack_path, &bytes, opts.dry_run)?;
        write_atomic(
            &dest.join("OWNERSHIP.textproto"),
            OWNERSHIP.as_bytes(),
            opts.dry_run,
        )?;
        report.framework_ids.push(id.clone());
        report.written_files.push(pack_path.display().to_string());
    }
    report.framework_count = report.framework_ids.len() as u32;
    Ok(report)
}

/// List installed framework ids under a skills root.
pub fn installed(root: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for dir in sorted_dirs(root)? {
        if dir.join("framework.pb").is_file() && dir.join("OWNERSHIP.textproto").is_file() {
            out.push(
                dir.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string(),
            );
        }
    }
    Ok(out)
}
