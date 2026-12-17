#![forbid(unsafe_code)]
//! Lucid content store: JSONL records, the payload compiler (FORMAT.md), gate v2
//! (FORMAT.md §6), and the packed embedded corpus.

pub mod compile;
pub mod domains;
pub mod gate;
pub mod pack;
pub mod store;
pub mod token;
