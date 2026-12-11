//! Probe file of case 5 of `F2-state-snapshots.md`, second probe: a probe in `step_work` whose
//! declaration names `probe.value` and `probe.ledger_value` for reading and `probe.ledger_value`
//! for changing. A rule that changes values of the ledger only may read both parts
//! (F-STATE.006), so the build does not fail. It needs the probe files `state_probe_values` and
//! `state_registry_both`. Only a test build that names this file reads it (A-CI.006).

use crate::num::Whole;
use crate::probe_state_probe_values::{ProbeLedgerValue, ProbeValue};
use crate::state::{Access, Owner, StepRule, WorldInTick, step_rule};
use crate::tick::{Rule, Step};

crate::declaration! {
    /// The declaration of the probe.
    pub struct LedgerOnlyDeclaration {
        reads: [ProbeValue, ProbeLedgerValue],
        changes: [ProbeLedgerValue],
    }
}

/// The probe.
pub struct LedgerOnlyProbe;

impl StepRule<()> for LedgerOnlyProbe {
    const IDENTIFIER: &'static str = "PROBE-LEDGER.002";
    const STEP: Step = Step::Work;
    type Declaration = LedgerOnlyDeclaration;

    fn evaluate(access: &mut Access<'_, '_, LedgerOnlyDeclaration, ()>) {
        let value = access
            .get::<ProbeValue>(Owner::Match)
            .copied()
            .unwrap_or(Whole::ZERO);
        if let Some(mut ledger) = access.change::<ProbeLedgerValue>(Owner::Match) {
            *ledger = *ledger + value;
        }
    }
}

/// The rule of the probe.
pub const RULE: Rule<WorldInTick, ()> = step_rule::<LedgerOnlyProbe, ()>();
