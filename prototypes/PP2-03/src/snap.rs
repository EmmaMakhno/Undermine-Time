//! Snapshots of the reversible state (F-SNAP.001 to F-SNAP.012).
//!
//! The store holds the snapshots of `snapshot.stored`: the first is a full
//! snapshot (`base`), every other a difference snapshot (`diffs`). The store
//! also holds `shadow`, the state (F-SNAP.003) of the last snapshot, so that
//! a new difference snapshot is formed by comparing the reversible state with
//! it (F-SNAP.002). A difference snapshot holds the new value of each changed
//! state entry. With `keep_old` it also holds the old value, so that a
//! restore can start from the last snapshot and go backward; F-SNAP.002 does
//! not require the old values, and the report gives the memory with and
//! without them.

use crate::state::{table_count, Scalars, State, Thing};
use crate::water::Spring;
use std::collections::VecDeque;

/// A full snapshot, and the state of any snapshot (F-SNAP.003).
#[derive(Clone)]
pub struct Full {
    pub tick: u64,
    pub tables: Vec<Vec<u16>>,
    pub things: Vec<Thing>,
    pub springs: Vec<Spring>,
    pub water_pending: Vec<u32>,
    pub soil_queue: Vec<u32>,
    pub sc: Scalars,
}

/// The changed entries of one cell table.
#[derive(Clone, Default)]
pub struct TableDiff {
    pub table: u16,
    /// Cells in ascending order (F-SNAP.023: row, then column).
    pub cells: Vec<u32>,
    pub new: Vec<u16>,
    /// Old values; empty unless the store keeps them.
    pub old: Vec<u16>,
}

/// A difference snapshot (F-SNAP.002). The things, springs and scalars of the
/// scripted match are never removed, so list (b) of F-SNAP.002 is always
/// empty and is not stored.
#[derive(Clone)]
pub struct Diff {
    pub tick: u64,
    pub tables: Vec<TableDiff>,
    /// Changed or added things, ascending identifier.
    pub things: Vec<Thing>,
    /// Old values of the changed things (same order); empty without keep_old.
    pub things_old: Vec<Thing>,
    /// Count of things before this snapshot, to undo additions.
    pub things_len_before: usize,
    /// Lists that are one state entry each: stored whole when they changed.
    pub water_pending: Option<Vec<u32>>,
    pub soil_queue: Option<Vec<u32>>,
    pub water_pending_old: Option<Vec<u32>>,
    pub soil_queue_old: Option<Vec<u32>>,
    /// Springs and scalars: few values, stored whole.
    pub springs: Vec<Spring>,
    pub sc: Scalars,
}

fn vec_bytes<T>(v: &Vec<T>) -> u64 {
    (v.capacity() * std::mem::size_of::<T>()) as u64
}

impl Full {
    pub fn of(st: &State) -> Full {
        Full {
            tick: st.sc.tick,
            tables: (0..table_count(st.players())).map(|i| st.table(i).clone()).collect(),
            things: st.things.clone(),
            springs: st.springs.clone(),
            water_pending: st.water.pending(),
            soil_queue: st.soil.queue(),
            sc: st.sc.clone(),
        }
    }

    pub fn bytes(&self) -> u64 {
        self.tables.iter().map(vec_bytes).sum::<u64>()
            + vec_bytes(&self.things)
            + vec_bytes(&self.springs)
            + vec_bytes(&self.water_pending)
            + vec_bytes(&self.soil_queue)
    }

    /// Copies this state into the reversible state (F-SNAP.011).
    pub fn install(&self, st: &mut State) {
        for (dst, src) in st.tables_mut().into_iter().zip(self.tables.iter()) {
            dst.copy_from_slice(src);
        }
        st.things.clone_from(&self.things);
        st.springs.clone_from(&self.springs);
        st.water.set_pending(&self.water_pending);
        st.soil.set_queue(&self.soil_queue);
        st.sc = self.sc.clone();
        st.rebuild_caches();
    }
}

impl Diff {
    /// Bytes of the new values and their keys.
    pub fn bytes_new(&self) -> u64 {
        let mut b = vec_bytes(&self.tables) + vec_bytes(&self.things) + vec_bytes(&self.springs);
        for t in &self.tables {
            b += vec_bytes(&t.cells) + vec_bytes(&t.new);
        }
        b += self.water_pending.as_ref().map_or(0, vec_bytes);
        b += self.soil_queue.as_ref().map_or(0, vec_bytes);
        b
    }

    /// Bytes of the old values.
    pub fn bytes_old(&self) -> u64 {
        let mut b = vec_bytes(&self.things_old);
        for t in &self.tables {
            b += vec_bytes(&t.old);
        }
        b += self.water_pending_old.as_ref().map_or(0, vec_bytes);
        b += self.soil_queue_old.as_ref().map_or(0, vec_bytes);
        b
    }

    /// Count of changed cell entries of each table.
    pub fn entries(&self) -> u64 {
        self.tables.iter().map(|t| t.cells.len() as u64).sum()
    }
}

/// Values copied into tables by a forward diff (F-SNAP.003).
fn forward_tables(tables: &mut [&mut Vec<u16>], d: &Diff) {
    for td in &d.tables {
        let t = &mut *tables[td.table as usize];
        for (&c, &v) in td.cells.iter().zip(td.new.iter()) {
            t[c as usize] = v;
        }
    }
}

fn backward_tables(tables: &mut [&mut Vec<u16>], d: &Diff) {
    for td in &d.tables {
        let t = &mut *tables[td.table as usize];
        for (&c, &v) in td.cells.iter().zip(td.old.iter()) {
            t[c as usize] = v;
        }
    }
}

fn forward_things(things: &mut Vec<Thing>, d: &Diff) {
    for t in &d.things {
        match things.binary_search_by_key(&t.id, |x| x.id) {
            Ok(i) => things[i] = t.clone(),
            Err(i) => things.insert(i, t.clone()),
        }
    }
}

fn backward_things(things: &mut Vec<Thing>, d: &Diff) {
    things.truncate(d.things_len_before);
    for t in &d.things_old {
        if let Ok(i) = things.binary_search_by_key(&t.id, |x| x.id) {
            things[i] = t.clone();
        }
    }
}

impl Full {
    fn table_refs(&mut self) -> Vec<&mut Vec<u16>> {
        self.tables.iter_mut().collect()
    }

    /// F-SNAP.003: the state of the next snapshot.
    pub fn forward(&mut self, d: &Diff) {
        forward_tables(&mut self.table_refs(), d);
        forward_things(&mut self.things, d);
        if let Some(v) = &d.water_pending {
            self.water_pending.clone_from(v);
        }
        if let Some(v) = &d.soil_queue {
            self.soil_queue.clone_from(v);
        }
        self.springs.clone_from(&d.springs);
        self.sc = d.sc.clone();
        self.tick = d.tick;
    }

    /// The state of the snapshot before `d`, given the state of `d` and the
    /// previous springs and scalars.
    pub fn backward(&mut self, d: &Diff, prev_tick: u64, prev_springs: &[Spring], prev_sc: &Scalars) {
        backward_tables(&mut self.table_refs(), d);
        backward_things(&mut self.things, d);
        if let Some(v) = &d.water_pending_old {
            self.water_pending.clone_from(v);
        }
        if let Some(v) = &d.soil_queue_old {
            self.soil_queue.clone_from(v);
        }
        self.springs = prev_springs.to_vec();
        self.sc = prev_sc.clone();
        self.tick = prev_tick;
    }
}

/// The snapshots of the last kept ticks.
pub struct Store {
    pub keep_old: bool,
    pub base: Full,
    pub diffs: VecDeque<Diff>,
    pub shadow: Full,
}

/// Forms the changed entries of one table by comparing blocks of 64 cells
/// first (F-SNAP.002), and brings the shadow table up to date.
fn compare_table(i: usize, live: &[u16], shadow: &mut [u16], keep_old: bool) -> TableDiff {
    let mut d = TableDiff { table: i as u16, ..Default::default() };
    const B: usize = 64;
    for (bi, (lb, sb)) in live.chunks(B).zip(shadow.chunks_mut(B)).enumerate() {
        if lb == &*sb {
            continue;
        }
        for (j, (&lv, sv)) in lb.iter().zip(sb.iter_mut()).enumerate() {
            if lv != *sv {
                d.cells.push((bi * B + j) as u32);
                d.new.push(lv);
                if keep_old {
                    d.old.push(*sv);
                }
                *sv = lv;
            }
        }
    }
    d.cells.shrink_to_fit();
    d.new.shrink_to_fit();
    d.old.shrink_to_fit();
    d
}

impl Store {
    /// F-SNAP.005: the list with the one full snapshot of match setup.
    pub fn new(st: &State, keep_old: bool) -> Store {
        let base = Full::of(st);
        Store { keep_old, shadow: base.clone(), base, diffs: VecDeque::new() }
    }

    /// F-SNAP.006: adds a difference snapshot formed against the last one.
    pub fn save(&mut self, st: &State) {
        let keep = self.keep_old;
        let mut tables = Vec::new();
        for i in 0..self.shadow.tables.len() {
            let td = compare_table(i, st.table(i), &mut self.shadow.tables[i], keep);
            if !td.cells.is_empty() {
                tables.push(td);
            }
        }
        tables.shrink_to_fit();
        let mut things = Vec::new();
        let mut things_old = Vec::new();
        let before = self.shadow.things.len();
        for (i, t) in st.things.iter().enumerate() {
            match self.shadow.things.get(i) {
                Some(s) if s == t => {}
                Some(s) => {
                    if keep {
                        things_old.push(s.clone());
                    }
                    things.push(t.clone());
                }
                None => things.push(t.clone()),
            }
        }
        things.shrink_to_fit();
        things_old.shrink_to_fit();
        self.shadow.things.clone_from(&st.things);
        let wp = st.water.pending();
        let (water_pending, water_pending_old) = if wp != self.shadow.water_pending {
            let old = std::mem::replace(&mut self.shadow.water_pending, wp.clone());
            (Some(wp), if keep { Some(old) } else { None })
        } else {
            (None, None)
        };
        let sq = st.soil.queue();
        let (soil_queue, soil_queue_old) = if sq != self.shadow.soil_queue {
            let old = std::mem::replace(&mut self.shadow.soil_queue, sq.clone());
            (Some(sq), if keep { Some(old) } else { None })
        } else {
            (None, None)
        };
        self.shadow.springs.clone_from(&st.springs);
        self.shadow.sc = st.sc.clone();
        self.shadow.tick = st.sc.tick;
        self.diffs.push_back(Diff {
            tick: st.sc.tick,
            tables,
            things,
            things_old,
            things_len_before: before,
            water_pending,
            soil_queue,
            water_pending_old,
            soil_queue_old,
            springs: st.springs.clone(),
            sc: st.sc.clone(),
        });
    }

    /// F-SNAP.007: removes every snapshot whose next snapshot is not above
    /// now - kept; the first snapshot that stays becomes a full snapshot.
    /// Returns the count of removed snapshots.
    pub fn prune(&mut self, now: u64, kept: u64) -> usize {
        let limit = now.saturating_sub(kept);
        let mut removed = 0;
        while let Some(d) = self.diffs.front() {
            if d.tick > limit || now < kept {
                break;
            }
            let d = self.diffs.pop_front().unwrap();
            self.base.forward(&d);
            removed += 1;
        }
        removed
    }

    /// Count of snapshots in `snapshot.stored`.
    pub fn len(&self) -> usize {
        1 + self.diffs.len()
    }

    pub fn is_empty(&self) -> bool {
        false
    }

    /// Tick number of snapshot j (0 = base).
    pub fn tick_of(&self, j: usize) -> u64 {
        if j == 0 {
            self.base.tick
        } else {
            self.diffs[j - 1].tick
        }
    }

    /// Index of the last snapshot whose tick number is not above t.
    pub fn find(&self, t: u64) -> Option<usize> {
        if self.base.tick > t {
            return None;
        }
        // diffs ascend by tick.
        let k = self.diffs.partition_point(|d| d.tick <= t);
        Some(k)
    }

    /// Restore by F-SNAP.003 forward: the state of snapshot j, built from the
    /// full snapshot and the difference snapshots 1..=j, written into `st`.
    pub fn restore_forward(&self, j: usize, st: &mut State) {
        self.base.install(st);
        {
            let mut refs = st.tables_mut();
            for d in self.diffs.iter().take(j) {
                forward_tables(&mut refs, d);
            }
        }
        let mut things = std::mem::take(&mut st.things);
        let mut wp: Option<&Vec<u32>> = None;
        let mut sq: Option<&Vec<u32>> = None;
        for d in self.diffs.iter().take(j) {
            forward_things(&mut things, d);
            if d.water_pending.is_some() {
                wp = d.water_pending.as_ref();
            }
            if d.soil_queue.is_some() {
                sq = d.soil_queue.as_ref();
            }
        }
        st.things = things;
        if j > 0 {
            let d = &self.diffs[j - 1];
            st.springs.clone_from(&d.springs);
            st.sc = d.sc.clone();
        }
        if let Some(v) = wp {
            st.water.set_pending(v);
        }
        if let Some(v) = sq {
            st.soil.set_queue(v);
        }
        st.rebuild_caches();
    }

    /// Restore backward: the state of the last snapshot, with the old values
    /// of the difference snapshots after j applied from the last to j+1,
    /// written into `st`. Needs `keep_old`.
    pub fn restore_backward(&self, j: usize, st: &mut State) {
        assert!(self.keep_old, "a backward restore needs the old values");
        self.shadow.install(st);
        {
            let mut refs = st.tables_mut();
            for d in self.diffs.iter().skip(j).rev() {
                backward_tables(&mut refs, d);
            }
        }
        let mut things = std::mem::take(&mut st.things);
        let mut wp: Option<&Vec<u32>> = None;
        let mut sq: Option<&Vec<u32>> = None;
        for d in self.diffs.iter().skip(j).rev() {
            backward_things(&mut things, d);
            if d.water_pending_old.is_some() {
                wp = d.water_pending_old.as_ref();
            }
            if d.soil_queue_old.is_some() {
                sq = d.soil_queue_old.as_ref();
            }
        }
        st.things = things;
        let (sp, sc) = if j == 0 { (&self.base.springs, &self.base.sc) } else { (&self.diffs[j - 1].springs, &self.diffs[j - 1].sc) };
        st.springs.clone_from(sp);
        st.sc = sc.clone();
        if let Some(v) = wp {
            st.water.set_pending(v);
        }
        if let Some(v) = sq {
            st.soil.set_queue(v);
        }
        st.rebuild_caches();
    }

    /// F-SNAP.011 and F-SNAP.012 for a carried-out rewind: the reversible
    /// state becomes the state of snapshot j, and the snapshots after j are
    /// removed. The shadow becomes the state of snapshot j.
    pub fn rewind_to(&mut self, j: usize, st: &mut State) {
        if self.keep_old {
            while self.diffs.len() > j {
                let d = self.diffs.pop_back().unwrap();
                let (pt, sp, sc) = if self.diffs.is_empty() {
                    (self.base.tick, self.base.springs.clone(), self.base.sc.clone())
                } else {
                    let p = self.diffs.back().unwrap();
                    (p.tick, p.springs.clone(), p.sc.clone())
                };
                self.shadow.backward(&d, pt, &sp, &sc);
            }
            self.shadow.install(st);
        } else {
            self.restore_forward(j, st);
            self.diffs.truncate(j);
            self.shadow = Full::of(st);
        }
    }

    /// Bytes of all snapshots: (full snapshot, new values of the differences,
    /// old values of the differences, shadow).
    pub fn bytes(&self) -> (u64, u64, u64, u64) {
        let mut new = 0;
        let mut old = 0;
        for d in &self.diffs {
            new += d.bytes_new();
            old += d.bytes_old();
        }
        new += (self.diffs.capacity() * std::mem::size_of::<Diff>()) as u64;
        (self.base.bytes(), new, old, self.shadow.bytes())
    }
}
