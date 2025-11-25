// src/lib.rs
#![forbid(unsafe_code)]
#![warn(missing_docs, clippy::all, clippy::pedantic)]
#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod prelude;
mod commands;
mod error;
mod models;
mod storage;

// Re-export the most common things so `use crate::prelude::*;` is enough
pub use prelude::*;

// Keep public API minimal and explicit
pub use error::{Error, Result};
