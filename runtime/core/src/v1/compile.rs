//! Deterministic per-framework `framework.pb` compiler and router index builder.
//!
//! Each pack is a `FrameworkPack` envelope containing the compiled framework
//! plus `magic`, `SCHEMA_HASH`, and `content_sha256`. Compile gates are
//! status-aware: `draft` requires L1+L2, `active` requires L1-L4. Compilation
//! is deterministic: the same source tree yields byte-identical packs.

use super::gates::{self, GateTier};
use super::generated::{Framework, FrameworkStatus, RouteIndex};
use super::router;
use super::store::{find_banned_files, load_all, load_framework};
use super::{decode_pack, encode_pack};
use crate::error::{Error, Result};
use std::fs;
use std::path::{Path, PathBuf};

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

/// Compile an in-memory framework against the given frameworks root directory, running the tiered gates.
pub fn compile_framework_with_root(
    framework: &Framework,
    root: &Path,
    source_commit: &str,
) -> Result<Vec<u8>> {
    let path = format!("frameworks/{}", framework.id);
    for tier in gates::all_tiers() {
        if framework.status == FrameworkStatus::Active || tier <= GateTier::L2 {
            let report = gates::run(std::slice::from_ref(framework), root, tier, true);
            if report.result != "PASS" {
                let messages: Vec<String> = report
                    .issues
                    .iter()
                    .map(|i| format!("{} {}: {}", i.tier, i.path, i.message))
                    .collect();
                return Err(Error::Model(format!(
                    "{path}: gate {} failed: {}",
                    tier.as_str(),
                    messages.join("; ")
                )));
            }
        }
    }
    Ok(encode_pack(framework, source_commit))
}

/// Compile an in-memory framework using the default `frameworks` directory, running the tiered gates.
pub fn compile_framework(framework: &Framework, source_commit: &str) -> Result<Vec<u8>> {
    let root = PathBuf::from("frameworks");
    compile_framework_with_root(framework, &root, source_commit)
}

/// Compile one framework folder on disk with L1 and banned-file checks.
pub fn compile_framework_dir(dir: &Path, source_commit: &str) -> Result<(String, Vec<u8>)> {
    let banned = find_banned_files(dir)?;
    if !banned.is_empty() {
        return Err(Error::Model(format!(
            "{}: banned file types: {}",
            dir.display(),
            banned
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )));
    }
    let framework = load_framework(dir)?;
    let id = framework.id.clone();
    let root = dir
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let bytes = compile_framework_with_root(&framework, root, source_commit)?;
    let decoded = decode_pack(&bytes)?;
    if decoded.encode_to_vec() != framework.encode_to_vec() {
        return Err(Error::Model(format!(
            "{id}: compiled pack does not roundtrip"
        )));
    }
    Ok((id, bytes))
}

/// Compile every framework under `root` into `out`: `<id>.framework.pb`.
pub fn compile_dir(root: &Path, out: &Path, source_commit: &str) -> Result<Vec<String>> {
    if !out.is_dir() {
        fs::create_dir_all(out).map_err(|e| io(out, e))?;
    }
    let mut written = Vec::new();
    for dir in super::store::framework_dirs(root)? {
        let (id, bytes) = compile_framework_dir(&dir, source_commit)?;
        let path = out.join(format!("{id}.framework.pb"));
        fs::write(&path, &bytes).map_err(|e| io(&path, e))?;
        written.push(id);
    }
    written.sort();
    Ok(written)
}

/// Build the compact router index from the framework tree.
pub fn build_router_index(root: &Path) -> Result<RouteIndex> {
    let frameworks = load_all(root)?;
    Ok(router::build_index(&frameworks))
}
