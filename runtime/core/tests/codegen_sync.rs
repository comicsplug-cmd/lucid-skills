use std::path::PathBuf;

/// Generate Rust for the shipped schema against the v1 runtime module.
fn generate_for_test(bytes: &[u8]) -> Result<String, String> {
    lucid_codegen::generate_rust_for_schema(bytes, "schema/lucid.proto", "v1")
}

fn proto_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .expect("runtime/core is two levels below repo root")
        .join("schema/lucid.proto")
}

#[test]
fn parser_and_generator_reject_unsupported_or_invalid_schema() {
    // map fields banned for canonical determinism
    let bad_map = r#"
        syntax = "proto3";
        package t;
        message M { map<string, string> kv = 1; }
    "#;
    assert!(generate_for_test(bad_map.as_bytes()).is_err());

    // proto3 enum first value must be zero
    let bad_enum = r#"
        syntax = "proto3";
        package t;
        enum E { E_ONE = 1; }
        message M { E e = 1; }
    "#;
    assert!(generate_for_test(bad_enum.as_bytes()).is_err());

    // recursive value-typed messages rejected
    let recursive = r#"
        syntax = "proto3";
        package t;
        message A { B b = 1; }
        message B { A a = 1; }
    "#;
    assert!(generate_for_test(recursive.as_bytes()).is_err());

    // duplicate field numbers rejected
    let dup_field = r#"
        syntax = "proto3";
        package t;
        message M { string a = 1; string b = 1; }
    "#;
    assert!(generate_for_test(dup_field.as_bytes()).is_err());

    // unknown field type rejected
    let unknown_ty = r#"
        syntax = "proto3";
        package t;
        message M { Missing x = 1; }
    "#;
    assert!(generate_for_test(unknown_ty.as_bytes()).is_err());

    // enum value names must follow the ENUM_TYPE_ prefix convention
    let bad_prefix = r#"
        syntax = "proto3";
        package t;
        enum Kind { WRONG_ONE = 0; }
    "#;
    assert!(generate_for_test(bad_prefix.as_bytes()).is_err());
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
fn checked_in_generated_code_matches_schema_byte_for_byte() {
    let bytes = std::fs::read(proto_path()).expect("read schema/lucid.proto");
    let generated = generate_for_test(&bytes).expect("generate rust");
    let checked_in = include_str!("../src/v1/generated.rs");
    assert_eq!(
        generated, checked_in,
        "schema/lucid.proto and core/src/v1/generated.rs are out of sync; run `cargo run -p lucid-framework-codegen -- --write`"
    );
}

#[test]
fn schema_hash_is_sha256_of_exact_proto_bytes() {
    let bytes = std::fs::read(proto_path()).unwrap();
    let hex = lucid_framework_codegen::schema_hash(&bytes);
    assert_eq!(lucid_core::v1::SCHEMA_HASH, hex);
}
