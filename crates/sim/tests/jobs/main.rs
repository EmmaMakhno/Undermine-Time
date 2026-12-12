//! Tests of the parallel jobs of `crates/sim` (system `F-JOBS`): cases 63 to 70, 95 and 99 of
//! `spec/F1-numbers-time-jobs.md`, and case 72 with the neighbour probe of case 67, which the tests
//! of the tick loop leave out. Each test reads its expected numbers from the rule file and names
//! its case. Tasks PP1-11 and HX-15.

// The expected numbers of the cases and the entries of `spec/params.toml`, read by the helpers
// of the tests of the number types.
#[allow(dead_code)]
#[path = "../num/support.rs"]
mod support;

mod builds;
mod common;
mod merge;
mod regions;
mod reports;
mod threads;
mod ticks;
