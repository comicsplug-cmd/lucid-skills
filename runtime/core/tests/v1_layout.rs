//! Verify the layered v1 repository layout and machine-readable specs.

use lucid_core::textproto::Record;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .expect("runtime/core is two levels below repo root")
        .to_path_buf()
}

#[test]
fn all_spec_records_parse_as_textproto() {
    let root = repo_root();
    for rel in [
        "criteria/invariant-structure.textproto",
        "schema/lucid.proto", // checked by codegen test, not textproto
        "spec/v1.textproto",
        "catalog/substrates.textproto",
        "catalog/frameworks.textproto",
    ] {
        if rel.ends_with(".proto") {
            continue;
        }
        let text = std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
        Record::parse(&text).unwrap_or_else(|e| panic!("{rel}: {e}"));
    }
}

#[test]
fn criteria_encodes_all_stages() {
    let text = std::fs::read_to_string(repo_root().join("criteria/invariant-structure.textproto"))
        .expect("read criteria");
    let mut r = Record::parse(&text).unwrap();
    assert_eq!(
        r.take_string("magic").unwrap().unwrap(),
        "lucid.criteria.v1"
    );
    let stage2 = r
        .take_repeated_message("stage2_qualification_tests")
        .unwrap();
    assert_eq!(stage2.len(), 7);
    let stage3 = r.take_repeated_message("stage3_exclusion_vetoes").unwrap();
    assert_eq!(stage3.len(), 4);
    let stage4 = r.take_repeated_message("stage4_verdict_types").unwrap();
    assert_eq!(stage4.len(), 5);
    let steps = r.take_repeated_message("procedure_step").unwrap();
    assert_eq!(steps.len(), 7);
}

#[test]
fn substrate_catalog_covers_all_36_frameworks_exactly_once() {
    let root = repo_root();
    let text = std::fs::read_to_string(root.join("catalog/substrates.textproto")).unwrap();
    let mut r = Record::parse(&text).unwrap();
    let substrates = r.take_repeated_message("substrate").unwrap();
    assert_eq!(substrates.len(), 6);
    let mut listed = BTreeSet::new();
    for mut s in substrates {
        let ids = s.take_repeated_string("frameworks").unwrap();
        for id in ids {
            assert!(
                listed.insert(id.clone()),
                "duplicate framework '{id}' in substrate catalog"
            );
            assert!(
                root.join("frameworks")
                    .join(&id)
                    .join("FRAMEWORK.textproto")
                    .is_file(),
                "substrate catalog names missing framework '{id}'"
            );
        }
    }
    assert_eq!(listed.len(), 36);
}

#[test]
fn framework_catalog_matches_corpus() {
    let root = repo_root();
    let text = std::fs::read_to_string(root.join("catalog/frameworks.textproto")).unwrap();
    let mut r = Record::parse(&text).unwrap();
    let entries = r.take_repeated_message("entry").unwrap();
    assert_eq!(entries.len(), 36);
    let mut ids = BTreeSet::new();
    for mut e in entries {
        let id = e.take_string("framework_id").unwrap().unwrap();
        assert!(ids.insert(id.clone()), "duplicate catalog entry '{id}'");
        assert!(root
            .join("frameworks")
            .join(&id)
            .join("FRAMEWORK.textproto")
            .is_file());
    }
    for dir in std::fs::read_dir(root.join("frameworks")).unwrap() {
        let dir = dir.unwrap().path();
        if dir.join("FRAMEWORK.textproto").is_file() {
            let id = dir.file_name().unwrap().to_str().unwrap();
            assert!(ids.contains(id), "framework '{id}' missing from catalog");
        }
    }
}
