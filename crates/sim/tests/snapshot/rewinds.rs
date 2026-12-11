//! The rewind and the replay: cases 30 to 45 and 49 to 52 of `F2-state-snapshots.md`, and the
//! parts of cases 3, 4 and 48 that carry out a rewind (F-SNAP.009 to F-SNAP.022, F-STATE.001,
//! F-STATE.004, F-STATE.005, F-STATE.013, F-STATE.017).

use std::cell::Cell;

use sim::num::Whole;
use sim::snapshot::{
    DiscardedCommands, Replaying, RewindPending, RewindTarget, SnapshotParameters, SnapshotsStored,
    WaitingRejection,
};
use sim::state::values::{ArrivalCount, CommandStored, SimTick};
use sim::state::{
    Access, Event, Owner, Part, StateValue, StepRule, WorldInTick, registry, step_rule,
};
use sim::tick::{Arrival, Rejection, Rule, Step};

use crate::game::{DRAW_PROBE, Game, LEDGER_PROBE, ProbeCommand, Start, THINGS_PROBE, base_match};
use crate::state_probes::{
    ProbeLedgerValue, ProbeSystemEvent, ProbeThing, ProbeThingValue, ProbeValue, whole,
};
use crate::support::{count, expected, expected_exact, minutes_of, seconds_of};

/// A command of the kind `order` with the content `target` from a match recording.
fn order(game: &mut Game, stamp: i64, player: i64, arrival: i64, target: i64) {
    game.recording(stamp, player, arrival, ProbeCommand::Order(whole(target)));
}

/// A probe command from the client of `player`.
fn from_client(player: i64, content: ProbeCommand) -> Arrival<ProbeCommand> {
    Arrival::FromClient {
        player: whole(player),
        content,
    }
}

/// A probe command of a match recording.
fn from_recording(
    stamp: i64,
    player: i64,
    arrival: i64,
    content: ProbeCommand,
) -> Arrival<ProbeCommand> {
    Arrival::FromRecording(sim::tick::StoredCommand {
        stamp: whole(stamp),
        player: whole(player),
        arrival: whole(arrival),
        content,
    })
}

// The first start of case 3: the probes of the base match change the values of the kinds (y)
// and (z); a rule file lists no value of another kind today.
// Rule: F-STATE.004, F-STATE.001
// Case 3 of F2-state-snapshots.md.
#[test]
fn a_rewind_restores_every_kind_of_the_reversible_state() {
    let mut game = base_match(Some(17));
    game.run(27);
    assert_eq!(game.sim_tick(), 17);
    assert_eq!(
        game.differences_to_copy(17),
        expected(3, "reversible_state_differences")
    );
}

// The first start of case 4, and the six values of the kinds (f) and (g) in the program registry.
// Rule: F-STATE.005, F-STATE.001
// Case 4 of F2-state-snapshots.md.
#[test]
fn a_rewind_leaves_the_ledger_as_it_was() {
    let mut game = base_match(Some(17));
    game.run(26);
    game.compute();
    // The values directly before the rewind: after `step_snapshot` of the tick 27.
    let ledger_before = game.ledger_value();
    let counts_before = [game.arrival_count(0), game.arrival_count(1)];
    game.after_tick();
    assert_eq!(game.rewinds_carried_out(), 1);
    let ledger_differences = usize::from(game.ledger_value() != ledger_before)
        + usize::from([game.arrival_count(0), game.arrival_count(1)] != counts_before);
    assert_eq!(count(ledger_differences), expected(4, "ledger_differences"));

    let program = registry();
    let named_values_in_ledger = [
        CommandStored::NAME,
        ArrivalCount::NAME,
        SnapshotsStored::NAME,
        RewindPending::NAME,
        RewindTarget::NAME,
        Replaying::NAME,
    ]
    .iter()
    .filter(|name| {
        program
            .iter()
            .any(|entry| entry.name() == **name && entry.part() == Part::Ledger)
    })
    .count();
    assert_eq!(
        count(named_values_in_ledger),
        expected(4, "named_values_in_ledger")
    );
    // `snapshot.rewinds` and `snapshot.discarded_commands` are in the ledger as well.
    for name in ["snapshot.rewinds", DiscardedCommands::NAME] {
        assert!(
            program
                .iter()
                .any(|entry| entry.name() == name && entry.part() == Part::Ledger),
            "{name}"
        );
    }
}

// The test of §19.7: step, save a copy, step, rewind, compare.
// Rule: F-SNAP.009, F-SNAP.010, F-SNAP.011, F-SNAP.012, F-SNAP.013, F-SNAP.014, F-SNAP.015, F-SNAP.016, F-SNAP.017, F-SNAP.018, F-SNAP.019
// Case 30 of F2-state-snapshots.md.
#[test]
fn step_save_a_copy_step_rewind_compare() {
    let mut game = base_match(Some(17));
    game.run(17);
    assert_eq!(
        game.probe_value(),
        expected(30, "probe_value_after_tick_17")
    );
    game.run(9);
    assert_eq!(game.sim_tick(), 26);
    assert_eq!(
        count(game.stored().len()),
        expected(30, "commands_stored_before")
    );
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(30, "snapshots_before")
    );
    assert_eq!(
        game.probe_value(),
        expected(30, "probe_value_after_tick_26")
    );

    game.run(1);
    assert_eq!(game.sim_tick(), expected(30, "sim.tick"));
    assert_eq!(
        game.differences_to_copy(17),
        expected(30, "reversible_state_differences")
    );
    assert_eq!(game.probe_value(), expected(30, "probe.value"));
    assert_eq!(
        i128::from(game.tick_loop.random_state().value()),
        expected(30, "random.state")
    );
    assert_eq!(
        game.next_identifier(),
        expected(30, "state.next_identifier")
    );
    assert_eq!(count(game.things().len()), expected(30, "things"));
    assert_eq!(
        game.exists(1),
        expected(30, "things_found_with_identifier_1")
    );
    assert_eq!(game.ledger_value(), expected(30, "probe.ledger_value"));
    assert_eq!(count(game.stored().len()), expected(30, "commands_stored"));
    assert_eq!(
        count(game.discarded().len()),
        expected(30, "commands_discarded")
    );
    let stamps: Vec<i64> = game
        .discarded()
        .iter()
        .map(|discarded| discarded.command.stamp.get())
        .collect();
    assert_eq!(stamps, vec![25, 27]);
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(30, "snapshots")
    );
    assert_eq!(
        game.last_snapshot(),
        expected(30, "tick_number_of_last_snapshot")
    );
    assert_eq!(game.replayed_ticks, expected(30, "replayed_ticks"));
    assert_eq!(
        game.rewind_pending(),
        expected(30, "snapshot.rewind_pending")
    );
    assert_eq!(game.replaying(), expected(30, "snapshot.replaying"));
    let rewinds = game.rewinds();
    assert_eq!(count(rewinds.len()), expected(30, "rewinds_recorded"));
    assert_eq!(
        i128::from(rewinds[0].tick_before.get()),
        expected(30, "tick_number_of_recorded_rewind")
    );
    assert_eq!(
        i128::from(rewinds[0].target.get()),
        expected(30, "target_of_recorded_rewind")
    );
}

// Rule: F-SNAP.012, F-SNAP.013, F-SNAP.019, F-SNAP.016, F-STATE.010
// Case 31 of F2-state-snapshots.md.
#[test]
fn the_match_after_a_rewind() {
    let mut game = base_match(Some(17));
    game.run(27);
    assert_eq!(game.sim_tick(), 17);
    game.recording(18, 0, 2, ProbeCommand::Create(whole(180)));
    game.run(10);
    assert_eq!(game.sim_tick(), expected(31, "sim.tick"));
    assert_eq!(
        game.rewinds_carried_out(),
        expected(31, "rewinds_carried_out")
    );
    assert_eq!(game.probe_value(), expected(31, "probe.value"));
    assert_eq!(game.ledger_value(), expected(31, "probe.ledger_value"));
    assert_eq!(
        game.thing_with_value(180),
        expected(31, "identifier_of_thing_of_command")
    );
    assert_eq!(
        game.thing_with_value(220),
        expected(31, "identifier_of_thing_of_tick_22")
    );
    assert_eq!(
        game.exists(1),
        expected(31, "things_found_with_identifier_1")
    );
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(31, "snapshots")
    );
    assert_eq!(count(game.stored().len()), expected(31, "commands_stored"));
    assert_eq!(
        count(game.discarded().len()),
        expected(31, "commands_discarded")
    );
    for discarded in game.discarded() {
        assert_eq!(
            i128::from(discarded.rewind.get()),
            expected(31, "rewind_number_of_discarded_commands")
        );
    }
    assert_eq!(
        i128::from(game.discarded()[0].command.stamp.get()),
        expected(31, "stamp_of_first_discarded_command")
    );
    assert_eq!(
        i128::from(game.discarded()[1].command.stamp.get()),
        expected(31, "stamp_of_second_discarded_command")
    );

    order(&mut game, 28, 0, 3, 20);
    let replayed_before = game.replayed_ticks;
    game.run(1);
    assert_eq!(
        game.sim_tick(),
        expected(31, "sim_tick_after_second_rewind")
    );
    assert_eq!(
        game.differences_to_copy(20),
        expected(31, "differences_after_second_rewind")
    );
    assert_eq!(
        game.replayed_ticks - replayed_before,
        expected(31, "replayed_ticks_of_second_rewind")
    );
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(31, "snapshots_after_second_rewind")
    );
    assert_eq!(
        game.last_snapshot(),
        expected(31, "tick_number_of_last_snapshot_after_second_rewind")
    );
}

// Rule: F-SNAP.009, F-SNAP.021
// Case 32 of F2-state-snapshots.md.
#[test]
fn the_moment_of_a_rewind_and_the_commands_that_waited_during_its_tick() {
    let mut game = base_match(Some(17));
    game.run(26);
    game.plan(27, false, from_client(0, ProbeCommand::Add(whole(7))));
    game.run(1);
    assert!(game.reading.carried_out());
    assert_eq!(game.ledger_value(), expected(32, "probe.ledger_value"));
    assert_eq!(count(game.stored().len()), expected(32, "commands_stored"));
    assert_eq!(
        count(game.discarded().len()),
        expected(32, "commands_discarded")
    );
    assert_eq!(game.rejected, expected(32, "commands_rejected"));
    assert_eq!(game.results, vec![Err(WaitingRejection::RewindCarriedOut)]);
    assert_eq!(
        game.arrival_count(0),
        expected(32, "arrival_count_of_player_0")
    );
    let applied = game.applied();
    game.run(1);
    assert_eq!(game.sim_tick(), 18);
    assert_eq!(
        count(game.applied() - applied),
        expected(32, "commands_applied_in_next_tick")
    );

    // Second start: no rewind is ordered.
    let mut second = base_match(None);
    second.run(26);
    assert_eq!(
        second.rewinds_carried_out(),
        expected(32, "rewinds_carried_out_without_order")
    );
    assert_eq!(second.sim_tick(), expected(32, "sim_tick_without_order"));

    // Third start: the target 28, above the present tick.
    let mut third = base_match(Some(28));
    third.run(26);
    third.plan(27, false, from_client(0, ProbeCommand::Add(whole(7))));
    third.run(1);
    assert!(!third.reading.carried_out());
    assert_eq!(third.results, vec![Ok(())]);
    assert_eq!(
        third.rewinds_carried_out(),
        expected(32, "rewinds_carried_out_with_target_28")
    );
    let waiting = third.stored().last().unwrap();
    assert_eq!(waiting.content, ProbeCommand::Add(whole(7)));
    assert_eq!(
        i128::from(waiting.stamp.get()),
        expected(32, "stamp_of_waiting_command_with_target_28")
    );
    assert_eq!(
        count(third.stored().len()),
        expected(32, "commands_stored_with_target_28")
    );
    assert_eq!(
        third.arrival_count(0),
        expected(32, "arrival_count_of_player_0_with_target_28")
    );
}

/// The match of cases 33 to 41: the small test parameter file, the probes `rules`, and a command
/// of the kind `order` with the stamp `stamp`, the player 0, the arrival number 0 and the content
/// `target`, computed for `stamp` ticks.
fn ordered_match(rules: &[Rule<WorldInTick, ProbeCommand>], stamp: i64, target: i64) -> Game {
    let mut game = Start::small().with_rules(rules).game();
    order(&mut game, stamp, 0, 0, target);
    game.run(usize::try_from(stamp).unwrap());
    game
}

/// The six numbers that cases 33 to 41 read, for the case `case`.
fn assert_rewind_numbers(case: u32, game: &Game, target: i64) {
    assert_eq!(i128::from(target), expected(case, "target"));
    assert_eq!(
        game.rewinds_carried_out(),
        expected(case, "rewinds_carried_out")
    );
    assert_eq!(game.sim_tick(), expected(case, "sim.tick"));
    assert_eq!(game.replayed_ticks, expected(case, "replayed_ticks"));
    assert_eq!(
        game.rewind_pending(),
        expected(case, "snapshot.rewind_pending")
    );
    assert_eq!(
        count(game.stored().len()),
        expected(case, "commands_stored")
    );
}

// Rule: F-SNAP.010
// Case 33 of F2-state-snapshots.md.
#[test]
fn a_rewind_one_tick_shorter_than_the_window() {
    let game = ordered_match(&[], 75, 16);
    assert_rewind_numbers(33, &game, 16);
}

// Rule: F-SNAP.010
// Case 34 of F2-state-snapshots.md.
#[test]
fn a_rewind_of_the_length_of_the_window() {
    let game = ordered_match(&[], 75, 15);
    assert_rewind_numbers(34, &game, 15);
}

// Rule: F-SNAP.010
// Case 35 of F2-state-snapshots.md.
#[test]
fn a_rewind_one_tick_longer_than_the_window() {
    let game = ordered_match(&[], 75, 14);
    assert_eq!(game.reading, sim::snapshot::RewindReading::NotCarriedOut);
    assert_rewind_numbers(35, &game, 14);
}

// Rule: F-SNAP.010, F-SNAP.014
// Case 36 of F2-state-snapshots.md.
#[test]
fn a_target_one_tick_below_the_present_tick() {
    let game = ordered_match(&[], 25, 24);
    assert_rewind_numbers(36, &game, 24);
}

// Rule: F-SNAP.010, F-SNAP.014
// Case 37 of F2-state-snapshots.md.
#[test]
fn a_target_at_the_present_tick() {
    let game = ordered_match(&[], 25, 25);
    assert_rewind_numbers(37, &game, 25);
}

// Rule: F-SNAP.010
// Case 38 of F2-state-snapshots.md.
#[test]
fn a_target_one_tick_above_the_present_tick() {
    let game = ordered_match(&[], 25, 26);
    assert_rewind_numbers(38, &game, 26);
}

// Rule: F-SNAP.010
// Case 39 of F2-state-snapshots.md.
#[test]
fn a_target_one_tick_below_the_start_of_the_match() {
    let game = ordered_match(&[], 5, -1);
    assert_rewind_numbers(39, &game, -1);
}

// Rule: F-SNAP.010, F-SNAP.012, F-SNAP.014, F-SNAP.016
// Case 40 of F2-state-snapshots.md.
#[test]
fn a_target_at_the_start_of_the_match() {
    let game = ordered_match(&[DRAW_PROBE, THINGS_PROBE], 5, 0);
    assert_rewind_numbers(40, &game, 0);
    assert_eq!(
        game.differences_to_copy(0),
        expected(40, "reversible_state_differences")
    );
    assert_eq!(count(game.things().len()), expected(40, "things"));
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(40, "snapshots")
    );
    assert_eq!(
        game.last_snapshot(),
        expected(40, "tick_number_of_last_snapshot")
    );
}

// Rule: F-SNAP.010, F-SNAP.014
// Case 41 of F2-state-snapshots.md.
#[test]
fn a_target_one_tick_above_the_start_of_the_match() {
    let game = ordered_match(&[], 5, 1);
    assert_rewind_numbers(41, &game, 1);
}

/// The match of case 42 after its second rewind.
fn case_42_match() -> Game {
    let mut game = Start::small().with_rules(&[DRAW_PROBE]).game();
    order(&mut game, 130, 0, 0, 70);
    game.run(130);
    order(&mut game, 71, 1, 0, 11);
    game.run(1);
    game
}

// Rule: F-SNAP.007, F-SNAP.010, F-SNAP.016
// Case 42 of F2-state-snapshots.md.
#[test]
fn rewinds_one_after_another_and_a_target_at_the_oldest_snapshot() {
    let mut first = Start::small().with_rules(&[DRAW_PROBE]).game();
    order(&mut first, 130, 0, 0, 70);
    first.run(130);
    assert_eq!(
        first.sim_tick(),
        expected(42, "sim_tick_after_first_rewind")
    );
    assert_eq!(
        first.oldest_snapshot(),
        expected(42, "tick_number_of_oldest_snapshot")
    );

    let game = case_42_match();
    assert_eq!(
        game.sim_tick(),
        expected(42, "sim_tick_after_second_rewind")
    );
    assert_eq!(
        game.differences_to_copy(11),
        expected(42, "differences_after_second_rewind")
    );

    for (target, name) in [
        (9, "one_below_oldest_snapshot"),
        (10, "oldest_snapshot"),
        (11, "one_above_oldest_snapshot"),
    ] {
        let mut game = case_42_match();
        order(&mut game, 12, 0, 1, target);
        game.run(1);
        assert_eq!(i128::from(target), expected(42, &format!("target_{name}")));
        assert_eq!(
            game.sim_tick(),
            expected(42, &format!("sim_tick_after_order_to_{name}"))
        );
        assert_eq!(
            game.rewinds_carried_out(),
            expected(42, &format!("rewinds_carried_out_after_order_to_{name}"))
        );
        assert_eq!(
            game.rewind_pending(),
            expected(42, &format!("rewind_pending_after_order_to_{name}"))
        );
    }
}

// Rule: F-SNAP.004, F-SNAP.014, F-SNAP.016
// Case 43 of F2-state-snapshots.md.
#[test]
fn the_longest_replay() {
    let mut game = Start {
        parameters: SnapshotParameters::BASE,
        ..Start::small()
    }
    .with_rules(&[DRAW_PROBE])
    .game();
    order(&mut game, 401, 0, 0, 399);
    game.run(401);
    assert_eq!(game.sim_tick(), expected(43, "sim.tick"));
    assert_eq!(game.replayed_ticks, expected(43, "replayed_ticks"));
    assert_eq!(
        game.differences_to_copy(399),
        expected(43, "reversible_state_differences")
    );
    let replayed = Whole::new(i64::try_from(game.replayed_ticks).unwrap());
    let replayed_game_time = seconds_of(replayed);
    assert_eq!(replayed_game_time, expected_exact(43, "replayed_game_time"));
    let interval = seconds_of(game.snapshots.parameters().interval());
    assert_eq!(
        interval,
        expected_exact(43, "game_time_of_snapshot_interval")
    );
    // Both denominators are above 0, so the order of the two quotients is the order of the
    // products of each numerator with the other denominator.
    let shorter = replayed_game_time.numerator() * interval.denominator()
        < interval.numerator() * replayed_game_time.denominator();
    assert_eq!(
        i128::from(shorter),
        expected(43, "replay_shorter_than_snapshot_interval")
    );
}

// Rule: F-SNAP.015, F-SNAP.014
// Case 44 of F2-state-snapshots.md.
#[test]
fn a_replayed_tick_applies_a_command_that_orders_a_rewind() {
    let mut game = Start::small().with_rules(&[LEDGER_PROBE]).game();
    order(&mut game, 15, 0, 0, 15);
    let applied = game.applied();
    game.run(15);
    // The command was applied in the tick 15 and again in the replayed tick 15.
    assert_eq!(game.applied() - applied, 2);
    assert_eq!(
        game.rewinds_carried_out(),
        expected(44, "rewinds_carried_out")
    );
    assert_eq!(game.replayed_ticks, expected(44, "replayed_ticks"));
    assert_eq!(
        game.rewind_pending(),
        expected(44, "snapshot.rewind_pending")
    );
    assert_eq!(game.ledger_value(), expected(44, "probe.ledger_value"));
    assert_eq!(count(game.stored().len()), expected(44, "commands_stored"));
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(44, "snapshots")
    );
    game.run(3);
    assert_eq!(
        game.sim_tick(),
        expected(44, "sim_tick_after_three_more_ticks")
    );
    assert_eq!(
        game.rewinds_carried_out(),
        expected(44, "rewinds_carried_out_after_three_more_ticks")
    );
}

// Rule: F-SNAP.017, F-SNAP.013, F-SNAP.019, F-STATE.005
// Case 45 of F2-state-snapshots.md.
#[test]
fn the_ledger_after_a_rewind() {
    let mut game = base_match(Some(17));
    game.recording(18, 0, 7, ProbeCommand::Add(whole(3)));
    game.run(20);
    game.client(0, ProbeCommand::Add(Whole::ONE));
    game.client(0, ProbeCommand::Add(Whole::ONE));
    game.client(1, ProbeCommand::Add(Whole::ONE));
    for stored in &game.stored()[game.stored().len() - 3..] {
        assert_eq!(stored.stamp, whole(21));
    }
    game.run(7);
    assert_eq!(game.sim_tick(), 17);
    assert_eq!(
        game.arrival_count(0),
        expected(45, "arrival_count_of_player_0")
    );
    assert_eq!(
        game.arrival_count(1),
        expected(45, "arrival_count_of_player_1")
    );
    assert_eq!(game.ledger_value(), expected(45, "probe.ledger_value"));
    assert_eq!(game.rewind_target(), expected(45, "snapshot.rewind_target"));
    assert_eq!(count(game.stored().len()), expected(45, "commands_stored"));
    assert_eq!(
        count(game.discarded().len()),
        expected(45, "commands_discarded")
    );
    let stamps: Vec<i64> = game
        .discarded()
        .iter()
        .map(|discarded| discarded.command.stamp.get())
        .collect();
    assert_eq!(stamps, vec![25, 27, 18, 21, 21, 21]);
    assert_eq!(
        i128::from(game.discarded()[2].command.stamp.get()),
        expected(45, "stamp_of_third_discarded_command")
    );

    game.client(0, ProbeCommand::Add(Whole::ONE));
    let next = game.stored().last().unwrap();
    assert_eq!(
        i128::from(next.arrival.get()),
        expected(45, "arrival_of_next_command_of_player_0")
    );
    assert_eq!(
        i128::from(next.stamp.get()),
        expected(45, "stamp_of_next_command_of_player_0")
    );
}

sim::declaration! {
    struct CreateAtTwelveDeclaration {
        reads: [SimTick, sim::state::values::NextIdentifier],
        changes: [ProbeThingValue, sim::state::values::NextIdentifier],
    }
}

/// The probe of case 48 in `step_work`: it creates a probe thing with the `probe.thing_value` 120
/// in the tick 12.
struct CreateAtTwelve;

impl StepRule<ProbeCommand> for CreateAtTwelve {
    const IDENTIFIER: &'static str = "PROBE-THING.001";
    const STEP: Step = Step::Work;
    type Declaration = CreateAtTwelveDeclaration;

    fn evaluate(access: &mut Access<'_, '_, CreateAtTwelveDeclaration, ProbeCommand>) {
        if access.tick_number() == whole(12) {
            access.create::<ProbeThing>((whole(120),));
        }
    }
}

sim::declaration! {
    struct NoteDeclaration {
        reads: [SimTick],
        changes: [ProbeLedgerValue],
    }
}

/// The probe of case 48 in `step_control`: it sets `probe.ledger_value` to 1, the identifier of
/// the thing of the tick 12, in the tick 12.
struct NoteIdentifier;

impl StepRule<ProbeCommand> for NoteIdentifier {
    const IDENTIFIER: &'static str = "PROBE-NOTE.001";
    const STEP: Step = Step::Control;
    type Declaration = NoteDeclaration;

    fn evaluate(access: &mut Access<'_, '_, NoteDeclaration, ProbeCommand>) {
        if access.tick_number() == whole(12) {
            access.set::<ProbeLedgerValue>(Owner::Match, Whole::ONE);
        }
    }
}

thread_local! {
    /// What the probe that reads the identifier in `probe.ledger_value` found in the last tick:
    /// the `probe.thing_value` of the thing found, if one was found.
    static FOUND: Cell<Option<Whole>> = const { Cell::new(None) };
}

sim::declaration! {
    struct FindDeclaration {
        reads: [ProbeLedgerValue, ProbeThingValue],
        changes: [],
    }
}

/// The probe of case 48 in `step_sight` that reads the identifier in `probe.ledger_value` and
/// looks for the thing with that identifier (F-STATE.013).
struct FindProbe;

impl StepRule<ProbeCommand> for FindProbe {
    const IDENTIFIER: &'static str = "PROBE-FIND.001";
    const STEP: Step = Step::Sight;
    type Declaration = FindDeclaration;

    fn evaluate(access: &mut Access<'_, '_, FindDeclaration, ProbeCommand>) {
        let identifier = *access.get::<ProbeLedgerValue>(Owner::Match).unwrap();
        let found = if access.find::<ProbeThingValue>(identifier) {
            access
                .get::<ProbeThingValue>(Owner::Thing(identifier))
                .copied()
        } else {
            None
        };
        FOUND.with(|cell| cell.set(found));
    }
}

const CREATE_AT_TWELVE: Rule<WorldInTick, ProbeCommand> =
    step_rule::<CreateAtTwelve, ProbeCommand>();
const NOTE_IDENTIFIER: Rule<WorldInTick, ProbeCommand> =
    step_rule::<NoteIdentifier, ProbeCommand>();
const FIND_PROBE: Rule<WorldInTick, ProbeCommand> = step_rule::<FindProbe, ProbeCommand>();

// The third start of case 48.
// Rule: F-STATE.017, F-STATE.013
// Case 48 of F2-state-snapshots.md.
#[test]
fn the_ledger_and_things_after_a_rewind() {
    let mut game = Start::small()
        .with_rules(&[CREATE_AT_TWELVE, NOTE_IDENTIFIER, FIND_PROBE])
        .game();
    order(&mut game, 15, 0, 0, 11);
    game.run(15);
    assert_eq!(game.sim_tick(), 11);
    assert_eq!(game.ledger_value(), expected(48, "probe.ledger_value"));
    let identifier = i64::try_from(game.ledger_value()).unwrap();
    assert_eq!(
        game.exists(identifier),
        expected(48, "things_found_with_identifier_of_ledger")
    );

    game.recording(12, 1, 0, ProbeCommand::Create(whole(7)));
    game.run(1);
    assert_eq!(game.thing_with_value(7), 1);
    assert_eq!(game.thing_with_value(120), 2);
    let found = FOUND.with(Cell::get);
    assert_eq!(
        i128::from(found.is_some()),
        expected(48, "things_found_with_identifier_of_ledger_after_next_tick")
    );
    assert_eq!(
        i128::from(found.unwrap().get()),
        expected(48, "thing_value_of_thing_found")
    );
    assert_eq!(count(game.things().len()), expected(48, "things"));
}

// Rule: F-SNAP.012, F-SNAP.011, F-SNAP.016
// Case 49 of F2-state-snapshots.md.
#[test]
fn targets_one_tick_below_a_snapshot_tick_at_it_and_one_tick_above_it() {
    for (target, name) in [
        (19, "one_below_snapshot_tick"),
        (20, "snapshot_tick"),
        (21, "one_above_snapshot_tick"),
    ] {
        let mut game = Start::small().with_rules(&[DRAW_PROBE]).game();
        order(&mut game, 27, 0, 0, target);
        game.run(26);
        assert_eq!(game.snapshot_ticks(), vec![0, 10, 20]);
        game.run(1);
        assert_eq!(i128::from(target), expected(49, &format!("target_{name}")));
        assert_eq!(
            game.sim_tick(),
            expected(49, &format!("sim_tick_for_target_{name}"))
        );
        assert_eq!(
            count(game.snapshots.stored().len()),
            expected(49, &format!("snapshots_for_target_{name}"))
        );
        assert_eq!(
            game.last_snapshot(),
            expected(
                49,
                &format!("tick_number_of_last_snapshot_for_target_{name}")
            )
        );
        assert_eq!(
            game.replayed_ticks,
            expected(49, &format!("replayed_ticks_for_target_{name}"))
        );
        assert_eq!(game.differences_to_copy(target), 0);
    }
}

// Rule: F-SNAP.010
// Case 50 of F2-state-snapshots.md.
#[test]
fn the_longest_rewind_with_the_entries_of_params_toml() {
    assert_eq!(
        i128::from(SnapshotParameters::BASE.window().get()),
        expected(50, "ticks_of_window")
    );
    let mut longest = Whole::ZERO;
    for (target, name) in [
        (2, "rewind_one_tick_shorter"),
        (1, "rewind_of_the_window"),
        (0, "rewind_one_tick_longer"),
    ] {
        let mut game = Start {
            parameters: SnapshotParameters::BASE,
            ..Start::small()
        }
        .game();
        order(&mut game, 12001, 0, 0, target);
        game.run(12001);
        assert_eq!(
            i128::from(target),
            expected(50, &format!("target_of_{name}"))
        );
        assert_eq!(
            game.rewinds_carried_out(),
            expected(50, &format!("rewinds_carried_out_for_{name}"))
        );
        assert_eq!(
            game.sim_tick(),
            expected(50, &format!("sim_tick_for_{name}"))
        );
        for rewind in game.rewinds() {
            let back = rewind.tick_before.minus(rewind.target);
            if back > longest {
                longest = back;
            }
        }
    }
    assert_eq!(
        i128::from(longest.get()),
        expected(50, "ticks_of_longest_rewind")
    );
    assert_eq!(minutes_of(longest), expected_exact(50, "longest_rewind"));
}

// Rule: F-SNAP.020, F-SNAP.021, F-SNAP.016
// Case 51 of F2-state-snapshots.md.
#[test]
fn commands_that_reach_the_server_during_a_rewind() {
    let mut game = base_match(Some(17));
    game.run(26);
    // First: while the tick 27 is computed.
    game.plan(27, false, from_client(0, ProbeCommand::Add(whole(7))));
    // Second: after F-SNAP.019 and before the first replayed tick, while `sim.tick` is 10.
    game.before_replay
        .push(from_recording(15, 0, 5, ProbeCommand::Add(whole(50))));
    // Third: while the replayed tick 12 is computed.
    game.plan(
        12,
        true,
        from_recording(18, 1, 5, ProbeCommand::Add(whole(3))),
    );
    // Fourth: while the replayed tick 14 is computed.
    game.plan(14, true, from_client(1, ProbeCommand::Add(whole(9))));
    game.run(1);
    assert_eq!(
        game.results,
        vec![
            Err(WaitingRejection::RewindCarriedOut),
            Err(WaitingRejection::Receiving(Rejection::StampNotAboveTick)),
            Ok(()),
            Err(WaitingRejection::RewindCarriedOut),
        ]
    );
    assert_eq!(game.sim_tick(), expected(51, "sim.tick"));
    assert_eq!(
        game.differences_to_copy(17),
        expected(51, "reversible_state_differences")
    );
    assert_eq!(game.probe_value(), expected(51, "probe.value"));
    assert_eq!(count(game.stored().len()), expected(51, "commands_stored"));
    assert_eq!(game.rejected, expected(51, "commands_rejected"));
    assert_eq!(
        i128::from(game.stored().last().unwrap().stamp.get()),
        expected(51, "stamp_of_last_stored_command")
    );
    assert_eq!(
        game.arrival_count(0),
        expected(51, "arrival_count_of_player_0")
    );
    assert_eq!(
        game.arrival_count(1),
        expected(51, "arrival_count_of_player_1")
    );

    // Fifth: after the rewind has ended and the server has taken the waiting commands.
    game.client(0, ProbeCommand::Add(Whole::ONE));
    let fifth = game.stored().last().unwrap();
    assert_eq!(
        i128::from(fifth.stamp.get()),
        expected(51, "stamp_of_command_after_rewind")
    );
    assert_eq!(
        i128::from(fifth.arrival.get()),
        expected(51, "arrival_of_command_after_rewind")
    );
    let applied = game.applied();
    game.run(1);
    assert_eq!(game.sim_tick(), 18);
    assert_eq!(
        count(game.applied() - applied),
        expected(51, "commands_applied_in_next_tick")
    );
}

/// The probe event `probe_view_event`, which a probe reports to the view.
struct ProbeViewEvent;

impl Event for ProbeViewEvent {
    const NAME: &'static str = "probe_view_event";
    type Content = Whole;
}

/// The system of the view, which receives the events that a probe reports to the view.
const VIEW: &str = "PROBE-VIEW";

/// The system of the second probe of case 52.
const SECOND: &str = "PROBE-SECOND";

thread_local! {
    /// view_events of section 9: the count of probe events that the view has received, counted
    /// outside the program.
    static VIEW_EVENTS: Cell<usize> = const { Cell::new(0) };
}

sim::declaration! {
    struct ReportDeclaration {
        reads: [],
        changes: [],
    }
}

/// The probe of case 52 in `step_work`: in every tick it reports one event `probe_view_event` to
/// the view and one event `probe_system_event` to the second probe.
struct ReportProbe;

impl StepRule<ProbeCommand> for ReportProbe {
    const IDENTIFIER: &'static str = "PROBE-REPORT.001";
    const STEP: Step = Step::Work;
    type Declaration = ReportDeclaration;

    fn evaluate(access: &mut Access<'_, '_, ReportDeclaration, ProbeCommand>) {
        access.report::<ProbeViewEvent>(VIEW, Whole::ZERO);
        access.report::<ProbeSystemEvent>(SECOND, Whole::ZERO);
    }
}

/// The view, in `step_sight`: it receives the events `probe_view_event` of the tick and counts
/// them outside the program. It changes no state value.
struct ViewProbe;

impl StepRule<ProbeCommand> for ViewProbe {
    const IDENTIFIER: &'static str = "PROBE-VIEW.001";
    const STEP: Step = Step::Sight;
    type Declaration = ReportDeclaration;

    fn evaluate(access: &mut Access<'_, '_, ReportDeclaration, ProbeCommand>) {
        let received = access.received::<ProbeViewEvent>().len();
        VIEW_EVENTS.with(|events| events.set(events.get() + received));
    }
}

sim::declaration! {
    struct RaiseDeclaration {
        reads: [ProbeValue],
        changes: [ProbeValue],
    }
}

/// The second probe of case 52, in `step_combat`: it raises `probe.value` by 1 for each event that
/// it receives from the event list of the tick (F-STATE.018).
struct SecondProbe;

impl StepRule<ProbeCommand> for SecondProbe {
    const IDENTIFIER: &'static str = "PROBE-SECOND.001";
    const STEP: Step = Step::Combat;
    type Declaration = RaiseDeclaration;

    fn evaluate(access: &mut Access<'_, '_, RaiseDeclaration, ProbeCommand>) {
        let received = access.received::<ProbeSystemEvent>().len();
        if let Some(mut value) = access.change::<ProbeValue>(Owner::Match) {
            for _ in 0..received {
                *value = *value + Whole::ONE;
            }
        }
    }
}

const REPORT_PROBE: Rule<WorldInTick, ProbeCommand> = step_rule::<ReportProbe, ProbeCommand>();
const VIEW_PROBE: Rule<WorldInTick, ProbeCommand> = step_rule::<ViewProbe, ProbeCommand>();
const SECOND_PROBE: Rule<WorldInTick, ProbeCommand> = step_rule::<SecondProbe, ProbeCommand>();

// Rule: F-SNAP.022, F-SNAP.016
// Case 52 of F2-state-snapshots.md.
#[test]
fn events_in_a_replayed_tick() {
    VIEW_EVENTS.with(|events| events.set(0));
    let game = ordered_match(&[REPORT_PROBE, VIEW_PROBE, SECOND_PROBE], 15, 15);
    assert_eq!(game.replayed_ticks, expected(52, "replayed_ticks"));
    assert_eq!(
        count(VIEW_EVENTS.with(Cell::get)),
        expected(52, "view_events")
    );
    assert_eq!(game.probe_value(), expected(52, "probe.value"));
    assert_eq!(
        game.differences_to_copy(15),
        expected(52, "reversible_state_differences")
    );
}
