//! Probe file that uses the standard library of Rust with the line `use std::time::Instant;` of
//! case 38 of `A1-automated-build.md`. The line `extern crate std;` links the standard library
//! where the target has one, so that the build for the processor of the machine accepts the file;
//! the build for `aarch64-unknown-none`, which has no standard library, fails (A-CI.021). Only a
//! test build that names this file reads it (A-CI.006).

extern crate std;

pub use std::time::Instant;
