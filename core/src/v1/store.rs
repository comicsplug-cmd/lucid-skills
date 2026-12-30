//! Canonical v1 folder loader for the authoring repository.
//!
//! Disk manifests never embed child collections or the knowledge store; this
//! loader populates those fields from folders in deterministic sorted order.
//!
//! Layout:
//! ```text
//! Frameworks/<framework-id>/
//! ├── FRAMEWORK.textproto          # identity + core{...} + signals
//! ├── Knowledge/<source-id>.textproto
//! └── <instantiation-id>/
//!     ├── INSTANTIATION.textproto  # scope marker
//!     └── Guides/<guide-id>.textproto  # convention
//! ```

use super::generated::{ContingentInstantiation, Framework, Guide, Knowledge};
use crate::error::{Error, Result};
use std::fs;
use std::path::{Path, PathBuf};

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

fn folder_name(dir: &Path) -> String {
    dir.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string()
}

fn file_stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string()
}

pub fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|e| io(path, e))
}

pub fn sorted_dirs(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
        let path = entry.map_err(|e| io(dir, e))?.path();
        if path.is_dir() {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

pub fn sorted_files(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
        let path = entry.map_err(|e| io(dir, e))?.path();
        if path.is_file() {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

/// Every directory directly under `root` holding a `FRAMEWORK.textproto`.
pub fn framework_dirs(root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for dir in sorted_dirs(root)? {
        if dir.join("FRAMEWORK.textproto").is_file() {
            out.push(dir);
        }
    }
    Ok(out)
}

/// Banned extensions anywhere under a framework folder. Only `.textproto`
/// manifests and `.pb` packs may ship; prose/foreign formats are banned.
pub const BANNED_EXTENSIONS: [&str; 9] =
    ["json", "jsonl", "py", "c", "h", "cpp", "md", "txt", "yaml"];

pub fn find_banned_files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    walk_banned(root, &mut out)?;
    out.sort();
    Ok(out)
}

fn walk_banned(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir).map_err(|e| io(dir, e))? {
        let path = entry.map_err(|e| io(dir, e))?.path();
        if path.is_dir() {
            walk_banned(&path, out)?;
            continue;
        }
        let banned = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| BANNED_EXTENSIONS.contains(&e))
            .unwrap_or(false);
        if banned {
            out.push(path);
        }
    }
    Ok(())
}

/// Load one framework from its folder.
pub fn load_framework(dir: &Path) -> Result<Framework> {
    let manifest_path = dir.join("FRAMEWORK.textproto");
    if !manifest_path.is_file() {
        return Err(Error::Io(format!(
            "{}: missing FRAMEWORK.textproto",
            dir.display()
        )));
    }
    let text = read_text(&manifest_path)?;
    let mut framework = Framework::from_textproto(&text)?;

    let declared = folder_name(dir);
    if framework.id != declared {
        return Err(Error::Model(format!(
            "{}: manifest id '{}' does not equal folder name '{declared}'",
            manifest_path.display(),
            framework.id
        )));
    }

    framework.knowledge = load_knowledge(&dir.join("Knowledge"))?;

    let mut instantiations = Vec::new();
    for inst_dir in sorted_dirs(dir)? {
        let name = folder_name(&inst_dir);
        if name == "Knowledge" || name == "Evals" || name == "Assets" {
            continue;
        }
        let inst_manifest = inst_dir.join("INSTANTIATION.textproto");
        if !inst_manifest.is_file() {
            continue;
        }
        let inst_text = read_text(&inst_manifest)?;
        let mut inst = ContingentInstantiation::from_textproto(&inst_text)?;
        if inst.id != name {
            return Err(Error::Model(format!(
                "{}: instantiation id '{}' does not equal folder name '{name}'",
                inst_manifest.display(),
                inst.id
            )));
        }
        inst.guides = load_guides(&inst_dir.join("Guides"))?;
        instantiations.push(inst);
    }
    framework.instantiations = instantiations;
    Ok(framework)
}

pub fn load_knowledge(dir: &Path) -> Result<Vec<Knowledge>> {
    let mut out = Vec::new();
    for path in sorted_files(dir)? {
        if path.extension().and_then(|e| e.to_str()) != Some("textproto") {
            continue;
        }
        let text = read_text(&path)?;
        let record = Knowledge::from_textproto(&text)?;
        let stem = file_stem(&path);
        if record.id != stem {
            return Err(Error::Model(format!(
                "{}: knowledge id '{}' does not equal file stem '{stem}'",
                path.display(),
                record.id
            )));
        }
        out.push(record);
    }
    Ok(out)
}

fn load_guides(dir: &Path) -> Result<Vec<Guide>> {
    let mut out = Vec::new();
    for path in sorted_files(dir)? {
        if path.extension().and_then(|e| e.to_str()) != Some("textproto") {
            continue;
        }
        let text = read_text(&path)?;
        let guide = Guide::from_textproto(&text)?;
        let stem = file_stem(&path);
        if guide.id != stem {
            return Err(Error::Model(format!(
                "{}: guide id '{}' does not equal file stem '{stem}'",
                path.display(),
                guide.id
            )));
        }
        out.push(guide);
    }
    Ok(out)
}

/// Kebab-case identifier: ASCII lowercase letters or digits separated by single
/// hyphens. No underscores, no leading, trailing, or doubled hyphens.
pub fn valid_ident(id: &str) -> bool {
    if id.is_empty() {
        return false;
    }
    let bytes = id.as_bytes();
    if bytes[0] == b'-' || bytes[bytes.len() - 1] == b'-' {
        return false;
    }
    let mut prev_hyphen = false;
    for b in bytes {
        if *b == b'-' {
            if prev_hyphen {
                return false;
            }
            prev_hyphen = true;
            continue;
        }
        prev_hyphen = false;
        if !b.is_ascii_lowercase() && !b.is_ascii_digit() {
            return false;
        }
    }
    true
}

pub fn load_all(root: &Path) -> Result<Vec<Framework>> {
    let mut out = Vec::new();
    for dir in framework_dirs(root)? {
        out.push(load_framework(&dir)?);
    }
    Ok(out)
}

pub fn load_framework_by_id(root: &Path, id: &str) -> Result<Framework> {
    let dir = root.join(id);
    if !dir.is_dir() {
        return Err(Error::Model(format!(
            "no framework folder '{}'",
            dir.display()
        )));
    }
    load_framework(&dir)
}
