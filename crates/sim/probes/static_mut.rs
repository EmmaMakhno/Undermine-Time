//! Probe file of case 16 of `A1-automated-build.md` that holds the line
//! `static mut COUNT: i64 = 0;`. The compiler accepts it; the reading of A-CI.024 rejects it, so
//! that its test build fails (A-CI.008). Only a test build that names this file reads it
//! (A-CI.006).

/// A changeable value that lives as long as the program.
pub static mut COUNT: i64 = 0;
