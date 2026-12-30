#![forbid(unsafe_code)]

pub mod error;
pub mod sha256;
pub mod textproto;
pub mod v1;

pub use error::{Error, Result};
