use lucid_core::v6::compile::compile_domain_dir;
use lucid_core::v6::gate::{check_corpus, check_domain_dir};
use lucid_core::v6::store::{domain_dirs, find_banned_files, load_all};
use lucid_core::v6::DomainStatus;
use std::path::{Path, PathBuf};

fn domains_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("Domains")
}

#[test]
fn all_domains_load_from_flat_v6_store_and_pass_l1_l2() {
    let root = domains_root();
    assert!(
        !root.join("draft").exists(),
        "Domains/draft/ must be flattened by L2 migration"
    );
    let dirs = domain_dirs(&root).unwrap();
    let domains = load_all(&root).unwrap();
    assert_eq!(
        domains.len(),
        59,
        "expected 59 flat domains (active grows during L6 rollout, remainder draft)"
    );
    assert_eq!(dirs.len(), domains.len());

    let (_, issues) = check_corpus(&root, true, true);
    assert!(
        issues.is_empty(),
        "v6 L1/L2 corpus gate failed:\n{:#?}",
        issues.iter().take(20).collect::<Vec<_>>()
    );

    let active = domains
        .iter()
        .filter(|d| d.status == DomainStatus::Active)
        .count();
    let draft = domains
        .iter()
        .filter(|d| d.status == DomainStatus::Draft)
        .count();
    assert_eq!(active + draft, 59, "every domain is either active or draft");
    assert!(
        active >= 7,
        "at least the 7 L4/L5 promoted domains remain active"
    );
    for foundation in [
        "natural-language",
        "design",
        "system-design",
        "programming",
        "rust",
        "ai-engineering",
        "art-history",
    ] {
        let found = domains
            .iter()
            .find(|d| d.id == foundation)
            .unwrap_or_else(|| panic!("{foundation} missing"));
        assert_eq!(
            found.status,
            DomainStatus::Active,
            "{foundation} must remain active L1-L4"
        );
    }
}

#[test]
fn every_domain_compiles_to_a_lossless_deterministic_pack() {
    let root = domains_root();
    for dir in domain_dirs(&root).unwrap() {
        let id = dir.file_name().unwrap().to_str().unwrap().to_string();
        let (name1, bytes1) = compile_domain_dir(&dir, "test").unwrap();
        let (name2, bytes2) = compile_domain_dir(&dir, "test").unwrap();
        assert_eq!(name1, id);
        assert_eq!(name2, id);
        assert_eq!(bytes1, bytes2, "non-deterministic pack for {id}");
        let decoded = lucid_core::v6::decode_pack(&bytes1).unwrap();
        assert_eq!(decoded.id, id);
        let issues = check_domain_dir(&dir, true, true);
        assert!(issues.is_empty(), "{id} issues: {issues:?}");
    }
}

#[test]
fn migrated_corpus_preserves_evidence_and_artifacts() {
    let root = domains_root();
    let domains = load_all(&root).unwrap();
    let active = domains
        .iter()
        .find(|d| d.id == "design")
        .expect("design domain present");
    assert_eq!(active.status, DomainStatus::Active);
    assert!(!active.components.is_empty());
    assert!(!active.standards.is_empty() || !active.practitioner_notes.is_empty());
    for d in &domains {
        for c in &d.components {
            assert!(!c.principles.is_empty(), "{}/{} empty", d.id, c.id);
            assert!(c.principles.iter().any(|p| p.id == c.entry_principle));
            for p in &c.principles {
                assert_eq!(p.guides.iter().filter(|g| g.variant.is_empty()).count(), 1);
                assert!(
                    !p.evidence.is_empty(),
                    "{}/{}/{} no evidence",
                    d.id,
                    c.id,
                    p.id
                );
                for ev in &p.evidence {
                    assert!(d.source(&ev.source_id).is_some());
                    assert!(!ev.relevance.trim().is_empty());
                }
                for g in &p.guides {
                    assert_eq!(g.principle_id, p.id);
                    assert!(!g.steps.is_empty(), "{} steps empty", g.id);
                    assert!(!g.verify.is_empty(), "{} verify empty", g.id);
                    for s in &g.sources {
                        assert!(p.evidence.iter().any(|e| &e.source_id == s));
                    }
                }
            }
        }
    }
}

#[test]
fn domains_tree_has_no_banned_files_or_legacy_manifests() {
    let root = domains_root();
    let banned = find_banned_files(&root).unwrap();
    assert!(banned.is_empty(), "banned files: {banned:?}");
    let skill_textprotos: Vec<PathBuf> = walk_files(&root)
        .into_iter()
        .filter(|p| p.file_name().and_then(|n| n.to_str()) == Some("SKILL.textproto"))
        .collect();
    assert!(
        skill_textprotos.is_empty(),
        "legacy SKILL.textproto files remain: {skill_textprotos:?}"
    );
}

fn walk_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.is_dir() {
                out.extend(walk_files(&p));
            } else {
                out.push(p);
            }
        }
    }
    out
}
