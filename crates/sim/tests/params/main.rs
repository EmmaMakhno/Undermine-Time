//! The tests of the parameters (`spec/F3-parameters-match-setup.md`, system `F-PARAM`): the base
//! values that the build makes from the parameter file, the build failures of the loader, the
//! changed set of a setup and the parameter set of a match. Task PP1-12.
//!
//! Most tests make test builds of `crates/sim` with a test parameter file and probe files of
//! their case (A-CI.006) and read the numbers of the case from a small program built with that
//! library (`builds.rs`). Every expected number is read from the rule files at run time.

mod base_values;
mod build_failures;
mod builds;
mod changed_sets;
mod support;
