//! Probe file of case 48 of `F2-state-snapshots.md`, first registry: `probe.value` and
//! `probe.thing_value` in the reversible state and `probe.ledger_value` in the ledger, with the
//! match, a thing and the match as the kinds of their owners. The build produces a program. It
//! needs the probe file `state_probe_values`. Only a test build that names this file reads it
//! (A-CI.006).

use crate::probe_state_probe_values::{ProbeLedgerValue, ProbeThingValue, ProbeValue};
use crate::state::RegistryEntry;

/// The entries that the probe adds to the state registry.
pub const REGISTRY: &[RegistryEntry] = &[
    RegistryEntry::of::<ProbeValue>(),
    RegistryEntry::of::<ProbeThingValue>(),
    RegistryEntry::of::<ProbeLedgerValue>(),
];
