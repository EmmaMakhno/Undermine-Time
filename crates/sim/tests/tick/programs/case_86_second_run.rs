// The rules of the program of case 86 of `F1-numbers-time-jobs.md`, second start: the second run
// of case 49, the four probes of case 49 (`case_49_probes.rs`) in `step_work`, of which the probe
// F-FIX.004 states that it follows F-JOBS.001. No rule is a follower of itself, so the check of
// `rules_of_program` passes and the build produces the program (F-TICK.023).

rules_of_program! {
    pub const RULES: [Rule<Order, ()>] = [
        tick::Rule::in_step(RuleId::of_text("F-FIX.012"), tick::Step::Work, probe_f_fix_012)
            .as_probe(),
        tick::Rule::in_step(RuleId::of_text("F-TICK.003"), tick::Step::Work, probe_f_tick_003)
            .as_probe(),
        tick::Rule::in_step(RuleId::of_text("F-FIX.004"), tick::Step::Work, probe_f_fix_004)
            .following(RuleId::of_text("F-JOBS.001"))
            .as_probe(),
        tick::Rule::in_step(RuleId::of_text("F-JOBS.001"), tick::Step::Work, probe_f_jobs_001)
            .as_probe(),
    ];
}
