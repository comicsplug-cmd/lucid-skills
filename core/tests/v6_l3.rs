//! L3 tests: BM25 search, canonical retrieve, L3/L4 gates on compliant `active`
//! fixtures and failure mutations, binary-only runtime purity, atomic installer,
//! rollback, foreign-skill protection, and fetching updater against a local repo.

use lucid_core::sha256::sha256_hex;
use lucid_core::v6::checks::run_check;
use lucid_core::v6::compile::{compile_all, compile_domain_dir};
use lucid_core::v6::delivery::{
    install, load_installed_packs, run_transaction, update, InstallOptions, UpdateOptions,
};
use lucid_core::v6::gate::{check_corpus_tiers, check_domain_tiers, GateTier};
use lucid_core::v6::gates_l3l4::{check_l3_cross_domain, check_l3_model, check_l4_domain};
use lucid_core::v6::render::{
    ownership_marker, render_index, render_list, render_retrieve, render_show_principle,
};
use lucid_core::v6::search::{search_grouped, SearchOptions};
use lucid_core::v6::store::load_domain;
use lucid_core::v6::{
    decode_pack, Artifact, ArtifactKind, Check, Component, Domain, DomainStatus, EvidenceRef,
    Guide, Medium, Principle, RoutingCase, RoutingSuite, Source, SourceKind, Step, TaskEvalReport,
    TaskEvalScore, DEFAULT_PRECEDENCE,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("lucid-v6-l3-{tag}-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

const PHRASES: [&str; 12] = [
    "billet tempering",
    "ladle skimming",
    "crucible lining",
    "riser venting",
    "mold preheating",
    "slag deoxidation",
    "sinter induration",
    "tuyere airflow",
    "flux assaying",
    "ingot withdrawal",
    "sprue gating",
    "core compacting",
];

/// Build a fully L1-L4 compliant `active` domain model in memory.
fn compliant_domain(id: &str, title: &str) -> Domain {
    let mut components = Vec::new();
    // Two components (6 principles each) so component diversity caps never crowd out results.
    for (ci, comp_id) in ["thermal-control", "melt-handling"].iter().enumerate() {
        let mut principles = Vec::new();
        for k in 0..6usize {
            let idx = ci * 6 + k;
            let phrase = PHRASES[idx];
            let slug = phrase.replace(' ', "-");
            let pid = format!("p-{slug}");
            let gid = format!("g-{slug}");
            let sid = "foundry-handbook";
            let p = Principle {
                id: pid.clone(),
                name: format!("{} law", phrase),
                law: format!("Keep {phrase} within the calibrated furnace schedule table for every heat."),
                why: format!("Uncontrolled {phrase} causes microcracks and thermal shock inside solidifying metal."),
                how: "Measure the temperature curve and adjust the burner gas valve every ten minutes.".into(),
                scope: format!("Applies when casting ferrous alloys in refractory-lined crucibles during {phrase}."),
                break_allowed: false,
                deliberate_break: None,
                evidence: vec![EvidenceRef {
                    source_id: sid.into(),
                    relevance: format!("Section on {phrase} documents heat transfer coefficient for this mechanism {idx}."),
                }],
                related_guides: Vec::new(),
                guides: vec![Guide {
                    id: gid.clone(),
                    principle_id: pid.clone(),
                    variant: String::new(),
                    title: format!("{} procedure", title_case(phrase)),
                    when: format!("Perform {phrase} when batch temperature deviates from schedule"),
                    when_not: format!("Do not run {phrase} during maintenance shutdown or emergency power loss"),
                    prerequisites: vec!["Calibrated thermocouple probe".into()],
                    steps: vec![
                        Step {
                            instruction: format!("Record baseline reading before {phrase} starts on sheet {}", idx + 1),
                            condition: "always".into(),
                            expected: format!("Baseline temperature entry {idx} logged in the heat logbook"),
                        },
                        Step {
                            instruction: format!("Adjust gas regulator gradually during {phrase} until target curve holds"),
                            condition: "temperature below setpoint".into(),
                            expected: "Pyrometer display matches target setpoint within five degrees".into(),
                        },
                    ],
                    artifacts: vec![Artifact {
                        kind: ArtifactKind::WorkedExample,
                        label: format!("{phrase} sample curve"),
                        language: String::new(),
                        body: format!(
                            "Before: {phrase} batch ran with unlogged burner swings and cracked castings.\nAfter: {phrase} batch held 1180 C with steady valve increments; note: verified pyrometer log #{idx}."
                        ),
                        path: String::new(),
                    }],
                    fallbacks: vec![],
                    pitfalls: vec![
                        "Skipping preheat creates cold-shut defects on mold surfaces".into(),
                        "Overshooting setpoint oxidizes alloy melt".into(),
                    ],
                    verify: vec![Check {
                        method: "thermocouple reading".into(),
                        pass_condition: "Three consecutive readings within +/-5 C of setpoint".into(),
                        limit: "Thermocouple cannot measure surface scale emissivity variance".into(),
                        command: String::new(),
                    }],
                    sources: vec![sid.into()],
                    see_also: Vec::new(),
                }],
            };
            principles.push(p);
        }
        components.push(Component {
            id: (*comp_id).to_string(),
            title: title_case(comp_id),
            summary: format!("Covers {comp_id} operations on the shop floor."),
            boundary: format!(
                "Stops at {comp_id} boundary; refractory masonry repair belongs elsewhere."
            ),
            depends_on: Vec::new(),
            entry_principle: principles[0].id.clone(),
            principles,
        });
    }

    Domain {
        id: id.into(),
        title: title.into(),
        description: "Foundry floor thermal and melt control. Use when running heats; DO NOT trigger for software release.".into(),
        theme: "software".into(),
        status: DomainStatus::Active,
        precedence: DEFAULT_PRECEDENCE.into(),
        workflow: "1. Measure furnace state. 2. Retrieve matching guide. 3. Verify curve and log result.".into(),
        primary_medium: Medium::Procedure,
        triggers: vec!["furnace heat".into()],
        aliases: vec![format!("{id} alias")],
        exclusions: vec![],
        related_domains: vec![],
        standards: vec![Source {
            id: "foundry-handbook".into(),
            kind: SourceKind::Standard,
            title: "Industrial Furnace Operation Handbook".into(),
            url: "https://example.org/foundry-handbook".into(),
            locator: "Chapter 4, thermal balance tables".into(),
            quote: "Maintain furnace atmosphere and thermal gradient within specified limits to prevent cracking during solidification cycles.".into(),
            path: String::new(),
            retrieved_at: "2026-12-20".into(),
            sha256: String::new(),
        }],
        practitioner_notes: vec![],
        components,
        schema_version: "6".into(),
    }
}

fn title_case(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn routing_suite(d: &Domain) -> RoutingSuite {
    let mut cases = Vec::new();
    for g in d
        .components
        .iter()
        .flat_map(|c| &c.principles)
        .flat_map(|p| &p.guides)
    {
        // Derive the two-word phrase from guide id `g-phrase-words`.
        let phrase = g.id.strip_prefix("g-").unwrap().replace('-', " ");
        cases.push(RoutingCase {
            query: phrase,
            expect_guides: vec![g.id.clone()],
            forbid_guides: vec![],
            hard_negative: false,
        });
    }
    for q in [
        "photosynthesis chloroplast",
        "nebula spectroscopy",
        "violin intonation",
        "glacier moraine",
        "sonnet scansion",
        "tectonic subduction",
    ] {
        cases.push(RoutingCase {
            query: q.into(),
            expect_guides: vec![],
            forbid_guides: vec!["g-billet-tempering".into()],
            hard_negative: true,
        });
    }
    RoutingSuite {
        domain: d.id.clone(),
        cases,
    }
}

fn task_eval_report(d: &Domain) -> TaskEvalReport {
    TaskEvalReport {
        domain: d.id.clone(),
        model_label: "test-model-2026-12".into(),
        git_commit: "0123456789abcdef".into(),
        scores: vec![
            TaskEvalScore {
                task_id: "heat-1".into(),
                used_guides: false,
                criteria_passed: 1,
                criteria_total: 3,
                notes: "Blind baseline missed valve increments.".into(),
            },
            TaskEvalScore {
                task_id: "heat-1".into(),
                used_guides: true,
                criteria_passed: 3,
                criteria_total: 3,
                notes: "Guided run met all verify criteria.".into(),
            },
        ],
    }
}

/// Persist a `Domain` to canonical v6 folder layout (manifests stripped of inlined children).
fn write_domain_dir(root: &Path, d: &Domain, with_evals: bool) -> PathBuf {
    let dir = root.join(&d.id);
    let mut manifest = d.clone();
    manifest.components = Vec::new();
    manifest.standards = Vec::new();
    manifest.practitioner_notes = Vec::new();
    write(
        &dir.join("DOMAIN.textproto"),
        manifest.to_textproto().as_bytes(),
    );

    for s in &d.standards {
        let sub = if s.kind.is_normative() {
            "Standards"
        } else {
            "Practitioner-Notes"
        };
        write(
            &dir.join(sub).join(format!("{}.textproto", s.id)),
            s.to_textproto().as_bytes(),
        );
    }
    for n in &d.practitioner_notes {
        write(
            &dir.join("Practitioner-Notes")
                .join(format!("{}.textproto", n.id)),
            n.to_textproto().as_bytes(),
        );
    }

    for c in &d.components {
        let mut cm = c.clone();
        cm.principles = Vec::new();
        write(
            &dir.join(&c.id).join("COMPONENT.textproto"),
            cm.to_textproto().as_bytes(),
        );
        for p in &c.principles {
            let pdir = dir.join(&c.id).join("Principles").join(&p.id);
            let mut pm = p.clone();
            pm.guides = Vec::new();
            write(
                &pdir.join("PRINCIPLE.textproto"),
                pm.to_textproto().as_bytes(),
            );
            for g in &p.guides {
                write(
                    &pdir.join("Guides").join(format!("{}.textproto", g.id)),
                    g.to_textproto().as_bytes(),
                );
            }
        }
    }
    if with_evals {
        write(
            &dir.join("Evals/routing.textproto"),
            routing_suite(d).to_textproto().as_bytes(),
        );
        write(
            &dir.join("Evals/task-eval.textproto"),
            task_eval_report(d).to_textproto().as_bytes(),
        );
    }
    dir
}

#[test]
fn compliant_active_domain_passes_all_four_tiers_and_compiles() {
    let tmp = TempDir::new("full-pass");
    let root = tmp.path().join("Domains");
    let d = compliant_domain("foundry-craft", "Foundry Craft");
    let dir = write_domain_dir(&root, &d, true);

    let (count, issues) = check_corpus_tiers(
        &root,
        &[GateTier::L1, GateTier::L2, GateTier::L3, GateTier::L4],
        true,
    );
    assert_eq!(count, 1);
    assert!(
        issues.is_empty(),
        "expected zero gate issues, got: {issues:#?}"
    );

    let loaded = load_domain(&dir).unwrap();
    assert_eq!(loaded.id, d.id);
    assert_eq!(loaded.standards.len(), 1);

    let (cid, bytes) = compile_domain_dir(&dir, "commit-l3").unwrap();
    assert_eq!(cid, d.id);
    let decoded = decode_pack(&bytes).unwrap();
    assert_eq!(decoded.components.len(), 2);
    assert_eq!(decoded.standards.len(), 1);
}

#[test]
fn draft_domains_pass_default_gate_and_only_enter_search_when_included() {
    let tmp = TempDir::new("draft");
    let root = tmp.path().join("Domains");
    let mut d = compliant_domain("draft-craft", "Draft Craft");
    d.status = DomainStatus::Draft;
    d.standards[0].quote = "too short".into(); // fails L3 if checked
    let dir = write_domain_dir(&root, &d, false);

    // Default gate (L1+L2 on all, L3+L4 on active only) passes.
    let (_, issues) = check_corpus_tiers(
        &root,
        &[GateTier::L1, GateTier::L2, GateTier::L3, GateTier::L4],
        true,
    );
    assert!(issues.is_empty(), "draft failed default gate: {issues:?}");

    // Explicit --tier L3 (l3l4_active_only = false) evaluates draft and reports failures.
    let forced = check_domain_tiers(&dir, &[GateTier::L3], false);
    assert!(forced
        .iter()
        .any(|i| i.tier == GateTier::L3 && i.message.contains("40 characters")));

    // Compiler allows draft with L1+L2.
    let (_, bytes) = compile_domain_dir(&dir, "c1").unwrap();
    let decoded = decode_pack(&bytes).unwrap();

    // Default search excludes draft; include_draft opts in.
    let hidden = search_grouped(
        std::slice::from_ref(&decoded),
        "billet tempering",
        &SearchOptions::default(),
    );
    assert!(hidden.is_empty(), "draft appeared in default search");
    let opts = SearchOptions {
        include_draft: true,
        ..SearchOptions::default()
    };
    let shown = search_grouped(&[decoded], "billet tempering", &opts);
    assert!(!shown.is_empty() && !shown[0].hits.is_empty());

    // Install excludes draft unless --include-draft.
    let skills_root = tmp.path().join("skills");
    let base_opts = InstallOptions {
        source_root: root.clone(),
        domains: vec!["draft-craft".into()],
        updater: false,
        ..InstallOptions::default()
    };
    assert!(install(&base_opts, std::slice::from_ref(&skills_root)).is_err());

    let allow_draft = InstallOptions {
        include_draft: true,
        ..base_opts
    };
    let report = install(&allow_draft, std::slice::from_ref(&skills_root)).unwrap();
    assert_eq!(report.domain_ids, vec!["draft-craft".to_string()]);
    let skill_md = fs::read_to_string(skills_root.join("draft-craft/SKILL.md")).unwrap();
    assert_eq!(ownership_marker(&skill_md), Some("lucid: domain"));
    assert!(skills_root.join("draft-craft/skill.pb").is_file());
    assert!(!skills_root.join("draft-craft/DOMAIN.textproto").exists());
}

#[test]
fn l3_rejects_bad_evidence_boilerplate_paraphrase_break_and_artifacts() {
    let mut d = compliant_domain("alpha-craft", "Alpha Craft");

    // Short quote
    let mut bad_quote = d.clone();
    bad_quote.standards[0].quote = "short".into();
    assert!(check_l3_model(&bad_quote, None, true)
        .iter()
        .any(|i| i.message.contains("40 characters")));

    // Invalid retrieved_at
    let mut bad_date = d.clone();
    bad_date.standards[0].retrieved_at = "2026-02-30".into();
    assert!(check_l3_model(&bad_date, None, true)
        .iter()
        .any(|i| i.message.contains("ISO retrieved_at")));

    // Banned filler word in step instruction
    let mut bad_word = d.clone();
    bad_word.components[0].principles[0].guides[0].steps[0].instruction =
        "Leverage seamless synergy for robust best-in-class output".into();
    assert!(check_l3_model(&bad_word, None, true)
        .iter()
        .any(|i| i.message.contains("banned filler word")));

    // Tautological single-line artifact
    let mut bad_art = d.clone();
    bad_art.components[0].principles[0].guides[0].artifacts[0].body = "!facts.is_empty()".into();
    assert!(check_l3_model(&bad_art, None, true)
        .iter()
        .any(|i| i.message.contains("tautological")));

    // Law and why identical (Jaccard 1.0)
    let mut bad_para = d.clone();
    bad_para.components[0].principles[0].why = bad_para.components[0].principles[0].law.clone();
    assert!(check_l3_model(&bad_para, None, true)
        .iter()
        .any(|i| i.message.contains("paraphrase too closely")));

    // Self-negating break condition and missing break subfields
    let mut bad_break = d.clone();
    bad_break.components[0].principles[0].break_allowed = true;
    bad_break.components[0].principles[0].deliberate_break =
        Some(lucid_core::v6::ExceptionBranch {
            condition: "Never break this law under any circumstances".into(),
            justification: String::new(),
            cost_or_risk: "extra cost".into(),
        });
    let b_issues = check_l3_model(&bad_break, None, true);
    assert!(b_issues.iter().any(|i| i.message.contains("self-negating")));
    assert!(b_issues
        .iter()
        .any(|i| i.message.contains("justification must be non-empty")));

    // Identical relevance across sibling principles
    let mut bad_rel = d.clone();
    bad_rel.components[0].principles[1].evidence[0].relevance = bad_rel.components[0].principles[0]
        .evidence[0]
        .relevance
        .clone();
    assert!(check_l3_model(&bad_rel, None, true)
        .iter()
        .any(|i| i.message.contains("identical to sibling principle")));

    // Identical steps+artifacts across different domains fails L3.8
    let mut d2 = d.clone();
    d2.id = "beta-craft".into();
    assert!(!check_l3_cross_domain(&[d.clone(), d2], false).is_empty());

    // Draft never gated by L3 unless force=true
    d.status = DomainStatus::Draft;
    assert!(check_l3_model(&d, None, false).is_empty());
}

#[test]
fn l4_rejects_low_hit_rate_dominated_hard_negatives_and_missing_reports() {
    let tmp = TempDir::new("l4");
    let root = tmp.path().join("Domains");
    let d = compliant_domain("alpha-craft", "Alpha Craft");
    let dir = write_domain_dir(&root, &d, true);

    assert!(check_l4_domain(&dir, &d, false).is_empty());

    // Break 4 of 12 positive queries so Top-5 hit rate drops to 8/12 (< 0.80).
    let mut suite = routing_suite(&d);
    for c in suite.cases.iter_mut().take(4) {
        c.query = "unrelated zqxwv foobar".into();
    }
    write(
        &dir.join("Evals/routing.textproto"),
        suite.to_textproto().as_bytes(),
    );
    let issues = check_l4_domain(&dir, &d, false);
    assert!(
        issues
            .iter()
            .any(|i| i.message.contains("Top-5 guide hit rate")),
        "{issues:?}"
    );

    // Hard-negative dominated by a forbidden guide at rank 1.
    let mut suite2 = routing_suite(&d);
    suite2.cases.push(RoutingCase {
        query: "billet tempering".into(), // strongly matches g-billet-tempering
        expect_guides: vec![],
        forbid_guides: vec!["g-billet-tempering".into()],
        hard_negative: true,
    });
    write(
        &dir.join("Evals/routing.textproto"),
        suite2.to_textproto().as_bytes(),
    );
    let issues2 = check_l4_domain(&dir, &d, false);
    assert!(
        issues2
            .iter()
            .any(|i| i.message.contains("dominated by forbidden guides")),
        "{issues2:?}"
    );

    // Missing TaskEvalReport is caught.
    fs::remove_file(dir.join("Evals/task-eval.textproto")).unwrap();
    let issues3 = check_l4_domain(&dir, &d, false);
    assert!(
        issues3.iter().any(|i| i.message.contains("TaskEvalReport")),
        "{issues3:?}"
    );
}

#[test]
fn search_ranks_bm25_groups_domains_and_retrieves_only_from_target_pack() {
    let mut a = compliant_domain("alpha-craft", "Alpha Craft");
    let mut b = compliant_domain("beta-craft", "Beta Craft");
    // Make beta's titles/queries distinct so cross-domain duplicate check and search differ.
    for (ci, c) in b.components.iter_mut().enumerate() {
        for (pi, p) in c.principles.iter_mut().enumerate() {
            for g in &mut p.guides {
                g.title = format!("Beta specific procedure {} {}", ci, pi);
                g.steps[0].instruction =
                    format!("Execute beta-specific {} {} valve operation", ci, pi);
            }
        }
    }
    a.exclusions.push(lucid_core::v6::Exclusion {
        topic: "photosynthesis chloroplast".into(),
        redirect_domain: String::new(),
    });

    let pa = decode_pack(&compile_pack_bytes(&a)).unwrap();
    let pb = decode_pack(&compile_pack_bytes(&b)).unwrap();

    // Combined cross-domain query returns grouped hits for both packs (never hides one domain).
    let opts = SearchOptions {
        max_per_component: 0,
        top: 5,
        ..SearchOptions::default()
    };
    let groups = search_grouped(
        &[pa.clone(), pb.clone(), pa.clone()],
        "billet tempering Beta specific",
        &opts,
    );
    let ids: Vec<&str> = groups.iter().map(|g| g.domain.as_str()).collect();
    assert!(
        ids.contains(&"alpha-craft") && ids.contains(&"beta-craft"),
        "groups: {ids:?}"
    );

    // Retrieve renders canonical order with verbatim source quote, and never reads another pack.
    let text = render_retrieve(
        &pa,
        &["g-billet-tempering".into(), "g-ladle-skimming".into()],
    )
    .unwrap();
    assert!(
        text.contains("PRINCIPLE:")
            && text.contains("WHEN:")
            && text.contains("ARTIFACTS:")
            && text.contains("VERIFY:")
    );
    assert!(text.contains("Maintain furnace atmosphere and thermal gradient"));
    let err = render_retrieve(&pa, &["g-nonexistent".into()]);
    assert!(err.is_err());

    assert!(render_list(&pa, Some("thermal-control"))
        .unwrap()
        .contains("g-billet-tempering"));
    assert!(render_list(&pa, Some("nope")).is_err());
    assert!(render_index(&[pa.clone(), pb.clone()]).contains("theme: software"));
    assert!(
        render_show_principle(&pa, "thermal-control", "p-billet-tempering")
            .unwrap()
            .contains("core_guide: g-billet-tempering")
    );
}

fn compile_pack_bytes(d: &Domain) -> Vec<u8> {
    lucid_core::v6::encode_pack(d, "test-commit")
}

#[test]
fn binary_runtime_never_reads_source_tree_and_delivery_protects_foreign_skills() {
    let tmp = TempDir::new("binary-purity");
    let root = tmp.path().join("Domains");
    let d = compliant_domain("alpha-craft", "Alpha Craft");
    let _dir = write_domain_dir(&root, &d, true);

    // Pre-existing foreign directory with the same name is refused.
    let skills_root = tmp.path().join("skills");
    let foreign_dir = skills_root.join("alpha-craft");
    write(&foreign_dir.join("SKILL.md"), b"# User custom skill\n");
    write(&foreign_dir.join("user-data.txt"), b"keep me\n");
    let opts = InstallOptions {
        source_root: root.clone(),
        domains: vec!["alpha-craft".into()],
        updater: false,
        ..InstallOptions::default()
    };
    let err = install(&opts, std::slice::from_ref(&skills_root));
    assert!(err.is_err());
    assert!(fs::read_to_string(foreign_dir.join("user-data.txt")).unwrap() == "keep me\n");
    assert!(
        !foreign_dir.join("skill.pb").exists(),
        "partial pack written into foreign dir"
    );

    // Install cleanly to a fresh root, then delete the source tree completely.
    let clean_skills = tmp.path().join("clean-skills");
    let mut opts2 = opts.clone();
    opts2.router = true;
    opts2.updater = true;
    install(&opts2, std::slice::from_ref(&clean_skills)).unwrap();
    assert!(clean_skills.join("lucid/SKILL.md").is_file());
    assert!(clean_skills.join("lucid-updater/SKILL.md").is_file());

    fs::remove_dir_all(&root).unwrap();
    // Put a decoy Domains tree next to the skills root with garbage .textproto; runtime must ignore it.
    let decoy = clean_skills.join("Domains/alpha-craft");
    write(&decoy.join("DOMAIN.textproto"), b"garbage {{ not textproto");

    let packs = load_installed_packs(std::slice::from_ref(&clean_skills), false).unwrap();
    assert_eq!(packs.len(), 1);
    let hits = search_grouped(&packs, "crucible lining", &SearchOptions::default());
    assert!(!hits.is_empty() && hits[0].hits[0].guide_id == "g-crucible-lining");
    let out = render_retrieve(&packs[0], &["g-crucible-lining".into()]).unwrap();
    assert!(out.contains("Crucible lining procedure"));

    // Corrupt installed pack fails closed on load.
    write(
        &clean_skills.join("alpha-craft/skill.pb"),
        b"tampered-bytes",
    );
    assert!(load_installed_packs(std::slice::from_ref(&clean_skills), false).is_err());
}

#[test]
fn transaction_rolls_back_all_jobs_on_midway_failure() {
    let tmp = TempDir::new("txn-rollback");
    let a = tmp.path().join("a/SKILL.md");
    let b = tmp.path().join("b/SKILL.md");
    write(&a, b"original A");
    write(&b, b"original B");
    // Blocker is a regular file where a directory is needed for job 3.
    let blocker = tmp.path().join("blocker");
    write(&blocker, b"regular file");

    let jobs = vec![
        (a.clone(), b"modified A".to_vec()),
        (b.clone(), b"modified B".to_vec()),
        (
            blocker.join("child").join("SKILL.md"),
            b"never written".to_vec(),
        ),
    ];
    assert!(run_transaction(jobs, Vec::new()).is_err());
    assert_eq!(fs::read_to_string(&a).unwrap(), "original A");
    assert_eq!(fs::read_to_string(&b).unwrap(), "original B");
    assert_eq!(fs::read_to_string(&blocker).unwrap(), "regular file");
}

fn git(args: &[&str], cwd: &Path) {
    let out = Command::new("git")
        .arg("-c")
        .arg(format!(
            "core.hooksPath={}",
            cwd.join("nonexistent-hooks").display()
        ))
        .arg("-c")
        .arg("core.autocrlf=false")
        .arg("-c")
        .arg("core.eol=lf")
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("git binary available");
    assert!(
        out.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn updater_fetches_upstream_truth_checks_schema_gates_compiles_and_rolls_back_safely() {
    let tmp = TempDir::new("update");
    let upstream = tmp.path().join("upstream");
    fs::create_dir_all(&upstream).unwrap();
    git(&["init", "-b", "main", "--quiet"], &upstream);
    git(&["config", "user.name", "Test"], &upstream);
    git(&["config", "user.email", "test@example.com"], &upstream);

    // Write real Schema/lucid.proto bytes from this repo (LF exact).
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let proto_bytes = fs::read(repo_root.join("Schema/lucid.proto")).unwrap();
    assert_eq!(sha256_hex(&proto_bytes), lucid_core::v6::SCHEMA_HASH);
    write(&upstream.join("Schema/lucid.proto"), &proto_bytes);

    let domains_root = upstream.join("Domains");
    let d_a = compliant_domain("alpha-craft", "Alpha Craft");
    let d_b = compliant_domain("beta-craft", "Beta Craft v1");
    // Make d_b guide bodies differ from d_a so cross-domain L3.8 never trips.
    let mut d_b_fixed = d_b.clone();
    for (ci, c) in d_b_fixed.components.iter_mut().enumerate() {
        for (pi, p) in c.principles.iter_mut().enumerate() {
            for g in &mut p.guides {
                g.steps[0].instruction = format!("Run beta {ci} {pi} bespoke valve sequence");
                g.artifacts[0].body = format!(
                    "Before: beta {ci} {pi} curve drifted unrecorded.\nAfter: beta {ci} {pi} curve locked by operator note #{ci}-{pi}."
                );
            }
        }
    }
    write_domain_dir(&domains_root, &d_a, true);
    write_domain_dir(&domains_root, &d_b_fixed, true);

    git(&["add", "-A"], &upstream);
    git(&["commit", "--quiet", "-m", "v1"], &upstream);

    let skills_root = tmp.path().join("skills");
    let opts = InstallOptions {
        source_root: domains_root.clone(),
        domains: vec!["alpha-craft".into(), "beta-craft".into()],
        updater: false,
        router: false,
        ..InstallOptions::default()
    };
    install(&opts, std::slice::from_ref(&skills_root)).unwrap();

    // Add a foreign skill that update must never touch or remove.
    let foreign = skills_root.join("my-custom-skill");
    write(
        &foreign.join("SKILL.md"),
        b"---\nname: my-custom-skill\n---\nCustom\n",
    );
    write(&foreign.join("data.txt"), b"precious");

    // Upstream v2: change alpha title law scope phrase and delete beta-craft domain.
    let mut d_a_v2 = d_a.clone();
    d_a_v2.title = "Alpha Craft Updated Edition".into();
    write_domain_dir(&domains_root, &d_a_v2, true);
    fs::remove_dir_all(domains_root.join("beta-craft")).unwrap();
    git(&["add", "-A"], &upstream);
    git(&["commit", "--quiet", "-m", "v2"], &upstream);

    let u_opts = UpdateOptions {
        repo_url: upstream.to_string_lossy().replace('\\', "/"),
        git_ref: "main".to_string(),
        dry_run: false,
    };
    let report =
        update(&u_opts, std::slice::from_ref(&skills_root)).expect("update v2 should succeed");
    assert!(report.domain_ids.contains(&"alpha-craft".to_string()));
    assert!(
        !skills_root.join("beta-craft").exists(),
        "stale owned domain not removed"
    );

    let updated_bytes = fs::read(skills_root.join("alpha-craft/skill.pb")).unwrap();
    let updated_pack = decode_pack(&updated_bytes).unwrap();
    assert_eq!(updated_pack.title, "Alpha Craft Updated Edition");
    assert_eq!(
        fs::read_to_string(foreign.join("data.txt")).unwrap(),
        "precious"
    );

    // Schema mismatch upstream must refuse update and leave installed pack untouched.
    write(
        &upstream.join("Schema/lucid.proto"),
        b"syntax = \"proto3\";\n// incompatible schema\n",
    );
    git(&["add", "-A"], &upstream);
    git(&["commit", "--quiet", "-m", "bad schema"], &upstream);

    let err = update(&u_opts, std::slice::from_ref(&skills_root));
    assert!(err.is_err());
    assert_eq!(
        fs::read(skills_root.join("alpha-craft/skill.pb")).unwrap(),
        updated_bytes
    );
}

#[test]
fn compile_all_writes_packs_atomically_and_check_commands_report_limits() {
    let tmp = TempDir::new("compile-all");
    let root = tmp.path().join("Domains");
    let active = compliant_domain("alpha-craft", "Alpha Craft");
    let mut draft = compliant_domain("beta-craft", "Beta Craft");
    draft.status = DomainStatus::Draft;
    // Distinct guide bodies for draft vs active (draft excluded from cross-domain check, still good hygiene).
    for c in &mut draft.components {
        for p in &mut c.principles {
            for g in &mut p.guides {
                g.steps[0].instruction = format!("Draft-specific instruction {} {}", g.id, p.id);
            }
        }
    }
    write_domain_dir(&root, &active, true);
    write_domain_dir(&root, &draft, false);

    let out = tmp.path().join("out");
    let packs = compile_all(&root, &out, "c123").unwrap();
    assert_eq!(packs.len(), 2);
    assert!(out.join("alpha-craft.skill.pb").is_file());
    assert!(out.join("beta-craft.skill.pb").is_file());

    // Ban check: adding a .json file breaks compile before writing anything new.
    write(&root.join("alpha-craft/evals.json"), b"{}");
    let out2 = tmp.path().join("out2");
    assert!(compile_all(&root, &out2, "c123").is_err());
    assert!(!out2.join("alpha-craft.skill.pb").exists());

    // Pure-Rust prose check reports keepWhen/dropWhen and coverageLimit.
    let prose = tmp.path().join("sample.txt");
    write(
        &prose,
        b"Use seamless solutions here.\nLeverage synergy daily.\nClean imperative sentence.\n",
    );
    let report = run_check("prose", &prose).unwrap();
    let rendered = report.render();
    assert!(
        rendered.contains("keepWhen:")
            && rendered.contains("dropWhen:")
            && rendered.contains("coverageLimit:")
    );
    assert_eq!(report.findings.len(), 2);
    assert_eq!(report.findings[0].line, 1);
    assert_eq!(report.findings[1].line, 2);

    // Pack check validates compiled binary integrity.
    let good_pack = out.join("alpha-craft.skill.pb");
    assert!(run_check("pack", &good_pack).unwrap().findings.is_empty());
    let bad_pack = tmp.path().join("bad.skill.pb");
    write(&bad_pack, b"broken");
    assert_eq!(run_check("pack", &bad_pack).unwrap().findings.len(), 1);
}
