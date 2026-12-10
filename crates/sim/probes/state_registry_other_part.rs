//! Probe file of case 1 of `F2-state-snapshots.md`, third registry: `probe.value` in the ledger
//! and `probe.ledger_value` in the ledger, while the row of `probe.value` carries the mark
//! "reversible". The build fails by F-STATE.002. It needs the probe file `state_probe_values`.
//! Only a test build that names this file reads it (A-CI.006).

use crate::probe_state_probe_values::{ProbeLedgerValue, ProbeValue};
use crate::state::{OwnerKind, Part, RegistryEntry, StateValue};

/// The entries that the probe adds to the state registry.
pub const REGISTRY: &[RegistryEntry] = &[
    RegistryEntry::named(ProbeValue::NAME, Part::Ledger, OwnerKind::Match),
    RegistryEntry::of::<ProbeLedgerValue>(),
];
