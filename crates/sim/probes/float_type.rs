//! Probe file of case 16 of `A1-automated-build.md` that names the type `f64`. The compiler
//! accepts it; the reading of A-CI.022 rejects it, so that its test build fails (A-CI.008).
//! Only a test build that names this file reads it (A-CI.006).

/// Converts a whole number to the floating-point type that the simulation does not use.
pub fn widened(value: i32) -> f64 {
    f64::from(value)
}
