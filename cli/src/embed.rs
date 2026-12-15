//! Accessors over the corpus blob embedded at build time.

use lucid_core::pack::{unpack, Payloads, RoutingMeta};
use std::sync::OnceLock;

pub static BLOB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/corpus.bin"));

pub struct Corpus {
    pub meta: RoutingMeta,
    pub payloads: Payloads,
    pub hash: String,
}

pub fn corpus() -> &'static Corpus {
    static C: OnceLock<Corpus> = OnceLock::new();
    C.get_or_init(|| {
        let up = unpack(BLOB).expect("embedded corpus blob is sealed at build time");
        Corpus {
            meta: up.meta,
            payloads: up.payloads,
            hash: up.hash,
        }
    })
}

pub fn short_hash() -> String {
    corpus().hash.chars().take(12).collect()
}

pub fn version_line() -> String {
    format!(
        "lucid {} (corpus {})",
        env!("CARGO_PKG_VERSION"),
        short_hash()
    )
}
