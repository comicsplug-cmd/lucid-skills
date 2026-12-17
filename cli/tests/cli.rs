use lucid::install::{install, update, ROUTER_SKILL, UPDATER_SKILL};
use lucid::router::{best_domain, route};
use lucid_core::store::load_all;
use std::fs;
use std::path::PathBuf;

fn fixture_domains() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("core")
        .join("tests")
        .join("fixtures")
        .join("Domains")
}

fn temp_root(tag: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("lucid-test-{}-{tag}", std::process::id()));
    p
}

#[test]
fn route_selects_domain_and_principle() {
    let skills = load_all(&fixture_domains()).unwrap();
    let hits = route(&skills, "my command hangs waiting for input in a script");
    assert!(!hits.is_empty());
    assert_eq!(best_domain(&hits), Some("cli"));
    assert_eq!(hits[0].principle, "Never Prompt in Scripts");
    assert!(hits[0].guide.is_some());
}

#[test]
fn route_returns_empty_for_unrelated_query() {
    let skills = load_all(&fixture_domains()).unwrap();
    let hits = route(&skills, "photosynthesis chloroplast");
    assert!(hits.is_empty());
}

#[test]
fn install_writes_domain_skill_router_and_single_updater() {
    let skills = load_all(&fixture_domains()).unwrap();
    let root = temp_root("install");
    let written = install(&skills, &root, false).unwrap();
    assert!(root.join("cli").join("SKILL.md").is_file());
    assert!(root.join("cli").join("skill.pb").is_file());
    assert!(root.join(ROUTER_SKILL).join("SKILL.md").is_file());
    assert!(root.join(UPDATER_SKILL).join("SKILL.md").is_file());
    let entries: Vec<String> = fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    let updaters = entries
        .iter()
        .filter(|n| n.to_ascii_lowercase().contains("updater"))
        .count();
    assert_eq!(
        updaters, 1,
        "only one updater skill is allowed: {entries:?}"
    );
    let domain_skill = fs::read_to_string(root.join("cli").join("SKILL.md")).unwrap();
    assert!(domain_skill.contains("name: cli"));
    assert!(domain_skill.contains("Never Prompt in Scripts"));
    let updater = fs::read_to_string(root.join(UPDATER_SKILL).join("SKILL.md")).unwrap();
    assert!(updater.contains("all installed Lucid skills at one time"));
    assert_eq!(written.len(), 4);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn update_replaces_owned_skills_and_keeps_foreign_skills() {
    let skills = load_all(&fixture_domains()).unwrap();
    let root = temp_root("update");
    install(&skills, &root, false).unwrap();
    // Stale owned skill from an older install.
    let stale = root.join("old-domain");
    fs::create_dir_all(&stale).unwrap();
    fs::write(
        stale.join("SKILL.md"),
        "---\nname: old-domain\nlucid: domain\n---\n",
    )
    .unwrap();
    // Foreign skill must stay.
    let foreign = root.join("foreign-skill");
    fs::create_dir_all(&foreign).unwrap();
    fs::write(foreign.join("SKILL.md"), "---\nname: foreign-skill\n---\n").unwrap();

    let report = update(&skills, &root, false).unwrap();
    assert!(!stale.exists());
    assert!(foreign.is_dir());
    assert_eq!(report.removed.len(), 1);
    assert!(root.join("cli").join("skill.pb").is_file());
    assert!(root.join(UPDATER_SKILL).join("SKILL.md").is_file());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn update_dry_run_removes_nothing() {
    let skills = load_all(&fixture_domains()).unwrap();
    let root = temp_root("update-dry");
    install(&skills, &root, false).unwrap();
    let stale = root.join("old-domain");
    fs::create_dir_all(&stale).unwrap();
    fs::write(
        stale.join("SKILL.md"),
        "---\nname: old-domain\nlucid: domain\n---\n",
    )
    .unwrap();
    let report = update(&skills, &root, true).unwrap();
    assert!(stale.is_dir());
    assert_eq!(report.removed.len(), 1);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn install_dry_run_writes_nothing() {
    let skills = load_all(&fixture_domains()).unwrap();
    let root = temp_root("dryrun");
    let written = install(&skills, &root, true).unwrap();
    assert!(!root.exists());
    assert_eq!(written.len(), 4);
}
