//! v7 substrate-framework model, deterministic wire/textproto codecs, and
//! `FrameworkPack` envelope. All types in `generated` are produced from
//! `Schema/lucid-v7.proto` by `tools/framework-codegen` and verified
//! byte-for-byte by the codegen sync test.
//!
//! A Framework governs one substrate or one aspect of one substrate. Guides are
//! obligations bound to substrate presence, so the binder engages on what an
//! artifact contains rather than on how a task is framed.

pub mod binder;
pub mod compile;
pub mod gates;
pub mod generated;
pub mod install;
pub mod render;
pub mod runtime;
pub mod store;

pub use generated::{
    Adjacency, BindLevel, BindMatch, BindReport, Component, DetectionKind, Fallback, Field,
    Framework, FrameworkPack, FrameworkStatus, Guide, IndexEntry, Knowledge, KnowledgeCite,
    KnowledgeKind, Obligation, OutOfScope, SubstrateIndex, SubstrateTrigger, Verify, VerifyForm,
    SCHEMA_HASH, SCHEMA_PACKAGE,
};

use crate::error::{Error, Result};
use crate::sha256::sha256_hex;

pub const FRAMEWORKPACK_MAGIC: &str = "lucid.frameworkpack.v7";
pub const SCHEMA_VERSION: &str = "7";
/// Default precedence chain. A framework never overrides a hard constraint.
pub const DEFAULT_PRECEDENCE: &str = "hard safety/security invariants > user's explicit task specification > user's standing project rules > framework obligation laws > stylistic defaults";

/// Fields are build-time classifiers. They never create runtime dependencies
/// and never affect binding or routing weight.
pub const KNOWN_FIELDS: [Field; 8] = [
    Field::Perception,
    Field::Time,
    Field::Space,
    Field::Quantity,
    Field::Symbol,
    Field::Life,
    Field::Value,
    Field::Matter,
];

impl Framework {
    pub fn component(&self, id: &str) -> Option<&Component> {
        self.components.iter().find(|c| c.id == id)
    }

    pub fn find_guide(&self, guide_id: &str) -> Option<&Guide> {
        self.components
            .iter()
            .flat_map(|c| &c.guides)
            .find(|g| g.id == guide_id)
    }

    pub fn find_knowledge(&self, source_id: &str) -> Option<&Knowledge> {
        self.knowledge.iter().find(|k| k.id == source_id)
    }

    /// Every substrate trigger declared across framework, components, and guides.
    /// Each entry is `(component_id, guide_id, trigger)`; ids are empty when the
    /// trigger lives at the framework or component level. The binder index is
    /// built from this list.
    pub fn all_triggers(&self) -> Vec<(String, String, &SubstrateTrigger)> {
        let mut out: Vec<(String, String, &SubstrateTrigger)> = Vec::new();
        for t in &self.triggers {
            out.push((String::new(), String::new(), t));
        }
        for c in &self.components {
            for t in &c.triggers {
                out.push((c.id.clone(), String::new(), t));
            }
            for g in &c.guides {
                for t in &g.triggers {
                    out.push((c.id.clone(), g.id.clone(), t));
                }
            }
        }
        out
    }
}

impl Field {
    /// Whether the field is one of the known classifiers. `Unspecified` is not
    /// known; a framework must declare which field it is classified under.
    pub fn is_known(self) -> bool {
        KNOWN_FIELDS.contains(&self)
    }
}

/// Encode a framework into a self-contained, integrity-checked `FrameworkPack`.
pub fn encode_pack(framework: &Framework, source_commit: &str) -> Vec<u8> {
    let canonical = framework.encode_to_vec();
    let content_sha256 = sha256_hex(&canonical);
    let pack = FrameworkPack {
        magic: FRAMEWORKPACK_MAGIC.to_string(),
        schema_hash: SCHEMA_HASH.to_string(),
        source_commit: source_commit.to_string(),
        content_sha256,
        framework: Some(framework.clone()),
    };
    pack.encode_to_vec()
}

/// Decode and fully verify a `FrameworkPack`: magic, schema hash, and the
/// SHA-256 of the canonical framework payload. Fails closed on any mismatch.
pub fn decode_pack_envelope(bytes: &[u8]) -> Result<FrameworkPack> {
    let pack = FrameworkPack::decode(bytes)?;
    if pack.magic != FRAMEWORKPACK_MAGIC {
        return Err(Error::Wire(format!(
            "framework pack magic mismatch: expected '{FRAMEWORKPACK_MAGIC}', got '{}'",
            pack.magic
        )));
    }
    if pack.schema_hash != SCHEMA_HASH {
        return Err(Error::Model(format!(
            "framework pack schema_hash mismatch: binary expects {SCHEMA_HASH}, pack has {}",
            pack.schema_hash
        )));
    }
    let framework = pack
        .framework
        .as_ref()
        .ok_or_else(|| Error::Model("framework pack is missing framework payload".into()))?;
    let actual = sha256_hex(&framework.encode_to_vec());
    if actual != pack.content_sha256 {
        return Err(Error::Model(format!(
            "framework pack content_sha256 mismatch: expected {}, computed {actual}",
            pack.content_sha256
        )));
    }
    Ok(pack)
}

pub fn decode_pack(bytes: &[u8]) -> Result<Framework> {
    let pack = decode_pack_envelope(bytes)?;
    pack.framework
        .ok_or_else(|| Error::Model("framework pack is missing framework payload".into()))
}
