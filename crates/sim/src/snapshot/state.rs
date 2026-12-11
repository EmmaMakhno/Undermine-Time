//! The reversible state as a snapshot holds it: the state entries with their names and owners in
//! the order of their keys (F-SNAP.001, F-SNAP.023), the comparison of two values of one state
//! entry (F-SNAP.024), the two lists of a difference snapshot (F-SNAP.002), and the state of a
//! snapshot formed from them (F-SNAP.003).

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::cmp::Ordering;

use crate::num::Whole;
use crate::state::values::{RandomStateValue, SimTick};
use crate::state::{Column, Owner, StateValue, World, value_in};
use crate::tick::{RandomState, TickLoop, TickValues};

/// The name and the owner of one state entry (F-SNAP.001).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EntryName {
    pub name: &'static str,
    pub owner: Owner,
}

impl EntryName {
    /// The order of two state entries by their keys. The key of a state entry is the position of
    /// its name among the names of the state registry in ascending order, and the two numbers of
    /// its owner (F-SNAP.023). The names of the registry are distinct, so the order of the
    /// positions is the order of the names themselves, compared character by character by
    /// character code, a name that is the start of a longer name standing before it; the order
    /// needs no registry.
    /// Rule: F-SNAP.023
    pub fn key_order(&self, other: &EntryName) -> Ordering {
        self.name
            .as_bytes()
            .cmp(other.name.as_bytes())
            .then_with(|| self.owner.numbers().cmp(&other.owner.numbers()))
    }
}

/// Sorts `entries` in ascending order of their keys.
/// Rule: F-SNAP.023
pub(super) fn sort_by_key(entries: &mut [EntryName]) {
    entries.sort_by(EntryName::key_order);
}

/// The names of the two values of the reversible state that the tick loop holds (F-STATE.004,
/// kind (y)): each has one state entry, whose owner is the match.
const TICK_LOOP_NAMES: &[&str] = &[SimTick::NAME, RandomStateValue::NAME];

/// Every state entry of the reversible state at one moment, with its value: the columns of the
/// values that the world state holds, by their names, and `sim.tick` and `random.state`, which the
/// tick loop holds. A full snapshot holds such a state (F-SNAP.001), and the state of every
/// snapshot is one (F-SNAP.003). It holds no value of the ledger (F-STATE.001).
pub struct State {
    columns: BTreeMap<&'static str, Box<dyn Column>>,
    values: TickValues,
}

impl Clone for State {
    fn clone(&self) -> State {
        State {
            columns: self
                .columns
                .iter()
                .map(|(name, column)| (*name, column.copy()))
                .collect(),
            values: self.values,
        }
    }
}

impl core::fmt::Debug for State {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("State")
            .field("entries", &self.entries())
            .field("values", &self.values)
            .finish()
    }
}

impl State {
    /// A copy of every state entry of the reversible state of a match, as it is at this moment:
    /// the values of the reversible state that `world` holds and the values `sim.tick` and
    /// `random.state` of `tick_loop`. No value of the ledger is copied.
    /// Rule: F-SNAP.001, F-STATE.001
    pub fn of_match<C>(world: &World, tick_loop: &TickLoop<C>) -> State {
        State {
            columns: world
                .reversible()
                .map(|column| (column.name(), column.copy()))
                .collect(),
            values: tick_loop.reversible(),
        }
    }

    /// The columns of the values that the world state holds, by their names.
    pub(super) fn columns(&self) -> &BTreeMap<&'static str, Box<dyn Column>> {
        &self.columns
    }

    /// `sim.tick` and `random.state`.
    pub fn tick_values(&self) -> TickValues {
        self.values
    }

    /// The count of state entries.
    /// Rule: F-SNAP.001
    pub fn entry_count(&self) -> usize {
        self.columns
            .values()
            .map(|column| column.entry_count())
            .sum::<usize>()
            + TICK_LOOP_NAMES.len()
    }

    /// The names and owners of the state entries, in ascending order of their keys.
    /// Rule: F-SNAP.001, F-SNAP.023
    pub fn entries(&self) -> Vec<EntryName> {
        let mut entries: Vec<EntryName> = self
            .columns
            .values()
            .flat_map(|column| {
                let name = column.name();
                column
                    .owners()
                    .into_iter()
                    .map(move |owner| EntryName { name, owner })
            })
            .collect();
        entries.extend(TICK_LOOP_NAMES.iter().map(|&name| EntryName {
            name,
            owner: Owner::Match,
        }));
        sort_by_key(&mut entries);
        entries
    }

    /// The value of the state entry of `V` whose owner is `owner`; `None` if the state holds no
    /// such entry. `sim.tick` and `random.state` are read with [`State::tick_values`].
    pub fn get<V: StateValue>(&self, owner: Owner) -> Option<&V::Data> {
        value_in::<V>(&**self.columns.get(V::NAME)?, owner)
    }

    /// The count of state entries that this state or `other` holds and that the other lacks or
    /// holds with another value (F-SNAP.024).
    /// Rule: F-SNAP.024
    pub fn differences(&self, other: &State) -> usize {
        let mut count = 0;
        for (name, column) in &self.columns {
            match other.columns.get(name) {
                Some(other_column) => {
                    count += column
                        .owners()
                        .into_iter()
                        .filter(|owner| !column.equal_entry(*owner, &**other_column))
                        .count();
                    count += other_column
                        .owners()
                        .into_iter()
                        .filter(|owner| !column.holds(*owner))
                        .count();
                }
                None => count += column.entry_count(),
            }
        }
        for (name, other_column) in &other.columns {
            if !self.columns.contains_key(name) {
                count += other_column.entry_count();
            }
        }
        count += usize::from(self.values.tick != other.values.tick);
        count += usize::from(self.values.random != other.values.random);
        count
    }

    /// The difference of `current` from this state, the compared state (F-SNAP.002): list (a)
    /// holds every state entry of `current` that this state lacks or holds with a value that is
    /// not equal (F-SNAP.024); list (b) names every state entry of this state that `current`
    /// lacks. A state entry with equal values in both states stands in neither list.
    /// Rule: F-SNAP.002, F-SNAP.024
    pub(super) fn difference_to(&self, current: &State) -> Difference {
        let mut held = BTreeMap::new();
        for (name, column) in &current.columns {
            let compared = self.columns.get(name);
            let mut changed = column.empty();
            for owner in column.owners() {
                let equal = compared.is_some_and(|compared| column.equal_entry(owner, &**compared));
                if !equal {
                    changed.set_entry_from(owner, &**column);
                }
            }
            if changed.entry_count() > 0 {
                held.insert(*name, changed);
            }
        }
        let mut removed = Vec::new();
        for (&name, compared) in &self.columns {
            for owner in compared.owners() {
                let kept = current
                    .columns
                    .get(name)
                    .is_some_and(|column| column.holds(owner));
                if !kept {
                    removed.push(EntryName { name, owner });
                }
            }
        }
        sort_by_key(&mut removed);
        Difference {
            held,
            tick: (current.values.tick != self.values.tick).then_some(current.values.tick),
            random: (current.values.random != self.values.random).then_some(current.values.random),
            removed,
        }
    }

    /// Changes this state by the difference `difference`: each state entry of its list (a)
    /// replaces the state entry of the same name and owner, or is added where the state has none;
    /// each state entry that its list (b) names is removed.
    /// Rule: F-SNAP.003
    pub(super) fn apply(&mut self, difference: &Difference) {
        for (name, changed) in &difference.held {
            match self.columns.get_mut(name) {
                Some(column) => {
                    for owner in changed.owners() {
                        column.set_entry_from(owner, &**changed);
                    }
                }
                None => {
                    self.columns.insert(*name, changed.copy());
                }
            }
        }
        if let Some(tick) = difference.tick {
            self.values.tick = tick;
        }
        if let Some(random) = difference.random {
            self.values.random = random;
        }
        for entry in &difference.removed {
            if let Some(column) = self.columns.get_mut(entry.name) {
                column.remove_entry(entry.owner);
            }
        }
    }
}

/// The two lists of a difference snapshot (F-SNAP.002): list (a), the state entries that differ
/// from the compared state or that it lacks, with their values, held as columns of the values of
/// the world state and as `sim.tick` and `random.state` where these differ; and list (b), the names
/// and owners of the state entries that the compared state holds and the reversible state lacks.
pub(super) struct Difference {
    held: BTreeMap<&'static str, Box<dyn Column>>,
    tick: Option<Whole>,
    random: Option<RandomState>,
    removed: Vec<EntryName>,
}

impl Difference {
    /// The names and owners of the state entries of list (a), in ascending order of their keys.
    /// Rule: F-SNAP.002, F-SNAP.023
    pub(super) fn held(&self) -> Vec<EntryName> {
        let mut entries: Vec<EntryName> = self
            .held
            .values()
            .flat_map(|column| {
                let name = column.name();
                column
                    .owners()
                    .into_iter()
                    .map(move |owner| EntryName { name, owner })
            })
            .collect();
        if self.tick.is_some() {
            entries.push(EntryName {
                name: SimTick::NAME,
                owner: Owner::Match,
            });
        }
        if self.random.is_some() {
            entries.push(EntryName {
                name: RandomStateValue::NAME,
                owner: Owner::Match,
            });
        }
        sort_by_key(&mut entries);
        entries
    }

    /// The names and owners of the state entries of list (b), in ascending order of their keys.
    /// Rule: F-SNAP.002, F-SNAP.023
    pub(super) fn removed(&self) -> &[EntryName] {
        &self.removed
    }
}
