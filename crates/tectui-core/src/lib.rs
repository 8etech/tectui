// SPDX-License-Identifier: MPL-2.0
//! Portable model, strict reader and validation for version 1 TectUI documents.
#![forbid(unsafe_code)]

pub mod diagnostic;
#[cfg(feature = "editing")]
pub mod edit;
pub mod model;
mod read;
pub mod registry;
mod validate;

pub use read::{LoadError, ParsedDocument, ValidatedDocument, load, parse};

pub const FORMAT_VERSION: u32 = 1;
pub const MAX_DOCUMENT_BYTES: usize = 1024 * 1024;
pub const MAX_JSON_DEPTH: usize = 48;
pub const MAX_JSON_VALUES: usize = 16_384;
pub const MAX_KEY_BYTES: usize = 128;
pub const MAX_POINTER_BYTES: usize = 1024;
pub const MAX_STRING_BYTES: usize = 65_536;
pub const MAX_NODES: usize = 1024;
pub const MAX_ACTION_ARGUMENTS: usize = 16;
pub const MAX_LOGICAL_LENGTH: u32 = 16_384;
