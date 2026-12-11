//! Probe file of case 48 of `F2-state-snapshots.md`, second registry: `probe.thing_ledger_value`
//! in the ledger with a thing as the kind of its owner. The test build that reads this file
//! states the row `probe.thing_ledger_value` with the mark "ledger", so that the check of
//! F-STATE.002 does not fail; the build fails by F-STATE.017. Only a test build that names this
//! file reads it (A-CI.006).

use crate::state::{OwnerKind, Part, RegistryEntry};

/// The entries that the probe adds to the state registry.
pub const REGISTRY: &[RegistryEntry] = &[RegistryEntry::named(
    "probe.thing_ledger_value",
    Part::Ledger,
    OwnerKind::Thing,
)];
