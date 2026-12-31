//! Lucid Skills v1: invariant-structure framework model, deterministic
//! proto3 wire/textproto codecs, compact router index, and pack envelope.
//!
//! All types in `generated` are produced from `schema/lucid.proto` by
//! `tools/framework-codegen` and verified byte-for-byte by the codegen sync test.
//!
//! Absolute rules:
//!   - Pure safe Rust (`#![forbid(unsafe_code)]`, zero external crates).
//!   - Machine-readable only: every command result is a proto3 text protobuf
//!     record; every installed artifact is a `.pb` or `.textproto` file.

pub mod compile;
pub mod gates;
#[rustfmt::skip]
pub mod generated;
pub mod install;
pub mod router;
pub mod runtime;
pub mod store;

pub use generated::{
    Category, CheckReport, ContingentInstantiation, Core, DeliveryReport, DetectionKind, Fallback,
    Framework, FrameworkPack, FrameworkStatus, GateIssue, GateReport, Guide, IdListReport,
    Knowledge, KnowledgeCite, KnowledgeKind, LoadPayload, QualificationTest, RouteIndex,
    RouteIndexEntry, RouteMatch, RouteReport, RouteSignal, SkillDelivery, Verdict, Verify,
    VerifyForm, VetoCheck, SCHEMA_HASH, SCHEMA_PACKAGE,
};

use crate::error::{Error, Result};
use crate::sha256::sha256_hex;

pub const FRAMEWORKPACK_MAGIC: &str = "lucid.frameworkpack.v1";
pub const ROUTEINDEX_MAGIC: &str = "lucid.routeindex.v1";
pub const ROUTEREPORT_MAGIC: &str = "lucid.routereport.v1";
pub const LOADPAYLOAD_MAGIC: &str = "lucid.loadpayload.v1";
pub const CHECKREPORT_MAGIC: &str = "lucid.checkreport.v1";
pub const GATEREPORT_MAGIC: &str = "lucid.gatereport.v1";
pub const DELIVERYREPORT_MAGIC: &str = "lucid.deliveryreport.v1";
pub const SKILLDELIVERY_MAGIC: &str = "lucid.skilldelivery.v1";
pub const IDLISTREPORT_MAGIC: &str = "lucid.idlistreport.v1";
pub const SCHEMA_VERSION: &str = "1";
/// Maximum number of frameworks engaged per route.
pub const ROUTE_BUDGET: u32 = 3;
/// Default precedence chain. A framework never overrides a hard constraint.
pub const DEFAULT_PRECEDENCE: &str =
    "hard safety/security invariants > user's explicit task specification > user's standing project rules > core invariants > conventions > stylistic defaults";

/// Tier category classifiers. Classification only: no runtime routing weight.
pub const KNOWN_CATEGORIES: [Category; 6] = [
    Category::Tier1PerceptualAnchors,
    Category::Tier2LanguageSymbolic,
    Category::Tier3Structural,
    Category::Tier4ReasoningUncertainty,
    Category::Tier5ChangeAction,
    Category::Tier6Domain,
];

impl Category {
    pub fn is_known(self) -> bool {
        KNOWN_CATEGORIES.contains(&self)
    }
}

impl Verdict {
    /// Whether the verdict denotes a discovered invariant core eligible to be
    /// an active framework. Conventions and contingent regularities are not.
    pub fn is_discovered_core(self) -> bool {
        matches!(
            self,
            Verdict::InvariantFramework
                | Verdict::ConditionalInvariantFramework
                | Verdict::NecessaryStructure
        )
    }
}

impl Framework {
    pub fn instantiation(&self, id: &str) -> Option<&ContingentInstantiation> {
        self.instantiations.iter().find(|c| c.id == id)
    }

    pub fn find_guide(&self, guide_id: &str) -> Option<&Guide> {
        self.instantiations
            .iter()
            .flat_map(|c| &c.guides)
            .find(|g| g.id == guide_id)
    }

    pub fn find_knowledge(&self, source_id: &str) -> Option<&Knowledge> {
        self.knowledge.iter().find(|k| k.id == source_id)
    }

    /// Every routing signal declared across framework, instantiations, guides.
    /// Each entry is `(instantiation_id, guide_id, signal)`; ids are empty when
    /// the signal lives at the framework or instantiation level.
    pub fn all_signals(&self) -> Vec<(String, String, &RouteSignal)> {
        let mut out: Vec<(String, String, &RouteSignal)> = Vec::new();
        for s in &self.signals {
            out.push((String::new(), String::new(), s));
        }
        for c in &self.instantiations {
            for s in &c.signals {
                out.push((c.id.clone(), String::new(), s));
            }
            for g in &c.guides {
                for s in &g.signals {
                    out.push((c.id.clone(), g.id.clone(), s));
                }
            }
        }
        out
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

/// Decode and fully verify a `FrameworkPack`: magic, schema hash, and SHA-256.
/// Fails closed on any mismatch.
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
