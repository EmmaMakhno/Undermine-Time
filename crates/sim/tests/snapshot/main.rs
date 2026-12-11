//! Tests of the snapshots, the command log and the replay of `crates/sim` (system `F-SNAP` of
//! `spec/F2-state-snapshots.md`): the cases 14 to 45, 49 to 53 and 55 of section 9, and the parts
//! of cases 3, 4 and 48 that carry out a rewind. Each test reads its expected numbers from the
//! rule file and names its case. Case 30 is the test of §19.7: step, save a copy, step, rewind,
//! compare. Task PP1-10.

mod builds;
mod entries;
mod game;
mod rewinds;
mod saving;
mod support;

// The probe values of section 9 and the state registry of a case, which the tests of the state
// store define.
#[allow(dead_code)]
#[path = "../state/probes.rs"]
mod state_probes;
