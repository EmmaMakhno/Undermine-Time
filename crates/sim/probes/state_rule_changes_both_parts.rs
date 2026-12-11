//! Probe file of case 5 of `F2-state-snapshots.md`, third probe: a probe in `step_work` whose
//! declaration names `probe.value` for reading and `probe.value` and `probe.ledger_value` for
//! changing. It reads no value of the ledger, so the build does not fail (F-STATE.006). It needs
//! the probe files `state_probe_values` and `state_registry_both`. Only a test build that names
//! this file reads it (A-CI.006).

use crate::num::Whole;
use crate::probe_state_probe_values::{ProbeLedgerValue, ProbeValue};
use crate::state::{Access, Owner, StepRule, WorldInTick, step_rule};
use crate::tick::{Rule, Step};

crate::declaration! {
    /// The declaration of the probe.
    pub struct BothPartsDeclaration {
        reads: [ProbeValue],
        changes: [ProbeValue, ProbeLedgerValue],
    }
}

/// The probe.
pub struct BothPartsProbe;

impl StepRule<()> for BothPartsProbe {
    const IDENTIFIER: &'static str = "PROBE-LEDGER.003";
    const STEP: Step = Step::Work;
    type Declaration = BothPartsDeclaration;

    fn evaluate(access: &mut Access<'_, '_, BothPartsDeclaration, ()>) {
        if let Some(mut value) = access.change::<ProbeValue>(Owner::Match) {
            *value = *value + Whole::ONE;
        }
        let value = access
            .get::<ProbeValue>(Owner::Match)
            .copied()
            .unwrap_or(Whole::ZERO);
        access.set::<ProbeLedgerValue>(Owner::Match, value);
    }
}

/// The rule of the probe.
pub const RULE: Rule<WorldInTick, ()> = step_rule::<BothPartsProbe, ()>();
