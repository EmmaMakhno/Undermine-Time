//! Probe file of case 46 of `F2-state-snapshots.md`, second probe: a probe in `step_work` whose
//! declaration names `probe.value` for reading only, and that reads and changes `probe.value`.
//! The compiler does not accept the change, so the build fails (F-STATE.015). It needs the probe
//! files `state_probe_values` and `state_registry_both`. Only a test build that names this file
//! reads it (A-CI.006).

use crate::num::Whole;
use crate::probe_state_probe_values::ProbeValue;
use crate::state::{Access, Owner, StepRule, WorldInTick, step_rule};
use crate::tick::{Rule, Step};

crate::declaration! {
    /// The declaration of the probe.
    pub struct ReadOnlyDeclaration {
        reads: [ProbeValue],
        changes: [],
    }
}

/// The probe.
pub struct UndeclaredChangeProbe;

impl StepRule<()> for UndeclaredChangeProbe {
    const IDENTIFIER: &'static str = "PROBE-DECLARATION.002";
    const STEP: Step = Step::Work;
    type Declaration = ReadOnlyDeclaration;

    fn evaluate(access: &mut Access<'_, '_, ReadOnlyDeclaration, ()>) {
        let read = access
            .get::<ProbeValue>(Owner::Match)
            .copied()
            .unwrap_or(Whole::ZERO);
        access.set::<ProbeValue>(Owner::Match, read + Whole::ONE);
    }
}

/// The rule of the probe.
pub const RULE: Rule<WorldInTick, ()> = step_rule::<UndeclaredChangeProbe, ()>();
