//! The two collections of the world state: the list and the ordered map (F-STATE.007), and the
//! walks through them (F-STATE.016). The simulation holds no other collection (F-STATE.008).

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::fmt::Debug;

use crate::num::Whole;

/// A key of an ordered map: a whole number, or a row of whole numbers of one fixed length. Whole
/// numbers are compared as signed numbers, and two rows by their first numbers and, where these
/// are equal, by the next numbers in turn (F-STATE.007).
pub trait Key: Clone + Ord + Debug + 'static {}

impl Key for Whole {}

impl<const LENGTH: usize> Key for [Whole; LENGTH] {}

/// One entry of a list with the mark that tells it apart from every other entry of the same list.
/// The mark is no part of the value of the list: two lists are compared by their entries alone.
#[derive(Clone, Debug)]
struct ListEntry<T> {
    mark: u64,
    value: T,
}

/// A list: its entries stay in the order in which they were added, and a rule that walks it goes
/// from its first entry to its last (F-STATE.007). An entry is only added at the end.
#[derive(Clone, Debug)]
pub struct List<T> {
    entries: Vec<ListEntry<T>>,
    next_mark: u64,
}

impl<T> Default for List<T> {
    fn default() -> Self {
        List::new()
    }
}

impl<T> List<T> {
    /// The empty list.
    pub const fn new() -> List<T> {
        List {
            entries: Vec::new(),
            next_mark: 0,
        }
    }

    /// The count of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True if the list holds no entry.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Adds `value` to the end of the list.
    /// Rule: F-STATE.007
    pub fn push(&mut self, value: T) {
        let mark = self.next_mark;
        self.next_mark += 1;
        self.entries.push(ListEntry { mark, value });
    }

    /// The entry at the position `position`, counted from 0.
    pub fn get(&self, position: usize) -> Option<&T> {
        self.entries.get(position).map(|entry| &entry.value)
    }

    /// Removes the entry at the position `position`, counted from 0; the entries after it keep
    /// their order.
    pub fn remove(&mut self, position: usize) -> Option<T> {
        (position < self.entries.len()).then(|| self.entries.remove(position).value)
    }

    /// Removes every entry.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// The entries from the first to the last.
    /// Rule: F-STATE.007
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.entries.iter().map(|entry| &entry.value)
    }

    /// A walk through the entries that the list holds at this moment (F-STATE.016).
    /// Rule: F-STATE.007, F-STATE.016
    pub fn walk(&self) -> ListWalk {
        ListWalk {
            marks: self.entries.iter().map(|entry| entry.mark).collect(),
            next: 0,
        }
    }

    /// The entry of the mark `mark`, if the list still holds it. The marks rise from the first
    /// entry to the last, because an entry is only added at the end.
    fn entry_of_mark(&self, mark: u64) -> Option<&T> {
        self.entries
            .binary_search_by(|entry| entry.mark.cmp(&mark))
            .ok()
            .map(|index| &self.entries[index].value)
    }
}

impl<T: PartialEq> List<T> {
    /// The position, counted from 0, of the first entry equal to `value`.
    pub fn position_of(&self, value: &T) -> Option<usize> {
        self.entries.iter().position(|entry| entry.value == *value)
    }

    /// Removes the first entry equal to `value`; true if the list held one.
    pub fn remove_first(&mut self, value: &T) -> bool {
        match self.position_of(value) {
            Some(position) => {
                self.entries.remove(position);
                true
            }
            None => false,
        }
    }
}

/// Two lists are equal if they hold the same count of entries and the entries at each position
/// are equal; the marks do not enter the comparison (F-SNAP.024).
impl<T: PartialEq> PartialEq for List<T> {
    fn eq(&self, other: &List<T>) -> bool {
        self.entries.len() == other.entries.len()
            && self
                .entries
                .iter()
                .zip(other.entries.iter())
                .all(|(first, second)| first.value == second.value)
    }
}

impl<T: Eq> Eq for List<T> {}

/// A walk through a list: it goes through the entries that the list held when the walk started,
/// from the first to the last. An entry that is removed before the walk reaches it is left out,
/// and an entry that is added during the walk is not reached (F-STATE.016).
#[derive(Clone, Debug)]
pub struct ListWalk {
    marks: Vec<u64>,
    next: usize,
}

impl ListWalk {
    /// The next entry of the walk in `list`, the list as it is at this moment; `None` when the
    /// walk has ended.
    /// Rule: F-STATE.007, F-STATE.016
    pub fn next<T: Clone>(&mut self, list: &List<T>) -> Option<T> {
        while self.next < self.marks.len() {
            let mark = self.marks[self.next];
            self.next += 1;
            if let Some(value) = list.entry_of_mark(mark) {
                return Some(value.clone());
            }
        }
        None
    }
}

/// An ordered map: one entry for each key, walked in ascending order of the keys (F-STATE.007).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OrderedMap<K: Key, V> {
    entries: BTreeMap<K, V>,
}

impl<K: Key, V> Default for OrderedMap<K, V> {
    fn default() -> Self {
        OrderedMap::new()
    }
}

impl<K: Key, V> OrderedMap<K, V> {
    /// The empty ordered map.
    pub const fn new() -> OrderedMap<K, V> {
        OrderedMap {
            entries: BTreeMap::new(),
        }
    }

    /// The count of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True if the map holds no entry.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Sets the entry of `key` to `value`, adding the key if the map lacks it; returns the earlier
    /// entry.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.entries.insert(key, value)
    }

    /// Removes the key with its entry.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.entries.remove(key)
    }

    /// The entry of `key`.
    pub fn get(&self, key: &K) -> Option<&V> {
        self.entries.get(key)
    }

    /// The entry of `key`, to change it.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.entries.get_mut(key)
    }

    /// True if the map holds `key`.
    pub fn contains_key(&self, key: &K) -> bool {
        self.entries.contains_key(key)
    }

    /// The keys with their entries, in ascending order of the keys.
    /// Rule: F-STATE.007
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.entries.iter()
    }

    /// A walk through the keys that the map holds at this moment (F-STATE.016).
    /// Rule: F-STATE.007, F-STATE.016
    pub fn walk(&self) -> MapWalk<K> {
        MapWalk {
            keys: self.entries.keys().cloned().collect(),
            next: 0,
        }
    }
}

/// A walk through an ordered map: it goes through the keys that the map held when the walk
/// started, in ascending order. A key that is removed before the walk reaches it is left out,
/// and a key that is added during the walk is not reached (F-STATE.016).
#[derive(Clone, Debug)]
pub struct MapWalk<K: Key> {
    keys: Vec<K>,
    next: usize,
}

impl<K: Key> MapWalk<K> {
    /// The next key of the walk with its entry in `map`, the map as it is at this moment; `None`
    /// when the walk has ended.
    /// Rule: F-STATE.007, F-STATE.016
    pub fn next<V: Clone>(&mut self, map: &OrderedMap<K, V>) -> Option<(K, V)> {
        while self.next < self.keys.len() {
            let key = self.keys[self.next].clone();
            self.next += 1;
            if let Some(value) = map.get(&key) {
                return Some((key, value.clone()));
            }
        }
        None
    }
}
