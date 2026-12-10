//! Things and their identifiers: cases 9, 10, 11 and 13 of `F2-state-snapshots.md`
//! (F-STATE.010, F-STATE.012, F-STATE.013).

use std::cell::RefCell;

use sim::num::Whole;
use sim::state::values::NextIdentifier;
use sim::state::{Access, Owner, StepRule, World, step_rule};
use sim::tick::{Rule, Step};

use crate::probes::{Match, PLAYERS, ProbeThingValue, ProbeValue, whole};
use crate::support::{count, expected};

sim::declaration! {
    struct CreateDeclaration {
        reads: [NextIdentifier],
        changes: [ProbeThingValue, NextIdentifier],
    }
}

/// The probe of case 9 in `step_combat`: it creates one probe thing with the value 1.
struct CombatProbe;

impl StepRule<()> for CombatProbe {
    const IDENTIFIER: &'static str = "PROBE-COMBAT.001";
    const STEP: Step = Step::Combat;
    type Declaration = CreateDeclaration;

    fn evaluate(access: &mut Access<'_, '_, CreateDeclaration, ()>) {
        access.create::<ProbeThingValue>(whole(1));
    }
}

/// The probe of case 9 in `step_movement`: it creates two probe things in one evaluation, first
/// one with the value 2 and then one with 3.
struct MovementProbe;

impl StepRule<()> for MovementProbe {
    const IDENTIFIER: &'static str = "PROBE-MOVEMENT.001";
    const STEP: Step = Step::Movement;
    type Declaration = CreateDeclaration;

    fn evaluate(access: &mut Access<'_, '_, CreateDeclaration, ()>) {
        access.create::<ProbeThingValue>(whole(2));
        access.create::<ProbeThingValue>(whole(3));
    }
}

const COMBAT_RULE: Rule<World, ()> = step_rule::<CombatProbe, ()>();
const MOVEMENT_RULE: Rule<World, ()> = step_rule::<MovementProbe, ()>();

// Rule: F-STATE.010
// Case 9 of F2-state-snapshots.md.
#[test]
fn identifiers_follow_the_order_of_creation() {
    // The probes are given in this order: first the probe of step_combat.
    let mut game = Match::new(PLAYERS, &[], vec![COMBAT_RULE, MOVEMENT_RULE]);
    game.compute(1);
    assert_eq!(
        game.thing_with_value(1),
        expected(9, "identifier_of_thing_of_step_combat")
    );
    assert_eq!(
        game.thing_with_value(2),
        expected(9, "identifier_of_first_thing_of_step_movement")
    );
    assert_eq!(
        game.thing_with_value(3),
        expected(9, "identifier_of_second_thing_of_step_movement")
    );
    assert_eq!(game.next_identifier(), expected(9, "state.next_identifier"));
}

sim::declaration! {
    struct RaiseAndCreateDeclaration {
        reads: [ProbeValue, NextIdentifier],
        changes: [ProbeValue, ProbeThingValue, NextIdentifier],
    }
}

/// The probe of cases 10 and 11: in every tick it raises `probe.value` by 5 and then creates one
/// probe thing.
struct RaiseAndCreateProbe;

impl StepRule<()> for RaiseAndCreateProbe {
    const IDENTIFIER: &'static str = "PROBE-CREATE.001";
    const STEP: Step = Step::Work;
    type Declaration = RaiseAndCreateDeclaration;

    fn evaluate(access: &mut Access<'_, '_, RaiseAndCreateDeclaration, ()>) {
        if let Some(value) = access.change::<ProbeValue>(Owner::Match) {
            *value = *value + whole(5);
        }
        access.create::<ProbeThingValue>(Whole::ZERO);
    }
}

const RAISE_AND_CREATE_RULE: Rule<World, ()> = step_rule::<RaiseAndCreateProbe, ()>();

/// The start of cases 10 and 11: `state.next_identifier` is `next_identifier`.
fn largest_start(next_identifier: Whole) -> Match {
    let mut game = Match::new(PLAYERS, &[], vec![RAISE_AND_CREATE_RULE]);
    assert!(
        game.world
            .set_in_setup::<NextIdentifier>(Owner::Match, next_identifier)
    );
    game
}

// Rule: F-STATE.010
// Case 10 of F2-state-snapshots.md.
#[test]
fn a_thing_is_created_one_step_below_the_largest_identifier() {
    // The largest whole number minus 1.
    let mut game = largest_start(Whole::LARGEST - Whole::ONE);
    game.compute(1);
    assert_eq!(count(game.things().len()), expected(10, "things"));
    assert_eq!(
        game.next_identifier(),
        expected(10, "state.next_identifier")
    );
    assert_eq!(game.probe_value(), expected(10, "probe.value"));
    assert_eq!(
        i128::from(game.things()[0].get()),
        expected(10, "identifier_of_thing")
    );
    game.compute(1);
    assert_eq!(
        count(game.things().len()),
        expected(10, "things_after_second_tick")
    );
}

// Rule: F-STATE.010
// Case 11 of F2-state-snapshots.md.
#[test]
fn no_thing_is_created_at_the_largest_identifier() {
    let mut game = largest_start(Whole::LARGEST);
    game.compute(1);
    assert_eq!(count(game.things().len()), expected(11, "things"));
    assert_eq!(
        game.next_identifier(),
        expected(11, "state.next_identifier")
    );
    // The rest of the probe is evaluated.
    assert_eq!(game.probe_value(), expected(11, "probe.value"));
}

thread_local! {
    /// For each evaluation of the probe that looks up the identifiers 2 and 3: the tick number
    /// and the count of things found with each identifier. The test reads it outside the program.
    static FOUND: RefCell<Vec<(i64, i128, i128)>> = const { RefCell::new(Vec::new()) };
    /// The identifier of the thing that the third probe of case 13 created.
    static CREATED: RefCell<Option<Whole>> = const { RefCell::new(None) };
}

sim::declaration! {
    struct CreateThreeDeclaration {
        reads: [NextIdentifier],
        changes: [ProbeThingValue, NextIdentifier],
    }
}

/// The first probe of case 13: in the tick 1 it creates three probe things with the values 10,
/// 20 and the identifier of the second thing.
struct CreateThreeProbe;

impl StepRule<()> for CreateThreeProbe {
    const IDENTIFIER: &'static str = "PROBE-REMOVE.001";
    const STEP: Step = Step::Work;
    type Declaration = CreateThreeDeclaration;

    fn evaluate(access: &mut Access<'_, '_, CreateThreeDeclaration, ()>) {
        if access.tick_number() == whole(1) {
            access.create::<ProbeThingValue>(whole(10));
            let second = access.create::<ProbeThingValue>(whole(20)).unwrap();
            access.create::<ProbeThingValue>(second);
        }
    }
}

sim::declaration! {
    struct RemoveDeclaration {
        reads: [],
        changes: [ProbeThingValue],
    }
}

/// The second probe of case 13: in the tick 2 it removes the thing with the identifier 2.
struct RemoveProbe;

impl StepRule<()> for RemoveProbe {
    const IDENTIFIER: &'static str = "PROBE-REMOVE.002";
    const STEP: Step = Step::Work;
    type Declaration = RemoveDeclaration;

    fn evaluate(access: &mut Access<'_, '_, RemoveDeclaration, ()>) {
        if access.tick_number() == whole(2) {
            access.remove::<ProbeThingValue>(whole(2));
        }
    }
}

/// The third probe of case 13: in the tick 3 it creates one probe thing.
struct CreateOneProbe;

impl StepRule<()> for CreateOneProbe {
    const IDENTIFIER: &'static str = "PROBE-REMOVE.003";
    const STEP: Step = Step::Work;
    type Declaration = CreateThreeDeclaration;

    fn evaluate(access: &mut Access<'_, '_, CreateThreeDeclaration, ()>) {
        if access.tick_number() == whole(3) {
            let created = access.create::<ProbeThingValue>(Whole::ZERO);
            CREATED.with(|cell| *cell.borrow_mut() = created);
        }
    }
}

sim::declaration! {
    struct LookUpDeclaration {
        reads: [ProbeThingValue],
        changes: [],
    }
}

/// The fourth probe of case 13, in `step_combat`: in every tick it looks up the identifiers 2
/// and 3 and counts the things that it finds.
struct LookUpProbe;

impl StepRule<()> for LookUpProbe {
    const IDENTIFIER: &'static str = "PROBE-LOOKUP.001";
    const STEP: Step = Step::Combat;
    type Declaration = LookUpDeclaration;

    fn evaluate(access: &mut Access<'_, '_, LookUpDeclaration, ()>) {
        let found = |identifier: i64| i128::from(access.find::<ProbeThingValue>(whole(identifier)));
        let record = (access.tick_number().get(), found(2), found(3));
        FOUND.with(|cell| cell.borrow_mut().push(record));
    }
}

const CREATE_THREE_RULE: Rule<World, ()> = step_rule::<CreateThreeProbe, ()>();
const REMOVE_RULE: Rule<World, ()> = step_rule::<RemoveProbe, ()>();
const CREATE_ONE_RULE: Rule<World, ()> = step_rule::<CreateOneProbe, ()>();
const LOOK_UP_RULE: Rule<World, ()> = step_rule::<LookUpProbe, ()>();

/// The counts of things found with the identifiers 2 and 3 in the tick `tick`.
fn found_in_tick(tick: i64) -> (i128, i128) {
    FOUND.with(|cell| {
        let records = cell.borrow();
        let record = records
            .iter()
            .find(|record| record.0 == tick)
            .unwrap_or_else(|| panic!("no look-up in the tick {tick}: {records:?}"));
        (record.1, record.2)
    })
}

// Rule: F-STATE.012, F-STATE.013
// Case 13 of F2-state-snapshots.md.
#[test]
fn a_removed_thing_keeps_its_identifier_unused() {
    let mut game = Match::new(
        PLAYERS,
        &[],
        vec![
            CREATE_THREE_RULE,
            REMOVE_RULE,
            CREATE_ONE_RULE,
            LOOK_UP_RULE,
        ],
    );
    game.compute(2);
    let (found_2, found_3) = found_in_tick(2);
    assert_eq!(count(game.things().len()), expected(13, "things"));
    assert_eq!(found_2, expected(13, "things_found_with_identifier_2"));
    assert_eq!(found_3, expected(13, "things_found_with_identifier_3"));
    assert_eq!(
        game.next_identifier(),
        expected(13, "state.next_identifier")
    );
    assert_eq!(
        game.thing_value(whole(3)),
        expected(13, "thing_value_of_thing_3")
    );

    game.compute(1);
    let created = CREATED
        .with(|cell| *cell.borrow())
        .expect("a thing was created");
    assert_eq!(
        i128::from(created.get()),
        expected(13, "identifier_of_new_thing")
    );
    let (found_2, _) = found_in_tick(3);
    assert_eq!(
        found_2,
        expected(13, "things_found_with_identifier_2_after_new_thing")
    );
}
