//! Copied without change from `prototypes/PP2-03/src/world.rs`.
//! Terrain, water and surface state of one match (GDD §3.2).
//! A column is one cell of the map. Each column holds 16-bit masks; bit k is
//! the cube at level index k (index 0 = level param:terrain.level.min).

/// The 8 neighbours of §6.3 in their fixed order: the 4 along the grid,
/// then the 4 diagonal ones.
pub const DIRS8: [(i32, i32); 8] = [(0, -1), (1, 0), (0, 1), (-1, 0), (1, -1), (1, 1), (-1, 1), (-1, -1)];

/// Names of the cell tables of the world, in ascending order (F-SNAP.023).
pub const WORLD_TABLES: [&str; 10] = [
    "surface.condition",
    "surface.fertility",
    "surface.timber",
    "terrain.crystal",
    "terrain.gate",
    "terrain.ore",
    "terrain.soil",
    "terrain.solid",
    "terrain.structure",
    "terrain.water",
];

#[derive(Clone)]
pub struct World {
    /// Cells on each side of the map.
    pub n: usize,
    /// Levels of a column (§3.1).
    pub l: usize,
    /// Bits of all levels.
    pub mask: u16,
    /// Surface condition (§7.5): 0 ordinary, 1 farmland, 2 mud.
    pub condition: Vec<u16>,
    /// Fertility of the surface cell (§8.2).
    pub fertility: Vec<u16>,
    /// Timber stock of the surface cell (§8.4).
    pub timber: Vec<u16>,
    /// Crystal cubes; a subset of `solid`.
    pub crystal: Vec<u16>,
    /// Cubes of a sluice cell (§7.8). Kept for the layout of the state; the
    /// scripted match has no sluice.
    pub gate: Vec<u16>,
    /// Ore cubes; a subset of `solid`.
    pub ore: Vec<u16>,
    /// Soil cubes; a subset of `solid`. Other solid cubes are stone.
    pub soil: Vec<u16>,
    /// Material: 1 = the cube is not open space.
    pub solid: Vec<u16>,
    /// Open cubes occupied by a building, wall or tunnel structure.
    pub structure: Vec<u16>,
    /// Water: 1 = the cube is full (§7.1, whole cubes).
    pub water: Vec<u16>,
}

impl World {
    pub fn new(n: usize, l: usize) -> World {
        let cells = n * n;
        let z = || vec![0u16; cells];
        World {
            n,
            l,
            mask: ((1u32 << l) - 1) as u16,
            condition: z(),
            fertility: z(),
            timber: z(),
            crystal: z(),
            gate: z(),
            ore: z(),
            soil: z(),
            solid: z(),
            structure: z(),
            water: z(),
        }
    }

    /// Table i in the order of WORLD_TABLES.
    pub fn table(&self, i: usize) -> &Vec<u16> {
        match i {
            0 => &self.condition,
            1 => &self.fertility,
            2 => &self.timber,
            3 => &self.crystal,
            4 => &self.gate,
            5 => &self.ore,
            6 => &self.soil,
            7 => &self.solid,
            8 => &self.structure,
            _ => &self.water,
        }
    }

    pub fn table_mut(&mut self, i: usize) -> &mut Vec<u16> {
        match i {
            0 => &mut self.condition,
            1 => &mut self.fertility,
            2 => &mut self.timber,
            3 => &mut self.crystal,
            4 => &mut self.gate,
            5 => &mut self.ore,
            6 => &mut self.soil,
            7 => &mut self.solid,
            8 => &mut self.structure,
            _ => &mut self.water,
        }
    }

    /// Mutable references of all tables, in the order of WORLD_TABLES.
    pub fn tables_mut(&mut self) -> Vec<&mut Vec<u16>> {
        vec![
            &mut self.condition,
            &mut self.fertility,
            &mut self.timber,
            &mut self.crystal,
            &mut self.gate,
            &mut self.ore,
            &mut self.soil,
            &mut self.solid,
            &mut self.structure,
            &mut self.water,
        ]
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
        !(self.solid[c] | self.gate[c] | self.structure[c]) & self.mask
    }

    /// Open cubes that are dry.
    #[inline]
    pub fn dry_open(&self, c: usize) -> u16 {
        self.open(c) & !self.water[c]
    }

    /// Neighbour along the grid in direction d (north, east, south, west).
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

    /// Count of full water cubes.
    pub fn water_total(&self) -> u64 {
        self.water.iter().map(|w| w.count_ones() as u64).sum()
    }

    /// Count of soil cubes.
    pub fn soil_total(&self) -> u64 {
        self.soil.iter().map(|w| w.count_ones() as u64).sum()
    }
}

/// A set of columns to examine in the next update. The list is sorted before
/// use, so the order of processing is fixed (§19.4).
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

    fn next_epoch(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.mark.iter_mut().for_each(|m| *m = 0);
            self.epoch = 1;
        }
    }

    /// Takes the set in ascending column order and starts an empty set.
    pub fn take(&mut self) -> Vec<u32> {
        let mut v = std::mem::take(&mut self.list);
        v.sort_unstable();
        self.next_epoch();
        v
    }

    /// The set in ascending column order: the state value of the set.
    pub fn sorted(&self) -> Vec<u32> {
        let mut v = self.list.clone();
        v.sort_unstable();
        v
    }

    /// Replaces the set (restoring a snapshot).
    pub fn set(&mut self, cols: &[u32]) {
        self.list.clear();
        self.next_epoch();
        for &c in cols {
            self.add(c as usize);
        }
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
}
