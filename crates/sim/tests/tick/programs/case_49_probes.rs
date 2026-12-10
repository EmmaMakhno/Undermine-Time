// The four probes of case 49 of `F1-numbers-time-jobs.md`, rules of `step_work` that add their
// identifiers to a list. The test of case 49 holds them, and the programs of case 86 hold them
// with the tables of `case_86_circle.rs` and `case_86_second_run.rs`.
//
// A program file is no module of its own: the test program includes it in a module, and the test
// of a build writes it into a probe file of the library (A-CI.006). Each of the two places brings
// the library modules `num` and `tick`, the macro `rules_of_program` and the type `Vec` into
// scope.

use tick::{Pass, RuleId};

/// The world of the probes: the identifiers in the order of evaluation.
#[derive(Default)]
pub struct Order {
    pub identifiers: Vec<RuleId>,
}

pub fn probe_f_fix_012(pass: &mut Pass<'_, Order, ()>) {
    pass.world.identifiers.push(RuleId::of_text("F-FIX.012"));
}

pub fn probe_f_tick_003(pass: &mut Pass<'_, Order, ()>) {
    pass.world.identifiers.push(RuleId::of_text("F-TICK.003"));
}

pub fn probe_f_fix_004(pass: &mut Pass<'_, Order, ()>) {
    pass.world.identifiers.push(RuleId::of_text("F-FIX.004"));
}

pub fn probe_f_jobs_001(pass: &mut Pass<'_, Order, ()>) {
    pass.world.identifiers.push(RuleId::of_text("F-JOBS.001"));
}
