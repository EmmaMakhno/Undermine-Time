//! Probe file of case 3 of `F2-state-snapshots.md`, second start: the state registry places
//! `state.next_identifier` in the ledger, and the test build reads a row of
//! `state.next_identifier` with the mark "ledger", so that the comparison of F-STATE.002 holds and
//! only the check of F-STATE.004 fails. Only a test build that names this file reads it
//! (A-CI.006).

use crate::state::values::NextIdentifier;
use crate::state::{OwnerKind, Part, RegistryEntry, StateValue};

/// The entry that replaces the entry of the program of the same name.
pub const REGISTRY: &[RegistryEntry] = &[RegistryEntry::named(
    NextIdentifier::NAME,
    Part::Ledger,
    OwnerKind::Match,
)];
