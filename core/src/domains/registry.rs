//! Routing metadata + payload compilation from Rust-defined domains.
use crate::pack::{compile_domain, Payloads, RoutingMeta};
use crate::store::DomainStore;

type DomainBuilder = fn() -> DomainStore;

const DOMAINS: &[(&str, DomainBuilder)] = &[
    ("ai-engineering", super::ai_engineering::domain),
    ("architecture", super::architecture::domain),
    ("backend", super::backend::domain),
    ("cli", super::cli::domain),
    ("code-review", super::code_review::domain),
    ("data-engineering", super::data_engineering::domain),
    ("database", super::database::domain),
    ("devops", super::devops::domain),
    ("graphics", super::graphics::domain),
    ("ios", super::ios::domain),
    ("learning", super::learning::domain),
    ("machine-learning", super::machine_learning::domain),
    ("media", super::media::domain),
    ("networking", super::networking::domain),
    ("open-source", super::open_source::domain),
    ("programming", super::programming::domain),
    ("qa-testing", super::qa_testing::domain),
    ("rust", super::rust::domain),
    ("security", super::security::domain),
    ("statistics", super::statistics::domain),
    ("ui", super::ui::domain),
    ("web", super::web::domain),
];

/// Corpus directory names covered by Rust-defined domain modules.
pub fn domain_names() -> Vec<String> {
    DOMAINS
        .iter()
        .map(|(name, _)| (*name).to_string())
        .collect()
}

pub fn register_all(meta: &mut RoutingMeta, payloads: &mut Payloads) {
    for (_, build) in DOMAINS {
        compile_domain(&build(), meta, payloads);
    }
}
