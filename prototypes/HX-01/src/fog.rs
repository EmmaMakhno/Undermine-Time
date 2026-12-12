//! Fog memory of task HX-19 (`docs/measurements/hex-speed-gaps.md`, scenario 2). A player's
//! memory holds, for every cell it has seen, the cell's column as it was when the player last
//! saw it (GDD §10.6, state "fog"). The direct method keeps a full copy of the terrain per
//! player. The fast method keeps per player only the cells that changed after the player last
//! saw them, in an ordered map (§19.4), and one bit per cell that marks whether such an entry
//! exists; the memory of a cell without an entry is its current column. Whether a player has
//! ever seen a cell (black or not) is the same in both and is kept by the caller.
use crate::terrain::World;
use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

/// A column: solid prisms, water prisms, wall or building.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Column {
    pub solid: u16,
    pub water: u16,
    pub blocked: u8,
}

impl Column {
    #[inline]
    pub fn of(w: &World, c: usize) -> Column {
        Column { solid: w.solid[c], water: w.water[c], blocked: w.blocked[c] }
    }
    pub fn bytes(&self) -> [u8; 5] {
        let s = self.solid.to_le_bytes();
        let t = self.water.to_le_bytes();
        [s[0], s[1], t[0], t[1], self.blocked]
    }
}

#[derive(Clone)]
pub struct FogDirect {
    cells: usize,
    solid: Vec<u16>,
    water: Vec<u16>,
    blocked: Vec<u8>,
}

impl FogDirect {
    pub fn new(players: usize, cells: usize) -> FogDirect {
        let n = players * cells;
        FogDirect { cells, solid: vec![0; n], water: vec![0; n], blocked: vec![0; n] }
    }
    /// The player sees cell `c`: its copy takes the column `col`.
    #[inline]
    pub fn write(&mut self, p: usize, c: usize, col: Column) {
        let i = p * self.cells + c;
        self.solid[i] = col.solid;
        self.water[i] = col.water;
        self.blocked[i] = col.blocked;
    }
    pub fn view(&self, p: usize, c: usize) -> Column {
        let i = p * self.cells + c;
        Column { solid: self.solid[i], water: self.water[i], blocked: self.blocked[i] }
    }
}

#[derive(Clone)]
pub struct FogFast {
    cells: usize,
    has: Vec<u64>,
    maps: Vec<BTreeMap<u32, Column>>,
}

impl FogFast {
    pub fn new(players: usize, cells: usize) -> FogFast {
        FogFast { cells, has: vec![0; (players * cells + 63) / 64], maps: vec![BTreeMap::new(); players] }
    }
    /// A prism of cell `c` changed while the player, who has seen `c`, does not see it: keep
    /// the column `old` from before the change, unless an older entry is kept.
    #[inline]
    pub fn changed_unseen(&mut self, p: usize, c: usize, old: Column) {
        let i = p * self.cells + c;
        let (k, b) = (i / 64, 1u64 << (i % 64));
        if self.has[k] & b == 0 {
            self.has[k] |= b;
            self.maps[p].insert(c as u32, old);
        }
    }
    /// Cell `c` comes into the player's sight: its entry, if any, is dropped.
    #[inline]
    pub fn seen(&mut self, p: usize, c: usize) {
        let i = p * self.cells + c;
        let (k, b) = (i / 64, 1u64 << (i % 64));
        if self.has[k] & b != 0 {
            self.has[k] &= !b;
            self.maps[p].remove(&(c as u32));
        }
    }
    pub fn view(&self, w: &World, p: usize, c: usize) -> Column {
        match self.maps[p].get(&(c as u32)) {
            Some(&col) => col,
            None => Column::of(w, c),
        }
    }
    pub fn entries(&self) -> usize {
        self.maps.iter().map(|m| m.len()).sum()
    }
}
