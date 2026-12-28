//! Pure safe Rust generator for the v7 substrate-framework model.
//! Delegates parsing and code emission to `lucid-codegen`, which is schema
//! agnostic, so the v6 and v7 codec surfaces stay single-sourced.

#[allow(dead_code)]
#[path = "../../../core/src/sha256.rs"]
mod sha256;

pub const V7_SCHEMA_LABEL: &str = "Schema/lucid-v7.proto";
pub const V7_RUNTIME_MODULE: &str = "v7";

/// Generate `core/src/v7/generated.rs` contents from raw `lucid-v7.proto` bytes.
pub fn generate_v7(proto_bytes: &[u8]) -> Result<String, String> {
    lucid_codegen::generate_rust_for_schema(proto_bytes, V7_SCHEMA_LABEL, V7_RUNTIME_MODULE)
}

/// SHA-256 of the exact schema bytes. Embedded into generated packs so a pack
/// produced by one schema version is rejected by a binary built against another.
pub fn schema_hash(proto_bytes: &[u8]) -> String {
    sha256::sha256_hex(proto_bytes)
}
