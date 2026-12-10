//! Probe file of case 4 of `F2-state-snapshots.md`, second start: the state registry places
//! `snapshot.rewind_pending` in the reversible state, and the test build reads a row of
//! `snapshot.rewind_pending` with the mark "reversible", so that the comparison of F-STATE.002
//! holds and only the check of F-STATE.005 fails. Only a test build that names this file reads it
//! (A-CI.006).

use crate::state::{OwnerKind, Part, RegistryEntry};

/// The entry of `snapshot.rewind_pending`, which the program of task PP1-10 holds.
pub const REGISTRY: &[RegistryEntry] = &[RegistryEntry::named(
    "snapshot.rewind_pending",
    Part::Reversible,
    OwnerKind::Match,
)];
