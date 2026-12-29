//! v7 binder and gate tests.
//!
//! These prove the two claims the design rests on:
//! 1. Binding fires on substrate presence, not task framing.
//! 2. A guide with no obligation, no citation, or no falsifiable check does not compile.

use lucid_core::v7::binder;
use lucid_core::v7::gates;
use lucid_core::v7::generated::{
    BindLevel, Component, DetectionKind, Field, Framework, FrameworkStatus, Guide, Knowledge,
    KnowledgeCite, KnowledgeKind, Obligation, OutOfScope, SubstrateTrigger, Verify, VerifyForm,
};

fn knowledge(id: &str) -> Knowledge {
    Knowledge {
        id: id.into(),
        kind: KnowledgeKind::Specification,
        title: format!("{id} title"),
        url: format!("https://example.org/{id}"),
        locator: "section 1".into(),
        quote: "A verbatim quote long enough to satisfy the forty character floor.".into(),
        path: String::new(),
        retrieved_at: "2026-12-28".into(),
        sha256: String::new(),
    }
}

fn trigger(
    substrate: &str,
    kind: DetectionKind,
    token: &str,
    pattern: &str,
    min: u32,
) -> SubstrateTrigger {
    SubstrateTrigger {
        substrate: substrate.into(),
        detection: kind,
        token: token.into(),
        pattern: pattern.into(),
        min_count: min,
        rationale: "Presence of this signal means the substrate is present.".into(),
    }
}

fn obligation(id: &str) -> Obligation {
    Obligation {
        id: id.into(),
        statement: "Body text against its background must reach a contrast ratio of 4.5:1.".into(),
        detection: "A foreground and background colour pair appears.".into(),
        violation: "Text is emitted below the threshold.".into(),
        consequence: "Low-vision readers cannot read the text.".into(),
        citations: vec![KnowledgeCite {
            source_id: "wcag-contrast".into(),
            supports: "The threshold value.".into(),
        }],
    }
}

fn guide(id: &str, component_id: &str, triggers: Vec<SubstrateTrigger>) -> Guide {
    Guide {
        id: id.into(),
        component_id: component_id.into(),
        title: format!("{id} title"),
        obligation_summary: "Text/background pairs must meet the contrast threshold.".into(),
        obligations: vec![obligation(&format!("{id}-rule"))],
        triggers,
        verify: Some(Verify {
            form: VerifyForm::Numeric,
            criterion: "contrast ratio >= 4.5:1".into(),
            pass_condition: "Every pair measures at or above 4.5:1.".into(),
            limit: "Does not measure perceived weight at large sizes.".into(),
            command: String::new(),
        }),
        fallbacks: Vec::new(),
        out_of_scope: vec![OutOfScope {
            topic: "Pigment mixing".into(),
            reason: "Governed by physical media, not perceived light.".into(),
            redirect: "painting".into(),
        }],
        citations: vec![KnowledgeCite {
            source_id: "wcag-contrast".into(),
            supports: "The threshold.".into(),
        }],
        see_also: Vec::new(),
    }
}

fn framework() -> Framework {
    let mut fw = Framework {
        id: "color-theory".into(),
        title: "Color Theory".into(),
        summary: "Governs perceived light as hue, value, and chroma.".into(),
        field: Field::Perception,
        status: FrameworkStatus::Active,
        substrate: "perceived light".into(),
        schema_version: "7".into(),
        precedence: "hard constraints > user task > framework obligations > style".into(),
        summon_triggers: vec!["color contrast".into(), "hex color".into()],
        do_not_trigger: vec!["pigment mixing".into()],
        ..Framework::default()
    };
    fw.knowledge.push(knowledge("wcag-contrast"));
    fw.components.push(Component {
        id: "contrast".into(),
        title: "Contrast".into(),
        summary: "Relations between foreground and background.".into(),
        boundary: "Text and non-text pairs only.".into(),
        depends_on: Vec::new(),
        entry_component: String::new(),
        triggers: Vec::new(),
        guides: vec![guide(
            "contrast-legibility",
            "contrast",
            vec![
                trigger("color", DetectionKind::Pattern, "", "hex-color", 2),
                trigger("contrast", DetectionKind::Literal, "contrast", "", 1),
            ],
        )],
    });
    fw
}

// ---------------------------------------------------------------------------
// Stage 1: the index scan
// ---------------------------------------------------------------------------

#[test]
fn literal_trigger_requires_word_boundary() {
    let fw = framework();
    let idx = binder::build_index(&fw);

    let hit = binder::scan("the contrast ratio fails here", &idx);
    assert!(
        hit.iter().any(|m| m.substrate == "contrast"),
        "literal token should match: {hit:?}"
    );

    // "discontrast" contains "contrast" but must not engage the framework.
    let miss = binder::scan("there is no discontrast in this word", &idx);
    assert!(
        !miss.iter().any(|m| m.substrate == "contrast"),
        "substring must not match: {miss:?}"
    );
}

#[test]
fn pattern_trigger_reads_structural_input_not_vocabulary() {
    let fw = framework();
    let idx = binder::build_index(&fw);

    // No colour vocabulary at all, only hex literals.
    let hit = binder::scan("foreground #3b5f8f on background #f8fafb", &idx);
    assert!(
        hit.iter().any(|m| m.substrate == "color"),
        "hex literals should engage without colour words: {hit:?}"
    );

    // The word "color" alone must not engage a pattern trigger.
    let miss = binder::scan("colour theory matters for legibility", &idx);
    assert!(
        !miss.iter().any(|m| m.substrate == "color"),
        "prose alone must not engage a pattern trigger: {miss:?}"
    );
}

#[test]
fn pattern_min_count_is_enforced() {
    let fw = framework();
    let idx = binder::build_index(&fw);

    // min_count is 2 for hex-color: one literal must not engage.
    let one = binder::scan("foreground #3b5f8f only", &idx);
    assert!(
        !one.iter().any(|m| m.substrate == "color"),
        "single literal below min_count must not engage: {one:?}"
    );

    let two = binder::scan("#3b5f8f on #f8fafb", &idx);
    assert!(
        two.iter().any(|m| m.substrate == "color"),
        "two literals meet min_count: {two:?}"
    );
}

#[test]
fn hex_literal_rejects_long_digit_runs() {
    assert_eq!(binder::count_pattern("#3b5f8f", "hex-color"), 1);
    assert_eq!(binder::count_pattern("#abc", "hex-color"), 1);
    assert_eq!(binder::count_pattern("#3b5f8f8f8f8f", "hex-color"), 0);
    assert_eq!(binder::count_pattern("no colours here", "hex-color"), 0);
}

#[test]
fn interval_ratio_rejects_time_and_date_values() {
    assert_eq!(
        binder::count_pattern("a perfect fifth spans 3:2", "interval-ratio"),
        1
    );
    assert_eq!(
        binder::count_pattern("the meeting is at 12:30", "interval-ratio"),
        0
    );
}

#[test]
fn unknown_pattern_fails_closed() {
    assert_eq!(
        binder::count_pattern("#3b5f8f 3:2 -> x", "not-a-real-pattern"),
        0
    );
    assert!(!binder::is_known_pattern("not-a-real-pattern"));
}

#[test]
fn index_is_deterministic_and_sorted() {
    let fw = framework();
    let a = binder::build_index(&fw);
    let b = binder::build_index(&fw);
    assert_eq!(a.entry_count, b.entry_count);
    assert_eq!(
        a.entries
            .iter()
            .map(|e| (&e.guide_id, &e.substrate, &e.token, &e.pattern))
            .collect::<Vec<_>>(),
        b.entries
            .iter()
            .map(|e| (&e.guide_id, &e.substrate, &e.token, &e.pattern))
            .collect::<Vec<_>>()
    );
}

// ---------------------------------------------------------------------------
// Stage 2: engagement and binding
// ---------------------------------------------------------------------------

#[test]
fn scan_with_no_substrate_returns_none_and_loads_no_guides() {
    let fw = framework();
    let idx = binder::build_index(&fw);
    let report = binder::bind(&fw, "a plain sentence about quarterly revenue", &idx);

    assert_eq!(report.level, BindLevel::None);
    assert_eq!(report.loaded_guides, 0);
    assert!(report.matches.is_empty());
    assert!(report.adjacent_frameworks.is_empty());
}

#[test]
fn substrate_presence_engages_without_task_framing() {
    let fw = framework();
    let idx = binder::build_index(&fw);

    // A neutral prompt with no design language at all.
    let report = binder::bind(&fw, "write the CSS as #3b5f8f on #f8fafb", &idx);

    assert_eq!(report.level, BindLevel::Engaged);
    assert_eq!(report.loaded_guides, 1);
    assert!(!report.matches.is_empty());
    assert!(
        report
            .matches
            .iter()
            .any(|m| m.guide_id == "contrast-legibility"),
        "obligation should be reported: {:?}",
        report.matches
    );
}

#[test]
fn bind_reports_scanned_rows_and_loaded_guides() {
    let fw = framework();
    let idx = binder::build_index(&fw);
    let report = binder::bind(&fw, "#3b5f8f on #f8fafb", &idx);

    assert!(report.scanned_tokens > 0);
    assert!(report.loaded_guides <= report.scanned_tokens);
}

#[test]
fn adjacency_is_reported_only_for_shared_substrate() {
    let mut fw = framework();
    fw.adjacencies.push(lucid_core::v7::generated::Adjacency {
        framework_id: "typography".into(),
        shared_substrate: "color".into(),
        note: "Both constrain text legibility.".into(),
    });
    let idx = binder::build_index(&fw);

    let engaged = binder::bind(&fw, "#3b5f8f on #f8fafb", &idx);
    assert_eq!(engaged.adjacent_frameworks, vec!["typography".to_string()]);

    let idle = binder::bind(&fw, "nothing here", &idx);
    assert!(idle.adjacent_frameworks.is_empty());
}

// ---------------------------------------------------------------------------
// Pack roundtrip
// ---------------------------------------------------------------------------

#[test]
fn pack_roundtrips_and_fails_closed_on_tampering() {
    let fw = framework();
    let bytes = lucid_core::v7::encode_pack(&fw, "test-commit");
    let decoded = lucid_core::v7::decode_pack(&bytes).expect("pack should decode");
    assert_eq!(decoded.id, fw.id);
    assert_eq!(decoded.encode_to_vec(), fw.encode_to_vec());

    let mut tampered = bytes.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0xff;
    assert!(
        lucid_core::v7::decode_pack(&tampered).is_err(),
        "tampered pack must be rejected"
    );
}

// ---------------------------------------------------------------------------
// Gates: what does not compile
// ---------------------------------------------------------------------------

#[test]
fn compliant_framework_passes_l1_l2_l3_l4() {
    let fw = framework();
    let issues = gates::check_framework(&fw, "Frameworks/color-theory", false);
    assert!(
        issues.is_empty(),
        "compliant framework should pass, got: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn guide_without_obligation_fails_l3() {
    let mut fw = framework();
    fw.components[0].guides[0].obligations.clear();
    let issues = gates::check_l3(&fw, "Frameworks/color-theory");
    assert!(
        issues
            .iter()
            .any(|i| i.tier == gates::GateTier::L3 && i.message.contains("carries no obligation")),
        "expected obligation failure, got: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn obligation_without_citation_fails_l3() {
    let mut fw = framework();
    fw.components[0].guides[0].obligations[0].citations.clear();
    let issues = gates::check_l3(&fw, "Frameworks/color-theory");
    assert!(
        issues
            .iter()
            .any(|i| i.message.contains("cites no knowledge")),
        "expected citation failure: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn obligation_without_violation_fails_l3() {
    let mut fw = framework();
    fw.components[0].guides[0].obligations[0].violation.clear();
    let issues = gates::check_l3(&fw, "Frameworks/color-theory");
    assert!(
        issues
            .iter()
            .any(|i| i.message.contains("names no violation")),
        "expected violation failure: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn guide_without_verify_check_fails_l3() {
    let mut fw = framework();
    fw.components[0].guides[0].verify = None;
    let issues = gates::check_l3(&fw, "Frameworks/color-theory");
    assert!(
        issues
            .iter()
            .any(|i| i.message.contains("carries no verify check")),
        "expected verify failure: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn verify_without_declared_limit_fails_l3() {
    let mut fw = framework();
    if let Some(v) = &mut fw.components[0].guides[0].verify {
        v.limit.clear();
    }
    let issues = gates::check_l3(&fw, "Frameworks/color-theory");
    assert!(
        issues
            .iter()
            .any(|i| i.message.contains("declares no limit")),
        "expected limit failure: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn guide_without_out_of_scope_fails_l3() {
    let mut fw = framework();
    fw.components[0].guides[0].out_of_scope.clear();
    let issues = gates::check_l3(&fw, "Frameworks/color-theory");
    assert!(
        issues
            .iter()
            .any(|i| i.message.contains("names no out-of-scope")),
        "expected scope failure: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn dangling_knowledge_citation_fails_l2() {
    let mut fw = framework();
    fw.components[0].guides[0].citations[0].source_id = "absent-record".into();
    fw.components[0].guides[0].obligations[0].citations[0].source_id = "absent-record".into();
    let issues = lucid_core::v7::store::check_l2(&fw, &std::path::PathBuf::from("x"));
    assert!(
        issues
            .iter()
            .any(|i| i.message.contains("absent from the framework store")),
        "expected dangling citation: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn framework_without_triggers_cannot_bind_and_fails() {
    let mut fw = framework();
    fw.components[0].guides[0].triggers.clear();
    let idx = binder::build_index(&fw);
    assert_eq!(idx.entry_count, 0);

    let issues = gates::check_framework(&fw, "Frameworks/color-theory", false);
    assert!(
        issues.iter().any(|i| i.message.contains("can never bind")),
        "expected bind failure: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn banned_filler_word_fails_l3() {
    let mut fw = framework();
    fw.components[0].guides[0].obligations[0].statement = "Use a robust contrast approach.".into();
    let issues = gates::check_l3(&fw, "Frameworks/color-theory");
    assert!(
        issues
            .iter()
            .any(|i| i.message.contains("banned filler word")),
        "expected banned word failure: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn short_quote_fails_l3() {
    let mut fw = framework();
    fw.knowledge[0].quote = "too short".into();
    let issues = gates::check_l3(&fw, "Frameworks/color-theory");
    assert!(
        issues.iter().any(|i| i.message.contains("at least 40")),
        "expected quote length failure: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn url_source_without_retrieved_date_fails_l3() {
    let mut fw = framework();
    fw.knowledge[0].retrieved_at.clear();
    let issues = gates::check_l3(&fw, "Frameworks/color-theory");
    assert!(
        issues.iter().any(|i| i.message.contains("retrieved_at")),
        "expected date failure: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn example_prefixed_knowledge_id_fails_l3() {
    let mut fw = framework();
    fw.knowledge[0].id = "example-thing".into();
    let issues = gates::check_l3(&fw, "Frameworks/color-theory");
    assert!(
        issues.iter().any(|i| i.message.contains("example-")),
        "expected placeholder failure: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn duplicate_guide_id_across_components_fails_l2() {
    let mut fw = framework();
    let mut clone = fw.components[0].clone();
    clone.id = "other".into();
    fw.components.push(clone);
    let issues = lucid_core::v7::store::check_l2(&fw, &std::path::PathBuf::from("x"));
    assert!(
        issues
            .iter()
            .any(|i| i.message.contains("duplicate guide id")),
        "expected duplicate failure: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn component_cycle_fails_l2() {
    let mut fw = framework();
    fw.components.push(Component {
        id: "second".into(),
        title: "Second".into(),
        summary: "s".into(),
        boundary: "b".into(),
        depends_on: vec!["contrast".into()],
        entry_component: String::new(),
        triggers: Vec::new(),
        guides: vec![guide("second-guide", "second", vec![])]
            .into_iter()
            .map(|mut g| {
                g.component_id = "second".into();
                g
            })
            .collect(),
    });
    // Make the first component depend on the second to close the cycle.
    fw.components[0].depends_on = vec!["second".into()];
    let issues = lucid_core::v7::store::check_l2(&fw, &std::path::PathBuf::from("x"));
    assert!(
        issues.iter().any(|i| i.message.contains("cycle")),
        "expected cycle failure: {}",
        gates::format_issues(&issues)
    );
}

// ---------------------------------------------------------------------------
// Identifier and date validation
// ---------------------------------------------------------------------------

#[test]
fn kebab_case_validation() {
    assert!(lucid_core::v7::store::valid_ident("color-theory"));
    assert!(lucid_core::v7::store::valid_ident("a"));
    assert!(lucid_core::v7::store::valid_ident("v2-rule"));
    assert!(!lucid_core::v7::store::valid_ident(""));
    assert!(!lucid_core::v7::store::valid_ident("Color_Theory"));
    assert!(!lucid_core::v7::store::valid_ident("-leading"));
    assert!(!lucid_core::v7::store::valid_ident("trailing-"));
    assert!(!lucid_core::v7::store::valid_ident("double--hyphen"));
    assert!(!lucid_core::v7::store::valid_ident("UPPER"));
}

#[test]
fn iso_date_validation() {
    assert!(gates::is_iso_date("2026-12-28"));
    assert!(gates::is_iso_date("1999-01-01"));
    assert!(!gates::is_iso_date("2026-13-01"));
    assert!(!gates::is_iso_date("2026-12-32"));
    assert!(!gates::is_iso_date("26-12-28"));
    assert!(!gates::is_iso_date("2026/12/28"));
    assert!(!gates::is_iso_date(""));
}

// ---------------------------------------------------------------------------
// Cross-framework duplicate detection
// ---------------------------------------------------------------------------

#[test]
fn identical_obligation_bodies_across_frameworks_fail_l3() {
    let mut a = framework();
    a.id = "framework-a".into();
    let mut b = framework();
    b.id = "framework-b".into();
    let issues = gates::check_l3_cross(&[a, b]);
    assert!(
        issues
            .iter()
            .any(|i| i.message.contains("duplicates the obligation body")),
        "expected duplicate failure: {}",
        gates::format_issues(&issues)
    );
}

#[test]
fn distinct_obligation_bodies_pass_cross_check() {
    let mut a = framework();
    a.id = "framework-a".into();
    let mut b = framework();
    b.id = "framework-b".into();
    b.components[0].guides[0].obligations[0].statement =
        "Non-text UI elements must reach 3:1.".into();
    let issues = gates::check_l3_cross(&[a, b]);
    assert!(
        issues.is_empty(),
        "distinct bodies should pass: {}",
        gates::format_issues(&issues)
    );
}

// ---------------------------------------------------------------------------
// Corpus index
// ---------------------------------------------------------------------------

#[test]
fn merged_index_deduplicates_and_sorts() {
    let mut a = framework();
    a.id = "aaa".into();
    let mut b = framework();
    b.id = "bbb".into();
    let indexes = vec![binder::build_index(&b), binder::build_index(&a)];
    let merged = binder::merge_index(&indexes);

    assert_eq!(merged.framework_count, 2);
    assert_eq!(merged.entry_count, 2 * a.all_triggers().len() as u32);
    let ids: Vec<&str> = merged
        .entries
        .iter()
        .map(|e| e.framework_id.as_str())
        .collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted, "merged index must be sorted by framework");
}

#[test]
fn index_for_rejects_framework_without_triggers() {
    let mut fw = framework();
    fw.components[0].guides[0].triggers.clear();
    let err = binder::index_for(&fw).expect_err("should fail");
    assert!(format!("{err}").contains("no substrate triggers"));
}
