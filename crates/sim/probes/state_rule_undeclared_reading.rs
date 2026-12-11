//! Probe file of case 46 of `F2-state-snapshots.md`, third probe: a probe in `step_work` whose
//! declaration names `probe.value` for changing only, and that reads `probe.ledger_value` and
//! changes `probe.value`. The compiler does not accept the reading, so the build fails
//! (F-STATE.015). It needs the probe files `state_probe_values` and `state_registry_both`. Only a
//! test build that names this file reads it (A-CI.006).

use crate::num::Whole;
use crate::probe_state_probe_values::{ProbeLedgerValue, ProbeValue};
use crate::state::{Access, Owner, StepRule, WorldInTick, step_rule};
use crate::tick::{Rule, Step};

crate::declaration! {
    /// The declaration of the probe.
    pub struct ChangeOnlyDeclaration {
        reads: [],
        changes: [ProbeValue],
    }
}

/// The probe.
pub struct UndeclaredReadingProbe;

impl StepRule<()> for UndeclaredReadingProbe {
    const IDENTIFIER: &'static str = "PROBE-DECLARATION.003";
    const STEP: Step = Step::Work;
    type Declaration = ChangeOnlyDeclaration;

    fn evaluate(access: &mut Access<'_, '_, ChangeOnlyDeclaration, ()>) {
        let read = access
            .get::<ProbeLedgerValue>(Owner::Match)
            .copied()
            .unwrap_or(Whole::ZERO);
        access.set::<ProbeValue>(Owner::Match, read);
    }
}

/// The rule of the probe.
pub const RULE: Rule<WorldInTick, ()> = step_rule::<UndeclaredReadingProbe, ()>();
