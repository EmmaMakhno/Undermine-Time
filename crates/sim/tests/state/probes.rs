//! The probe values and the probe event of section 9 of `F2-state-snapshots.md`, defined in the
//! test, and the start of a case: the state registry of the case, the world state of a match with
//! that registry, and its tick loop.

use sim::num::Whole;
use sim::state::values::{ArrivalCount, CommandStored, NextIdentifier, RandomStateValue, SimTick};
use sim::state::{
    Event, Holder, List, OrderedMap, Owner, OwnerKind, Part, ROWS, RegistryEntry, Row, StateValue,
    ThingKind, World, WorldInTick, check, registry,
};
use sim::tick::{RandomState, Rule, Schedule, TickLoop, TickParameters};

/// `probe.value`: a whole number of the reversible state that exists once for the match and
/// starts at 0.
pub struct ProbeValue;

impl StateValue for ProbeValue {
    const NAME: &'static str = "probe.value";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = Whole;

    fn start() -> Option<Whole> {
        Some(Whole::ZERO)
    }
}

/// `probe.ledger_value`: a whole number of the ledger that exists once for the match and starts
/// at 0.
pub struct ProbeLedgerValue;

impl StateValue for ProbeLedgerValue {
    const NAME: &'static str = "probe.ledger_value";
    const PART: Part = Part::Ledger;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = Whole;

    fn start() -> Option<Whole> {
        Some(Whole::ZERO)
    }
}

/// `probe.thing_value`: the one state value of a probe thing, a whole number of the reversible
/// state.
pub struct ProbeThingValue;

impl StateValue for ProbeThingValue {
    const NAME: &'static str = "probe.thing_value";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Thing;
    type Data = Whole;
}

/// A probe thing: a thing with the one state value `probe.thing_value`.
pub struct ProbeThing;

impl ThingKind for ProbeThing {
    type Values = (ProbeThingValue,);
}

/// `probe.list`: a list whose entries are whole numbers or rows of whole numbers; an entry that
/// is one whole number is a row of one number.
pub struct ProbeList;

impl StateValue for ProbeList {
    const NAME: &'static str = "probe.list";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = List<Vec<Whole>>;

    fn start() -> Option<List<Vec<Whole>>> {
        Some(List::new())
    }
}

/// `probe.named`: a list of whole numbers that names things by their identifiers or players by
/// their player numbers.
pub struct ProbeNamed;

impl StateValue for ProbeNamed {
    const NAME: &'static str = "probe.named";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = List<Whole>;

    fn start() -> Option<List<Whole>> {
        Some(List::new())
    }
}

/// `probe.map`: an ordered map whose keys are whole numbers.
pub struct ProbeMap;

impl StateValue for ProbeMap {
    const NAME: &'static str = "probe.map";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = OrderedMap<Whole, Whole>;

    fn start() -> Option<OrderedMap<Whole, Whole>> {
        Some(OrderedMap::new())
    }
}

/// `probe.row_map`: an ordered map whose keys are rows of two whole numbers.
pub struct ProbeRowMap;

impl StateValue for ProbeRowMap {
    const NAME: &'static str = "probe.row_map";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = OrderedMap<[Whole; 2], Whole>;

    fn start() -> Option<OrderedMap<[Whole; 2], Whole>> {
        Some(OrderedMap::new())
    }
}

/// The probe event `probe_system_event`, whose content is one whole number.
pub struct ProbeSystemEvent;

impl Event for ProbeSystemEvent {
    const NAME: &'static str = "probe_system_event";
    type Content = Whole;
}

/// `random.state` at the start of a case.
pub const RANDOM_STATE: u64 = 1234567;

/// The count of players at the start of a case.
pub const PLAYERS: i64 = 2;

/// The state registry of a case: the values of the program that the start of a case names
/// (`sim.tick`, `random.state`, `state.next_identifier`) with the values of the ledger of the
/// tick loop, the three probe values, and the entries `more` of the probe collections and of the
/// program values that the case names. The test asserts that the registry agrees with the rows
/// that a test build of the case reads: the rows of the rule files and one row for each probe
/// value (F-STATE.002).
pub fn case_registry(more: &[RegistryEntry]) -> Vec<RegistryEntry> {
    let start = [
        SimTick::NAME,
        RandomStateValue::NAME,
        NextIdentifier::NAME,
        CommandStored::NAME,
        ArrivalCount::NAME,
    ];
    let mut entries: Vec<RegistryEntry> = registry()
        .into_iter()
        .filter(|entry| start.contains(&entry.name()))
        .collect();
    entries.extend([
        RegistryEntry::of::<ProbeValue>(),
        RegistryEntry::of::<ProbeLedgerValue>(),
        RegistryEntry::of::<ProbeThingValue>(),
    ]);
    entries.extend(more.iter().copied());
    let mut rows: Vec<Row> = ROWS.to_vec();
    rows.extend(
        entries
            .iter()
            .filter(|entry| entry.name().starts_with("probe."))
            .map(|entry| Row::new(entry.name(), entry.part())),
    );
    assert_eq!(check(&[entries.as_slice()], &[], &rows), Ok(()));
    entries
}

/// A match at the start of a case: the world state, its tick loop and the rules of the case.
pub struct Match {
    pub world: World,
    pub tick_loop: TickLoop<()>,
    pub schedule: Schedule<WorldInTick, ()>,
}

impl Match {
    /// A match of `players` players with the registry of the case and the rules `rules`.
    pub fn new(players: i64, more: &[RegistryEntry], rules: Vec<Rule<WorldInTick, ()>>) -> Match {
        let players = Whole::new(players);
        Match {
            world: World::for_match(&case_registry(more), players),
            tick_loop: TickLoop::new(
                TickParameters::BASE,
                players,
                RandomState::of_value(RANDOM_STATE).unwrap(),
            ),
            schedule: Schedule::new(rules).unwrap(),
        }
    }

    /// Computes `count` ticks.
    pub fn compute(&mut self, count: usize) {
        for _ in 0..count {
            self.world.compute_tick(&mut self.tick_loop, &self.schedule);
        }
    }

    /// The value of `probe.value`.
    pub fn probe_value(&self) -> i128 {
        whole_of(self.world.get::<ProbeValue>(Owner::Match))
    }

    /// The value of `state.next_identifier`.
    pub fn next_identifier(&self) -> i128 {
        whole_of(self.world.get::<NextIdentifier>(Owner::Match))
    }

    /// The identifiers of the probe things that exist, in ascending order.
    pub fn things(&self) -> Vec<Whole> {
        self.world.things::<ProbeThingValue>()
    }

    /// The `probe.thing_value` of the thing with the identifier `identifier`.
    pub fn thing_value(&self, identifier: Whole) -> i128 {
        whole_of(self.world.get::<ProbeThingValue>(Owner::Thing(identifier)))
    }

    /// The identifier of the probe thing whose `probe.thing_value` is `value`.
    pub fn thing_with_value(&self, value: i64) -> i128 {
        let found: Vec<Whole> = self
            .things()
            .into_iter()
            .filter(|identifier| self.thing_value(*identifier) == i128::from(value))
            .collect();
        assert_eq!(found.len(), 1, "things with the value {value}: {found:?}");
        i128::from(found[0].get())
    }

    /// The entries of `probe.list`, in the order of the list.
    pub fn list(&self) -> Vec<Vec<Whole>> {
        self.world
            .get::<ProbeList>(Owner::Match)
            .expect("the registry of the case holds probe.list")
            .iter()
            .cloned()
            .collect()
    }

    /// The count of state entries that the reversible state holds: the entries of the world
    /// state and the values of the reversible state that the tick loop holds, one for the match
    /// each.
    pub fn state_entries(&self) -> usize {
        let held_by_tick_loop = self
            .world
            .registry()
            .iter()
            .filter(|entry| {
                entry.holder() == Some(Holder::TickLoop) && entry.part() == Part::Reversible
            })
            .count();
        self.world.reversible_entry_count() + held_by_tick_loop
    }
}

/// A whole number of a state entry as the tests compare it with an expected number.
pub fn whole_of(value: Option<&Whole>) -> i128 {
    i128::from(value.expect("the state entry exists").get())
}

/// The whole number `value`.
pub fn whole(value: i64) -> Whole {
    Whole::new(value)
}
