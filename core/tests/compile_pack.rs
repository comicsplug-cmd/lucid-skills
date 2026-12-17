use lucid_core::compile::{compile_all, compile_skill};
use lucid_core::pack::{decode_corpus, encode_corpus, SCHEMA_VERSION};
use lucid_core::store::load_domain;
use std::path::PathBuf;

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("Domains")
}

#[test]
fn compile_skill_returns_canonical_bytes() {
    let skill = load_domain(&fixture_root().join("cli")).unwrap();
    let a = compile_skill(&skill).unwrap();
    let b = compile_skill(&skill).unwrap();
    assert_eq!(a, b);
    let back = lucid_core::wire::decode_skill(&a).unwrap();
    assert_eq!(skill, back);
}

#[test]
fn compile_rejects_ungated_skill() {
    let mut skill = load_domain(&fixture_root().join("cli")).unwrap();
    skill.components.clear();
    let err = compile_skill(&skill).unwrap_err();
    assert!(err.to_string().contains("domain has no components"));
}

#[test]
fn compile_all_reads_tree_and_packs() {
    let compiled = compile_all(&fixture_root()).unwrap();
    assert_eq!(compiled.len(), 1);
    assert_eq!(compiled[0].0, "cli");
    let skill = load_domain(&fixture_root().join("cli")).unwrap();
    let packed = encode_corpus(std::slice::from_ref(&skill));
    let (version, skills) = decode_corpus(&packed).unwrap();
    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(skills, vec![skill]);
}

#[test]
fn corpus_encoding_is_order_independent() {
    let a = load_domain(&fixture_root().join("cli")).unwrap();
    let mut b = a.clone();
    b.domain = "zzz".into();
    let x = encode_corpus(&[a.clone(), b.clone()]);
    let y = encode_corpus(&[b, a]);
    assert_eq!(x, y);
}
