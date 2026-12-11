//! The world state of a match in its two parts, the reversible state and the ledger
//! (F-STATE.001), with the things and their identifiers (F-STATE.010 to F-STATE.013) and the event
//! list of the tick (F-STATE.018).

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::any::Any;
use core::marker::PhantomData;

use crate::num::Whole;
use crate::tick::{Schedule, TickLoop};

use super::registry::RegistryEntry;
use super::value::{Declared, Owner, OwnerKind, Part, StateValue};
use super::values::{NextIdentifier, PlayerCount};

/// The values of one state value: one state entry for each owner that has one (F-SNAP.001). The
/// world state holds each state value as a column of this kind, whatever the type of its data.
pub trait Column: Any {
    /// The name of the state value.
    fn name(&self) -> &'static str;
    /// The kind of the owners of its entries.
    fn owner_kind(&self) -> OwnerKind;
    /// The count of its state entries.
    fn entry_count(&self) -> usize;
    /// The owners of its state entries, in ascending order of their two numbers.
    fn owners(&self) -> Vec<Owner>;
    /// True if the value has a state entry of `owner`.
    fn holds(&self, owner: Owner) -> bool;
    /// Removes the state entry of `owner`; true if there was one.
    fn remove_entry(&mut self, owner: Owner) -> bool;
    /// A copy of every state entry.
    fn copy(&self) -> Box<dyn Column>;
    /// A column of the same state value that holds no state entry.
    fn empty(&self) -> Box<dyn Column>;
    /// True if `other` is a column of the same state value whose entry of `owner` is equal to the
    /// entry of `owner` of this column, or if both lack such an entry.
    fn equal_entry(&self, owner: Owner, other: &dyn Column) -> bool;
    /// Sets the state entry of `owner` to a copy of the entry of `owner` of `other`, adding it if
    /// this column lacks it. Returns false and changes nothing if `other` is no column of the same
    /// state value or holds no entry of `owner`.
    fn set_entry_from(&mut self, owner: Owner, other: &dyn Column) -> bool;
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// The state entries of the state value `V`, in ascending order of the two numbers of their
/// owners (F-STATE.009, F-STATE.011).
struct Values<V: StateValue> {
    entries: BTreeMap<(Whole, Whole), V::Data>,
    value: PhantomData<V>,
}

impl<V: StateValue> Values<V> {
    fn get(&self, owner: Owner) -> Option<&V::Data> {
        self.entries.get(&owner.numbers())
    }

    fn get_mut(&mut self, owner: Owner) -> Option<&mut V::Data> {
        self.entries.get_mut(&owner.numbers())
    }

    fn set(&mut self, owner: Owner, data: V::Data) {
        self.entries.insert(owner.numbers(), data);
    }
}

impl<V: StateValue> Column for Values<V> {
    fn name(&self) -> &'static str {
        V::NAME
    }

    fn owner_kind(&self) -> OwnerKind {
        V::OWNER
    }

    fn entry_count(&self) -> usize {
        self.entries.len()
    }

    fn owners(&self) -> Vec<Owner> {
        self.entries
            .keys()
            .map(|numbers| Owner::of_numbers(V::OWNER, *numbers))
            .collect()
    }

    fn holds(&self, owner: Owner) -> bool {
        owner.kind() == V::OWNER && self.entries.contains_key(&owner.numbers())
    }

    fn remove_entry(&mut self, owner: Owner) -> bool {
        owner.kind() == V::OWNER && self.entries.remove(&owner.numbers()).is_some()
    }

    fn copy(&self) -> Box<dyn Column> {
        Box::new(Values::<V> {
            entries: self.entries.clone(),
            value: PhantomData,
        })
    }

    fn empty(&self) -> Box<dyn Column> {
        Box::new(Values::<V> {
            entries: BTreeMap::new(),
            value: PhantomData,
        })
    }

    fn equal_entry(&self, owner: Owner, other: &dyn Column) -> bool {
        match other.as_any().downcast_ref::<Values<V>>() {
            Some(other) => self.get(owner) == other.get(owner),
            None => false,
        }
    }

    fn set_entry_from(&mut self, owner: Owner, other: &dyn Column) -> bool {
        let data = other
            .as_any()
            .downcast_ref::<Values<V>>()
            .and_then(|other| other.get(owner))
            .cloned();
        match data {
            Some(data) => {
                self.set(owner, data);
                true
            }
            None => false,
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// The empty values of the state value `V` for a match of `players` players: the starting value
/// of `V` (F-SETUP.035, act (f)) once for the match or once for each player number from 0 to
/// `players` minus 1, where `V` has one; no entry otherwise.
pub(super) fn new_column<V: StateValue>(players: Whole) -> Box<dyn Column> {
    let mut values = Values::<V> {
        entries: BTreeMap::new(),
        value: PhantomData,
    };
    if let Some(start) = V::start() {
        match V::OWNER {
            OwnerKind::Match => values.set(Owner::Match, start),
            OwnerKind::Player => {
                for player in 0..players.get().max(0) {
                    values.set(Owner::Player(Whole::new(player)), start.clone());
                }
            }
            OwnerKind::Cell | OwnerKind::Thing => {}
        }
    }
    Box::new(values)
}

/// The value of the state entry of `V` whose owner is `owner` in `column`; `None` if `column` is
/// no column of `V` or holds no such entry. A copy of the reversible state, such as the state of a
/// snapshot (`F2-state-snapshots.md`, F-SNAP.003), is read in this way.
pub fn value_in<V: StateValue>(column: &dyn Column, owner: Owner) -> Option<&V::Data> {
    column.as_any().downcast_ref::<Values<V>>()?.get(owner)
}

/// An event that a rule reports to another system (F-STATE.018). `Content` is what the event
/// carries.
pub trait Event: 'static {
    /// The name of the event, as the section "Commands and events" of its rule file writes it.
    const NAME: &'static str;
    type Content: Clone + 'static;
}

/// One event of the event list of the tick: its name, the system to which it was reported, and
/// its content.
struct ReportedEvent {
    name: &'static str,
    system: &'static str,
    content: Box<dyn Any>,
}

/// The world state of one match: the reversible state and the ledger, stored apart (F-STATE.001),
/// each a map from the name of a state value to its values, in ascending order of the names; and
/// the event list of the tick, which is no state value (F-STATE.018).
///
/// The world state holds the state values of the registry whose holder is the world
/// ([`super::Holder::World`]); the tick loop holds the others. A rule reaches a state value only
/// through the [`super::Access`] that it receives (F-STATE.015). Outside a rule, the embedding
/// program and the tests read the values with [`World::get`], and match setup sets them with
/// [`World::set_in_setup`] and creates things with [`World::create_in_setup`] (F-TICK.022).
pub struct World {
    reversible: BTreeMap<&'static str, Box<dyn Column>>,
    ledger: BTreeMap<&'static str, Box<dyn Column>>,
    registry: Vec<RegistryEntry>,
    events: Vec<ReportedEvent>,
}

impl World {
    /// The world state of a match of `players` players with the state registry `registry`: each
    /// state value that the world holds is placed in the part that its entry names, with its
    /// starting values (F-SETUP.035, act (f)); `setup.player_count` is set to `players`
    /// (F-SETUP.006), if the registry holds it. The program gives [`super::registry`].
    /// Rule: F-STATE.001, F-STATE.002
    pub fn for_match(registry: &[RegistryEntry], players: Whole) -> World {
        let mut world = World {
            reversible: BTreeMap::new(),
            ledger: BTreeMap::new(),
            registry: registry.to_vec(),
            events: Vec::new(),
        };
        for entry in registry {
            if let Some(column) = entry.new_column(players) {
                match entry.part() {
                    Part::Reversible => world.reversible.insert(entry.name(), column),
                    Part::Ledger => world.ledger.insert(entry.name(), column),
                };
            }
        }
        world.set_in_setup::<PlayerCount>(Owner::Match, players);
        world
    }

    /// The state registry of the world.
    pub fn registry(&self) -> &[RegistryEntry] {
        &self.registry
    }

    /// The part of the world state that holds the state value `V`, as the registry places it.
    fn part_of(&self, name: &str) -> Option<Part> {
        if self.reversible.contains_key(name) {
            Some(Part::Reversible)
        } else if self.ledger.contains_key(name) {
            Some(Part::Ledger)
        } else {
            None
        }
    }

    fn column(&self, name: &str) -> Option<&dyn Column> {
        match self.part_of(name)? {
            Part::Reversible => self.reversible.get(name).map(|column| &**column),
            Part::Ledger => self.ledger.get(name).map(|column| &**column),
        }
    }

    fn column_mut(&mut self, name: &str) -> Option<&mut Box<dyn Column>> {
        match self.part_of(name)? {
            Part::Reversible => self.reversible.get_mut(name),
            Part::Ledger => self.ledger.get_mut(name),
        }
    }

    fn values<V: StateValue>(&self) -> Option<&Values<V>> {
        self.column(V::NAME)?.as_any().downcast_ref::<Values<V>>()
    }

    fn values_mut<V: StateValue>(&mut self) -> Option<&mut Values<V>> {
        self.column_mut(V::NAME)?
            .as_any_mut()
            .downcast_mut::<Values<V>>()
    }

    /// The value of the state entry of `V` whose owner is `owner`; `None` if the world state holds
    /// no such entry.
    pub fn get<V: StateValue>(&self, owner: Owner) -> Option<&V::Data> {
        self.values::<V>()?.get(owner)
    }

    pub(super) fn get_mut<V: StateValue>(&mut self, owner: Owner) -> Option<&mut V::Data> {
        self.values_mut::<V>()?.get_mut(owner)
    }

    /// Sets the state entry of `V` whose owner is `owner` to `data`, adding it if the world state
    /// lacks it. The owner of a thing must exist (F-STATE.013): a value is never set for a thing
    /// that no rule created. Returns true if the entry was set.
    pub(super) fn set<V: StateValue>(&mut self, owner: Owner, data: V::Data) -> bool {
        if owner.kind() != V::OWNER {
            return false;
        }
        if let Owner::Thing(identifier) = owner
            && !self.exists(identifier)
        {
            return false;
        }
        match self.values_mut::<V>() {
            Some(values) => {
                values.set(owner, data);
                true
            }
            None => false,
        }
    }

    /// Sets a state value as match setup does, outside a step (F-TICK.022): match setup gives
    /// the state values their values before the first tick (`F3-parameters-match-setup.md`,
    /// F-SETUP.035). A test sets the start of its case in the same way. Returns true if the entry
    /// was set.
    pub fn set_in_setup<V: StateValue>(&mut self, owner: Owner, data: V::Data) -> bool {
        self.set::<V>(owner, data)
    }

    /// Creates a thing as match setup does (F-STATE.010): see [`World::create`].
    /// Rule: F-STATE.010
    pub fn create_in_setup<V: StateValue>(&mut self, data: V::Data) -> Option<Whole> {
        self.create::<V>(data)
    }

    /// Creates a thing whose one state entry is the entry of `V` with the value `data`: the thing
    /// receives the value of `state.next_identifier` as its identifier, the entry is added to the
    /// reversible state, and `state.next_identifier` rises by 1. If `state.next_identifier`
    /// equals the largest whole number, no thing is created, no entry is added and no value
    /// changes. Returns the identifier of the thing created. A rule adds the other values of the
    /// thing in the same evaluation.
    /// Rule: F-STATE.010
    pub(super) fn create<V: StateValue>(&mut self, data: V::Data) -> Option<Whole> {
        if V::OWNER != OwnerKind::Thing || V::PART != Part::Reversible {
            return None;
        }
        let identifier = *self.get::<NextIdentifier>(Owner::Match)?;
        if identifier == Whole::LARGEST {
            return None;
        }
        let values = self.values_mut::<V>()?;
        values.set(Owner::Thing(identifier), data);
        self.set::<NextIdentifier>(Owner::Match, identifier + Whole::ONE);
        Some(identifier)
    }

    /// Removes the thing with the identifier `identifier`: every state entry whose owner is the
    /// thing leaves the reversible state. `state.next_identifier` does not change, a value of
    /// another owner that holds the identifier keeps it, and no value of the ledger changes,
    /// because no value of the ledger has a thing as its owner (F-STATE.017). Returns true if the
    /// thing existed.
    /// Rule: F-STATE.012
    pub(super) fn remove_thing(&mut self, identifier: Whole) -> bool {
        let owner = Owner::Thing(identifier);
        let mut removed = false;
        for column in self.reversible.values_mut() {
            if column.owner_kind() == OwnerKind::Thing {
                removed |= column.remove_entry(owner);
            }
        }
        removed
    }

    /// True if the thing with the identifier `identifier` exists: the reversible state holds a
    /// state entry whose owner is that thing. An identifier read from a state value, from a value
    /// of the ledger or from a command finds the thing that has it at this moment.
    /// Rule: F-STATE.013
    pub fn exists(&self, identifier: Whole) -> bool {
        let owner = Owner::Thing(identifier);
        self.reversible
            .values()
            .any(|column| column.owner_kind() == OwnerKind::Thing && column.holds(owner))
    }

    /// True if the thing with the identifier `identifier` exists and holds a state entry of `V`,
    /// the value that makes it a thing of its kind.
    /// Rule: F-STATE.013
    pub(super) fn holds_thing<V: StateValue>(&self, identifier: Whole) -> bool {
        self.column(V::NAME)
            .is_some_and(|column| column.holds(Owner::Thing(identifier)))
    }

    /// The identifiers of the things that hold a state entry of `V`, in ascending order
    /// (F-STATE.011).
    /// Rule: F-STATE.011
    pub fn things<V: StateValue>(&self) -> Vec<Whole> {
        match self.column(V::NAME) {
            Some(column) if column.owner_kind() == OwnerKind::Thing => column
                .owners()
                .into_iter()
                .filter_map(|owner| match owner {
                    Owner::Thing(identifier) => Some(identifier),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The count of state entries of the reversible state that the world state holds.
    pub fn reversible_entry_count(&self) -> usize {
        self.reversible
            .values()
            .map(|column| column.entry_count())
            .sum()
    }

    /// The count of state entries of the ledger that the world state holds.
    pub fn ledger_entry_count(&self) -> usize {
        self.ledger
            .values()
            .map(|column| column.entry_count())
            .sum()
    }

    /// The values of the reversible state, in ascending order of their names.
    pub fn reversible(&self) -> impl Iterator<Item = &dyn Column> {
        self.reversible.values().map(|column| &**column)
    }

    /// The values of the ledger, in ascending order of their names.
    pub fn ledger(&self) -> impl Iterator<Item = &dyn Column> {
        self.ledger.values().map(|column| &**column)
    }

    /// Sets the reversible state that the world state holds to `columns`, a copy of the
    /// reversible state by the names of its values: each value of the reversible state receives a
    /// copy of the column of its name, so that every state entry of that column receives its value,
    /// and a value whose name `columns` lacks loses every state entry. No value of the ledger
    /// changes. The restoring of a snapshot is one of the changes outside a step (F-TICK.022).
    /// Rule: F-SNAP.011, F-STATE.001
    pub(crate) fn restore_reversible(&mut self, columns: &BTreeMap<&'static str, Box<dyn Column>>) {
        for column in self.reversible.values_mut() {
            let restored = match columns.get(column.name()) {
                Some(saved) => saved.copy(),
                None => column.empty(),
            };
            *column = restored;
        }
    }

    /// The value of the state entry of `V` whose owner is `owner`, to change it outside a step:
    /// the rules of a rewind change in this way the values of the ledger that F-SNAP.017 lists
    /// (F-STATE.006, F-TICK.022).
    /// Rule: F-SNAP.009, F-SNAP.014, F-SNAP.018
    pub(crate) fn change_outside_step<V: StateValue>(
        &mut self,
        owner: Owner,
    ) -> Option<&mut V::Data> {
        self.get_mut::<V>(owner)
    }

    /// Copies of the columns of the ledger that `declared` names and that the world state holds.
    /// In a replayed tick the program makes them before it evaluates a rule whose declaration
    /// names these values for changing, and puts them back with
    /// [`World::put_back_ledger_columns`] when it accepts the changes of the rule.
    /// Rule: F-SNAP.015
    pub(super) fn copy_ledger_columns(&self, declared: &[Declared]) -> Vec<Box<dyn Column>> {
        declared
            .iter()
            .filter(|value| value.part == Part::Ledger)
            .filter_map(|value| self.ledger.get(value.name))
            .map(|column| column.copy())
            .collect()
    }

    /// Puts back the columns of the ledger that [`World::copy_ledger_columns`] copied: every
    /// change that the rule made to these values is left out.
    /// Rule: F-SNAP.015
    pub(super) fn put_back_ledger_columns(&mut self, columns: Vec<Box<dyn Column>>) {
        for column in columns {
            self.ledger.insert(column.name(), column);
        }
    }

    /// Adds an event to the end of the event list of the tick.
    /// Rule: F-STATE.018
    pub(super) fn report<E: Event>(&mut self, system: &'static str, content: E::Content) {
        self.events.push(ReportedEvent {
            name: E::NAME,
            system,
            content: Box::new(content),
        });
    }

    /// Every event of the name of `E` that the event list of the tick holds and that was reported
    /// to the system `system`, in the order of the list. The receiving removes no event.
    /// Rule: F-STATE.018
    pub(super) fn received<E: Event>(&self, system: &str) -> Vec<E::Content> {
        self.events
            .iter()
            .filter(|event| event.name == E::NAME && event.system == system)
            .filter_map(|event| event.content.downcast_ref::<E::Content>().cloned())
            .collect()
    }

    /// The count of events that the event list of the tick holds.
    pub fn event_count(&self) -> usize {
        self.events.len()
    }

    /// Computes one tick of the tick loop `tick_loop` with the rules of `schedule` on this world
    /// state. The event list of the tick is empty when `step_commands` starts, and every event is
    /// removed when `step_snapshot` has ended, so that no event is kept from one tick to the
    /// next, in a replayed tick as in every other tick. A value that is no state value lives only
    /// within the evaluation of a rule or within this list.
    /// Rule: F-STATE.003, F-STATE.018
    pub fn compute_tick<C>(&mut self, tick_loop: &mut TickLoop<C>, schedule: &Schedule<World, C>) {
        self.events.clear();
        tick_loop.compute_tick(schedule, self);
        self.events.clear();
    }
}
