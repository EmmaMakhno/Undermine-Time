//! Probe file of case 4 of `F2-state-snapshots.md`, second start: the state registry places
//! `command.stored` in the reversible state, and the test build reads a row of `command.stored`
//! with the mark "reversible", so that the comparison of F-STATE.002 holds and only the check of
//! F-STATE.005 fails. Only a test build that names this file reads it (A-CI.006).

use crate::state::values::CommandStored;
use crate::state::{OwnerKind, Part, RegistryEntry, StateValue};

/// The entry that replaces the entry of the program of the same name.
pub const REGISTRY: &[RegistryEntry] = &[RegistryEntry::named(
    CommandStored::NAME,
    Part::Reversible,
    OwnerKind::Match,
)];
