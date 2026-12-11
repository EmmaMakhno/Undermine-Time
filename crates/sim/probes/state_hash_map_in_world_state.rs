//! Probe file of case 7 of `F2-state-snapshots.md`, first probe: a state value of the world state
//! whose type names `HashMap`, a type of the list of rejected collection types. The name stands
//! here for an ordered map, so that the compiler would accept the file; the reading of A-CI.023,
//! which is the check that F-STATE.008 names, rejects it, so that the build fails. Only a test
//! build that names this file reads it (A-CI.006).

use crate::state::{OwnerKind, Part, StateValue};

/// A type with a name of the list of rejected collection types.
pub type HashMap = alloc::collections::BTreeMap<i64, i64>;

/// A state value of the reversible state held in that type.
pub struct ProbeHashValue;

impl StateValue for ProbeHashValue {
    const NAME: &'static str = "probe.map";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = HashMap;
}
