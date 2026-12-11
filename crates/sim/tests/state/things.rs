//! Things and their identifiers: cases 9, 10, 11 and 13 of `F2-state-snapshots.md`
//! (F-STATE.010, F-STATE.012, F-STATE.013), and the removal of a thing of a kind with two state
//! values (F-STATE.012, F-STATE.015).

use std::cell::RefCell;

use sim::num::Whole;
use sim::state::values::{NextIdentifier, SimTick};
use sim::state::{
    Access, Owner, OwnerKind, Part, RegistryEntry, StateValue, StepRule, ThingKind, WorldInTick,
    step_rule,
};
use sim::tick::{Rule, Step};

use crate::probes::{Match, PLAYERS, ProbeThing, ProbeThingValue, ProbeValue, whole};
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
        access.create::<ProbeThing>((whole(1),));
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
        access.create::<ProbeThing>((whole(2),));
        access.create::<ProbeThing>((whole(3),));
    }
}

const COMBAT_RULE: Rule<WorldInTick, ()> = step_rule::<CombatProbe, ()>();
const MOVEMENT_RULE: Rule<WorldInTick, ()> = step_rule::<MovementProbe, ()>();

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
        if let Some(mut value) = access.change::<ProbeValue>(Owner::Match) {
            *value = *value + whole(5);
        }
        access.create::<ProbeThing>((Whole::ZERO,));
    }
}

const RAISE_AND_CREATE_RULE: Rule<WorldInTick, ()> = step_rule::<RaiseAndCreateProbe, ()>();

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
        reads: [SimTick, NextIdentifier],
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
            access.create::<ProbeThing>((whole(10),));
            let second = access.create::<ProbeThing>((whole(20),)).unwrap();
            access.create::<ProbeThing>((second,));
        }
    }
}

sim::declaration! {
    struct RemoveDeclaration {
        reads: [SimTick],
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
            access.remove::<ProbeThing>(whole(2));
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
            let created = access.create::<ProbeThing>((Whole::ZERO,));
            CREATED.with(|cell| *cell.borrow_mut() = created);
        }
    }
}

sim::declaration! {
    struct LookUpDeclaration {
        reads: [SimTick, ProbeThingValue],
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

const CREATE_THREE_RULE: Rule<WorldInTick, ()> = step_rule::<CreateThreeProbe, ()>();
const REMOVE_RULE: Rule<WorldInTick, ()> = step_rule::<RemoveProbe, ()>();
const CREATE_ONE_RULE: Rule<WorldInTick, ()> = step_rule::<CreateOneProbe, ()>();
const LOOK_UP_RULE: Rule<WorldInTick, ()> = step_rule::<LookUpProbe, ()>();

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

/// `probe.other_thing_value`: a second state value of a thing, a whole number of the reversible
/// state. It exists only in this test; the test asserts that its registry agrees with one row for
/// it, as for every probe value (F-STATE.002).
struct ProbeOtherThingValue;

impl StateValue for ProbeOtherThingValue {
    const NAME: &'static str = "probe.other_thing_value";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Thing;
    type Data = Whole;
}

/// A thing with the two state values `probe.thing_value` and `probe.other_thing_value`.
struct PairThing;

impl ThingKind for PairThing {
    type Values = (ProbeThingValue, ProbeOtherThingValue);
}

sim::declaration! {
    struct PairDeclaration {
        reads: [SimTick, NextIdentifier],
        changes: [ProbeThingValue, ProbeOtherThingValue, NextIdentifier],
    }
}

thread_local! {
    /// What the probe of the things with two state values found in the tick 2: whether the
    /// removal as a probe thing removed the thing 1, whether the value of the thing 2 that its
    /// kind lacks was set, and whether the removal as a thing of two values removed the thing 1.
    static PAIR: RefCell<Option<(bool, bool, bool)>> = const { RefCell::new(None) };
}

/// The probe of the things with two state values: in the tick 1 it creates the thing 1 with both
/// values and the probe thing 2; in the tick 2 it removes the thing 1 as a probe thing, sets the
/// `probe.other_thing_value` of the thing 2, and removes the thing 1 as a thing of two values.
struct PairProbe;

impl StepRule<()> for PairProbe {
    const IDENTIFIER: &'static str = "PROBE-PAIR.001";
    const STEP: Step = Step::Work;
    type Declaration = PairDeclaration;

    fn evaluate(access: &mut Access<'_, '_, PairDeclaration, ()>) {
        if access.tick_number() == whole(1) {
            access.create::<PairThing>((whole(10), whole(5)));
            access.create::<ProbeThing>((whole(20),));
        } else if access.tick_number() == whole(2) {
            let removed_as_probe_thing = access.remove::<ProbeThing>(whole(1));
            let other_value_set =
                access.set::<ProbeOtherThingValue>(Owner::Thing(whole(2)), whole(7));
            let removed_as_pair = access.remove::<PairThing>(whole(1));
            PAIR.with(|cell| {
                *cell.borrow_mut() =
                    Some((removed_as_probe_thing, other_value_set, removed_as_pair))
            });
        }
    }
}

const PAIR_RULE: Rule<WorldInTick, ()> = step_rule::<PairProbe, ()>();

// Rule: F-STATE.012, F-STATE.010, F-STATE.015
// The removal of a thing changes only the state values that the declaration names: every state
// entry of the thing is an entry of a state value of its kind, and the removal of the thing 1
// removes the entries of both of its values (review of PP1-09, difference 2).
#[test]
fn the_removal_of_a_thing_removes_the_values_of_its_kind() {
    let mut game = Match::new(
        PLAYERS,
        &[RegistryEntry::of::<ProbeOtherThingValue>()],
        vec![PAIR_RULE],
    );
    game.compute(1);
    let (thing, other) = (Owner::Thing(whole(1)), Owner::Thing(whole(2)));
    assert!(game.world.get::<ProbeThingValue>(thing).is_some());
    assert!(game.world.get::<ProbeOtherThingValue>(thing).is_some());
    assert!(game.world.get::<ProbeOtherThingValue>(other).is_none());

    game.compute(1);
    let (removed_as_probe_thing, other_value_set, removed_as_pair) = PAIR
        .with(|cell| *cell.borrow())
        .expect("the probe was evaluated in the tick 2");
    // The thing 1 holds a value that a probe thing lacks, so it is no probe thing.
    assert!(!removed_as_probe_thing);
    // A thing receives its state entries when it is created; none is added later.
    assert!(!other_value_set);
    assert!(game.world.get::<ProbeOtherThingValue>(other).is_none());
    // The removal as a thing of two values removes both entries of the thing 1.
    assert!(removed_as_pair);
    assert!(!game.world.exists(whole(1)));
    assert!(game.world.get::<ProbeThingValue>(thing).is_none());
    assert!(game.world.get::<ProbeOtherThingValue>(thing).is_none());
    assert!(game.world.exists(whole(2)));
}
