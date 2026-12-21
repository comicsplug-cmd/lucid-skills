use lucid_core::gate::validate;
use lucid_core::store::{find_banned_files, load_all, load_domain};
use lucid_core::wire::{decode_skill, encode_skill};
use std::path::PathBuf;

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("Domains")
}

#[test]
fn loads_domain_tree_from_folders() {
    let root = fixture_root();
    let skill = load_domain(&root.join("cli")).unwrap();
    assert_eq!(skill.domain, "cli");
    assert_eq!(skill.components.len(), 1);
    let c = &skill.components[0];
    assert_eq!(c.id, "arguments");
    let p = &c.principles[0];
    assert_eq!(p.id, "never-prompt-in-scripts");
    assert_eq!(p.guides.len(), 1);
    assert_eq!(p.standards.len(), 1);
    assert_eq!(p.standards[0].id, "clig-guidelines");
    assert!(p.practitioner_notes.is_empty());
}

#[test]
fn loaded_domain_passes_gate() {
    let skill = load_domain(&fixture_root().join("cli")).unwrap();
    let issues = validate(&skill);
    assert!(issues.is_empty(), "unexpected issues: {issues:?}");
}

#[test]
fn loaded_domain_roundtrips_through_wire() {
    let skill = load_domain(&fixture_root().join("cli")).unwrap();
    let bytes = encode_skill(&skill);
    let back = decode_skill(&bytes).unwrap();
    assert_eq!(skill, back);
}

#[test]
fn load_all_reads_every_domain_folder() {
    let all = load_all(&fixture_root()).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].domain, "cli");
}

#[test]
fn gate_rejects_broken_reference_and_empty_fields() {
    let mut skill = load_domain(&fixture_root().join("cli")).unwrap();
    let p = &mut skill.components[0].principles[0];
    p.guides[0].sources = vec!["missing-source".into()];
    p.standards.clear();
    p.practitioner_notes.clear();
    p.law.clear();
    let issues = validate(&skill);
    let joined = issues
        .iter()
        .map(|i| i.message.clone())
        .collect::<Vec<_>>()
        .join(" | ");
    assert!(joined.contains("unknown source 'missing-source'"));
    assert!(joined.contains("no standard and no practitioner's note"));
    assert!(joined.contains("law is empty"));
}

#[test]
fn gate_allows_guide_without_code() {
    let mut skill = load_domain(&fixture_root().join("cli")).unwrap();
    let g = &mut skill.components[0].principles[0].guides[0];
    g.code.clear();
    let issues = validate(&skill);
    assert!(issues.is_empty(), "unexpected issues: {issues:?}");
}

#[test]
fn gate_rejects_guide_without_steps_or_verify() {
    let mut skill = load_domain(&fixture_root().join("cli")).unwrap();
    let g = &mut skill.components[0].principles[0].guides[0];
    g.verify.clear();
    g.steps.clear();
    let issues = validate(&skill);
    assert_eq!(issues.len(), 2, "{issues:?}");
}

#[test]
fn gate_rejects_empty_code_block_body() {
    let mut skill = load_domain(&fixture_root().join("cli")).unwrap();
    let g = &mut skill.components[0].principles[0].guides[0];
    g.code.push(lucid_core::CodeBlock {
        language: "rust".into(),
        body: "   ".into(),
    });
    let issues = validate(&skill);
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert!(issues[0].message.contains("code block body is empty"));
}

#[test]
fn fixture_tree_has_no_json_files() {
    let banned = find_banned_files(&fixture_root()).unwrap();
    assert!(banned.is_empty(), "banned files: {banned:?}");
}
