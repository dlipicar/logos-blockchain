//! Native Rust `blockchain_module` crate over `logos-sdk-rust` and the workspace's
//! internal `lb-*` blockchain crates.
//!
//! Only `sys` (POSIX durability & private-file helpers) and SDK-generated FFI glue
//! (`generated`) contain `unsafe` code (`sys.rs` is explicitly allowlisted for
//! `logos-rust-lint`). All node integration and business logic is `#![deny(unsafe_code)]`.

#![deny(unsafe_code)]

#[allow(unsafe_code)]
pub mod generated;

pub mod blake3;
pub mod convert;
pub mod deployment;
pub mod engine;
pub mod keys;
pub mod keystore;
pub mod libenv;
pub mod module;
pub mod node;
pub mod participation;
pub mod public;
pub mod sending;
pub mod spends;
#[allow(unsafe_code)]
pub mod sys;
pub mod userconfig;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod public_tests;
