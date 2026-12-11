//! The event list of the tick: case 54 of `F2-state-snapshots.md` (F-STATE.018).

use sim::num::Whole;
use sim::state::{Access, Owner, RegistryEntry, StepRule, WorldInTick, step_rule};
use sim::tick::{Rule, Step};

use crate::probes::{Match, PLAYERS, ProbeList, ProbeSystemEvent, ProbeValue, whole};
use crate::support::{count, expected, position};

/// The system of the second probe, which stands in the place of another system.
const SECOND_SYSTEM: &str = "PROBE-SECOND";

sim::declaration! {
    struct ReportDeclaration {
        reads: [],
        changes: [],
    }
}

/// The first probe, in `step_work`: in every tick it reports three events `probe_system_event`
/// to the second probe, with the contents 5, 2 and 9, in this order.
struct ReportProbe;

impl StepRule<()> for ReportProbe {
    const IDENTIFIER: &'static str = "PROBE-REPORT.001";
    const STEP: Step = Step::Work;
    type Declaration = ReportDeclaration;

    fn evaluate(access: &mut Access<'_, '_, ReportDeclaration, ()>) {
        for content in [5, 2, 9] {
            access.report::<ProbeSystemEvent>(SECOND_SYSTEM, whole(content));
        }
    }
}

sim::declaration! {
    struct RaiseDeclaration {
        reads: [ProbeValue],
        changes: [ProbeValue],
    }
}

/// Raises `probe.value` by `amount` for each event that the rule receives.
fn raise_for_each_event(access: &mut Access<'_, '_, RaiseDeclaration, ()>, amount: Whole) {
    let received = access.received::<ProbeSystemEvent>().len();
    if let Some(mut value) = access.change::<ProbeValue>(Owner::Match) {
        for _ in 0..received {
            *value = *value + amount;
        }
    }
}

/// The first rule of the second probe, in `step_movement`: it raises `probe.value` by 100 for
/// each event that it receives.
struct MovementRule;

impl StepRule<()> for MovementRule {
    const IDENTIFIER: &'static str = "PROBE-SECOND.001";
    const STEP: Step = Step::Movement;
    type Declaration = RaiseDeclaration;

    fn evaluate(access: &mut Access<'_, '_, RaiseDeclaration, ()>) {
        raise_for_each_event(access, whole(100));
    }
}

sim::declaration! {
    struct AddDeclaration {
        reads: [ProbeList],
        changes: [ProbeList],
    }
}

/// The second rule of the second probe, in `step_combat`: it adds the content of each event that
/// it receives to `probe.list`, in the order in which it receives the events.
struct CombatRule;

impl StepRule<()> for CombatRule {
    const IDENTIFIER: &'static str = "PROBE-SECOND.002";
    const STEP: Step = Step::Combat;
    type Declaration = AddDeclaration;

    fn evaluate(access: &mut Access<'_, '_, AddDeclaration, ()>) {
        let received = access.received::<ProbeSystemEvent>();
        let mut list = access.change::<ProbeList>(Owner::Match).unwrap();
        for content in received {
            list.push(vec![content]);
        }
    }
}

/// The third rule of the second probe, in `step_control`: it raises `probe.value` by 1 for each
/// event that it receives.
struct ControlRule;

impl StepRule<()> for ControlRule {
    const IDENTIFIER: &'static str = "PROBE-SECOND.003";
    const STEP: Step = Step::Control;
    type Declaration = RaiseDeclaration;

    fn evaluate(access: &mut Access<'_, '_, RaiseDeclaration, ()>) {
        raise_for_each_event(access, Whole::ONE);
    }
}

const REPORT_RULE: Rule<WorldInTick, ()> = step_rule::<ReportProbe, ()>();
const MOVEMENT_RULE: Rule<WorldInTick, ()> = step_rule::<MovementRule, ()>();
const COMBAT_RULE: Rule<WorldInTick, ()> = step_rule::<CombatRule, ()>();
const CONTROL_RULE: Rule<WorldInTick, ()> = step_rule::<ControlRule, ()>();

// Rule: F-STATE.018
// Case 54 of F2-state-snapshots.md.
#[test]
fn events_live_in_the_event_list_of_their_tick() {
    let mut game = Match::new(
        PLAYERS,
        &[RegistryEntry::of::<ProbeList>()],
        vec![REPORT_RULE, MOVEMENT_RULE, COMBAT_RULE, CONTROL_RULE],
    );
    game.compute(1);
    // No event is kept from one tick to the next.
    assert_eq!(game.world.event_count(), 0);
    let list = game.list();
    for content in [5, 2, 9] {
        assert_eq!(
            position(&list, &vec![whole(content)]),
            expected(54, &format!("list_position_of_{content}")),
            "content {content}"
        );
    }

    game.compute(1);
    assert_eq!(game.world.event_count(), 0);
    assert_eq!(game.probe_value(), expected(54, "probe.value"));
    assert_eq!(count(game.list().len()), expected(54, "list_entries"));
    assert_eq!(count(game.state_entries()), expected(54, "state_entries"));
}

/// The system of the probe that reports to itself.
const KEEP_SYSTEM: &str = "PROBE-KEEP";

/// A probe in `step_work`: in every tick it adds to `probe.list` the count of events
/// `probe_system_event` that it receives, then reports one such event to its own system.
struct KeepProbe;

impl StepRule<()> for KeepProbe {
    const IDENTIFIER: &'static str = "PROBE-KEEP.001";
    const STEP: Step = Step::Work;
    type Declaration = AddDeclaration;

    fn evaluate(access: &mut Access<'_, '_, AddDeclaration, ()>) {
        let received = access.received::<ProbeSystemEvent>().len();
        {
            let mut list = access.change::<ProbeList>(Owner::Match).unwrap();
            list.push(vec![whole(i64::try_from(received).unwrap())]);
        }
        access.report::<ProbeSystemEvent>(KEEP_SYSTEM, Whole::ONE);
    }
}

const KEEP_RULE: Rule<WorldInTick, ()> = step_rule::<KeepProbe, ()>();

// Rule: F-STATE.018, F-STATE.003
// Difference 4 of docs/tasks/PP1-09-review.md: a rule reaches the event list only through an
// `Access`, which only the world state of a tick (`WorldInTick`) gives, and only
// `World::compute_tick` hands that to the tick loop; it empties the event list before
// `step_commands` and after `step_snapshot`, so the rule receives in the second tick no event of
// the first.
#[test]
fn a_rule_receives_no_event_of_an_earlier_tick() {
    let mut game = Match::new(
        PLAYERS,
        &[RegistryEntry::of::<ProbeList>()],
        vec![KEEP_RULE],
    );
    game.compute(1);
    assert_eq!(game.world.event_count(), 0);
    game.compute(1);
    assert_eq!(game.world.event_count(), 0);
    assert_eq!(game.list(), vec![vec![Whole::ZERO], vec![Whole::ZERO]]);
}
