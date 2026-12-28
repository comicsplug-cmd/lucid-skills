//! Deterministic per-framework `framework.pb` compiler.
//!
//! Each pack is a `FrameworkPack` envelope containing the compiled framework
//! with inlined knowledge, plus `magic`, `SCHEMA_HASH`, and `content_sha256`.
//! Compile gates are status-aware: `draft` requires L1+L2, `active` requires
//! L1-L4. Compilation is deterministic: the same source tree always produces
//! byte-identical packs.

use super::binder;
use super::gates::{format_issues, required_tiers, GateTier};
use super::generated::{Framework, FrameworkStatus, SubstrateIndex};
use super::store::{find_banned_files, load_all, load_framework};
use super::{decode_pack, encode_pack, FrameworkPack, SCHEMA_HASH};
use crate::error::{Error, Result};
use crate::sha256::sha256_hex;
use std::fs;
use std::path::{Path, PathBuf};

fn io(path: &Path, err: std::io::Error) -> Error {
    Error::Io(format!("{}: {err}", path.display()))
}

/// Compile an in-memory framework. Runs L2 integrity and, for `active`, the L3
/// substance and L4 bind-reachability checks.
pub fn compile_framework(framework: &Framework, source_commit: &str) -> Result<Vec<u8>> {
    let path = PathBuf::from(format!("Frameworks/{}", framework.id));
    let mut issues = super::store::check_l2(framework, &path);
    if framework.status == FrameworkStatus::Active {
        issues.extend(super::gates::check_l3(
            framework,
            &format!("Frameworks/{}", framework.id),
        ));
        let index = binder::build_index(framework);
        issues.extend(super::gates::check_l4(
            framework,
            &format!("Frameworks/{}", framework.id),
            &index,
        ));
    }
    if !issues.is_empty() {
        return Err(Error::Model(format_issues(&issues)));
    }
    Ok(encode_pack(framework, source_commit))
}

/// Compile one framework folder on disk. Also runs L1 and the banned-file scan.
pub fn compile_framework_dir(dir: &Path, source_commit: &str) -> Result<(String, Vec<u8>)> {
    let issues = super::store::check_framework_dir(dir);
    if !issues.is_empty() {
        return Err(Error::Model(format_issues(&issues)));
    }
    let framework = load_framework(dir)?;
    let id = framework.id.clone();
    let bytes = compile_framework(&framework, source_commit)?;
    // Roundtrip guard: the pack must decode to the same framework bytes.
    let decoded = decode_pack(&bytes)?;
    if decoded.encode_to_vec() != framework.encode_to_vec() {
        return Err(Error::Model(format!(
            "{id}: compiled pack does not roundtrip losslessly"
        )));
    }
    Ok((id, bytes))
}

/// Compile every framework under `root` into `out`, writing `<id>.framework.pb`.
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
    Ok(written)
}

/// Build the corpus substrate index: one flat, deterministically ordered row set
/// across every framework. This is the stage-1 artifact the binder scans.
pub fn build_corpus_index(root: &Path, include_draft: bool) -> Result<SubstrateIndex> {
    let mut indexes = Vec::new();
    for fw in load_all(root)? {
        if fw.status == FrameworkStatus::Draft && !include_draft {
            continue;
        }
        indexes.push(binder::build_index(&fw));
    }
    let mut merged = binder::merge_index(&indexes);
    let mut payload = Vec::new();
    for e in &merged.entries {
        payload.extend_from_slice(&e.encode_to_vec());
    }
    merged.content_sha256 = sha256_hex(&payload);
    Ok(merged)
}

/// Gate every framework under `root` at the tiers each status requires.
pub fn gate_dir(
    root: &Path,
    tiers: &[GateTier],
    include_draft: bool,
) -> Result<Vec<super::gates::GateIssue>> {
    let banned = find_banned_files(root).unwrap_or_default();
    let mut issues: Vec<super::gates::GateIssue> = banned
        .iter()
        .map(|p| {
            super::gates::GateIssue::new(
                GateTier::L1,
                p.display().to_string(),
                "banned file type in framework tree",
            )
        })
        .collect();

    let corpus = load_all(root)?;
    let active_count = corpus
        .iter()
        .filter(|f| f.status == FrameworkStatus::Active)
        .count();
    let _ = active_count;

    for fw in &corpus {
        let required = required_tiers(fw.status);
        let evaluate = if tiers.is_empty() {
            // Default: L1+L2 always, L3+L4 on active frameworks.
            true
        } else {
            tiers.iter().any(|t| required.contains(t))
                || (include_draft
                    && tiers
                        .iter()
                        .any(|t| *t == GateTier::L3 || *t == GateTier::L4))
        };
        if !evaluate {
            continue;
        }
        issues.extend(super::gates::check_framework(
            fw,
            &format!("Frameworks/{}", fw.id),
            include_draft,
        ));
    }

    if tiers.is_empty() || tiers.contains(&GateTier::L3) {
        issues.extend(super::gates::check_l3_cross(&corpus));
    }

    issues.sort_by(|a, b| (a.tier, &a.path, &a.message).cmp(&(b.tier, &b.path, &b.message)));
    Ok(issues)
}

/// Corpus summary for gate output: counts by status and field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusSummary {
    pub total: usize,
    pub active: usize,
    pub draft: usize,
    pub index_entries: usize,
}

pub fn summarize(root: &Path, include_draft: bool) -> Result<CorpusSummary> {
    let corpus = load_all(root)?;
    let active = corpus
        .iter()
        .filter(|f| f.status == FrameworkStatus::Active)
        .count();
    let index = build_corpus_index(root, include_draft)?;
    Ok(CorpusSummary {
        total: corpus.len(),
        active,
        draft: corpus.len() - active,
        index_entries: index.entry_count as usize,
    })
}

/// The schema hash the running binary was built against. Exposed so the CLI can
/// report a mismatch before attempting a load.
pub fn binary_schema_hash() -> &'static str {
    SCHEMA_HASH
}

/// Verify a compiled pack against the running binary's schema hash without
/// decoding the payload. Fails closed on mismatch.
pub fn check_pack_compatible(bytes: &[u8]) -> Result<()> {
    let pack = FrameworkPack::decode(bytes)?;
    if pack.schema_hash != SCHEMA_HASH {
        return Err(Error::Model(format!(
            "pack schema_hash {} does not match binary {SCHEMA_HASH}",
            pack.schema_hash
        )));
    }
    Ok(())
}
