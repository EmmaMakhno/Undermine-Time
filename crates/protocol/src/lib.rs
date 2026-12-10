//! The protocol messages that pass between server and client, and their encoding (GDD §19.3,
//! `N1-protocol-server-bridge.md`).
//!
//! The library is written without the standard library of Rust (A-CI.021, N-PROTO.001).

#![no_std]

extern crate alloc;
