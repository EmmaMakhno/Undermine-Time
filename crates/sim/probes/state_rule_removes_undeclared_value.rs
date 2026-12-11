//! Probe file of difference 2 of `docs/tasks/PP1-09-review.md`: a kind of thing with two state
//! values, `probe.thing_value` and `probe.other_thing_value`, and a probe in `step_work` whose
//! declaration names only `probe.thing_value` for changing and that removes a thing of that kind.
//! The removal changes the entry of `probe.other_thing_value` of the thing (F-STATE.012), which
//! the declaration does not name, so the compiler does not accept it and the build fails
//! (F-STATE.015). It needs the probe files `state_probe_values` and `state_registry_things`. Only
//! a test build that names this file reads it (A-CI.006).

use crate::num::Whole;
use crate::probe_state_probe_values::ProbeThingValue;
use crate::state::{
    Access, OwnerKind, Part, StateValue, StepRule, ThingKind, WorldInTick, step_rule,
};
use crate::tick::{Rule, Step};

/// `probe.other_thing_value`, the second state value of the kind of thing of the probe.
pub struct ProbeOtherThingValue;

impl StateValue for ProbeOtherThingValue {
    const NAME: &'static str = "probe.other_thing_value";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Thing;
    type Data = Whole;
}

/// The kind of thing of the probe.
pub struct PairThing;

impl ThingKind for PairThing {
    type Values = (ProbeThingValue, ProbeOtherThingValue);
}

crate::declaration! {
    /// The declaration of the probe.
    pub struct OneValueDeclaration {
        reads: [],
        changes: [ProbeThingValue],
    }
}

/// The probe.
pub struct RemovesUndeclaredProbe;

impl StepRule<()> for RemovesUndeclaredProbe {
    const IDENTIFIER: &'static str = "PROBE-REMOVE.001";
    const STEP: Step = Step::Work;
    type Declaration = OneValueDeclaration;

    fn evaluate(access: &mut Access<'_, '_, OneValueDeclaration, ()>) {
        access.remove::<PairThing>(Whole::ONE);
    }
}

/// The rule of the probe.
pub const RULE: Rule<WorldInTick, ()> = step_rule::<RemovesUndeclaredProbe, ()>();
