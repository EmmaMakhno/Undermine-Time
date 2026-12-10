//! Probe file of case 1 of `F2-state-snapshots.md`, fourth registry: `probe.value` in the
//! reversible state and no entry for `probe.ledger_value`, whose row the test build reads. The
//! build does not fail: the program keeps no value of the name `probe.ledger_value`
//! (F-STATE.002). It needs the probe file `state_probe_values`. Only a test build that names this
//! file reads it (A-CI.006).

use crate::probe_state_probe_values::ProbeValue;
use crate::state::RegistryEntry;

/// The entries that the probe adds to the state registry.
pub const REGISTRY: &[RegistryEntry] = &[RegistryEntry::of::<ProbeValue>()];
