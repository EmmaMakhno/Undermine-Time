//! Cases 43 to 47, 84, 85, 96, 97 and 103 of `F1-numbers-time-jobs.md`: commands of match
//! recordings, arrival numbers, the order of the commands of one tick and of the rules of one
//! command, the stamp of a command of a client, and commands that reach the server while a tick
//! is computed, which the server program holds until the tick has ended.

use sim::num::Whole;
use sim::tick::{
    Arrival, Pass, Rejection, Rule, RuleId, Schedule, Step, StoredCommand, TickLoop, TickValues,
};

use crate::builds::build_program;
use crate::common::{compute, id, position, tick_loop_at, whole};
use crate::support::expected_number;

/// The program of case 97, which the test of the case also builds as a probe file of the library.
mod program_of_case_97 {
    use sim::{num, rules_of_program, tick};
    include!("programs/case_97.rs");
}

/// The program file of case 97.
const CASE_97: &str = include_str!("programs/case_97.rs");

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
    /// The commands that reached the server while a tick was computed, in the order in which
    /// they reached it. The server program holds them, outside the library `crates/sim`
    /// (N-SERVER.012); in this test the world of the probes stands in its place.
    waiting: Vec<Arrival<Kind>>,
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

/// In the tick with the tick number 6, a command of the client of player 0 reaches the server
/// during `step_commands`: the server program holds it. Its content is of the first kind, so that
/// the test can find it in `command.stored`.
fn reach_during_step_commands(pass: &mut Pass<'_, Log, Kind>) {
    if pass.tick_number() == whole(6) {
        pass.world.waiting.push(client(0, Kind::First));
    }
}

/// In the tick with the tick number 6, a command of the client of player 0 reaches the server
/// during `step_work`: the server program holds it. Its content is of the second kind.
fn reach_during_step_work(pass: &mut Pass<'_, Log, Kind>) {
    if pass.tick_number() == whole(6) {
        pass.world.waiting.push(client(0, Kind::Second));
    }
}

/// The kind of a command that reaches the server.
fn kind_of(arrival: &Arrival<Kind>) -> Kind {
    match arrival {
        Arrival::FromClient { content, .. } => *content,
        Arrival::FromRecording(command) => command.content,
    }
}

// Rule: F-TICK.034, F-TICK.033, F-TICK.006
// Case 85 of F1-numbers-time-jobs.md.
#[test]
fn commands_that_reach_the_server_while_a_tick_is_computed() {
    let schedule = Schedule::new(vec![
        Rule::in_step(id("F-TICK.034"), Step::Commands, reach_during_step_commands).as_probe(),
        Rule::in_step(id("F-TICK.033"), Step::Work, reach_during_step_work).as_probe(),
        Rule::of_command(id("F-TICK.005"), any_kind, record_application).as_probe(),
    ])
    .unwrap();
    let mut log = Log::default();
    let mut tick_loop = tick_loop_at::<Kind>(1, 5, 0);
    // The tick with the tick number 6. The tick loop receives a command only through `receive`,
    // which cannot run while `compute_tick` holds the tick loop: both commands wait in the
    // server program.
    tick_loop.compute_tick(&schedule, &mut log);
    assert!(tick_loop.stored().is_empty());
    let kinds: Vec<Kind> = log.waiting.iter().map(kind_of).collect();
    assert_eq!(kinds, vec![Kind::First, Kind::Second]);
    // After step_snapshot of the tick the server program receives the waiting commands, in the
    // order in which they reached the server (act (f) of N-SERVER.012).
    for arrival in std::mem::take(&mut log.waiting) {
        assert_eq!(tick_loop.receive(arrival), Ok(()));
    }
    // The tick with the tick number 7.
    tick_loop.compute_tick(&schedule, &mut log);
    assert!(log.waiting.is_empty());

    let stored_of = |kind: Kind| {
        tick_loop
            .stored()
            .iter()
            .find(|command| command.content == kind)
            .unwrap()
    };
    let during_step_commands = stored_of(Kind::First);
    let during_step_work = stored_of(Kind::Second);
    assert_eq!(
        during_step_commands.stamp.get() as i128,
        expected_number(85, "stamp_of_command_during_step_commands")
    );
    assert_eq!(
        during_step_work.stamp.get() as i128,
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
        during_step_commands.arrival.get() as i128,
        expected_number(85, "arrival_of_command_during_step_commands")
    );
    assert_eq!(
        during_step_work.arrival.get() as i128,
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
    use program_of_case_97::{Kind, List, RULES};

    // The build builds the program: the library with the program file of the case as a probe
    // file, whose table `rules_of_program!` checks while the program is built.
    let (build_failures, errors) = build_program("case-97", &[CASE_97]);
    assert_eq!(
        build_failures,
        expected_number(97, "build_failures"),
        "{errors}"
    );

    // One tick with the same rules, which this test program holds and whose check its build
    // passed. The start of case 96, with a command of the first kind (arrival number 0) and one
    // of the second kind (arrival number 1).
    let schedule = Schedule::new(RULES.to_vec()).unwrap();
    let mut tick_loop = tick_loop_at::<Kind>(1, 6, 0);
    for (arrival, content) in [(0, Kind::First), (1, Kind::Second)] {
        let command = StoredCommand {
            stamp: whole(7),
            player: whole(0),
            arrival: whole(arrival),
            content,
        };
        assert_eq!(tick_loop.receive(Arrival::FromRecording(command)), Ok(()));
    }
    let mut list = List::default();
    compute(&mut tick_loop, &schedule, &mut list, 1);
    assert_eq!(tick_loop.tick(), whole(7));
    let expected = [
        ("F-FIX.012", 0, "position_of_f_fix_012_of_arrival_0"),
        ("F-FIX.004", 0, "position_of_f_fix_004_of_arrival_0"),
        ("F-TICK.003", 1, "position_of_f_tick_003_of_arrival_1"),
        ("F-FIX.004", 1, "position_of_f_fix_004_of_arrival_1"),
    ];
    for (probe, arrival, name) in expected {
        assert_eq!(
            position(&list.entries, &(id(probe), whole(arrival))),
            expected_number(97, name),
            "{name}"
        );
    }
    assert_eq!(list.entries.len(), expected.len());
}

/// The content of a command of case 103: its place of receipt.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Receipt {
    First,
    Second,
    Third,
}

fn any_receipt(_: &Receipt) -> bool {
    true
}

/// Each command of case 103 adds its place of receipt to a list.
fn add_receipt(pass: &mut Pass<'_, Vec<Receipt>, Receipt>, command: &StoredCommand<Receipt>) {
    pass.world.push(command.content);
}

// The order of two commands of one player with the same arrival number is the order in which
// they stand in `command.stored` (Q-F1-007): only a changed match recording holds two such
// commands.
// Rule: F-TICK.008, F-TICK.007
// Case 103 of F1-numbers-time-jobs.md.
#[test]
fn two_commands_of_one_player_with_the_same_arrival_number() {
    let schedule = Schedule::new(vec![
        Rule::of_command(id("F-TICK.008"), any_receipt, add_receipt).as_probe(),
    ])
    .unwrap();
    // A match of 1 player with the player number 0; `sim.tick` = 6; `command.stored` is empty.
    let mut tick_loop = tick_loop_at::<Receipt>(1, 6, 0);
    assert!(tick_loop.stored().is_empty());
    for (arrival, receipt) in [
        (1, Receipt::First),
        (0, Receipt::Second),
        (1, Receipt::Third),
    ] {
        let command = StoredCommand {
            stamp: whole(7),
            player: whole(0),
            arrival: whole(arrival),
            content: receipt,
        };
        assert_eq!(tick_loop.receive(Arrival::FromRecording(command)), Ok(()));
    }
    let mut list = Vec::new();
    compute(&mut tick_loop, &schedule, &mut list, 1);
    assert_eq!(tick_loop.tick(), whole(7));
    for (receipt, name) in [
        (Receipt::First, "position_of_first_received_command"),
        (Receipt::Second, "position_of_second_received_command"),
        (Receipt::Third, "position_of_third_received_command"),
    ] {
        assert_eq!(
            position(&list, &receipt),
            expected_number(103, name),
            "{name}"
        );
    }
    assert_eq!(list.len(), 3);
}
