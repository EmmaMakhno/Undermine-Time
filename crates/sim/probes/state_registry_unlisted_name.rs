//! Probe file of case 1 of `F2-state-snapshots.md`, second registry: `probe.value` in the
//! reversible state, and `probe.other_value`, a name that no row holds, in the reversible state.
//! The build fails by F-STATE.002. It needs the probe file `state_probe_values`. Only a test
//! build that names this file reads it (A-CI.006).

use crate::probe_state_probe_values::ProbeValue;
use crate::state::{OwnerKind, Part, RegistryEntry};

/// The entries that the probe adds to the state registry.
pub const REGISTRY: &[RegistryEntry] = &[
    RegistryEntry::of::<ProbeValue>(),
    RegistryEntry::named("probe.other_value", Part::Reversible, OwnerKind::Match),
];
