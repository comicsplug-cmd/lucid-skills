//! v6 model, deterministic wire/textproto codecs, and `SkillPack` envelope.
//! All types in `generated` are produced from `Schema/lucid.proto` by
//! `tools/codegen` and verified byte-for-byte by the codegen sync test.

pub mod checks;
pub mod compile;
pub mod delivery;
pub mod gate;
pub mod gates_l3l4;
pub mod generated;
pub mod migrate;
pub mod render;
pub mod runtime;
pub mod search;
pub mod store;

pub use generated::{
    Artifact, ArtifactKind, Check, Component, Domain, DomainStatus, EvidenceRef, ExceptionBranch,
    Exclusion, Fallback, Guide, Medium, Principle, RoutingCase, RoutingSuite, SkillPack, Source,
    SourceKind, Step, TaskEvalCase, TaskEvalReport, TaskEvalRubric, TaskEvalScore, SCHEMA_HASH,
    SCHEMA_PACKAGE,
};

use crate::error::{Error, Result};
use crate::sha256::sha256_hex;

pub const SKILLPACK_MAGIC: &str = "lucid.skillpack.v6";
pub const SCHEMA_VERSION: &str = "6";
pub const DEFAULT_PRECEDENCE: &str =
    "hard safety/security invariants > user's explicit task specification > user's standing project rules (AGENTS.md, CLAUDE.md, memory) > domain principle laws > stylistic defaults";

/// Catalog tags used only for browsing and bundle installs, never runtime deps.
pub const KNOWN_THEMES: [&str; 9] = [
    "software",
    "design",
    "art",
    "writing",
    "marketing",
    "data",
    "science",
    "people",
    "business",
];

pub fn is_known_theme(tag: &str) -> bool {
    KNOWN_THEMES.contains(&tag)
}

impl SourceKind {
    /// External/normative/case sources, excluding internal synthesis and unset.
    pub fn is_external(self) -> bool {
        matches!(
            self,
            Self::Standard
                | Self::Specification
                | Self::Paper
                | Self::PractitionerNote
                | Self::Dataset
        )
    }

    pub fn is_normative(self) -> bool {
        matches!(
            self,
            Self::Standard | Self::Specification | Self::Paper | Self::Dataset
        )
    }
}

impl Domain {
    pub fn component(&self, id: &str) -> Option<&Component> {
        self.components.iter().find(|c| c.id == id)
    }

    pub fn find_guide(&self, guide_id: &str) -> Option<&Guide> {
        self.components
            .iter()
            .flat_map(|c| &c.principles)
            .flat_map(|p| &p.guides)
            .find(|g| g.id == guide_id)
    }

    pub fn find_principle_of_guide(&self, guide_id: &str) -> Option<&Principle> {
        self.components
            .iter()
            .flat_map(|c| &c.principles)
            .find(|p| p.guides.iter().any(|g| g.id == guide_id))
    }

    pub fn source(&self, source_id: &str) -> Option<&Source> {
        self.standards
            .iter()
            .chain(self.practitioner_notes.iter())
            .find(|s| s.id == source_id)
    }
}

/// Encode a domain into a self-contained, integrity-checked `SkillPack` binary.
pub fn encode_pack(domain: &Domain, source_commit: &str) -> Vec<u8> {
    let canonical_domain = domain.encode_to_vec();
    let content_sha256 = sha256_hex(&canonical_domain);
    let pack = SkillPack {
        magic: SKILLPACK_MAGIC.to_string(),
        schema_hash: SCHEMA_HASH.to_string(),
        source_commit: source_commit.to_string(),
        content_sha256,
        domain: Some(domain.clone()),
    };
    pack.encode_to_vec()
}

/// Decode and fully verify a `SkillPack` binary: magic, schema hash, and
/// SHA-256 of the canonical `Domain` payload. Fails closed on any mismatch.
pub fn decode_pack_envelope(bytes: &[u8]) -> Result<SkillPack> {
    let pack = SkillPack::decode(bytes)?;
    if pack.magic != SKILLPACK_MAGIC {
        return Err(Error::Wire(format!(
            "skill pack magic mismatch: expected '{SKILLPACK_MAGIC}', got '{}'",
            pack.magic
        )));
    }
    if pack.schema_hash != SCHEMA_HASH {
        return Err(Error::Model(format!(
            "skill pack schema_hash mismatch: binary expects {SCHEMA_HASH}, pack has {}",
            pack.schema_hash
        )));
    }
    let domain = pack
        .domain
        .as_ref()
        .ok_or_else(|| Error::Model("skill pack is missing domain payload".into()))?;
    let actual_hash = sha256_hex(&domain.encode_to_vec());
    if actual_hash != pack.content_sha256 {
        return Err(Error::Model(format!(
            "skill pack content_sha256 mismatch: expected {}, computed {actual_hash}",
            pack.content_sha256
        )));
    }
    Ok(pack)
}

pub fn decode_pack(bytes: &[u8]) -> Result<Domain> {
    let pack = decode_pack_envelope(bytes)?;
    pack.domain
        .ok_or_else(|| Error::Model("skill pack is missing domain payload".into()))
}
