//! Probe file of the cases of `F2-state-snapshots.md`: the probe values of section 9 that the
//! test builds of the system `F-STATE` use. `probe.value` is a whole number of the reversible
//! state that exists once for the match and starts at 0; `probe.ledger_value` is a whole number of
//! the ledger that exists once for the match and starts at 0; `probe.thing_value` is the one state
//! value of a probe thing, a whole number of the reversible state. The file declares no entry of
//! the state registry: the probe file of each case states the registry of its case. Only a test
//! build that names this file reads it (A-CI.006).

use crate::num::Whole;
use crate::state::{OwnerKind, Part, StateValue};

/// `probe.value`.
pub struct ProbeValue;

impl StateValue for ProbeValue {
    const NAME: &'static str = "probe.value";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = Whole;

    fn start() -> Option<Whole> {
        Some(Whole::ZERO)
    }
}

/// `probe.ledger_value`.
pub struct ProbeLedgerValue;

impl StateValue for ProbeLedgerValue {
    const NAME: &'static str = "probe.ledger_value";
    const PART: Part = Part::Ledger;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = Whole;

    fn start() -> Option<Whole> {
        Some(Whole::ZERO)
    }
}

/// `probe.thing_value`, the state value of a probe thing.
pub struct ProbeThingValue;

impl StateValue for ProbeThingValue {
    const NAME: &'static str = "probe.thing_value";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Thing;
    type Data = Whole;
}
