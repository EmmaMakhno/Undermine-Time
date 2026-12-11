//! The order of the state entries of a snapshot and the comparison of collections: cases 53 and 55
//! of `F2-state-snapshots.md` (F-SNAP.023, F-SNAP.024, F-SNAP.002).

use sim::num::Whole;
use sim::snapshot::EntryName;
use sim::state::values::{NextIdentifier, SimTick};
use sim::state::{Access, Owner, RegistryEntry, StateValue, StepRule, WorldInTick, step_rule};
use sim::tick::{Rule, Step};

use crate::game::{Game, ProbeCommand, Start};
use crate::state_probes::{ProbeList, ProbeMap, ProbeThing, ProbeThingValue, whole};
use crate::support::{count, expected, flag, position};

sim::declaration! {
    struct ListDeclaration {
        reads: [SimTick, NextIdentifier, ProbeList],
        changes: [ProbeThingValue, NextIdentifier, ProbeList],
    }
}

/// Sets `probe.list` to the whole numbers `entries`, in this order, after it removed every entry.
fn set_list(access: &mut Access<'_, '_, ListDeclaration, ProbeCommand>, entries: [i64; 2]) {
    let mut list = access.change::<ProbeList>(Owner::Match).unwrap();
    list.clear();
    for entry in entries {
        list.push(vec![whole(entry)]);
    }
}

/// The probe of case 53 in `step_work`.
struct ListProbe;

impl StepRule<ProbeCommand> for ListProbe {
    const IDENTIFIER: &'static str = "PROBE-LIST.001";
    const STEP: Step = Step::Work;
    type Declaration = ListDeclaration;

    fn evaluate(access: &mut Access<'_, '_, ListDeclaration, ProbeCommand>) {
        match access.tick_number().get() {
            3 => {
                for value in [30, 20, 10] {
                    access.create::<ProbeThing>((whole(value),));
                }
                set_list(access, [5, 2]);
            }
            12 => set_list(access, [5, 2]),
            22 => set_list(access, [2, 5]),
            _ => {}
        }
    }
}

const LIST_PROBE: Rule<WorldInTick, ProbeCommand> = step_rule::<ListProbe, ProbeCommand>();

/// The name and owner of a state entry of the match.
fn of_match(name: &'static str) -> EntryName {
    EntryName {
        name,
        owner: Owner::Match,
    }
}

/// The list (a) of the difference snapshot of the tick `tick` of `game`.
fn held_by(game: &Game, tick: i64) -> Vec<EntryName> {
    let snapshot = &game.snapshots.stored()[game.snapshot_index(tick)];
    assert!(!snapshot.is_full());
    snapshot.held()
}

// Rule: F-SNAP.023, F-SNAP.024, F-SNAP.002
// Case 53 of F2-state-snapshots.md.
#[test]
fn the_order_of_the_state_entries_of_a_snapshot_and_equal_collections() {
    let mut start = Start::small().with_rules(&[LIST_PROBE]);
    start.more.push(RegistryEntry::of::<ProbeList>());
    let mut game = start.game();
    game.run(30);

    let held_10 = held_by(&game, 10);
    assert_eq!(
        count(held_10.len()),
        expected(53, "entries_held_by_snapshot_10")
    );
    assert_eq!(
        position(&held_10, &of_match(ProbeList::NAME)),
        expected(53, "position_of_probe_list")
    );
    for thing in 1..=3 {
        let entry = EntryName {
            name: ProbeThingValue::NAME,
            owner: Owner::Thing(Whole::new(thing)),
        };
        assert_eq!(
            position(&held_10, &entry),
            expected(53, &format!("position_of_thing_value_of_thing_{thing}"))
        );
    }
    assert_eq!(
        position(&held_10, &of_match(SimTick::NAME)),
        expected(53, "position_of_sim_tick")
    );
    assert_eq!(
        position(&held_10, &of_match(NextIdentifier::NAME)),
        expected(53, "position_of_next_identifier")
    );
    assert_eq!(
        flag(held_by(&game, 20).contains(&of_match(ProbeList::NAME))),
        expected(53, "probe_list_held_by_snapshot_20")
    );
    assert_eq!(
        flag(held_by(&game, 30).contains(&of_match(ProbeList::NAME))),
        expected(53, "probe_list_held_by_snapshot_30")
    );
}

sim::declaration! {
    struct MapDeclaration {
        reads: [SimTick, ProbeMap],
        changes: [ProbeMap],
    }
}

/// The probe of case 55 in `step_work`.
struct MapProbe;

impl StepRule<ProbeCommand> for MapProbe {
    const IDENTIFIER: &'static str = "PROBE-MAP.001";
    const STEP: Step = Step::Work;
    type Declaration = MapDeclaration;

    fn evaluate(access: &mut Access<'_, '_, MapDeclaration, ProbeCommand>) {
        let tick = access.tick_number().get();
        let mut map = access.change::<ProbeMap>(Owner::Match).unwrap();
        match tick {
            3 => {
                map.insert(whole(5), whole(50));
                map.insert(whole(2), whole(20));
            }
            12 => {
                map.remove(&whole(5));
                map.remove(&whole(2));
                map.insert(whole(2), whole(20));
                map.insert(whole(5), whole(50));
            }
            22 => {
                map.insert(whole(5), whole(51));
            }
            32 => {
                map.remove(&whole(5));
                map.insert(whole(6), whole(51));
            }
            _ => {}
        }
    }
}

const MAP_PROBE: Rule<WorldInTick, ProbeCommand> = step_rule::<MapProbe, ProbeCommand>();

// Rule: F-SNAP.024, F-SNAP.002
// Case 55 of F2-state-snapshots.md.
#[test]
fn equal_ordered_maps() {
    let mut start = Start::small().with_rules(&[MAP_PROBE]);
    start.more.push(RegistryEntry::of::<ProbeMap>());
    let mut game = start.game();
    game.run(40);
    for tick in [20, 30, 40] {
        assert_eq!(
            flag(held_by(&game, tick).contains(&of_match(ProbeMap::NAME))),
            expected(55, &format!("probe_map_held_by_snapshot_{tick}")),
            "tick {tick}"
        );
    }
}
