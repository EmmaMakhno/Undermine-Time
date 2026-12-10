//! Probe file of cases 1, 5 and 46 of `F2-state-snapshots.md`: the registry in which
//! `probe.value` stands in the reversible state and `probe.ledger_value` in the ledger, both with
//! the match as the kind of their owner, as the rows of the test build mark them. It needs the
//! probe file `state_probe_values`. Only a test build that names this file reads it (A-CI.006).

use crate::probe_state_probe_values::{ProbeLedgerValue, ProbeValue};
use crate::state::RegistryEntry;

/// The entries that the probe adds to the state registry.
pub const REGISTRY: &[RegistryEntry] = &[
    RegistryEntry::of::<ProbeValue>(),
    RegistryEntry::of::<ProbeLedgerValue>(),
];
