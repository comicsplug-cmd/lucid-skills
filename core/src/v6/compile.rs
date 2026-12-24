//! Deterministic per-domain `skill.pb` compiler (SYSTEM.md sections 2.6 and 7).
//!
//! Each pack is a `SkillPack` envelope containing the compiled `Domain` with
//! inlined source stores, `magic`, `SCHEMA_HASH`, and `content_sha256` integrity.
//! Compile gates are status-aware: `draft` requires L1+L2, `active` requires L1-L4.

use super::gate::{
    check_corpus_tiers, check_domain_tiers, check_l2_model, required_tiers, GateIssue, GateTier,
};
use super::gates_l3l4::{check_l3_cross_domain, check_l3_model};
use super::store::{find_banned_files, load_all, load_domain};
use super::{encode_pack, Domain, DomainStatus};
use crate::error::{Error, Result};
use std::fs;
use std::path::{Path, PathBuf};

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

fn format_issues(issues: &[GateIssue]) -> String {
    issues
        .iter()
        .map(|i| format!("{} {}: {}", i.tier.as_str(), i.path, i.message))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Compile an in-memory v6 domain. Runs L2 integrity and (for `active`) L3 model
/// substance checks. On-disk compile (`compile_domain_dir`) also runs L1 and L4.
pub fn compile_domain(domain: &Domain, source_commit: &str) -> Result<Vec<u8>> {
    let mut issues = check_l2_model(domain, None);
    if domain.status == DomainStatus::Active {
        issues.extend(check_l3_model(domain, None, false));
        issues.extend(check_l3_cross_domain(std::slice::from_ref(domain), false));
    }
    if !issues.is_empty() {
        return Err(Error::Model(format_issues(&issues)));
    }
    Ok(encode_pack(domain, source_commit))
}

/// Load one domain from its v6 folder, run its status-required gates (draft: L1+L2,
/// active: L1-L4), and encode its `skill.pb` bytes.
pub fn compile_domain_dir(dir: &Path, source_commit: &str) -> Result<(String, Vec<u8>)> {
    let domain = load_domain(dir)?;
    let tiers = required_tiers(domain.status);
    let issues = check_domain_tiers(dir, &tiers, true);
    if !issues.is_empty() {
        return Err(Error::Model(format_issues(&issues)));
    }
    if domain.status == DomainStatus::Active {
        let cross = check_l3_cross_domain(std::slice::from_ref(&domain), false);
        if !cross.is_empty() {
            return Err(Error::Model(format_issues(&cross)));
        }
    }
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

/// Gate the corpus first (L1+L2 on every domain, L3+L4 on `active` domains;
/// fail closed and write nothing if anything fails), then write
/// `<out>/<domain-id>.skill.pb` for every domain in deterministic order.
/// Returns all written packs, including draft packs (explicit opt-in install
/// filters draft status separately).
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
    let (_, issues) = check_corpus_tiers(
        domains_root,
        &[GateTier::L1, GateTier::L2, GateTier::L3, GateTier::L4],
        true,
    );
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
