//! Cases 43 to 47, 84, 85, 96 and 97 of `F1-numbers-time-jobs.md`: commands of match
//! recordings, arrival numbers, the order of the commands of one tick and of the rules of one
//! command, the stamp of a command of a client, and commands that reach the server while a tick
//! is computed.

use sim::num::Whole;
use sim::tick::{
    Arrival, Pass, Rejection, Rule, RuleId, Schedule, Step, StoredCommand, TickLoop, TickValues,
};

use crate::common::{compute, id, position, tick_loop_at, whole};
use crate::support::expected_number;

/// The content of a probe command: its kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    First,
    Second,
}

/// One entry that a probe adds to its list: the identifier of the probe, the tick number, the
/// player number and the arrival number of the command.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Entry {
    probe: RuleId,
    tick: Whole,
    player: Whole,
    arrival: Whole,
    content: Kind,
}

#[derive(Default)]
struct Log {
    entries: Vec<Entry>,
}

fn any_kind(_: &Kind) -> bool {
    true
}

fn first_kind(kind: &Kind) -> bool {
    *kind == Kind::First
}

fn second_kind(kind: &Kind) -> bool {
    *kind == Kind::Second
}

/// Adds an entry for the command; the identifier of the probe is its own.
fn add_entry(probe: RuleId, pass: &mut Pass<'_, Log, Kind>, command: &StoredCommand<Kind>) {
    let entry = Entry {
        probe,
        tick: pass.tick_number(),
        player: command.player,
        arrival: command.arrival,
        content: command.content,
    };
    pass.world.entries.push(entry);
}

fn probe_f_tick_003(pass: &mut Pass<'_, Log, Kind>, command: &StoredCommand<Kind>) {
    add_entry(id("F-TICK.003"), pass, command);
}

fn probe_f_fix_004(pass: &mut Pass<'_, Log, Kind>, command: &StoredCommand<Kind>) {
    add_entry(id("F-FIX.004"), pass, command);
}

fn probe_f_fix_012(pass: &mut Pass<'_, Log, Kind>, command: &StoredCommand<Kind>) {
    add_entry(id("F-FIX.012"), pass, command);
}

/// A schedule with one probe that applies every command and adds an entry.
fn counting_schedule() -> Schedule<Log, Kind> {
    Schedule::new(vec![
        Rule::of_command(id("F-TICK.003"), any_kind, probe_f_tick_003).as_probe(),
    ])
    .unwrap()
}

fn recorded(stamp: i64, player: i64, arrival: i64, content: Kind) -> Arrival<Kind> {
    Arrival::FromRecording(StoredCommand {
        stamp: whole(stamp),
        player: whole(player),
        arrival: whole(arrival),
        content,
    })
}

fn client(player: i64, content: Kind) -> Arrival<Kind> {
    Arrival::FromClient {
        player: whole(player),
        content,
    }
}

/// The start of case 43: a match of 2 players, `sim.tick` 5, every arrival count 0, no stored
/// command.
fn start_of_case_43() -> TickLoop<Kind> {
    tick_loop_at(2, 5, 0)
}

/// Receives a command of a match recording from the start of case 43, computes 3 ticks, and
/// returns the commands applied, the commands stored and the arrival count of player 0.
fn recording_of_case_43(arrival: Arrival<Kind>) -> (i128, i128, i128) {
    let schedule = counting_schedule();
    let mut log = Log::default();
    let mut tick_loop = start_of_case_43();
    let _ = tick_loop.receive(arrival);
    compute(&mut tick_loop, &schedule, &mut log, 3);
    (
        log.entries.len() as i128,
        tick_loop.stored().len() as i128,
        tick_loop.arrival_count(whole(0)).unwrap().get() as i128,
    )
}

// Rule: F-TICK.005, F-TICK.007
// Case 43 of F1-numbers-time-jobs.md.
#[test]
fn a_command_of_a_match_recording_stamped_one_tick_below_the_count_of_ticks() {
    let mut tick_loop = start_of_case_43();
    assert_eq!(
        tick_loop.receive(recorded(4, 0, 0, Kind::First)),
        Err(Rejection::StampNotAboveTick)
    );
    let (applied, stored, arrival_count) = recording_of_case_43(recorded(4, 0, 0, Kind::First));
    assert_eq!(applied, expected_number(43, "commands_applied"));
    assert_eq!(stored, expected_number(43, "commands_stored"));
    assert_eq!(arrival_count, expected_number(43, "command.arrival_count"));
}

// Rule: F-TICK.005, F-TICK.007
// Case 44 of F1-numbers-time-jobs.md.
#[test]
fn a_command_of_a_match_recording_stamped_with_the_count_of_ticks() {
    let (applied, stored, arrival_count) = recording_of_case_43(recorded(5, 0, 0, Kind::First));
    assert_eq!(applied, expected_number(44, "commands_applied"));
    assert_eq!(stored, expected_number(44, "commands_stored"));
    assert_eq!(arrival_count, expected_number(44, "command.arrival_count"));
}

// Rule: F-TICK.005, F-TICK.007, F-TICK.010
// Case 45 of F1-numbers-time-jobs.md.
#[test]
fn a_command_of_a_match_recording_stamped_one_tick_above_the_count_of_ticks() {
    let schedule = counting_schedule();
    let mut log = Log::default();
    let mut tick_loop = start_of_case_43();
    assert_eq!(tick_loop.receive(recorded(6, 0, 0, Kind::First)), Ok(()));
    compute(&mut tick_loop, &schedule, &mut log, 3);
    // The command is applied in step_commands of the tick with the tick number 6.
    assert_eq!(log.entries.len(), 1);
    assert_eq!(log.entries[0].tick, whole(6));
    assert_eq!(
        log.entries.len() as i128,
        expected_number(45, "commands_applied")
    );
    assert_eq!(
        tick_loop.stored().len() as i128,
        expected_number(45, "commands_stored")
    );
    assert_eq!(
        tick_loop.arrival_count(whole(0)).unwrap().get() as i128,
        expected_number(45, "command.arrival_count")
    );

    // From the same start: the player number 2 is no player number of a match of 2 players.
    let mut tick_loop = start_of_case_43();
    assert_eq!(
        tick_loop.receive(recorded(6, 2, 0, Kind::First)),
        Err(Rejection::UnknownPlayer)
    );
    assert_eq!(
        tick_loop.stored().len() as i128,
        expected_number(45, "commands_stored_of_unknown_player")
    );
}

// Rule: F-TICK.005, F-TICK.006
// Case 46 of F1-numbers-time-jobs.md.
#[test]
fn arrival_numbers_and_the_restoring_of_an_earlier_reversible_state() {
    let schedule = counting_schedule();
    let mut log = Log::default();
    let mut tick_loop = tick_loop_at::<Kind>(2, 5, 0);
    // Five commands in the order of players 0, 1, 0, 1, 0; the third command of player 0 has
    // the same content as the first.
    for (player, content) in [
        (0, Kind::First),
        (1, Kind::First),
        (0, Kind::Second),
        (1, Kind::Second),
        (0, Kind::First),
    ] {
        assert_eq!(tick_loop.receive(client(player, content)), Ok(()));
    }
    let of_player = |tick_loop: &TickLoop<Kind>, player: i64| -> Vec<Whole> {
        tick_loop
            .stored()
            .iter()
            .filter(|command| command.player == whole(player))
            .map(|command| command.arrival)
            .collect()
    };
    assert_eq!(
        of_player(&tick_loop, 0)[2].get() as i128,
        expected_number(46, "arrival_of_third_command_of_player_0")
    );
    assert_eq!(
        of_player(&tick_loop, 1)[1].get() as i128,
        expected_number(46, "arrival_of_second_command_of_player_1")
    );

    // 100 ticks; the reversible values after the tick with the tick number 50 are kept.
    let mut after_tick_50 = None;
    for _ in 0..100 {
        tick_loop.compute_tick(&schedule, &mut log);
        tick_loop.receive_waiting();
        if tick_loop.tick() == whole(50) {
            after_tick_50 = Some(tick_loop.reversible());
        }
    }
    assert_eq!(
        tick_loop.arrival_count(whole(0)).unwrap().get() as i128,
        expected_number(46, "count_of_player_0")
    );
    assert_eq!(
        tick_loop.arrival_count(whole(1)).unwrap().get() as i128,
        expected_number(46, "count_of_player_1")
    );

    // The probe sets sim.tick and random.state and changes no value of the ledger.
    let values: TickValues = after_tick_50.unwrap();
    tick_loop.restore(values);
    assert_eq!(tick_loop.reversible(), values);
    assert_eq!(
        tick_loop.arrival_count(whole(0)).unwrap().get() as i128,
        expected_number(46, "count_of_player_0_after_restoring")
    );
    assert_eq!(tick_loop.receive(client(0, Kind::First)), Ok(()));
    let last = tick_loop.stored().last().unwrap();
    assert_eq!(
        last.arrival.get() as i128,
        expected_number(46, "arrival_of_next_command_of_player_0_after_restoring")
    );
    assert_eq!(
        tick_loop.stored().len() as i128,
        expected_number(46, "commands_stored")
    );
}

// Rule: F-TICK.008, F-TICK.010, F-TICK.023
// Case 47 of F1-numbers-time-jobs.md.
#[test]
fn the_order_of_the_commands_of_one_tick() {
    // The commands of player 0 are of a kind whose probe is F-TICK.003, those of players 1 and 2
    // of a kind whose probe is F-FIX.004.
    let schedule = Schedule::new(vec![
        Rule::of_command(id("F-TICK.003"), first_kind, probe_f_tick_003).as_probe(),
        Rule::of_command(id("F-FIX.004"), second_kind, probe_f_fix_004).as_probe(),
    ])
    .unwrap();
    let mut log = Log::default();
    let mut tick_loop = tick_loop_at::<Kind>(3, 6, 0);
    let commands = [(0, 5), (0, 4), (1, 9), (2, 0), (2, 1)];
    for stamp in [7, 8, 9] {
        for (player, arrival) in commands {
            let kind = if player == 0 {
                Kind::First
            } else {
                Kind::Second
            };
            assert_eq!(
                tick_loop.receive(recorded(stamp, player, arrival, kind)),
                Ok(())
            );
        }
    }
    compute(&mut tick_loop, &schedule, &mut log, 3);
    for stamp in [7, 8, 9] {
        let list: Vec<(Whole, Whole)> = log
            .entries
            .iter()
            .filter(|entry| entry.tick == whole(stamp))
            .map(|entry| (entry.player, entry.arrival))
            .collect();
        for (player, arrival) in commands {
            let name = format!("tick_{stamp}_position_of_player_{player}_arrival_{arrival}");
            assert_eq!(
                position(&list, &(whole(player), whole(arrival))),
                expected_number(47, &name),
                "{name}"
            );
        }
    }
}

/// The world of case 84: the tick number in which each command was applied.
fn record_application(pass: &mut Pass<'_, Log, Kind>, command: &StoredCommand<Kind>) {
    add_entry(id("F-TICK.033"), pass, command);
}

// Rule: F-TICK.033, F-TICK.005
// Case 84 of F1-numbers-time-jobs.md.
#[test]
fn the_stamp_of_a_command_of_a_client() {
    let schedule = Schedule::new(vec![
        Rule::of_command(id("F-TICK.033"), any_kind, record_application).as_probe(),
    ])
    .unwrap();
    let mut log = Log::default();
    let mut tick_loop = tick_loop_at::<Kind>(2, 5, 0);
    assert_eq!(tick_loop.receive(client(1, Kind::First)), Ok(()));
    compute(&mut tick_loop, &schedule, &mut log, 3);
    let command = &tick_loop.stored()[0];
    assert_eq!(command.stamp.get() as i128, expected_number(84, "stamp"));
    assert_eq!(
        command.player.get() as i128,
        expected_number(84, "player_number")
    );
    assert_eq!(log.entries.len(), 1);
    assert_eq!(
        log.entries[0].tick.get() as i128,
        expected_number(84, "tick_of_application")
    );
}

/// A command of the client of player 0 reaches the server during the step of the probe, in the
/// tick with the tick number 6.
fn reach_in_tick_6(pass: &mut Pass<'_, Log, Kind>) {
    if pass.tick_number() == whole(6) {
        pass.reach_server(client(0, Kind::First));
    }
}

// Rule: F-TICK.034, F-TICK.033, F-TICK.006
// Case 85 of F1-numbers-time-jobs.md.
#[test]
fn commands_that_reach_the_server_while_a_tick_is_computed() {
    let schedule = Schedule::new(vec![
        Rule::in_step(id("F-TICK.034"), Step::Commands, reach_in_tick_6).as_probe(),
        Rule::in_step(id("F-TICK.033"), Step::Work, reach_in_tick_6).as_probe(),
        Rule::of_command(id("F-TICK.005"), any_kind, record_application).as_probe(),
    ])
    .unwrap();
    let mut log = Log::default();
    let mut tick_loop = tick_loop_at::<Kind>(1, 5, 0);
    // The tick with the tick number 6. While it is computed, no command is received.
    tick_loop.compute_tick(&schedule, &mut log);
    assert_eq!(tick_loop.stored().len(), 0);
    assert_eq!(tick_loop.waiting().len(), 2);
    // After step_snapshot the waiting commands are received in the order in which they reached
    // the server.
    let results = tick_loop.receive_waiting();
    assert_eq!(results, vec![Ok(()), Ok(())]);
    assert!(tick_loop.waiting().is_empty());
    // The tick with the tick number 7.
    tick_loop.compute_tick(&schedule, &mut log);
    tick_loop.receive_waiting();

    let stored = tick_loop.stored();
    assert_eq!(
        stored[0].stamp.get() as i128,
        expected_number(85, "stamp_of_command_during_step_commands")
    );
    assert_eq!(
        stored[1].stamp.get() as i128,
        expected_number(85, "stamp_of_command_during_step_work")
    );
    let applied_in = |tick: i64| {
        log.entries
            .iter()
            .filter(|entry| entry.tick == whole(tick))
            .count() as i128
    };
    assert_eq!(
        applied_in(6),
        expected_number(85, "commands_applied_in_tick_6")
    );
    assert_eq!(
        applied_in(7),
        expected_number(85, "commands_applied_in_tick_7")
    );
    assert_eq!(
        stored[0].arrival.get() as i128,
        expected_number(85, "arrival_of_command_during_step_commands")
    );
    assert_eq!(
        stored[1].arrival.get() as i128,
        expected_number(85, "arrival_of_command_during_step_work")
    );
}

/// The start of cases 96 and 97: a match of 1 player, `sim.tick` 6, two commands of a match
/// recording with the stamp 7, the player number 0 and the arrival numbers 0 and 1.
fn start_of_case_96(first: Kind, second: Kind) -> TickLoop<Kind> {
    let mut tick_loop = tick_loop_at::<Kind>(1, 6, 0);
    assert_eq!(tick_loop.receive(recorded(7, 0, 0, first)), Ok(()));
    assert_eq!(tick_loop.receive(recorded(7, 0, 1, second)), Ok(()));
    tick_loop
}

/// The list of a run: the identifier of the probe and the arrival number of each entry.
fn run_one_tick(schedule: &Schedule<Log, Kind>, first: Kind, second: Kind) -> Vec<(RuleId, Whole)> {
    let mut log = Log::default();
    let mut tick_loop = start_of_case_96(first, second);
    compute(&mut tick_loop, schedule, &mut log, 1);
    assert_eq!(tick_loop.tick(), whole(7));
    log.entries
        .iter()
        .map(|entry| (entry.probe, entry.arrival))
        .collect()
}

// Rule: F-TICK.010, F-TICK.023
// Case 96 of F1-numbers-time-jobs.md.
#[test]
fn the_order_of_the_rules_of_one_command() {
    // Given in this order: F-TICK.003, F-FIX.004.
    let first_run = Schedule::new(vec![
        Rule::of_command(id("F-TICK.003"), any_kind, probe_f_tick_003).as_probe(),
        Rule::of_command(id("F-FIX.004"), any_kind, probe_f_fix_004).as_probe(),
    ])
    .unwrap();
    let list = run_one_tick(&first_run, Kind::First, Kind::First);
    for (probe, arrival, name) in [
        ("F-FIX.004", 0, "position_of_f_fix_004_of_arrival_0"),
        ("F-TICK.003", 0, "position_of_f_tick_003_of_arrival_0"),
        ("F-FIX.004", 1, "position_of_f_fix_004_of_arrival_1"),
        ("F-TICK.003", 1, "position_of_f_tick_003_of_arrival_1"),
    ] {
        assert_eq!(
            position(&list, &(id(probe), whole(arrival))),
            expected_number(96, name),
            "{name}"
        );
    }

    let second_run = Schedule::new(vec![
        Rule::of_command(id("F-TICK.003"), any_kind, probe_f_tick_003).as_probe(),
        Rule::of_command(id("F-FIX.004"), any_kind, probe_f_fix_004)
            .following(id("F-TICK.003"))
            .as_probe(),
    ])
    .unwrap();
    let list = run_one_tick(&second_run, Kind::First, Kind::First);
    for (probe, arrival, name) in [
        ("F-TICK.003", 0, "named_position_of_f_tick_003_of_arrival_0"),
        ("F-FIX.004", 0, "named_position_of_f_fix_004_of_arrival_0"),
        ("F-TICK.003", 1, "named_position_of_f_tick_003_of_arrival_1"),
        ("F-FIX.004", 1, "named_position_of_f_fix_004_of_arrival_1"),
    ] {
        assert_eq!(
            position(&list, &(id(probe), whole(arrival))),
            expected_number(96, name),
            "{name}"
        );
    }
}

// Rule: F-TICK.010
// Case 97 of F1-numbers-time-jobs.md.
#[test]
fn a_follower_of_a_rule_that_is_not_a_rule_of_the_command() {
    // Given in this order: F-FIX.004, F-FIX.012, F-TICK.003.
    let rules = vec![
        Rule::of_command(id("F-FIX.004"), any_kind, probe_f_fix_004)
            .following(id("F-TICK.003"))
            .as_probe(),
        Rule::of_command(id("F-FIX.012"), first_kind, probe_f_fix_012).as_probe(),
        Rule::of_command(id("F-TICK.003"), second_kind, probe_f_tick_003).as_probe(),
    ];
    let schedule = Schedule::new(rules);
    let build_failures = i128::from(schedule.is_err());
    assert_eq!(build_failures, expected_number(97, "build_failures"));
    let list = run_one_tick(&schedule.unwrap(), Kind::First, Kind::Second);
    for (probe, arrival, name) in [
        ("F-FIX.012", 0, "position_of_f_fix_012_of_arrival_0"),
        ("F-FIX.004", 0, "position_of_f_fix_004_of_arrival_0"),
        ("F-TICK.003", 1, "position_of_f_tick_003_of_arrival_1"),
        ("F-FIX.004", 1, "position_of_f_fix_004_of_arrival_1"),
    ] {
        assert_eq!(
            position(&list, &(id(probe), whole(arrival))),
            expected_number(97, name),
            "{name}"
        );
    }
    assert_eq!(list.len(), 4);
}

// Rule: F-TICK.008
#[test]
fn two_commands_of_one_player_with_the_same_arrival_number_keep_the_order_in_which_they_were_stored()
 {
    // Q-F1-007, recommended option 1: only a changed match recording holds two such commands.
    let schedule = counting_schedule();
    let mut log = Log::default();
    let mut tick_loop = tick_loop_at::<Kind>(1, 0, 0);
    assert_eq!(tick_loop.receive(recorded(1, 0, 3, Kind::Second)), Ok(()));
    assert_eq!(tick_loop.receive(recorded(1, 0, 3, Kind::First)), Ok(()));
    compute(&mut tick_loop, &schedule, &mut log, 1);
    let applied: Vec<Kind> = log.entries.iter().map(|entry| entry.content).collect();
    assert_eq!(applied, vec![Kind::Second, Kind::First]);
}
