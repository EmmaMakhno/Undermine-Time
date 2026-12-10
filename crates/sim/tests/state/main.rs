//! Tests of the state store of `crates/sim` (system `F-STATE` of `spec/F2-state-snapshots.md`):
//! the cases 1 to 13, 46, 47, 48 and 54 of section 9, without the parts of cases 3, 4 and 48 that
//! carry out a rewind, which task PP1-10 builds. Each test reads its expected numbers from the
//! rule file and names its case. The probes of the cases that run a match stand in the test; the
//! probes of the cases of the build stand in probe files of `crates/sim/probes`. Task PP1-09.

mod builds;
mod events;
mod probes;
mod registry;
mod support;
mod things;
mod walks;

// The reading of the tables "State" of the build script (F-STATE.002), which the test compares
// with the rows that the library holds.
#[allow(dead_code)]
#[path = "../../build/rows.rs"]
mod rows;
