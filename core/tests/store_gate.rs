use lucid_core::gate::{validate, validate_corpus};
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
    assert_eq!(p.standards, vec!["clig-guidelines"]);
    assert_eq!(p.practitioner_notes, vec!["clig-exit-code-case"]);
    assert_eq!(skill.standards.len(), 1);
    assert_eq!(skill.standards[0].id, "clig-guidelines");
    assert_eq!(skill.practitioner_notes.len(), 1);
    assert_eq!(skill.practitioner_notes[0].id, "clig-exit-code-case");
    assert_eq!(skill.code_languages, vec!["rust"]);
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
    p.standards = vec!["missing-source".into()];
    p.practitioner_notes.clear();
    p.law.clear();
    let issues = validate(&skill);
    let joined = issues
        .iter()
        .map(|i| i.message.clone())
        .collect::<Vec<_>>()
        .join(" | ");
    assert!(
        joined.contains("standards references unknown source 'missing-source'"),
        "{joined}"
    );
    assert!(
        joined.contains("no standard and no practitioner's note"),
        "{joined}"
    );
    assert!(joined.contains("law is empty"), "{joined}");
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
fn gate_rejects_two_guides_on_one_principle() {
    let mut skill = load_domain(&fixture_root().join("cli")).unwrap();
    let mut extra = skill.components[0].principles[0].guides[0].clone();
    extra.id = "second-guide".into();
    extra.title = "A second instruction".into();
    skill.components[0].principles[0].guides.push(extra);
    let issues = validate(&skill);
    let joined = issues
        .iter()
        .map(|i| i.message.clone())
        .collect::<Vec<_>>()
        .join(" | ");
    assert!(joined.contains("exactly one is required"), "{joined}");
}

#[test]
fn gate_rejects_duplicate_guide_id_in_domain() {
    let mut skill = load_domain(&fixture_root().join("cli")).unwrap();
    let extra = skill.components[0].principles[0].guides[0].clone();
    skill.components[0].principles[0].guides.push(extra);
    let issues = validate(&skill);
    let joined = issues
        .iter()
        .map(|i| i.message.clone())
        .collect::<Vec<_>>()
        .join(" | ");
    assert!(joined.contains("duplicate guide id in domain"), "{joined}");
}

#[test]
fn corpus_gate_rejects_reused_guide_id_and_duplicate_body() {
    let a = load_domain(&fixture_root().join("cli")).unwrap();
    let mut b = a.clone();
    b.domain = "other".into();
    let issues = validate_corpus(&[a.clone(), b.clone()]);
    let joined = issues
        .iter()
        .map(|i| i.message.clone())
        .collect::<Vec<_>>()
        .join(" | ");
    assert!(
        joined.contains("guide id 'never-prompt-in-scripts-guide' is already used"),
        "{joined}"
    );
    assert!(joined.contains("duplicate guide body"), "{joined}");

    let mut c = a.clone();
    c.domain = "other".into();
    c.components[0].principles[0].guides[0].id = "renamed-guide".into();
    let issues = validate_corpus(&[a, c]);
    let joined = issues
        .iter()
        .map(|i| i.message.clone())
        .collect::<Vec<_>>()
        .join(" | ");
    assert!(joined.contains("duplicate guide body"), "{joined}");
}

#[test]
fn gate_rejects_placeholder_ids() {
    let mut skill = load_domain(&fixture_root().join("cli")).unwrap();
    skill.components[0].principles[0].id = "example-cli".into();
    skill.standards[0].id = "example-source".into();
    let issues = validate(&skill);
    let joined = issues
        .iter()
        .map(|i| i.message.clone())
        .collect::<Vec<_>>()
        .join(" | ");
    assert!(joined.contains("principle id is a placeholder"), "{joined}");
    assert!(
        joined.contains("source id 'example-source' is a placeholder"),
        "{joined}"
    );
}

#[test]
fn gate_rejects_undeclared_code_language() {
    let mut skill = load_domain(&fixture_root().join("cli")).unwrap();
    skill.code_languages.clear();
    let issues = validate(&skill);
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert!(issues[0].message.contains("not declared in code_languages"));

    let mut skill = load_domain(&fixture_root().join("cli")).unwrap();
    skill.components[0].principles[0].guides[0].code[0].language = "python".into();
    let issues = validate(&skill);
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert!(issues[0].message.contains("'python' is not declared"));
}

#[test]
fn gate_rejects_duplicate_source_id_across_store_kinds() {
    let mut skill = load_domain(&fixture_root().join("cli")).unwrap();
    let copy = skill.standards[0].clone();
    skill.practitioner_notes.push(copy);
    let issues = validate(&skill);
    let joined = issues
        .iter()
        .map(|i| i.message.clone())
        .collect::<Vec<_>>()
        .join(" | ");
    assert!(
        joined.contains("duplicate practitioner note id 'clig-guidelines'"),
        "{joined}"
    );
}

#[test]
fn gate_rejects_duplicate_source_body_under_two_ids() {
    let mut skill = load_domain(&fixture_root().join("cli")).unwrap();
    let mut copy = skill.standards[0].clone();
    copy.id = "clig-guidelines-copy".into();
    skill.standards.push(copy);
    let issues = validate(&skill);
    let joined = issues
        .iter()
        .map(|i| i.message.clone())
        .collect::<Vec<_>>()
        .join(" | ");
    assert!(joined.contains("duplicate source body"), "{joined}");
}

#[test]
fn load_rejects_missing_source_path() {
    let root = fixture_root().join("cli");
    let mut skill = load_domain(&root).unwrap();
    skill.practitioner_notes[0].path = "Practitioner-Notes/missing.html".into();
    assert_eq!(
        skill.practitioner_notes[0].path,
        "Practitioner-Notes/missing.html"
    );
    // Loading from disk catches a missing file; exercise the same rule by loading a copy.
    let tmp = std::env::temp_dir().join(format!("lucid-missing-path-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let dest = tmp.join("cli");
    copy_dir(&root, &dest);
    let bad = dest.join("SKILL.textproto");
    assert!(bad.is_file());
    std::fs::remove_file(dest.join("Practitioner-Notes/clig-exit-code-case.html")).unwrap();
    let err = load_domain(&dest).unwrap_err();
    assert!(err.to_string().contains("does not exist"), "{err}");
    let _ = std::fs::remove_dir_all(&tmp);
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn fixture_tree_has_no_json_files() {
    let banned = find_banned_files(&fixture_root()).unwrap();
    assert!(banned.is_empty(), "banned files: {banned:?}");
}
