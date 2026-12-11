//! Probe file of case 46 of `F2-state-snapshots.md`, first probe: a probe in `step_work` whose
//! declaration names `probe.value` for reading and for changing, and that reads and changes
//! `probe.value`. The build produces a program. It needs the probe files `state_probe_values` and
//! `state_registry_both`. Only a test build that names this file reads it (A-CI.006).

use crate::num::Whole;
use crate::probe_state_probe_values::ProbeValue;
use crate::state::{Access, Owner, StepRule, WorldInTick, step_rule};
use crate::tick::{Rule, Step};

crate::declaration! {
    /// The declaration of the probe.
    pub struct DeclaredDeclaration {
        reads: [ProbeValue],
        changes: [ProbeValue],
    }
}

/// The probe.
pub struct DeclaredProbe;

impl StepRule<()> for DeclaredProbe {
    const IDENTIFIER: &'static str = "PROBE-DECLARATION.001";
    const STEP: Step = Step::Work;
    type Declaration = DeclaredDeclaration;

    fn evaluate(access: &mut Access<'_, '_, DeclaredDeclaration, ()>) {
        let read = access
            .get::<ProbeValue>(Owner::Match)
            .copied()
            .unwrap_or(Whole::ZERO);
        access.set::<ProbeValue>(Owner::Match, read + Whole::ONE);
    }
}

/// The rule of the probe.
pub const RULE: Rule<WorldInTick, ()> = step_rule::<DeclaredProbe, ()>();
