//! Cases 48, 49, 55 to 57, 59 to 61, 72 and 86 of `F1-numbers-time-jobs.md`: the order of the
//! steps of a tick and of the rules of one step, update ticks, the soil slides of an update tick,
//! two runs of the same match, and two rules that follow each other.

use sim::num::Whole;
use sim::tick::time::soil_slide_limit;
use sim::tick::{
    Pass, Rule, RuleId, Schedule, ScheduleFailure, Step, StoredCommand, TickLoop, TickParameters,
    check_rules,
};

use crate::builds::build_program;
use crate::common::{compute, id, position, test_parameters, tick_loop_at, tick_loop_with, whole};
use crate::support::expected_number;

/// The four probes of case 49, which the programs of case 86 also hold.
mod case_49_probes {
    use sim::tick;
    include!("programs/case_49_probes.rs");
}

use case_49_probes::{Order, probe_f_fix_004, probe_f_fix_012, probe_f_jobs_001, probe_f_tick_003};

/// The program files of the two starts of case 86.
const CASE_49_PROBES: &str = include_str!("programs/case_49_probes.rs");
const CASE_86_CIRCLE: &str = include_str!("programs/case_86_circle.rs");
const CASE_86_SECOND_RUN: &str = include_str!("programs/case_86_second_run.rs");

/// The world of the probes of case 48: for each evaluation the step and the value of `sim.tick`
/// that the probe read.
#[derive(Default)]
struct StepLog {
    entries: Vec<(&'static str, Whole)>,
}

fn add_step(pass: &mut Pass<'_, StepLog, ()>) {
    let entry = (pass.step().name(), pass.sim_tick());
    pass.world.entries.push(entry);
}

// Rule: F-TICK.009, F-TICK.010, F-TICK.011, F-TICK.012, F-TICK.013, F-TICK.014, F-TICK.015, F-TICK.016, F-TICK.017, F-TICK.018, F-TICK.019, F-TICK.020, F-TICK.021, F-TICK.022
// Case 48 of F1-numbers-time-jobs.md.
#[test]
fn the_order_of_the_steps_of_a_tick() {
    // One probe in each step, given in the reverse order of the steps. A probe in step_commands
    // that is a rule of no command is evaluated once in that step.
    let identifiers = [
        "F-TICK.009",
        "F-TICK.011",
        "F-TICK.012",
        "F-TICK.013",
        "F-TICK.014",
        "F-TICK.015",
        "F-TICK.016",
        "F-TICK.017",
        "F-TICK.018",
        "F-TICK.019",
        "F-TICK.020",
        "F-TICK.021",
    ];
    let rules: Vec<Rule<StepLog, ()>> = Step::ALL
        .iter()
        .zip(identifiers)
        .rev()
        .map(|(step, identifier)| Rule::in_step(id(identifier), *step, add_step).as_probe())
        .collect();
    let schedule = Schedule::new(rules).unwrap();
    let mut world = StepLog::default();
    let mut tick_loop = tick_loop_at::<()>(1, 0, 0);
    let before = tick_loop.reversible();
    tick_loop.compute_tick(&schedule, &mut world);
    let after = tick_loop.reversible();

    let names: Vec<&'static str> = world.entries.iter().map(|(name, _)| *name).collect();
    for step in Step::ALL {
        let name = step.name();
        assert_eq!(
            position(&names, &name),
            expected_number(48, &format!("position_of_{name}")),
            "{name}"
        );
    }
    assert_eq!(Step::ALL.len() as i128, expected_number(48, "steps"));
    // A rule is given to the simulation only with its step (`Rule::in_step`,
    // `Rule::of_command`): no probe can be evaluated outside a step, so every entry names a step.
    let outside = names
        .iter()
        .filter(|name| !Step::ALL.iter().any(|step| step.name() == **name))
        .count();
    assert_eq!(
        outside as i128,
        expected_number(48, "probes_outside_a_step")
    );
    let sim_tick_of = |step: Step| {
        world
            .entries
            .iter()
            .find(|(name, _)| *name == step.name())
            .map(|(_, tick)| tick.get() as i128)
            .unwrap()
    };
    assert_eq!(
        sim_tick_of(Step::Snapshot) - sim_tick_of(Step::Sight),
        expected_number(48, "sim_tick_rise_between_step_sight_and_step_snapshot")
    );
    // At the start of step_snapshot, sim.tick is the value that its probe read, and no probe
    // draws, so random.state is the value before the tick; the tick loop changes neither in
    // step_snapshot.
    let differences = i128::from(after.tick.get() as i128 != sim_tick_of(Step::Snapshot))
        + i128::from(after.random != before.random);
    assert_eq!(
        differences,
        expected_number(48, "reversible_state_differences")
    );
}

// The second assertion proves that a rule of step_commands is a rule of a command (F-TICK.010),
// the third the refusal of two rules with one identifier, which the order of F-TICK.023 needs.
// Rule: F-TICK.020, F-TICK.010, F-TICK.023
#[test]
fn a_rule_that_is_no_probe_does_not_stand_in_step_count_and_a_rule_of_step_commands_is_a_rule_of_a_command()
 {
    let in_count: Vec<Rule<StepLog, ()>> =
        vec![Rule::in_step(id("F-TICK.020"), Step::Count, add_step)];
    assert_eq!(
        check_rules(&in_count),
        Err(ScheduleFailure::RuleInStepCount(id("F-TICK.020")))
    );
    let in_commands: Vec<Rule<StepLog, ()>> =
        vec![Rule::in_step(id("F-TICK.010"), Step::Commands, add_step)];
    assert_eq!(
        check_rules(&in_commands),
        Err(ScheduleFailure::WrongEvaluation(id("F-TICK.010")))
    );
    let twice: Vec<Rule<StepLog, ()>> = vec![
        Rule::in_step(id("F-TICK.013"), Step::Work, add_step),
        Rule::in_step(id("F-TICK.013"), Step::Combat, add_step),
    ];
    assert_eq!(
        check_rules(&twice),
        Err(ScheduleFailure::SameIdentifier(id("F-TICK.013")))
    );
}

/// A probe of case 49.
type OrderProbe = fn(&mut Pass<'_, Order, ()>);

/// The four probes of case 49 in `step_work`, in the order in which they are given. `follows`
/// names, for an identifier, the rule that its probe follows.
fn probes_of_case_49(follows: &[(&'static str, &'static str)]) -> Vec<Rule<Order, ()>> {
    let probes: [(&'static str, OrderProbe); 4] = [
        ("F-FIX.012", probe_f_fix_012),
        ("F-TICK.003", probe_f_tick_003),
        ("F-FIX.004", probe_f_fix_004),
        ("F-JOBS.001", probe_f_jobs_001),
    ];
    probes
        .iter()
        .map(|(identifier, probe)| {
            let rule = Rule::in_step(id(identifier), Step::Work, *probe).as_probe();
            match follows.iter().find(|(follower, _)| follower == identifier) {
                Some((_, leader)) => rule.following(id(leader)),
                None => rule,
            }
        })
        .collect()
}

/// Computes one tick of `rules` and returns the identifiers in the order of evaluation.
fn one_tick(rules: Vec<Rule<Order, ()>>, tick_loop: &mut TickLoop<()>) -> Vec<RuleId> {
    let schedule = Schedule::new(rules).unwrap();
    let mut world = Order::default();
    compute(tick_loop, &schedule, &mut world, 1);
    world.identifiers
}

fn check_positions(case: u32, list: &[RuleId], prefix: &str, identifiers: &[&'static str]) {
    for identifier in identifiers {
        let name = format!(
            "{prefix}position_of_{}",
            identifier.to_lowercase().replace(['-', '.'], "_")
        );
        assert_eq!(
            position(list, &id(identifier)),
            expected_number(case, &name),
            "{name}"
        );
    }
}

// Rule: F-TICK.023
// Case 49 of F1-numbers-time-jobs.md.
#[test]
fn the_order_of_the_rules_of_one_step() {
    let all = ["F-FIX.004", "F-FIX.012", "F-JOBS.001", "F-TICK.003"];
    // First run: no probe follows another.
    let list = one_tick(probes_of_case_49(&[]), &mut tick_loop_at(1, 0, 0));
    check_positions(49, &list, "", &all);
    // Second run: F-FIX.004 follows F-JOBS.001.
    let named = [("F-FIX.004", "F-JOBS.001")];
    let list = one_tick(probes_of_case_49(&named), &mut tick_loop_at(1, 0, 0));
    check_positions(49, &list, "named_", &all);
    // Third run: F-FIX.012 and F-TICK.003 follow F-JOBS.001, and F-FIX.004 follows F-FIX.012.
    let nested = [
        ("F-FIX.012", "F-JOBS.001"),
        ("F-TICK.003", "F-JOBS.001"),
        ("F-FIX.004", "F-FIX.012"),
    ];
    let list = one_tick(probes_of_case_49(&nested), &mut tick_loop_at(1, 0, 0));
    check_positions(49, &list, "nested_", &all);
    // Fourth run: the second run with the test parameter file of case 55 and sim.tick 0; the
    // probe F-JOBS.001 is evaluated in update ticks only, and tick 1 is no update tick.
    let mut rules = probes_of_case_49(&named);
    for rule in &mut rules {
        if rule.identifier() == id("F-JOBS.001") {
            *rule = rule.in_update_ticks_only();
        }
    }
    let list = one_tick(rules, &mut tick_loop_at(1, 0, 0));
    assert!(!list.contains(&id("F-JOBS.001")));
    check_positions(
        49,
        &list,
        "skipped_",
        &["F-FIX.012", "F-FIX.004", "F-TICK.003"],
    );
}

// Rule: F-TICK.023
// Case 86 of F1-numbers-time-jobs.md.
#[test]
fn two_rules_that_follow_each_other() {
    // First start: the program whose rules `rules_of_program!` declares in
    // `programs/case_86_circle.rs`. The check of the table runs while the program is built.
    let (build_failures, errors) =
        build_program("case-86-circle", &[CASE_49_PROBES, CASE_86_CIRCLE]);
    let statement = ScheduleFailure::FollowerOfItself(id("F-FIX.004")).statement();
    assert!(
        errors.contains(statement),
        "the build does not fail by F-TICK.023:\n{errors}"
    );
    assert_eq!(build_failures, expected_number(86, "build_failures"));
    // Second start: the second run of case 49.
    let (build_failures, errors) =
        build_program("case-86-second-run", &[CASE_49_PROBES, CASE_86_SECOND_RUN]);
    assert_eq!(
        build_failures,
        expected_number(86, "build_failures_without_circle"),
        "{errors}"
    );
    // Rules that a test forms while it runs: the schedule returns the same failure.
    let circle = probes_of_case_49(&[("F-FIX.004", "F-JOBS.001"), ("F-JOBS.001", "F-FIX.004")]);
    assert!(matches!(
        Schedule::new(circle),
        Err(ScheduleFailure::FollowerOfItself(_))
    ));
}

/// The world of the update probes: the count of their evaluations.
#[derive(Default)]
struct Updates {
    evaluations: i128,
}

fn count_update(pass: &mut Pass<'_, Updates, ()>) {
    pass.world.evaluations += 1;
}

/// The count of evaluations of a probe that is evaluated in update ticks only, over `count` ticks
/// from `sim.tick` = `tick`, with `parameters`.
fn update_ticks(parameters: TickParameters, tick: i64, count: i64) -> i128 {
    let schedule = Schedule::new(vec![
        Rule::in_step(id("F-TICK.027"), Step::Water, count_update)
            .in_update_ticks_only()
            .as_probe(),
    ])
    .unwrap();
    let mut world = Updates::default();
    let mut tick_loop = tick_loop_with::<()>(parameters, 1, tick, 0);
    compute(&mut tick_loop, &schedule, &mut world, count);
    world.evaluations
}

// Rule: F-TICK.027
// Case 55 of F1-numbers-time-jobs.md.
#[test]
fn the_tick_before_an_update_tick() {
    assert_eq!(
        update_ticks(test_parameters(), 6, 1),
        expected_number(55, "update_ticks")
    );
}

// Rule: F-TICK.027
// Case 56 of F1-numbers-time-jobs.md.
#[test]
fn an_update_tick() {
    assert_eq!(
        update_ticks(test_parameters(), 7, 1),
        expected_number(56, "update_ticks")
    );
}

// Rule: F-TICK.027
// Case 57 of F1-numbers-time-jobs.md.
#[test]
fn the_tick_after_an_update_tick_and_twenty_ticks() {
    assert_eq!(
        update_ticks(test_parameters(), 8, 1),
        expected_number(57, "update_ticks")
    );
    assert_eq!(
        update_ticks(test_parameters(), 0, 20),
        expected_number(57, "update_ticks_in_ticks_1_to_20")
    );
}

/// The world of the probe of soil slides: the soil slides that are due, and for each tick the
/// tick number and the count of soil slides processed in it.
#[derive(Default)]
struct Slides {
    due: i64,
    processed: Vec<(Whole, i64)>,
}

/// Stands in the place of the rule of soil slides of `W4-soil.md`: processes the soil slides
/// that are due one by one, up to the limit of the tick.
fn slide(pass: &mut Pass<'_, Slides, ()>) {
    let limit = soil_slide_limit(pass.tick_number(), pass.parameters()).get();
    let mut processed = 0;
    while pass.world.due > 0 && processed < limit {
        pass.world.due -= 1;
        processed += 1;
    }
    let tick = pass.tick_number();
    pass.world.processed.push((tick, processed));
}

/// Computes `count` ticks from `sim.tick` = `tick` with `due` soil slides due.
fn slides(tick: i64, due: i64, count: i64) -> (Slides, Vec<i64>) {
    let schedule = Schedule::new(vec![
        Rule::in_step(id("F-TICK.029"), Step::Terrain, slide).as_probe(),
    ])
    .unwrap();
    let mut world = Slides {
        due,
        ..Slides::default()
    };
    let mut tick_loop = tick_loop_at::<()>(1, tick, 0);
    let mut pending = Vec::new();
    for _ in 0..count {
        compute(&mut tick_loop, &schedule, &mut world, 1);
        pending.push(world.due);
    }
    (world, pending)
}

// Rule: F-TICK.029
// Case 59 of F1-numbers-time-jobs.md.
#[test]
fn soil_slides_one_below_the_limit_of_an_update_tick() {
    let (world, pending) = slides(3, 499, 1);
    assert_eq!(world.processed, vec![(whole(4), 499)]);
    assert_eq!(
        world.processed[0].1 as i128,
        expected_number(59, "slides_processed")
    );
    assert_eq!(pending[0] as i128, expected_number(59, "slides_pending"));
}

// Rule: F-TICK.029
// Case 60 of F1-numbers-time-jobs.md.
#[test]
fn soil_slides_at_the_limit_of_an_update_tick() {
    let (world, pending) = slides(3, 500, 1);
    assert_eq!(
        world.processed[0].1 as i128,
        expected_number(60, "slides_processed")
    );
    assert_eq!(pending[0] as i128, expected_number(60, "slides_pending"));
}

// Rule: F-TICK.029, F-TICK.027
// Case 61 of F1-numbers-time-jobs.md.
#[test]
fn soil_slides_one_above_the_limit_of_an_update_tick_and_the_ticks_between_two_update_ticks() {
    // The ticks 4 to 8.
    let (world, pending) = slides(3, 501, 5);
    let ticks: Vec<i64> = world.processed.iter().map(|(tick, _)| tick.get()).collect();
    assert_eq!(ticks, vec![4, 5, 6, 7, 8]);
    assert_eq!(
        world.processed[0].1 as i128,
        expected_number(61, "slides_processed")
    );
    assert_eq!(pending[0] as i128, expected_number(61, "slides_pending"));
    let between: i64 = world.processed[1..4].iter().map(|(_, count)| count).sum();
    assert_eq!(
        between as i128,
        expected_number(61, "slides_processed_in_ticks_5_to_7")
    );
    assert_eq!(
        pending[3] as i128,
        expected_number(61, "slides_pending_after_tick_7")
    );
    assert_eq!(
        world.processed[4].1 as i128,
        expected_number(61, "slides_processed_in_next_update_tick")
    );
}

// Rule: F-TICK.029, F-TICK.027
// Case 98 of F1-numbers-time-jobs.md.
#[test]
fn soil_slides_in_one_second() {
    // The ticks 1 to 20.
    let (world, pending) = slides(0, 3000, 20);
    let ticks: Vec<i64> = world.processed.iter().map(|(tick, _)| tick.get()).collect();
    assert_eq!(ticks, (1..=20).collect::<Vec<i64>>());
    let processed: i64 = world.processed.iter().map(|(_, count)| count).sum();
    assert_eq!(
        processed as i128,
        expected_number(98, "slides_processed_in_ticks_1_to_20")
    );
    assert_eq!(
        pending[19] as i128,
        expected_number(98, "slides_pending_after_tick_20")
    );
}

/// The world of the match of case 72: the numbers that the probes drew and the commands that
/// they applied.
#[derive(Default, Clone, PartialEq, Eq, Debug)]
struct Match {
    drawn: Vec<Whole>,
    applied: Vec<(Whole, Whole, Whole)>,
}

fn draw_in_match(pass: &mut Pass<'_, Match, ()>) {
    let number = pass.draw_below(whole(1000));
    pass.world.drawn.push(number);
}

fn apply_in_match(pass: &mut Pass<'_, Match, ()>, command: &StoredCommand<()>) {
    let entry = (pass.tick_number(), command.player, command.arrival);
    pass.world.applied.push(entry);
}

fn accept(_: &()) -> bool {
    true
}

/// One run of the match of case 72: the state after every tick.
fn run_match() -> Vec<(Match, i64, u64, usize)> {
    let schedule = Schedule::new(vec![
        Rule::in_step(id("F-TICK.026"), Step::Combat, draw_in_match).as_probe(),
        Rule::in_step(id("F-TICK.025"), Step::Movement, draw_in_match).as_probe(),
        Rule::of_command(id("F-TICK.008"), accept, apply_in_match).as_probe(),
    ])
    .unwrap();
    let mut world = Match::default();
    let mut tick_loop = tick_loop_at::<()>(3, 6, 1234567);
    for stamp in [7, 8, 9] {
        for (player, arrival) in [(0, 5), (0, 4), (1, 9), (2, 0), (2, 1)] {
            let command = StoredCommand {
                stamp: whole(stamp),
                player: whole(player),
                arrival: whole(arrival),
                content: (),
            };
            tick_loop
                .receive(sim::tick::Arrival::FromRecording(command))
                .unwrap();
        }
    }
    let mut states = Vec::new();
    for _ in 0..100 {
        compute(&mut tick_loop, &schedule, &mut world, 1);
        states.push((
            world.clone(),
            tick_loop.tick().get(),
            tick_loop.random_state().value(),
            tick_loop.stored().len(),
        ));
    }
    states
}

// The case runs the match on three machines (A-CI.020, task PP1-16) and with the probe of case
// 67 (F-JOBS, task PP1-11). This test runs it twice on one machine with the probes of cases 54
// and 47, without the standard library in the simulation.
// Rule: F-TICK.031
// Case 72 of F1-numbers-time-jobs.md.
#[test]
fn runs_of_the_same_match_give_the_same_state_after_every_tick() {
    let first = run_match();
    let second = run_match();
    let differences = first
        .iter()
        .zip(&second)
        .filter(|(one, other)| one != other)
        .count();
    assert_eq!(
        differences as i128,
        expected_number(72, "state_differences")
    );
    assert_eq!(first.len(), 100);
}
