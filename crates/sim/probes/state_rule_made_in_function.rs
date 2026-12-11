//! Probe file of difference 1 (b) of `docs/tasks/PP1-09-review.md`: a probe in `step_work` whose
//! declaration names `probe.ledger_value` for reading and `probe.value` for changing, as the first
//! probe of case 5 of `F2-state-snapshots.md`. The program makes its rule with `step_rule` in a
//! function and not in a constant; the check of the declaration still stops the build
//! (F-STATE.006). It needs the probe files `state_probe_values` and `state_registry_both`. Only a
//! test build that names this file reads it (A-CI.006).

use crate::num::Whole;
use crate::probe_state_probe_values::{ProbeLedgerValue, ProbeValue};
use crate::state::{Access, Owner, StepRule, WorldInTick, step_rule};
use crate::tick::{Rule, Step};

crate::declaration! {
    /// The declaration of the probe.
    pub struct MadeInFunctionDeclaration {
        reads: [ProbeLedgerValue],
        changes: [ProbeValue],
    }
}

/// The probe.
pub struct MadeInFunctionProbe;

impl StepRule<()> for MadeInFunctionProbe {
    const IDENTIFIER: &'static str = "PROBE-LEDGER.002";
    const STEP: Step = Step::Work;
    type Declaration = MadeInFunctionDeclaration;

    fn evaluate(access: &mut Access<'_, '_, MadeInFunctionDeclaration, ()>) {
        let read = access
            .get::<ProbeLedgerValue>(Owner::Match)
            .copied()
            .unwrap_or(Whole::ZERO);
        access.set::<ProbeValue>(Owner::Match, read);
    }
}

/// The rule of the probe, made when the function is called.
pub fn rule() -> Rule<WorldInTick, ()> {
    step_rule::<MadeInFunctionProbe, ()>()
}
