//! The orders in which a rule walks lists, ordered maps, cells, things and players, and the walks
//! during which entries and things are added and removed: cases 6, 8, 12 and 47 of
//! `F2-state-snapshots.md` (F-STATE.007, F-STATE.009, F-STATE.011, F-STATE.014, F-STATE.016),
//! and three walks during which an entry is added in the place of an entry that the walk has not
//! reached (F-STATE.016, difference 3 of `docs/tasks/PP1-09-review.md`). A probe writes what it
//! reaches into `probe.list`, or the test records it outside the program. The walk of the cells
//! of a map whose odd rows are one cell shorter reads its expected numbers from case 30 of
//! `W1-terrain.md` (F-STATE.009, W-TERRAIN.005; task HX-26).

use std::cell::RefCell;

use sim::num::Whole;
use sim::state::values::{MapHeight, MapWidth, NextIdentifier, PlayerCount, ShortOddRows, SimTick};
use sim::state::{Access, List, Owner, RegistryEntry, StepRule, WorldInTick, step_rule};
use sim::tick::{Rule, Step};

use crate::probes::{
    Match, PLAYERS, ProbeList, ProbeMap, ProbeNamed, ProbeRowMap, ProbeThing, ProbeThingValue,
    ProbeValue, whole,
};
use crate::support::{count, expected, expected_of_terrain, position};

thread_local! {
    /// What the probes of the running test reached, in the order of their walks; the test reads
    /// it outside the program.
    static REACHED: RefCell<Vec<(&'static str, Vec<Whole>)>> = const { RefCell::new(Vec::new()) };
}

/// Records that the walk `walk` reached `entry`.
fn reach(walk: &'static str, entry: Vec<Whole>) {
    REACHED.with(|reached| reached.borrow_mut().push((walk, entry)));
}

/// The entries that the walk `walk` reached, in the order of the walk.
fn reached(walk: &str) -> Vec<Vec<Whole>> {
    REACHED.with(|reached| {
        reached
            .borrow()
            .iter()
            .filter(|(name, _)| *name == walk)
            .map(|(_, entry)| entry.clone())
            .collect()
    })
}

/// Raises `probe.value` by 1.
fn raise_by_one<D, C>(access: &mut Access<'_, '_, D, C>)
where
    D: sim::state::Reads<ProbeValue> + sim::state::Changes<ProbeValue>,
{
    if let Some(mut value) = access.change::<ProbeValue>(Owner::Match) {
        *value = *value + Whole::ONE;
    }
}

const LIST_WALK: &str = "list";
const MAP_WALK: &str = "map";
const ROW_MAP_WALK: &str = "row_map";

sim::declaration! {
    struct OrderDeclaration {
        reads: [ProbeList, ProbeMap, ProbeRowMap],
        changes: [ProbeList, ProbeMap, ProbeRowMap],
    }
}

/// The probe of case 6: it adds the numbers and the rows, then walks the three collections.
struct OrderProbe;

impl StepRule<()> for OrderProbe {
    const IDENTIFIER: &'static str = "PROBE-ORDER.001";
    const STEP: Step = Step::Work;
    type Declaration = OrderDeclaration;

    fn evaluate(access: &mut Access<'_, '_, OrderDeclaration, ()>) {
        let numbers = [5, 2, 9, -4].map(whole);
        let rows = [[2, 9], [10, 1], [2, 3], [-1, 5]].map(|row| row.map(whole));
        {
            let mut list = access.change::<ProbeList>(Owner::Match).unwrap();
            for number in numbers {
                list.push(vec![number]);
            }
        }
        {
            let mut map = access.change::<ProbeMap>(Owner::Match).unwrap();
            for number in numbers {
                map.insert(number, Whole::ZERO);
            }
        }
        {
            let mut row_map = access.change::<ProbeRowMap>(Owner::Match).unwrap();
            for row in rows {
                row_map.insert(row, Whole::ZERO);
            }
        }

        let list = access.get::<ProbeList>(Owner::Match).unwrap();
        let mut walk = list.walk();
        while let Some(entry) = walk.next(list) {
            reach(LIST_WALK, entry);
        }
        let map = access.get::<ProbeMap>(Owner::Match).unwrap();
        let mut walk = map.walk();
        while let Some((key, _)) = walk.next(map) {
            reach(MAP_WALK, vec![key]);
        }
        let row_map = access.get::<ProbeRowMap>(Owner::Match).unwrap();
        let mut walk = row_map.walk();
        while let Some((key, _)) = walk.next(row_map) {
            reach(ROW_MAP_WALK, key.to_vec());
        }
    }
}

const ORDER_RULE: Rule<WorldInTick, ()> = step_rule::<OrderProbe, ()>();

/// The text of a number in the name of an expected number: "minus_4" for −4.
fn number_name(number: i64) -> String {
    if number < 0 {
        format!("minus_{}", -number)
    } else {
        number.to_string()
    }
}

// Rule: F-STATE.007
// Case 6 of F2-state-snapshots.md.
#[test]
fn a_list_keeps_the_order_of_adding_and_a_map_the_order_of_its_keys() {
    let mut game = Match::new(
        PLAYERS,
        &[
            RegistryEntry::of::<ProbeList>(),
            RegistryEntry::of::<ProbeMap>(),
            RegistryEntry::of::<ProbeRowMap>(),
        ],
        vec![ORDER_RULE],
    );
    game.compute(1);

    let list = reached(LIST_WALK);
    let map = reached(MAP_WALK);
    for number in [5, 2, 9, -4] {
        let name = number_name(number);
        assert_eq!(
            position(&list, &vec![whole(number)]),
            expected(6, &format!("list_position_of_{name}")),
            "list {name}"
        );
        assert_eq!(
            position(&map, &vec![whole(number)]),
            expected(6, &format!("map_position_of_{name}")),
            "map {name}"
        );
    }
    let row_map = reached(ROW_MAP_WALK);
    for row in [[2, 9], [10, 1], [2, 3], [-1, 5]] {
        let name = format!("{}_{}", number_name(row[0]), number_name(row[1]));
        assert_eq!(
            position(&row_map, &row.map(whole).to_vec()),
            expected(6, &format!("row_map_position_of_{name}")),
            "row map {name}"
        );
    }
}

sim::declaration! {
    struct CellDeclaration {
        reads: [MapWidth, MapHeight, ShortOddRows, ProbeList],
        changes: [ProbeList],
    }
}

/// The probe of case 8: it acts on every cell of the map in one evaluation and states no order.
struct CellProbe;

impl StepRule<()> for CellProbe {
    const IDENTIFIER: &'static str = "PROBE-CELL.001";
    const STEP: Step = Step::Work;
    type Declaration = CellDeclaration;

    fn evaluate(access: &mut Access<'_, '_, CellDeclaration, ()>) {
        for cell in access.cells() {
            let mut list = access.change::<ProbeList>(Owner::Match).unwrap();
            list.push(vec![cell.column, cell.row]);
        }
    }
}

const CELL_RULE: Rule<WorldInTick, ()> = step_rule::<CellProbe, ()>();

/// A match with the probe of case 8 on a map of `width` cells and `height` rows, with
/// `terrain.short_odd_rows` = `short_odd_rows`, the three values that `W1-terrain.md` lists
/// (W-TERRAIN.004, W-TERRAIN.024), after one tick: the cells in the order of the walk.
fn walked_cells(width: i64, height: i64, short_odd_rows: bool) -> Vec<Vec<Whole>> {
    let mut game = Match::new(
        PLAYERS,
        &[
            RegistryEntry::of::<ProbeList>(),
            RegistryEntry::of::<MapWidth>(),
            RegistryEntry::of::<MapHeight>(),
            RegistryEntry::of::<ShortOddRows>(),
        ],
        vec![CELL_RULE],
    );
    assert!(
        game.world
            .set_in_setup::<MapWidth>(Owner::Match, whole(width))
    );
    assert!(
        game.world
            .set_in_setup::<MapHeight>(Owner::Match, whole(height))
    );
    assert!(
        game.world
            .set_in_setup::<ShortOddRows>(Owner::Match, short_odd_rows)
    );
    game.compute(1);
    game.list()
}

// Rule: F-STATE.009
// Case 8 of F2-state-snapshots.md.
#[test]
fn a_rule_acts_on_the_cells_row_by_row() {
    // A map of 3 cells and 2 rows, as section 9 of `F1-numbers-time-jobs.md` defines it: each of
    // the two rows holds 3 cells (`terrain.short_odd_rows` = false).
    let (width, height) = (3, 2);
    let list = walked_cells(width, height, false);
    assert_eq!(count(list.len()), i128::from(width * height));
    for row in 0..height {
        for column in 0..width {
            assert_eq!(
                position(&list, &vec![whole(column), whole(row)]),
                expected(8, &format!("position_of_column_{column}_row_{row}")),
                "column {column}, row {row}"
            );
        }
    }
}

/// The cells that W-TERRAIN.005 creates on a map of `width` cells and `height` rows, in the
/// order in which it creates them: ascending row number and, within one row, ascending column
/// number (F-STATE.009). A row with an odd row number holds no cell with the column number
/// `width` minus 1 if `short_odd_rows` is true.
fn cells_of_map(width: i64, height: i64, short_odd_rows: bool) -> Vec<Vec<Whole>> {
    let mut cells = Vec::new();
    for row in 0..height {
        let row_width = if short_odd_rows && row % 2 == 1 {
            width - 1
        } else {
            width
        };
        for column in 0..row_width {
            cells.push(vec![whole(column), whole(row)]);
        }
    }
    cells
}

/// The highest column number of a cell in the row 1 among the cells `cells`.
fn highest_column_in_row_1(cells: &[Vec<Whole>]) -> i128 {
    let highest = cells
        .iter()
        .filter(|cell| cell[1] == Whole::ONE)
        .map(|cell| cell[0])
        .max()
        .expect("the map has a cell in the row 1");
    i128::from(highest.get())
}

// The walk of the cells goes through the cells that W-TERRAIN.005 creates, row by row, and on a
// map whose odd rows are one cell shorter it leaves out the last column of every odd row. The
// four matches of case 30 of `W1-terrain.md` have `map_width` 5; their `map_height` is 5, 5, 4
// and 5. W-TERRAIN.024, which sets `terrain.short_odd_rows` from the setup values, has no code
// yet: the test gives each map the value `short_odd_rows` that the case expects for its match.
// Rule: F-STATE.009, W-TERRAIN.005, W-TERRAIN.019, W-TERRAIN.024
// Case 30 of W1-terrain.md.
#[test]
fn a_rule_acts_on_the_cells_of_a_map_with_shorter_odd_rows_row_by_row() {
    let width = 5;
    for (height, suffix) in [
        (5, ""),
        (5, "_of_second_match"),
        (4, "_of_third_match"),
        (5, "_of_fourth_match"),
    ] {
        let short_odd_rows = expected_of_terrain(30, &format!("short_odd_rows{suffix}")) == 1;
        let list = walked_cells(width, height, short_odd_rows);
        assert_eq!(
            count(list.len()),
            expected_of_terrain(30, &format!("cells{suffix}")),
            "cells{suffix}"
        );
        assert_eq!(
            highest_column_in_row_1(&list),
            expected_of_terrain(30, &format!("highest_column_in_row_1{suffix}")),
            "highest_column_in_row_1{suffix}"
        );
        // Each cell of the map once, in ascending row number and, within one row, in ascending
        // column number; no cell outside the map (W-TERRAIN.019).
        assert_eq!(
            list,
            cells_of_map(width, height, short_odd_rows),
            "the walk{suffix}"
        );
    }
}

sim::declaration! {
    struct NamedThingsDeclaration {
        reads: [ProbeNamed, ProbeThingValue, ProbeList],
        changes: [ProbeList],
    }
}

/// The probe of the first run of case 12: it acts on the things that `probe.named` names.
struct NamedThingsProbe;

impl StepRule<()> for NamedThingsProbe {
    const IDENTIFIER: &'static str = "PROBE-NAMED.001";
    const STEP: Step = Step::Work;
    type Declaration = NamedThingsDeclaration;

    fn evaluate(access: &mut Access<'_, '_, NamedThingsDeclaration, ()>) {
        let named: Vec<Whole> = access
            .get::<ProbeNamed>(Owner::Match)
            .unwrap()
            .iter()
            .copied()
            .collect();
        let mut walk = access.walk_named_things::<ProbeThingValue>(named);
        while let Some(identifier) = walk.next(access) {
            let mut list = access.change::<ProbeList>(Owner::Match).unwrap();
            list.push(vec![identifier]);
        }
    }
}

sim::declaration! {
    struct NamedPlayersDeclaration {
        reads: [ProbeNamed, PlayerCount, ProbeList],
        changes: [ProbeList],
    }
}

/// The probe of the second run of case 12: it acts on the players that `probe.named` names.
struct NamedPlayersProbe;

impl StepRule<()> for NamedPlayersProbe {
    const IDENTIFIER: &'static str = "PROBE-NAMED.002";
    const STEP: Step = Step::Work;
    type Declaration = NamedPlayersDeclaration;

    fn evaluate(access: &mut Access<'_, '_, NamedPlayersDeclaration, ()>) {
        let named: Vec<Whole> = access
            .get::<ProbeNamed>(Owner::Match)
            .unwrap()
            .iter()
            .copied()
            .collect();
        for player in access.named_players(named) {
            let mut list = access.change::<ProbeList>(Owner::Match).unwrap();
            list.push(vec![player]);
        }
    }
}

const NAMED_THINGS_RULE: Rule<WorldInTick, ()> = step_rule::<NamedThingsProbe, ()>();
const NAMED_PLAYERS_RULE: Rule<WorldInTick, ()> = step_rule::<NamedPlayersProbe, ()>();

/// The start of case 12: a match of 3 players, three probe things with the identifiers 1, 2 and
/// 3, and `probe.named` with the numbers `named`, in this order.
fn named_start(named: [i64; 3], rule: Rule<WorldInTick, ()>) -> Match {
    let mut game = Match::new(
        3,
        &[
            RegistryEntry::of::<ProbeNamed>(),
            RegistryEntry::of::<ProbeList>(),
            RegistryEntry::of::<PlayerCount>(),
        ],
        vec![rule],
    );
    for _ in 0..3 {
        game.world.create_in_setup::<ProbeThing>((Whole::ZERO,));
    }
    assert_eq!(game.things(), [1, 2, 3].map(whole).to_vec());
    let mut list = List::new();
    for number in named {
        list.push(whole(number));
    }
    assert!(game.world.set_in_setup::<ProbeNamed>(Owner::Match, list));
    game
}

// Rule: F-STATE.011, F-STATE.014
// Case 12 of F2-state-snapshots.md.
#[test]
fn a_rule_acts_on_things_and_players_in_ascending_order() {
    let mut things = named_start([3, 1, 2], NAMED_THINGS_RULE);
    things.compute(1);
    let list = things.list();
    for identifier in [1, 2, 3] {
        assert_eq!(
            position(&list, &vec![whole(identifier)]),
            expected(12, &format!("position_of_thing_{identifier}")),
            "thing {identifier}"
        );
    }

    let mut players = named_start([2, 0, 1], NAMED_PLAYERS_RULE);
    players.compute(1);
    let list = players.list();
    for player in [0, 1, 2] {
        assert_eq!(
            position(&list, &vec![whole(player)]),
            expected(12, &format!("position_of_player_{player}")),
            "player {player}"
        );
    }
}

sim::declaration! {
    struct ThingWalkDeclaration {
        reads: [SimTick, ProbeThingValue, ProbeValue, NextIdentifier],
        changes: [ProbeThingValue, ProbeValue, NextIdentifier],
    }
}

const THING_WALK: &str = "things";

/// The probe of the first run of case 47.
struct ThingWalkProbe;

impl StepRule<()> for ThingWalkProbe {
    const IDENTIFIER: &'static str = "PROBE-WALK.001";
    const STEP: Step = Step::Work;
    type Declaration = ThingWalkDeclaration;

    fn evaluate(access: &mut Access<'_, '_, ThingWalkDeclaration, ()>) {
        let tick = access.tick_number().get();
        if tick == 1 {
            for _ in 0..3 {
                access.create::<ProbeThing>((Whole::ZERO,));
            }
        } else if tick == 2 {
            let mut walk = access.walk_things::<ProbeThingValue>();
            while let Some(identifier) = walk.next(access) {
                reach(THING_WALK, vec![identifier]);
                raise_by_one(access);
                access.create::<ProbeThing>((Whole::ZERO,));
                if identifier == whole(1) {
                    access.remove::<ProbeThing>(whole(2));
                }
            }
        }
    }
}

sim::declaration! {
    struct ListWalkDeclaration {
        reads: [SimTick, ProbeList, ProbeValue],
        changes: [ProbeList, ProbeValue],
    }
}

/// The probe of the second run of case 47.
struct ListWalkProbe;

impl StepRule<()> for ListWalkProbe {
    const IDENTIFIER: &'static str = "PROBE-WALK.002";
    const STEP: Step = Step::Work;
    type Declaration = ListWalkDeclaration;

    fn evaluate(access: &mut Access<'_, '_, ListWalkDeclaration, ()>) {
        let tick = access.tick_number().get();
        if tick == 1 {
            let mut list = access.change::<ProbeList>(Owner::Match).unwrap();
            for number in [5, 2, 9, -4] {
                list.push(vec![whole(number)]);
            }
        } else if tick == 2 {
            let mut walk = access.get::<ProbeList>(Owner::Match).unwrap().walk();
            while let Some(entry) = walk.next(access.get::<ProbeList>(Owner::Match).unwrap()) {
                raise_by_one(access);
                let mut list = access.change::<ProbeList>(Owner::Match).unwrap();
                list.push(vec![entry[0] + whole(100)]);
                if entry == vec![whole(5)] {
                    list.remove_first(&vec![whole(2)]);
                }
            }
        }
    }
}

sim::declaration! {
    struct MapWalkDeclaration {
        reads: [SimTick, ProbeMap, ProbeValue],
        changes: [ProbeMap, ProbeValue],
    }
}

/// The probe of the third run of case 47.
struct MapWalkProbe;

impl StepRule<()> for MapWalkProbe {
    const IDENTIFIER: &'static str = "PROBE-WALK.003";
    const STEP: Step = Step::Work;
    type Declaration = MapWalkDeclaration;

    fn evaluate(access: &mut Access<'_, '_, MapWalkDeclaration, ()>) {
        let tick = access.tick_number().get();
        if tick == 1 {
            let mut map = access.change::<ProbeMap>(Owner::Match).unwrap();
            for key in [5, 2, 9] {
                map.insert(whole(key), Whole::ZERO);
            }
        } else if tick == 2 {
            let mut walk = access.get::<ProbeMap>(Owner::Match).unwrap().walk();
            while let Some((key, _)) = walk.next(access.get::<ProbeMap>(Owner::Match).unwrap()) {
                raise_by_one(access);
                let mut map = access.change::<ProbeMap>(Owner::Match).unwrap();
                map.insert(key + whole(100), Whole::ZERO);
                if key == whole(2) {
                    map.remove(&whole(5));
                }
            }
        }
    }
}

const THING_WALK_RULE: Rule<WorldInTick, ()> = step_rule::<ThingWalkProbe, ()>();
const LIST_WALK_RULE: Rule<WorldInTick, ()> = step_rule::<ListWalkProbe, ()>();
const MAP_WALK_RULE: Rule<WorldInTick, ()> = step_rule::<MapWalkProbe, ()>();

// Rule: F-STATE.016, F-STATE.011, F-STATE.007
// Case 47 of F2-state-snapshots.md.
#[test]
fn a_walk_reaches_what_existed_when_it_started() {
    // First run: things.
    let mut game = Match::new(PLAYERS, &[], vec![THING_WALK_RULE]);
    game.compute(2);
    assert_eq!(
        count(reached(THING_WALK).len()),
        expected(47, "things_acted_on")
    );
    assert_eq!(reached(THING_WALK), vec![vec![whole(1)], vec![whole(3)]]);
    assert_eq!(game.probe_value(), expected(47, "probe.value"));
    assert_eq!(count(game.things().len()), expected(47, "things"));
    assert_eq!(
        game.next_identifier(),
        expected(47, "state.next_identifier")
    );
    assert_eq!(
        count(usize::from(game.world.exists(whole(2)))),
        expected(47, "things_found_with_identifier_2")
    );

    // Second run: a test build that holds `probe.list`.
    let mut game = Match::new(
        PLAYERS,
        &[RegistryEntry::of::<ProbeList>()],
        vec![LIST_WALK_RULE],
    );
    game.compute(2);
    assert_eq!(game.probe_value(), expected(47, "list_entries_reached"));
    assert_eq!(count(game.list().len()), expected(47, "list_entries"));

    // Third run: a test build that holds `probe.map`.
    let mut game = Match::new(
        PLAYERS,
        &[RegistryEntry::of::<ProbeMap>()],
        vec![MAP_WALK_RULE],
    );
    game.compute(2);
    assert_eq!(game.probe_value(), expected(47, "map_entries_reached"));
    let map = game.world.get::<ProbeMap>(Owner::Match).unwrap();
    assert_eq!(count(map.len()), expected(47, "map_entries"));
}

const MAP_AGAIN_WALK: &str = "map_again";

sim::declaration! {
    struct MapAgainDeclaration {
        reads: [ProbeMap],
        changes: [ProbeMap],
    }
}

/// A probe that fills `probe.map` with the keys 1, 2 and 3 and walks it; when the walk reaches
/// the key 1, it removes the key 3 and adds the key 3 again with the entry 9.
struct MapAgainProbe;

impl StepRule<()> for MapAgainProbe {
    const IDENTIFIER: &'static str = "PROBE-WALK.004";
    const STEP: Step = Step::Work;
    type Declaration = MapAgainDeclaration;

    fn evaluate(access: &mut Access<'_, '_, MapAgainDeclaration, ()>) {
        {
            let mut map = access.change::<ProbeMap>(Owner::Match).unwrap();
            for key in [1, 2, 3] {
                map.insert(whole(key), Whole::ZERO);
            }
        }
        let mut walk = access.get::<ProbeMap>(Owner::Match).unwrap().walk();
        while let Some((key, entry)) = walk.next(access.get::<ProbeMap>(Owner::Match).unwrap()) {
            reach(MAP_AGAIN_WALK, vec![key, entry]);
            if key == whole(1) {
                let mut map = access.change::<ProbeMap>(Owner::Match).unwrap();
                map.remove(&whole(3));
                map.insert(whole(3), whole(9));
            }
        }
    }
}

const MAP_AGAIN_RULE: Rule<WorldInTick, ()> = step_rule::<MapAgainProbe, ()>();

// Rule: F-STATE.016, F-STATE.007
// Difference 3 (a) of docs/tasks/PP1-09-review.md: the entry of the key 3 that the map held when
// the walk started is removed before the walk reaches it, and the entry of the key 3 that is
// added during the walk is not reached.
#[test]
fn a_map_walk_leaves_out_a_key_that_was_removed_and_added_again() {
    let mut game = Match::new(
        PLAYERS,
        &[RegistryEntry::of::<ProbeMap>()],
        vec![MAP_AGAIN_RULE],
    );
    game.compute(1);
    assert_eq!(
        reached(MAP_AGAIN_WALK),
        vec![vec![whole(1), Whole::ZERO], vec![whole(2), Whole::ZERO]]
    );
    let map = game.world.get::<ProbeMap>(Owner::Match).unwrap();
    assert_eq!(map.get(&whole(3)), Some(&whole(9)));
}

const LIST_SET_WALK: &str = "list_set";
const LIST_CHANGE_WALK: &str = "list_change";

sim::declaration! {
    struct ListReplacedDeclaration {
        reads: [ProbeList],
        changes: [ProbeList],
    }
}

/// Fills `probe.list` with 10, 20 and 30 and walks it, recording what the walk reaches under the
/// name `walk`; when the walk reaches 10, it puts a new list with 40 and 50 in place of the list,
/// through [`Access::set`] if `through_set` is true, and through the value that
/// [`Access::change`] hands out otherwise.
fn walk_replaced_list(
    access: &mut Access<'_, '_, ListReplacedDeclaration, ()>,
    walk_name: &'static str,
    through_set: bool,
) {
    {
        let mut list = access.change::<ProbeList>(Owner::Match).unwrap();
        for number in [10, 20, 30] {
            list.push(vec![whole(number)]);
        }
    }
    let mut walk = access.get::<ProbeList>(Owner::Match).unwrap().walk();
    while let Some(entry) = walk.next(access.get::<ProbeList>(Owner::Match).unwrap()) {
        reach(walk_name, entry.clone());
        if entry == vec![whole(10)] {
            let mut replacement = List::new();
            for number in [40, 50] {
                replacement.push(vec![whole(number)]);
            }
            if through_set {
                assert!(access.set::<ProbeList>(Owner::Match, replacement));
            } else {
                let mut list = access.change::<ProbeList>(Owner::Match).unwrap();
                *list = replacement;
            }
        }
    }
}

/// A probe that replaces the list during its walk through [`Access::set`].
struct ListSetProbe;

impl StepRule<()> for ListSetProbe {
    const IDENTIFIER: &'static str = "PROBE-WALK.005";
    const STEP: Step = Step::Work;
    type Declaration = ListReplacedDeclaration;

    fn evaluate(access: &mut Access<'_, '_, ListReplacedDeclaration, ()>) {
        walk_replaced_list(access, LIST_SET_WALK, true);
    }
}

/// A probe that replaces the list during its walk through the value that [`Access::change`]
/// hands out.
struct ListChangeProbe;

impl StepRule<()> for ListChangeProbe {
    const IDENTIFIER: &'static str = "PROBE-WALK.006";
    const STEP: Step = Step::Work;
    type Declaration = ListReplacedDeclaration;

    fn evaluate(access: &mut Access<'_, '_, ListReplacedDeclaration, ()>) {
        walk_replaced_list(access, LIST_CHANGE_WALK, false);
    }
}

const LIST_SET_RULE: Rule<WorldInTick, ()> = step_rule::<ListSetProbe, ()>();
const LIST_CHANGE_RULE: Rule<WorldInTick, ()> = step_rule::<ListChangeProbe, ()>();

// Rule: F-STATE.016, F-STATE.007
// Difference 3 (b) of docs/tasks/PP1-09-review.md: the entries 20 and 30 that the list held when
// the walk started are removed with the list that the new list replaces, and the entries 40 and
// 50 of the new list are added during the walk; the walk reaches 10 alone.
#[test]
fn a_list_walk_reaches_no_entry_of_a_list_that_replaces_the_list() {
    for (walk_name, rule) in [
        (LIST_SET_WALK, LIST_SET_RULE),
        (LIST_CHANGE_WALK, LIST_CHANGE_RULE),
    ] {
        let mut game = Match::new(PLAYERS, &[RegistryEntry::of::<ProbeList>()], vec![rule]);
        game.compute(1);
        assert_eq!(reached(walk_name), vec![vec![whole(10)]], "{walk_name}");
        assert_eq!(
            game.list(),
            vec![vec![whole(40)], vec![whole(50)]],
            "{walk_name}"
        );
    }
}

const NAMED_CREATE_WALK: &str = "named_create";

sim::declaration! {
    struct NamedCreateDeclaration {
        reads: [ProbeNamed, ProbeThingValue, NextIdentifier],
        changes: [ProbeThingValue, NextIdentifier],
    }
}

/// A probe that walks the things that `probe.named` names and creates one probe thing for each
/// thing that the walk reaches.
struct NamedCreateProbe;

impl StepRule<()> for NamedCreateProbe {
    const IDENTIFIER: &'static str = "PROBE-WALK.007";
    const STEP: Step = Step::Work;
    type Declaration = NamedCreateDeclaration;

    fn evaluate(access: &mut Access<'_, '_, NamedCreateDeclaration, ()>) {
        let named: Vec<Whole> = access
            .get::<ProbeNamed>(Owner::Match)
            .unwrap()
            .iter()
            .copied()
            .collect();
        let mut walk = access.walk_named_things::<ProbeThingValue>(named);
        while let Some(identifier) = walk.next(access) {
            reach(NAMED_CREATE_WALK, vec![identifier]);
            access.create::<ProbeThing>((Whole::ZERO,));
        }
    }
}

const NAMED_CREATE_RULE: Rule<WorldInTick, ()> = step_rule::<NamedCreateProbe, ()>();

// Rule: F-STATE.016, F-STATE.011, F-STATE.010
// Difference 3 (c) of docs/tasks/PP1-09-review.md: the things 1 and 2 exist and `probe.named`
// names 1 and 3; the thing created when the walk reaches the thing 1 receives the identifier 3,
// is added during the walk, and is not reached.
#[test]
fn a_walk_of_named_things_reaches_no_thing_created_during_the_walk() {
    let mut game = Match::new(
        PLAYERS,
        &[RegistryEntry::of::<ProbeNamed>()],
        vec![NAMED_CREATE_RULE],
    );
    for _ in 0..2 {
        game.world.create_in_setup::<ProbeThing>((Whole::ZERO,));
    }
    assert_eq!(game.things(), [1, 2].map(whole).to_vec());
    let mut named = List::new();
    for identifier in [1, 3] {
        named.push(whole(identifier));
    }
    assert!(game.world.set_in_setup::<ProbeNamed>(Owner::Match, named));
    game.compute(1);
    assert_eq!(reached(NAMED_CREATE_WALK), vec![vec![whole(1)]]);
    assert_eq!(game.things(), [1, 2, 3].map(whole).to_vec());
}
