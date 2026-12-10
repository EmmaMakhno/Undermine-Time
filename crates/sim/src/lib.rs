//! The simulation of Undermine Time: every rule that decides an outcome (GDD §19.3).
//!
//! The library is written without the standard library of Rust (A-CI.021, N-PROTO.001): it
//! uses the core language and memory allocation, and the program that embeds it supplies the
//! allocator. The build script `build.rs` rejects floating-point types and literals
//! (A-CI.022), hash maps (A-CI.023) and changeable values that live as long as the program
//! (A-CI.024) in the source text of the simulation before the compiler reads it.

#![no_std]

extern crate alloc;

// Whole numbers, fixed-point numbers and the routines of the exponential, the natural logarithm
// and the square root (F-FIX). Task PP1-07.
pub mod num;

// The tick loop: ticks and their steps, the commands of the players in their fixed order, the
// random generator, and the conversions of durations and rates (F-TICK). Task PP1-08.
pub mod tick;

// The probe files that a test build names (A-CI.006, A-CI.008). The build script writes this
// file; it declares no module in every build that is no test build.
include!(concat!(env!("OUT_DIR"), "/probes.rs"));
