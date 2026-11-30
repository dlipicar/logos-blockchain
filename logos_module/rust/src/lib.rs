//! Native Rust `blockchain_module` crate over `logos-sdk-rust` and `logos-blockchain-c`.
//!
//! Only `node_ffi` (in-process C-ABI calls to `logos_blockchain::api::*`) and `sys`
//! (POSIX durability & private-file helpers) contain `unsafe` code (both explicitly
//! allowlisted for `logos-rust-lint`). All business logic is `#![deny(unsafe_code)]`.

#![deny(unsafe_code)]

#[allow(unsafe_code)]
pub mod generated;

pub mod blake3;
pub mod deployment;
pub mod engine;
pub mod json_map;
pub mod keys;
pub mod keystore;
pub mod libenv;
pub mod ljson;
pub mod module;
#[allow(unsafe_code)]
pub mod node_ffi;
pub mod participation;
pub mod spends;
#[allow(unsafe_code)]
pub mod sys;
pub mod userconfig;

#[cfg(test)]
mod tests;
