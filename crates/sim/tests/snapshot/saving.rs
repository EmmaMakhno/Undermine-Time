//! The saving of snapshots: cases 14 to 23 of `F2-state-snapshots.md` (F-SNAP.001 to F-SNAP.007,
//! F-SNAP.023).

use sim::num::Whole;
use sim::snapshot::{EntryName, SnapshotParameterTexts, SnapshotParameters, State};
use sim::state::values::{NextIdentifier, SimTick};
use sim::state::{
    Access, Owner, Part, RegistryEntry, StateValue, StepRule, WorldInTick, step_rule,
};
use sim::tick::{Rule, Step, TickLoop, TickParameters};

use crate::game::{DRAW_PROBE, Game, ProbeCommand, SMALL, Start, parameters_of};
use crate::state_probes::{ProbeThing, ProbeThingValue, ProbeValue, whole};
use crate::support::{count, expected, expected_exact, flag, minutes_of, position};

/// ledger_values_held of section 9: the count of the state entries of `entries` whose value the
/// state registry of the world of the case, `registry`, places in the ledger. That registry holds
/// the values of the program, the probe values of the case (`probe.ledger_value` among them) and
/// the values of the snapshots.
fn ledger_values(registry: &[RegistryEntry], entries: &[EntryName]) -> i128 {
    count(
        entries
            .iter()
            .filter(|entry| {
                registry
                    .iter()
                    .any(|value| value.name() == entry.name && value.part() == Part::Ledger)
            })
            .count(),
    )
}

// Rule: F-SNAP.001, F-SNAP.005
// Case 14 of F2-state-snapshots.md.
#[test]
fn the_full_snapshot_of_the_start_of_a_match() {
    let game = Start::small().game();
    let stored = game.snapshots.stored();
    assert_eq!(count(stored.len()), expected(14, "snapshots"));
    assert!(stored[0].is_full());
    assert_eq!(
        i128::from(stored[0].tick().get()),
        expected(14, "tick_number_of_snapshot")
    );
    assert_eq!(count(stored[0].held().len()), expected(14, "entries_held"));
    assert_eq!(
        ledger_values(game.world.registry(), &stored[0].held()),
        expected(14, "ledger_values_held")
    );
}

sim::declaration! {
    struct ChangesDeclaration {
        reads: [SimTick, ProbeValue, NextIdentifier],
        changes: [ProbeValue, ProbeThingValue, NextIdentifier],
    }
}

/// The probe of cases 15 and 16 in `step_work`; it makes no draw.
struct ChangesProbe;

impl StepRule<ProbeCommand> for ChangesProbe {
    const IDENTIFIER: &'static str = "PROBE-CHANGES.001";
    const STEP: Step = Step::Work;
    type Declaration = ChangesDeclaration;

    fn evaluate(access: &mut Access<'_, '_, ChangesDeclaration, ProbeCommand>) {
        match access.tick_number().get() {
            2 => {
                access.create::<ProbeThing>((whole(5),));
            }
            4 => {
                access.set::<ProbeValue>(Owner::Match, whole(9));
            }
            6 => {
                access.set::<ProbeValue>(Owner::Match, whole(0));
            }
            7 => {
                access.create::<ProbeThing>((whole(7),));
            }
            9 => {
                access.remove::<ProbeThing>(whole(2));
            }
            12 => {
                access.remove::<ProbeThing>(whole(1));
            }
            15 => {
                access.set::<ProbeValue>(Owner::Match, whole(4));
            }
            _ => {}
        }
    }
}

const CHANGES_PROBE: Rule<WorldInTick, ProbeCommand> = step_rule::<ChangesProbe, ProbeCommand>();

/// The match of case 15 after its 20 ticks.
fn case_15_match() -> Game {
    let mut game = Start::small().with_rules(&[CHANGES_PROBE]).game();
    game.run(20);
    game
}

/// The name and owner of a state entry of the match.
fn of_match(name: &'static str) -> EntryName {
    EntryName {
        name,
        owner: Owner::Match,
    }
}

// Rule: F-SNAP.002, F-SNAP.006, F-SNAP.023
// Case 15 of F2-state-snapshots.md.
#[test]
fn a_difference_snapshot_holds_what_differs() {
    let game = case_15_match();
    let stored = game.snapshots.stored();
    assert_eq!(count(stored.len()), expected(15, "snapshots"));

    let snapshot_10 = &stored[game.snapshot_index(10)];
    assert!(!snapshot_10.is_full());
    let held_10 = snapshot_10.held();
    assert_eq!(
        count(held_10.len()),
        expected(15, "entries_held_by_snapshot_10")
    );
    assert_eq!(
        count(snapshot_10.named_as_removed().len()),
        expected(15, "entries_named_as_removed_by_snapshot_10")
    );
    assert_eq!(
        flag(held_10.contains(&of_match(ProbeValue::NAME))),
        expected(15, "probe_value_held_by_snapshot_10")
    );
    let thing_1 = EntryName {
        name: ProbeThingValue::NAME,
        owner: Owner::Thing(Whole::ONE),
    };
    assert_eq!(
        position(&held_10, &thing_1),
        expected(15, "position_of_thing_value_in_snapshot_10")
    );
    assert_eq!(
        position(&held_10, &of_match(SimTick::NAME)),
        expected(15, "position_of_sim_tick_in_snapshot_10")
    );
    assert_eq!(
        position(&held_10, &of_match(NextIdentifier::NAME)),
        expected(15, "position_of_next_identifier_in_snapshot_10")
    );

    let snapshot_20 = &stored[game.snapshot_index(20)];
    let held_20 = snapshot_20.held();
    assert_eq!(
        count(held_20.len()),
        expected(15, "entries_held_by_snapshot_20")
    );
    assert!(held_20.contains(&of_match(SimTick::NAME)));
    assert!(held_20.contains(&of_match(ProbeValue::NAME)));
    assert_eq!(
        count(snapshot_20.named_as_removed().len()),
        expected(15, "entries_named_as_removed_by_snapshot_20")
    );
    assert_eq!(snapshot_20.named_as_removed(), vec![thing_1]);

    let ledger_values_held: i128 = stored
        .iter()
        .map(|snapshot| ledger_values(game.world.registry(), &snapshot.held()))
        .sum();
    assert_eq!(ledger_values_held, expected(15, "ledger_values_held"));
}

/// A whole number of a state entry of `state`.
fn value_in<V: sim::state::StateValue<Data = Whole>>(state: &State) -> i128 {
    i128::from(state.get::<V>(Owner::Match).expect("the state entry").get())
}

// Rule: F-SNAP.003
// Case 16 of F2-state-snapshots.md.
#[test]
fn the_state_of_a_snapshot() {
    let game = case_15_match();
    let state_of = |tick: i64| {
        game.snapshots
            .state_of(game.snapshot_index(tick))
            .expect("the state of the snapshot")
    };
    let state_0 = state_of(0);
    let state_10 = state_of(10);
    let state_20 = state_of(20);
    assert_eq!(
        count(state_0.entry_count()),
        expected(16, "entries_of_state_of_snapshot_0")
    );
    assert_eq!(
        count(state_10.entry_count()),
        expected(16, "entries_of_state_of_snapshot_10")
    );
    assert_eq!(
        count(state_20.entry_count()),
        expected(16, "entries_of_state_of_snapshot_20")
    );
    assert_eq!(
        value_in::<ProbeValue>(&state_10),
        expected(16, "probe_value_of_state_of_snapshot_10")
    );
    assert_eq!(
        value_in::<ProbeValue>(&state_20),
        expected(16, "probe_value_of_state_of_snapshot_20")
    );
    assert_eq!(
        value_in::<NextIdentifier>(&state_20),
        expected(16, "next_identifier_of_state_of_snapshot_20")
    );
    assert_eq!(
        count(state_10.differences(game.copy(10))),
        expected(16, "differences_to_saved_copy_of_tick_10")
    );
    // The states of the snapshots of the ticks 0 and 20 equal their saved copies as well.
    assert_eq!(state_0.differences(game.copy(0)), 0);
    assert_eq!(state_20.differences(game.copy(20)), 0);
}

/// A match with the entries of `params.toml` whose `sim.tick` is `start` at the end of match
/// setup.
fn match_of_params_toml(start: i64) -> Game {
    Start {
        parameters: SnapshotParameters::BASE,
        sim_tick: start,
        ..Start::small()
    }
    .game()
}

// Rule: F-SNAP.004, F-SNAP.006
// Case 17 of F2-state-snapshots.md.
#[test]
fn the_tick_one_step_below_a_snapshot_tick() {
    let mut game = match_of_params_toml(198);
    assert_eq!(
        i128::from(game.snapshots.parameters().interval().get()),
        expected(17, "ticks_of_interval")
    );
    let saved = game.tick();
    assert_eq!(game.sim_tick(), 199);
    assert_eq!(flag(saved), expected(17, "snapshots_saved_in_tick"));
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(17, "snapshots")
    );
}

// Rule: F-SNAP.004, F-SNAP.006
// Case 18 of F2-state-snapshots.md.
#[test]
fn a_snapshot_tick() {
    let mut game = match_of_params_toml(199);
    let saved = game.tick();
    assert_eq!(game.sim_tick(), 200);
    assert_eq!(flag(saved), expected(18, "snapshots_saved_in_tick"));
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(18, "snapshots")
    );
}

// Rule: F-SNAP.004, F-SNAP.006
// Case 19 of F2-state-snapshots.md.
#[test]
fn the_tick_one_step_above_a_snapshot_tick_and_two_intervals() {
    // The state of case 17 with `sim.tick` = 200 and the two snapshots of case 18.
    let mut game = match_of_params_toml(199);
    game.tick();
    let saved = game.tick();
    assert_eq!(game.sim_tick(), 201);
    assert_eq!(flag(saved), expected(19, "snapshots_saved_in_tick"));
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(19, "snapshots")
    );

    // Second start: `sim.tick` = 0, and 401 ticks.
    let mut second = match_of_params_toml(0);
    second.run(401);
    assert_eq!(
        count(second.snapshots.stored().len()),
        expected(19, "snapshots_after_two_intervals")
    );
    assert_eq!(
        second.last_snapshot(),
        expected(19, "tick_number_of_last_snapshot")
    );
}

/// A match of 1 player with the small test parameter file in which the window and the allowance
/// have the texts `window` and `allowance`, and the first probe of the base match.
fn match_of_one_player(window: &'static [u8], allowance: &'static [u8]) -> Game {
    let texts = SnapshotParameterTexts {
        window,
        allowance,
        ..SMALL
    };
    Start {
        players: 1,
        parameters: parameters_of(texts),
        ..Start::small()
    }
    .with_rules(&[DRAW_PROBE])
    .game()
}

// Rule: F-SNAP.007
// Case 20 of F2-state-snapshots.md.
#[test]
fn the_second_snapshot_lies_one_tick_inside_the_limit_of_removal() {
    let mut game = match_of_one_player(b"0.0491", b"0.04");
    assert_eq!(
        i128::from(game.snapshots.parameters().window().get()),
        expected(20, "ticks_of_window")
    );
    game.run(69);
    assert_eq!(
        game.oldest_snapshot(),
        expected(20, "tick_number_of_oldest_snapshot_after_tick_69")
    );
    game.run(1);
    assert_eq!(
        game.oldest_snapshot(),
        expected(20, "tick_number_of_oldest_snapshot")
    );
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(20, "snapshots")
    );
}

// Rule: F-SNAP.007, F-SNAP.003
// Case 21 of F2-state-snapshots.md.
#[test]
fn the_second_snapshot_lies_at_the_limit_of_removal() {
    let mut game = match_of_one_player(SMALL.window, SMALL.allowance);
    assert_eq!(
        i128::from(game.snapshots.parameters().window().get()),
        expected(21, "ticks_of_window")
    );
    game.run(70);
    assert_eq!(
        game.oldest_snapshot(),
        expected(21, "tick_number_of_oldest_snapshot")
    );
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(21, "snapshots")
    );
    let oldest = &game.snapshots.stored()[0];
    assert!(oldest.is_full());
    assert_eq!(
        count(oldest.held().len()),
        expected(21, "entries_held_by_oldest_snapshot")
    );
    let state_10 = game.snapshots.state_of(0).unwrap();
    let state_20 = game.snapshots.state_of(1).unwrap();
    assert_eq!(
        count(state_10.differences(game.copy(10))),
        expected(21, "differences_of_state_of_oldest_snapshot")
    );
    assert_eq!(
        count(state_20.differences(game.copy(20))),
        expected(21, "differences_of_state_of_second_snapshot")
    );
    game.run(9);
    assert_eq!(game.sim_tick(), 79);
    assert_eq!(
        game.oldest_snapshot(),
        expected(
            21,
            "tick_number_of_oldest_snapshot_before_next_snapshot_tick"
        )
    );
}

// Rule: F-SNAP.007
// Case 22 of F2-state-snapshots.md.
#[test]
fn the_second_snapshot_lies_one_tick_outside_the_limit_of_removal() {
    let mut game = match_of_one_player(b"0.0508", SMALL.allowance);
    assert_eq!(
        i128::from(game.snapshots.parameters().window().get()),
        expected(22, "ticks_of_window")
    );
    game.run(70);
    assert_eq!(
        game.oldest_snapshot(),
        expected(22, "tick_number_of_oldest_snapshot")
    );
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(22, "snapshots")
    );
    game.run(1);
    assert_eq!(
        game.oldest_snapshot(),
        expected(22, "tick_number_of_oldest_snapshot_after_tick_71")
    );
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(22, "snapshots_after_tick_71")
    );
}

// Rule: F-SNAP.007, F-SNAP.004
// Case 23 of F2-state-snapshots.md.
#[test]
fn the_snapshots_that_a_match_of_2_players_keeps() {
    let mut game = match_of_params_toml(0);
    assert_eq!(
        i128::from(game.snapshots.parameters().window().get()),
        expected(23, "ticks_of_window")
    );
    game.run(24000);
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(23, "snapshots_after_two_windows")
    );
    assert_eq!(
        game.oldest_snapshot(),
        expected(23, "tick_number_of_oldest_snapshot_after_two_windows")
    );
    game.run(200);
    assert_eq!(game.sim_tick(), 24200);
    assert_eq!(
        count(game.snapshots.stored().len()),
        expected(23, "snapshots")
    );
    assert_eq!(
        game.oldest_snapshot(),
        expected(23, "tick_number_of_oldest_snapshot")
    );
    let kept = game.snapshots.kept_ticks(&game.tick_loop);
    assert_eq!(i128::from(kept.get()), expected(23, "kept_ticks"));
    assert_eq!(minutes_of(kept), expected_exact(23, "kept_game_time"));

    // Second start: a match of 8 players.
    let eight: TickLoop<ProbeCommand> = TickLoop::new(
        TickParameters::BASE,
        Whole::new(8),
        game.tick_loop.random_state(),
    );
    let kept_of_8 = game.snapshots.kept_ticks(&eight);
    assert_eq!(
        i128::from(kept_of_8.get()),
        expected(23, "kept_ticks_of_8_players")
    );
    assert_eq!(
        minutes_of(kept_of_8),
        expected_exact(23, "kept_game_time_of_8_players")
    );
}
