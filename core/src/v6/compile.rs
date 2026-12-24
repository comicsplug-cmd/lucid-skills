//! Deterministic per-domain `skill.pb` compiler (SYSTEM.md sections 2.6 and 7).
//!
//! Each pack is a `SkillPack` envelope containing the compiled `Domain` with
//! inlined source stores, `magic`, `SCHEMA_HASH`, and `content_sha256` integrity.

use super::gate::{check_corpus, check_domain_dir, check_l2_model};
use super::store::{find_banned_files, load_all, load_domain};
use super::{encode_pack, Domain};
use crate::error::{Error, Result};
use std::fs;
use std::path::{Path, PathBuf};

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

fn format_issues(issues: &[super::gate::GateIssue]) -> String {
    issues
        .iter()
        .map(|i| format!("{} {}: {}", i.tier.as_str(), i.path, i.message))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Compile an in-memory v6 domain after L2 model integrity checks.
pub fn compile_domain(domain: &Domain, source_commit: &str) -> Result<Vec<u8>> {
    let issues = check_l2_model(domain, None);
    if !issues.is_empty() {
        return Err(Error::Model(format_issues(&issues)));
    }
    Ok(encode_pack(domain, source_commit))
}

/// Load one domain from its v6 folder, run L1+L2 gates, and encode its pack.
pub fn compile_domain_dir(dir: &Path, source_commit: &str) -> Result<(String, Vec<u8>)> {
    let issues = check_domain_dir(dir, true, true);
    if !issues.is_empty() {
        return Err(Error::Model(format_issues(&issues)));
    }
    let domain = load_domain(dir)?;
    Ok((domain.id.clone(), encode_pack(&domain, source_commit)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledPack {
    pub domain: String,
    pub bytes: Vec<u8>,
    pub path: PathBuf,
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("skill.pb.tmp");
    fs::write(&tmp, bytes).map_err(|e| io(&tmp, e))?;
    if path.exists() {
        fs::remove_file(path).map_err(|e| io(path, e))?;
    }
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        io(path, e)
    })
}

/// Gate the whole corpus first (fail closed: write nothing if any domain fails),
/// then write `<out>/<domain-id>.skill.pb` for every domain in deterministic order.
pub fn compile_all(
    domains_root: &Path,
    out_dir: &Path,
    source_commit: &str,
) -> Result<Vec<CompiledPack>> {
    let banned = find_banned_files(domains_root)?;
    if !banned.is_empty() {
        let list = banned
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(Error::Model(format!("banned files in Domains/: {list}")));
    }
    let (_, issues) = check_corpus(domains_root, true, true);
    if !issues.is_empty() {
        return Err(Error::Model(format_issues(&issues)));
    }
    let domains = load_all(domains_root)?;
    fs::create_dir_all(out_dir).map_err(|e| io(out_dir, e))?;
    let mut out = Vec::new();
    for domain in domains {
        let bytes = encode_pack(&domain, source_commit);
        let path = out_dir.join(format!("{}.skill.pb", domain.id));
        write_atomic(&path, &bytes)?;
        out.push(CompiledPack {
            domain: domain.id,
            bytes,
            path,
        });
    }
    Ok(out)
}
