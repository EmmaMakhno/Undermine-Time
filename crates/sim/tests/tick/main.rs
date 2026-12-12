//! Tests of the tick loop of `crates/sim` (system `F-TICK`): cases 33 to 61, 71, 72, 79, 84 to 97
//! and 100 to 106 of `spec/F1-numbers-time-jobs.md`, without the cases of `F-JOBS` and the speed
//! test of case 62. Each test reads its expected numbers from the rule file and names its case.
//! Tasks PP1-08 and HX-15.

// The expected numbers of the cases and the entries of `spec/params.toml`, read by the helpers
// of the tests of the number types.
#[allow(dead_code)]
#[path = "../num/support.rs"]
mod support;

mod builds;
mod commands;
mod common;
mod parameters;
mod random;
mod steps;
mod time;
