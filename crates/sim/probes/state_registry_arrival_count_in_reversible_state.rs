//! Probe file of case 4 of `F2-state-snapshots.md`, second start: the state registry places
//! `command.arrival_count` in the reversible state, and the test build reads a row of
//! `command.arrival_count` with the mark "reversible", so that the comparison of F-STATE.002
//! holds and only the check of F-STATE.005 fails. Only a test build that names this file reads it
//! (A-CI.006).

use crate::state::values::ArrivalCount;
use crate::state::{OwnerKind, Part, RegistryEntry, StateValue};

/// The entry that replaces the entry of the program of the same name.
pub const REGISTRY: &[RegistryEntry] = &[RegistryEntry::named(
    ArrivalCount::NAME,
    Part::Reversible,
    OwnerKind::Player,
)];
