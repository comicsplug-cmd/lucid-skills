//! v1 router, gate, and deterministic codec tests.

use lucid_core::v1::gates::{self, GateTier};
use lucid_core::v1::router;
use lucid_core::v1::store::load_all;
use lucid_core::v1::{decode_pack, encode_pack, ROUTE_BUDGET};
use std::path::PathBuf;

fn frameworks_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .expect("runtime/core is two levels below repo root")
        .join("frameworks")
}

#[test]
fn corpus_loads_36_frameworks_and_passes_all_tiers() {
    let dir = frameworks_dir();
    let frameworks = load_all(&dir).unwrap();
    assert_eq!(frameworks.len(), 36);
    for tier in gates::all_tiers() {
        let report = gates::run(&frameworks, &dir, tier, true);
        assert_eq!(
            report.result,
            "PASS",
            "tier {}: {:?}",
            tier.as_str(),
            report.issues
        );
    }
}

#[test]
fn index_is_index_only_with_budget_3() {
    let frameworks = load_all(&frameworks_dir()).unwrap();
    let index = router::build_index(&frameworks);
    assert_eq!(index.entry_count, 36);
    assert_eq!(index.budget, ROUTE_BUDGET);
    router::verify_index(&index).unwrap();
    // No guide bodies or knowledge in the index.
    let text = index.to_textproto();
    assert!(!text.contains("violation:"));
    assert!(!text.contains("knowledge {"));
}

#[test]
fn routes_substrate_presence_not_task_framing() {
    let frameworks = load_all(&frameworks_dir()).unwrap();
    let index = router::build_index(&frameworks);
    let none = router::route("write a plain sentence about quarterly revenue", &index).unwrap();
    assert_eq!(none.match_count, 0);
    let engaged = router::route("render #3b5f8f text on a #f8fafb page", &index).unwrap();
    assert!(engaged
        .matches
        .iter()
        .any(|m| m.framework_id == "color-theory"));
    assert!(engaged.match_count <= ROUTE_BUDGET);
}

#[test]
fn route_is_deterministic_and_bounded() {
    let frameworks = load_all(&frameworks_dir()).unwrap();
    let index = router::build_index(&frameworks);
    let a = router::route("prime modulo graph queue contrast #3b5f8f #f8fafb", &index).unwrap();
    let b = router::route("prime modulo graph queue contrast #3b5f8f #f8fafb", &index).unwrap();
    assert_eq!(a, b);
    assert!(a.match_count <= 3);
}

#[test]
fn load_is_minimal_core_scope_convention() {
    let frameworks = load_all(&frameworks_dir()).unwrap();
    let ct = frameworks.iter().find(|f| f.id == "color-theory").unwrap();
    let payload = router::load(
        ct,
        Some("human-trichromatic-vision"),
        Some("wcag-text-contrast"),
    );
    assert!(payload.core.is_some());
    assert!(!payload.scope_marker.is_empty());
    assert_eq!(payload.guides.len(), 1);
    assert_eq!(payload.guides[0].id, "wcag-text-contrast");
    let text = payload.to_textproto();
    assert!(!text.contains("knowledge {"));
}

#[test]
fn wcag_verifier_is_binary_and_unrounded() {
    let frameworks = load_all(&frameworks_dir()).unwrap();
    let ct = frameworks.iter().find(|f| f.id == "color-theory").unwrap();
    let good = router::check(ct, "wcag-text-contrast", "#111111 on #ffffff").unwrap();
    assert!(good.pass);
    assert_eq!(good.verdict, "PASS");
    let bad = router::check(ct, "wcag-text-contrast", "#777777 on #ffffff").unwrap();
    assert!(!bad.pass);
    assert_eq!(bad.verdict, "FAIL");
}

#[test]
fn pack_roundtrips_and_fails_closed_on_corruption() {
    let frameworks = load_all(&frameworks_dir()).unwrap();
    let ct = frameworks.iter().find(|f| f.id == "color-theory").unwrap();
    let bytes = encode_pack(ct, "test");
    let decoded = decode_pack(&bytes).unwrap();
    assert_eq!(decoded.id, "color-theory");
    let mut corrupt = bytes.clone();
    let last = corrupt.len() - 1;
    corrupt[last] ^= 0xff;
    assert!(decode_pack(&corrupt).is_err());
}

#[test]
fn every_framework_has_instantiations_guides_and_knowledge() {
    let frameworks = load_all(&frameworks_dir()).unwrap();
    assert_eq!(frameworks.len(), 36);
    for f in &frameworks {
        assert!(!f.instantiations.is_empty(), "{}: no instantiations", f.id);
        assert!(!f.knowledge.is_empty(), "{}: no knowledge", f.id);
        let guides: usize = f.instantiations.iter().map(|c| c.guides.len()).sum();
        assert!(guides > 0, "{}: no guides", f.id);
        for c in &f.instantiations {
            assert!(!c.scope_marker.is_empty(), "{}: empty scope_marker", f.id);
        }
    }
}

#[test]
fn gate_rejects_guide_with_unbound_convention() {
    let dir = frameworks_dir();
    let mut frameworks = load_all(&dir).unwrap();
    let ct = frameworks
        .iter_mut()
        .find(|f| f.id == "color-theory")
        .unwrap();
    ct.instantiations[0].guides[0].cites_core_constraint = "not-a-core-constraint".to_string();
    let report = gates::run(&frameworks, &dir, GateTier::L3, true);
    assert_eq!(report.result, "FAIL");
    assert!(report
        .issues
        .iter()
        .any(|i| i.message.contains("not-a-core-constraint")));
}

#[test]
fn gate_tier_parsing() {
    assert_eq!(GateTier::parse("l1").unwrap(), GateTier::L1);
    assert_eq!(GateTier::parse("L4").unwrap(), GateTier::L4);
    assert!(GateTier::parse("L5").is_err());
}
