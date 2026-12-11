//! Probe file of case 3 of `F2-state-snapshots.md`, second start: the state registry places
//! `sim.tick` in the ledger, and the test build reads a row of `sim.tick` with the mark "ledger",
//! so that the comparison of F-STATE.002 holds and only the check of F-STATE.004 fails. Only a
//! test build that names this file reads it (A-CI.006).

use crate::state::values::SimTick;
use crate::state::{OwnerKind, Part, RegistryEntry, StateValue};

/// The entry that replaces the entry of the program of the same name.
pub const REGISTRY: &[RegistryEntry] = &[RegistryEntry::named(
    SimTick::NAME,
    Part::Ledger,
    OwnerKind::Match,
)];
