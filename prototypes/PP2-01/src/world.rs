//! Terrain and water state of the prototype (GDD §3.2).
//! A column is one cell of the map. Each column holds 16-bit masks; bit k is
//! the cube at level index k (index 0 = level param:terrain.level.min).

/// Neighbour directions along the grid: north, east, south, west.
pub const DIRS4: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
/// The 8 neighbours of §6.3 in their fixed order: the 4 along the grid,
/// then the 4 diagonal ones.
pub const DIRS8: [(i32, i32); 8] = [
    (0, -1),
    (1, 0),
    (0, 1),
    (-1, 0),
    (1, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
];

#[derive(Clone)]
pub struct World {
    /// Cells on each side of the map.
    pub n: usize,
    /// Levels of a column (GDD §3.1).
    pub l: usize,
    /// Bits of all levels.
    pub mask: u16,
    /// Material (soil, stone, ore, crystal): 1 = the cube is not open space.
    pub solid: Vec<u16>,
    /// Soil cubes; a subset of `solid`. Other solid cubes are stone.
    pub soil: Vec<u16>,
    /// Cubes of a sluice cell (§7.8). Water rules treat them as closed;
    /// water passes them only by the sluice flow.
    pub gate: Vec<u16>,
    /// Water: 1 = the cube is full (§7.1, whole cubes).
    pub water: Vec<u16>,
}

impl World {
    pub fn new(n: usize, l: usize) -> World {
        let cells = n * n;
        World {
            n,
            l,
            mask: ((1u32 << l) - 1) as u16,
            solid: vec![0; cells],
            soil: vec![0; cells],
            gate: vec![0; cells],
            water: vec![0; cells],
        }
    }

    #[inline]
    pub fn col(&self, x: usize, y: usize) -> usize {
        y * self.n + x
    }

    #[inline]
    pub fn xy(&self, c: usize) -> (usize, usize) {
        (c % self.n, c / self.n)
    }

    /// Open cubes that water may fill.
    #[inline]
    pub fn open(&self, c: usize) -> u16 {
        !(self.solid[c] | self.gate[c]) & self.mask
    }

    /// Open cubes that are dry.
    #[inline]
    pub fn dry_open(&self, c: usize) -> u16 {
        self.open(c) & !self.water[c]
    }

    /// Neighbour along the grid in direction d of DIRS4.
    #[inline]
    pub fn nb4(&self, c: usize, d: usize) -> Option<usize> {
        let n = self.n;
        let x = c % n;
        match d {
            0 => if c >= n { Some(c - n) } else { None },
            1 => if x + 1 < n { Some(c + 1) } else { None },
            2 => if c + n < n * n { Some(c + n) } else { None },
            _ => if x > 0 { Some(c - 1) } else { None },
        }
    }

    /// Neighbour by offset; None outside the map.
    #[inline]
    pub fn nb(&self, c: usize, dx: i32, dy: i32) -> Option<usize> {
        let (x, y) = self.xy(c);
        let nx = x as i64 + dx as i64;
        let ny = y as i64 + dy as i64;
        if nx < 0 || ny < 0 || nx >= self.n as i64 || ny >= self.n as i64 {
            None
        } else {
            Some(ny as usize * self.n + nx as usize)
        }
    }

    /// Height of the column: index of its highest solid cube plus 1, 0 if none.
    #[inline]
    pub fn height(&self, c: usize) -> usize {
        16 - self.solid[c].leading_zeros() as usize
    }

    /// Sets a column: solid at indices 0..=top, soil from `soil_from`, the
    /// rest open and dry.
    pub fn set_ground(&mut self, c: usize, top: usize, soil_from: usize) {
        let s = ((1u32 << (top + 1)) - 1) as u16;
        let soil = if soil_from <= top { s & !(((1u32 << soil_from) - 1) as u16) } else { 0 };
        self.solid[c] = s;
        self.soil[c] = soil;
        self.water[c] = 0;
        self.gate[c] = 0;
    }

    /// Makes the cubes of indices from..=to open space.
    pub fn carve(&mut self, c: usize, from: usize, to: usize) {
        for k in from..=to {
            let b = 1u16 << k;
            self.solid[c] &= !b;
            self.soil[c] &= !b;
        }
    }

    /// Fills the open cubes of indices from..=to with water.
    pub fn fill(&mut self, c: usize, from: usize, to: usize) {
        for k in from..=to {
            let b = 1u16 << k;
            if self.open(c) & b != 0 {
                self.water[c] |= b;
            }
        }
    }

    /// Count of full water cubes.
    pub fn water_total(&self) -> u64 {
        self.water.iter().map(|w| w.count_ones() as u64).sum()
    }

    /// Count of soil cubes.
    pub fn soil_total(&self) -> u64 {
        self.soil.iter().map(|w| w.count_ones() as u64).sum()
    }

    /// FNV-1a hash of the whole state, for determinism tests.
    pub fn hash(&self) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for v in [&self.solid, &self.soil, &self.gate, &self.water] {
            for &x in v.iter() {
                for b in x.to_le_bytes() {
                    h ^= b as u64;
                    h = h.wrapping_mul(0x100000001b3);
                }
            }
        }
        h
    }

    /// Water surface of a column for the sluice rule: index of the highest
    /// full cube plus 1; for a dry column, the index of its lowest open cube.
    pub fn surface(&self, c: usize) -> i64 {
        if self.water[c] != 0 {
            (16 - self.water[c].leading_zeros()) as i64
        } else {
            (self.solid[c] | self.gate[c]).trailing_ones() as i64
        }
    }
}

/// A set of columns to examine in the next update. The list is sorted before
/// use, so the order of processing is fixed (GDD §19.4).
pub struct ActiveSet {
    list: Vec<u32>,
    mark: Vec<u32>,
    epoch: u32,
}

impl ActiveSet {
    pub fn new(cells: usize) -> ActiveSet {
        ActiveSet { list: Vec::new(), mark: vec![0; cells], epoch: 1 }
    }

    #[inline]
    pub fn add(&mut self, c: usize) {
        if self.mark[c] != self.epoch {
            self.mark[c] = self.epoch;
            self.list.push(c as u32);
        }
    }

    /// Adds a column and its 4 neighbours along the grid.
    #[inline]
    pub fn add_nb(&mut self, w: &World, c: usize) {
        self.add(c);
        for d in 0..4 {
            if let Some(n) = w.nb4(c, d) {
                self.add(n);
            }
        }
    }

    /// Takes the set in ascending column order and starts an empty set.
    pub fn take(&mut self) -> Vec<u32> {
        let mut v = std::mem::take(&mut self.list);
        v.sort_unstable();
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.mark.iter_mut().for_each(|m| *m = 0);
            self.epoch = 1;
        }
        v
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
}
