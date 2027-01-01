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
fn corpus_loads_43_frameworks_and_passes_all_tiers() {
    let dir = frameworks_dir();
    let frameworks = load_all(&dir).unwrap();
    assert_eq!(frameworks.len(), 43);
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
fn index_is_capability_only_with_budget_3() {
    let frameworks = load_all(&frameworks_dir()).unwrap();
    let index = router::build_index(&frameworks);
    assert_eq!(index.entry_count, 43);
    assert_eq!(index.budget, ROUTE_BUDGET);
    router::verify_index(&index).unwrap();
    for e in &index.entries {
        assert!(!e.framework_id.is_empty());
        assert!(!e.capability.is_empty());
    }
    // Capabilities only: no signals, instantiations, guides, or knowledge.
    let text = index.to_textproto();
    assert!(!text.contains("violation:"));
    assert!(!text.contains("knowledge {"));
    assert!(!text.contains("signals {"));
    assert!(!text.contains("instantiation_ids:"));
}

#[test]
fn route_validates_router_selection_and_fails_closed() {
    let frameworks = load_all(&frameworks_dir()).unwrap();
    let index = router::build_index(&frameworks);
    let selected = vec!["color-theory".to_string(), "graph-theory".to_string()];
    let report = router::route(&selected, &index).unwrap();
    assert_eq!(report.match_count, 2);
    assert_eq!(report.matches[0].framework_id, "color-theory");
    assert_eq!(report.matches[0].rank, 1);
    assert!(!report.matches[0].capability.is_empty());
    assert_eq!(report.matches[1].framework_id, "graph-theory");
    assert_eq!(report.matches[1].rank, 2);
    assert_eq!(report, router::route(&selected, &index).unwrap());
    assert!(router::route(&["no-such-framework".to_string()], &index).is_err());
}

#[test]
fn load_is_complete_unfiltered_payload() {
    let frameworks = load_all(&frameworks_dir()).unwrap();
    let ct = frameworks.iter().find(|f| f.id == "color-theory").unwrap();
    let payload = router::load(ct);
    let ct_insts = ct.instantiations.len();
    let ct_guides: usize = ct.instantiations.iter().map(|c| c.guides.len()).sum();
    assert!(payload.core.is_some());
    assert!(!payload.scope_marker.is_empty());
    assert_eq!(payload.instantiations.len(), ct_insts);
    assert_eq!(payload.guides.len(), ct_guides);
    assert!(payload.guides.iter().any(|g| g.id == "wcag-text-contrast"));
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
    assert_eq!(frameworks.len(), 43);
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

#[test]
fn route_enforces_budget_and_still_rejects_unknown_after_budget() {
    let frameworks = load_all(&frameworks_dir()).unwrap();
    let index = router::build_index(&frameworks);
    let selected = vec![
        "color-theory".to_string(),
        "graph-theory".to_string(),
        "topology".to_string(),
        "number-theory".to_string(),
    ];
    let report = router::route(&selected, &index).unwrap();
    assert_eq!(report.budget, 3);
    assert_eq!(report.match_count, 3);
    assert!(report.truncated);
    assert_eq!(report.matches.len(), 3);

    let with_unknown = vec![
        "color-theory".to_string(),
        "graph-theory".to_string(),
        "topology".to_string(),
        "no-such-framework".to_string(),
    ];
    assert!(router::route(&with_unknown, &index).is_err());
}

#[test]
fn token_verifiers_match_case_insensitively() {
    let mut frameworks = load_all(&frameworks_dir()).unwrap();
    let ct = frameworks
        .iter_mut()
        .find(|f| f.id == "color-theory")
        .unwrap();
    let g = &mut ct.instantiations[0].guides[0];
    g.verify.as_mut().unwrap().command = "require-token:Fallback".to_string();
    let gid = g.id.clone();
    assert!(
        router::check(ct, &gid, "has fallback declared")
            .unwrap()
            .pass
    );
    assert!(!router::check(ct, &gid, "missing").unwrap().pass);

    ct.instantiations[0].guides[0]
        .verify
        .as_mut()
        .unwrap()
        .command = "forbid-token:Unsafe".to_string();
    assert!(
        !router::check(ct, &gid, "contains unsafe call")
            .unwrap()
            .pass
    );
    assert!(router::check(ct, &gid, "clean").unwrap().pass);
}

#[test]
fn gate_allows_diamond_dependencies_and_rejects_real_cycles() {
    use lucid_core::v1::generated::ContingentInstantiation;
    let dir = frameworks_dir();
    let mut frameworks = load_all(&dir).unwrap();
    let ct = frameworks
        .iter_mut()
        .find(|f| f.id == "color-theory")
        .unwrap();
    let mk = |id: &str, deps: &[&str]| ContingentInstantiation {
        id: id.to_string(),
        title: id.to_string(),
        summary: id.to_string(),
        scope_marker: "scope".to_string(),
        depends_on: deps.iter().map(|s| s.to_string()).collect(),
        signals: Vec::new(),
        guides: Vec::new(),
    };
    // Valid diamond: a -> {b, c}, b -> d, c -> d.
    ct.instantiations = vec![
        mk("inst-a", &["inst-b", "inst-c"]),
        mk("inst-b", &["inst-d"]),
        mk("inst-c", &["inst-d"]),
        mk("inst-d", &[]),
    ];
    let diamond = gates::run(std::slice::from_ref(ct), &dir, GateTier::L2, true);
    assert_eq!(diamond.result, "PASS", "{:?}", diamond.issues);

    // Real cycle: x -> y -> x.
    ct.instantiations = vec![mk("inst-x", &["inst-y"]), mk("inst-y", &["inst-x"])];
    let cyclic = gates::run(std::slice::from_ref(ct), &dir, GateTier::L2, true);
    assert_eq!(cyclic.result, "FAIL");
    assert!(cyclic
        .issues
        .iter()
        .any(|i| i.message.contains("dependency cycle")));
}

#[test]
fn gate_rejects_duplicate_qualification_number_and_evidence() {
    let dir = frameworks_dir();
    let mut frameworks = load_all(&dir).unwrap();
    let ct = frameworks
        .iter_mut()
        .find(|f| f.id == "color-theory")
        .unwrap();
    let core = ct.core.as_mut().unwrap();
    core.qualification[1].number = core.qualification[0].number;
    core.qualification[2].evidence = core.qualification[0].evidence.clone();
    let report = gates::run(std::slice::from_ref(ct), &dir, GateTier::L3, true);
    assert_eq!(report.result, "FAIL");
    assert!(report
        .issues
        .iter()
        .any(|i| i.message.contains("duplicate qualification test number")));
    assert!(report
        .issues
        .iter()
        .any(|i| i.message.contains("repeats identical evidence")));
}

#[test]
fn index_capabilities_are_compact_one_liners() {
    let frameworks = load_all(&frameworks_dir()).unwrap();
    let index = router::build_index(&frameworks);
    assert_eq!(index.entries.len(), 43);
    let max_words = 20;
    for e in &index.entries {
        let words = e.capability.split_whitespace().count();
        assert!(
            words <= max_words,
            "{}: capability has {words} words: {}",
            e.framework_id,
            e.capability
        );
        assert!(!e.capability.contains("Governs "));
    }
    let total_chars: usize = index.entries.iter().map(|e| e.capability.len()).sum();
    assert!(
        total_chars < 5200,
        "capability index too large: {total_chars} chars"
    );
}

#[test]
fn load_strips_build_time_metadata_and_deduplicates_scope() {
    let frameworks = load_all(&frameworks_dir()).unwrap();
    let ct = frameworks
        .iter()
        .find(|f| f.id == "causal-inference")
        .unwrap();
    let payload = router::load(ct);
    let text = payload.to_textproto();
    assert!(
        !text.contains("signals {"),
        "dead routing signals in payload"
    );
    assert!(
        !text.contains("citations {"),
        "dangling citations in payload"
    );
    assert!(!text.contains("qualification {"));
    assert!(!text.contains("veto_checks {"));
    assert!(payload.core.as_ref().unwrap().scope_marker.is_empty());
    assert_eq!(
        payload.scope_marker,
        ct.core.as_ref().unwrap().scope_marker.clone()
    );
}
