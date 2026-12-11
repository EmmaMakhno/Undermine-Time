//! Probe file of case 2 of `F2-state-snapshots.md`: a probe in `step_work` that counts its
//! evaluations in a changeable variable that its source text declares outside the world state and
//! outside every function, so that the variable lives as long as the program. The reading of
//! A-CI.024, which is the check that F-STATE.003 names, rejects it, so that the build fails and
//! produces no program. Only a test build that names this file reads it (A-CI.006).

use crate::state::{Access, StepRule, step_rule};
use crate::tick::{Rule, Step};

/// The count of evaluations of the probe, kept outside the world state.
static mut EVALUATIONS: i64 = 0;

crate::declaration! {
    /// The probe reads and changes no state value.
    pub struct CounterDeclaration {
        reads: [],
        changes: [],
    }
}

/// The probe.
pub struct CounterProbe;

impl StepRule<()> for CounterProbe {
    const IDENTIFIER: &'static str = "PROBE-COUNTER.001";
    const STEP: Step = Step::Work;
    type Declaration = CounterDeclaration;

    fn evaluate(_access: &mut Access<'_, '_, CounterDeclaration, ()>) {
        // SAFETY: the probe exists to be rejected by the build; no program holds it.
        unsafe {
            EVALUATIONS += 1;
        }
    }
}

/// The rule of the probe.
pub const RULE: Rule<crate::state::WorldInTick, ()> = step_rule::<CounterProbe, ()>();
