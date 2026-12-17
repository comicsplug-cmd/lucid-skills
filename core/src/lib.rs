#![forbid(unsafe_code)]

pub mod compile;
pub mod error;
pub mod gate;
pub mod model;
pub mod pack;
pub mod store;
pub mod textproto;
pub mod wire;

pub use error::{Error, Result};
pub use model::{CodeBlock, Component, Guide, Principle, Skill, Source};
