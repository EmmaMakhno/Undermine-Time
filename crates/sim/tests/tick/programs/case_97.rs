// The program of case 97 of `F1-numbers-time-jobs.md`: three probes of `step_commands`, given in
// this order and under these identifiers: F-FIX.004, F-FIX.012, F-TICK.003. The probe F-FIX.012
// is a rule of a command of the first kind only, the probe F-TICK.003 a rule of a command of the
// second kind only, and the probe F-FIX.004 a rule of a command of either kind that states that
// it follows F-TICK.003. Each probe adds its identifier and the arrival number of the command to
// a list. The test of case 97 builds the library with this file as a probe file and computes one
// tick with the same rules, which the test program holds.
//
// A program file is no module of its own: the test program includes it in a module, and the test
// of a build writes it into a probe file of the library (A-CI.006). Each of the two places brings
// the library modules `num` and `tick`, the macro `rules_of_program` and the type `Vec` into
// scope.

use num::Whole;
use tick::{Pass, Rule, RuleId, StoredCommand};

/// The content of a command: its kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    First,
    Second,
}

/// The list of the probes: the identifier of the probe and the arrival number of the command.
#[derive(Default)]
pub struct List {
    pub entries: Vec<(RuleId, Whole)>,
}

pub fn either_kind(_: &Kind) -> bool {
    true
}

pub fn first_kind(kind: &Kind) -> bool {
    *kind == Kind::First
}

pub fn second_kind(kind: &Kind) -> bool {
    *kind == Kind::Second
}

pub fn probe_f_fix_004(pass: &mut Pass<'_, List, Kind>, command: &StoredCommand<Kind>) {
    let entry = (RuleId::of_text("F-FIX.004"), command.arrival);
    pass.world.entries.push(entry);
}

pub fn probe_f_fix_012(pass: &mut Pass<'_, List, Kind>, command: &StoredCommand<Kind>) {
    let entry = (RuleId::of_text("F-FIX.012"), command.arrival);
    pass.world.entries.push(entry);
}

pub fn probe_f_tick_003(pass: &mut Pass<'_, List, Kind>, command: &StoredCommand<Kind>) {
    let entry = (RuleId::of_text("F-TICK.003"), command.arrival);
    pass.world.entries.push(entry);
}

rules_of_program! {
    pub const RULES: [Rule<List, Kind>] = [
        Rule::of_command(RuleId::of_text("F-FIX.004"), either_kind, probe_f_fix_004)
            .following(RuleId::of_text("F-TICK.003"))
            .as_probe(),
        Rule::of_command(RuleId::of_text("F-FIX.012"), first_kind, probe_f_fix_012).as_probe(),
        Rule::of_command(RuleId::of_text("F-TICK.003"), second_kind, probe_f_tick_003).as_probe(),
    ];
}
