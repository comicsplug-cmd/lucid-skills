use std::path::PathBuf;

fn proto_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("Schema/lucid.proto")
}

fn v7_proto_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("Schema/lucid-v7.proto")
}

#[test]
fn checked_in_generated_code_matches_schema_byte_for_byte() {
    let bytes = std::fs::read(proto_path()).expect("read Schema/lucid.proto");
    let generated = lucid_codegen::generate_rust(&bytes).expect("generate rust");
    let checked_in = include_str!("../src/v6/generated.rs");
    assert_eq!(
        generated, checked_in,
        "Schema/lucid.proto and core/src/v6/generated.rs are out of sync; run `cargo run -p lucid-codegen -- --write`"
    );
}

#[test]
fn schema_hash_is_sha256_of_exact_proto_bytes() {
    let bytes = std::fs::read(proto_path()).unwrap();
    let hex = lucid_core::sha256::sha256_hex(&bytes);
    assert_eq!(lucid_core::v6::SCHEMA_HASH, hex);
}

#[test]
fn parser_and_generator_reject_unsupported_or_invalid_schema() {
    // map fields banned for canonical determinism
    let bad_map = r#"
        syntax = "proto3";
        package t;
        message M { map<string, string> kv = 1; }
    "#;
    assert!(lucid_codegen::generate_rust(bad_map.as_bytes()).is_err());

    // proto3 enum first value must be zero
    let bad_enum = r#"
        syntax = "proto3";
        package t;
        enum E { E_ONE = 1; }
        message M { E e = 1; }
    "#;
    assert!(lucid_codegen::generate_rust(bad_enum.as_bytes()).is_err());

    // recursive value-typed messages rejected
    let recursive = r#"
        syntax = "proto3";
        package t;
        message A { B b = 1; }
        message B { A a = 1; }
    "#;
    assert!(lucid_codegen::generate_rust(recursive.as_bytes()).is_err());

    // duplicate field numbers rejected
    let dup_field = r#"
        syntax = "proto3";
        package t;
        message M { string a = 1; string b = 1; }
    "#;
    assert!(lucid_codegen::generate_rust(dup_field.as_bytes()).is_err());

    // unknown field type rejected
    let unknown_ty = r#"
        syntax = "proto3";
        package t;
        message M { Missing x = 1; }
    "#;
    assert!(lucid_codegen::generate_rust(unknown_ty.as_bytes()).is_err());

    // enum value names must follow the ENUM_TYPE_ prefix convention
    let bad_prefix = r#"
        syntax = "proto3";
        package t;
        enum Kind { WRONG_ONE = 0; }
    "#;
    assert!(lucid_codegen::generate_rust(bad_prefix.as_bytes()).is_err());
}

#[test]
fn integer_literals_and_strict_unknown_fields_work_in_textproto() {
    use lucid_core::textproto::{Record, Value};
    let mut r = Record::parse("a: 42 b: -7").unwrap();
    assert_eq!(r.fields[0].1, Value::Int(42));
    assert_eq!(r.take_uint32("a").unwrap(), Some(42));
    assert!(r.take_uint32("b").is_err());
}

#[test]
fn v7_generated_code_matches_schema_byte_for_byte() {
    let bytes = std::fs::read(v7_proto_path()).expect("read Schema/lucid-v7.proto");
    let generated = lucid_framework_codegen::generate_v7(&bytes).expect("generate v7 rust");
    let checked_in = include_str!("../src/v7/generated.rs");
    assert_eq!(
        generated, checked_in,
        "Schema/lucid-v7.proto and core/src/v7/generated.rs are out of sync; run `cargo run -p lucid-framework-codegen -- --write`"
    );
}

#[test]
fn v7_schema_hash_is_sha256_of_exact_proto_bytes() {
    let bytes = std::fs::read(v7_proto_path()).unwrap();
    let hex = lucid_framework_codegen::schema_hash(&bytes);
    assert_eq!(lucid_core::v7::SCHEMA_HASH, hex);
}

#[test]
fn v7_and_v6_schema_hashes_differ() {
    // The two schemas must never collide, or a v6 pack would load as v7.
    assert_ne!(lucid_core::v6::SCHEMA_HASH, lucid_core::v7::SCHEMA_HASH);
}
