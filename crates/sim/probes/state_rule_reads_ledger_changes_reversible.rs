//! Probe file of case 5 of `F2-state-snapshots.md`, first probe: a probe in `step_work` whose
//! declaration names `probe.ledger_value` for reading and `probe.value` for changing; it sets
//! `probe.value` to the value read. The build fails by F-STATE.006. It needs the probe files
//! `state_probe_values` and `state_registry_both`. Only a test build that names this file reads it
//! (A-CI.006).

use crate::num::Whole;
use crate::probe_state_probe_values::{ProbeLedgerValue, ProbeValue};
use crate::state::{Access, Owner, StepRule, WorldInTick, step_rule};
use crate::tick::{Rule, Step};

crate::declaration! {
    /// The declaration of the probe.
    pub struct ReadsLedgerDeclaration {
        reads: [ProbeLedgerValue],
        changes: [ProbeValue],
    }
}

/// The probe.
pub struct ReadsLedgerProbe;

impl StepRule<()> for ReadsLedgerProbe {
    const IDENTIFIER: &'static str = "PROBE-LEDGER.001";
    const STEP: Step = Step::Work;
    type Declaration = ReadsLedgerDeclaration;

    fn evaluate(access: &mut Access<'_, '_, ReadsLedgerDeclaration, ()>) {
        let read = access
            .get::<ProbeLedgerValue>(Owner::Match)
            .copied()
            .unwrap_or(Whole::ZERO);
        access.set::<ProbeValue>(Owner::Match, read);
    }
}

/// The rule of the probe.
pub const RULE: Rule<WorldInTick, ()> = step_rule::<ReadsLedgerProbe, ()>();
