//! Pure safe Rust proto3 schema -> Lucid Rust model/wire/textproto generator.
//! No external crates, no `protoc` binary required.

mod gen;
mod proto;

#[allow(dead_code)]
#[path = "../../../core/src/sha256.rs"]
mod sha256;

pub use gen::generate_rust_for;
pub use proto::{parse_proto, Schema};

/// Generate `core/src/v6/generated.rs` contents from raw `lucid.proto` bytes.
pub fn generate_rust(proto_bytes: &[u8]) -> Result<String, String> {
    let src = std::str::from_utf8(proto_bytes)
        .map_err(|e| format!("lucid.proto is not valid UTF-8: {e}"))?;
    let schema = proto::parse_proto(src)?;
    let schema_hash = sha256::sha256_hex(proto_bytes);
    gen::generate_rust_inner(&schema, &schema_hash)
}

/// Generate Rust for an arbitrary schema against a named runtime module.
/// `schema_label` is written into the generated header; `runtime_module` is the
/// `core/src/...` module that provides the shared wire/textproto helpers.
pub fn generate_rust_for_schema(
    proto_bytes: &[u8],
    schema_label: &str,
    runtime_module: &str,
) -> Result<String, String> {
    let src = std::str::from_utf8(proto_bytes)
        .map_err(|e| format!("{schema_label} is not valid UTF-8: {e}"))?;
    let schema = proto::parse_proto(src)?;
    let schema_hash = sha256::sha256_hex(proto_bytes);
    gen::generate_rust_for(&schema, &schema_hash, schema_label, runtime_module)
}
