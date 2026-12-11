//! Probe file of difference 1 (a) of `docs/tasks/PP1-09-review.md`: a rule of `step_work` that the
//! program makes with `Rule::in_step` and no declaration, and whose function reads `probe.value`
//! through the world state that its pass holds. The tick loop gives the function the world state
//! as a `WorldInTick`, through which no function outside the state store reaches a state value,
//! so the build fails (F-STATE.015). It needs the probe files `state_probe_values` and
//! `state_registry_both`. Only a test build that names this file reads it (A-CI.006).

use crate::num::Whole;
use crate::probe_state_probe_values::ProbeValue;
use crate::state::{Owner, WorldInTick};
use crate::tick::{Pass, Rule, RuleId, Step};

/// The function of the rule: it reads `probe.value` without a declaration.
fn read_without_declaration(pass: &mut Pass<'_, WorldInTick, ()>) {
    let read = pass
        .world
        .get::<ProbeValue>(Owner::Match)
        .copied()
        .unwrap_or(Whole::ZERO);
    let _ = read;
}

/// The rule of the probe.
pub const RULE: Rule<WorldInTick, ()> = Rule::in_step(
    RuleId::of_text("PROBE-UNDECLARED.001"),
    Step::Work,
    read_without_declaration,
);
