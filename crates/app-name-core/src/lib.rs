//! Core logic for a CarrNexa Rust CLI.
//!
//! This crate holds pure logic with no terminal, file, or process I/O. Keeping I/O in the binary
//! crate lets this logic be tested directly and reused by other front ends.

pub mod example;
