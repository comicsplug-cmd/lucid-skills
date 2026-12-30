//! Pure safe Rust generator for the v1 invariant-structure framework model.
//! Delegates parsing and code emission to `lucid-codegen`, which is schema
//! agnostic, so the codec surface stays single-sourced.

#[allow(dead_code)]
#[path = "../../../core/src/sha256.rs"]
mod sha256;

pub const V1_SCHEMA_LABEL: &str = "schema/lucid.proto";
pub const V1_RUNTIME_MODULE: &str = "v1";

/// Generate `runtime/core/src/v1/generated.rs` contents from raw `lucid.proto` bytes.
pub fn generate_v1(proto_bytes: &[u8]) -> Result<String, String> {
    lucid_codegen::generate_rust_for_schema(proto_bytes, V1_SCHEMA_LABEL, V1_RUNTIME_MODULE)
}

/// SHA-256 of the exact schema bytes. Embedded into generated packs so a pack
/// produced by one schema version is rejected by a binary built against another.
pub fn schema_hash(proto_bytes: &[u8]) -> String {
    sha256::sha256_hex(proto_bytes)
}
