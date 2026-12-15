//! Token counting (cl100k_base) used by the payload budgets (FORMAT.md §6).

use std::sync::OnceLock;

/// Number of cl100k_base tokens in `s` (ordinary encoding, no special tokens).
pub fn tok(s: &str) -> usize {
    static ENC: OnceLock<tiktoken_rs::CoreBPE> = OnceLock::new();
    let bpe = ENC.get_or_init(|| tiktoken_rs::cl100k_base().expect("cl100k_base encoding"));
    bpe.encode_ordinary(s).len()
}
