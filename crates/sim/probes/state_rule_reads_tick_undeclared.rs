//! Probe file of difference 2 of `docs/tasks/PP1-09-review.md`: a probe in `step_work` whose
//! declaration names `probe.value` for reading and changing and not `sim.tick`, and that sets
//! `probe.value` to the tick number. The tick number is read from `sim.tick` (F-TICK.001), which
//! the declaration does not name for reading, so the compiler does not accept it and the build
//! fails (F-STATE.015). It needs the probe files `state_probe_values` and `state_registry_both`.
//! Only a test build that names this file reads it (A-CI.006).

use crate::probe_state_probe_values::ProbeValue;
use crate::state::{Access, Owner, StepRule, WorldInTick, step_rule};
use crate::tick::{Rule, Step};

crate::declaration! {
    /// The declaration of the probe.
    pub struct WithoutTickDeclaration {
        reads: [ProbeValue],
        changes: [ProbeValue],
    }
}

/// The probe.
pub struct ReadsTickProbe;

impl StepRule<()> for ReadsTickProbe {
    const IDENTIFIER: &'static str = "PROBE-TICK.001";
    const STEP: Step = Step::Work;
    type Declaration = WithoutTickDeclaration;

    fn evaluate(access: &mut Access<'_, '_, WithoutTickDeclaration, ()>) {
        let tick = access.tick_number();
        access.set::<ProbeValue>(Owner::Match, tick);
    }
}

/// The rule of the probe.
pub const RULE: Rule<WorldInTick, ()> = step_rule::<ReadsTickProbe, ()>();
