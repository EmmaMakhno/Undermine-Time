//! Terrain of the prototype: for each cell a column of 15 levels as 16-bit masks (GDD §3.1,
//! §3.2). Bit k is the cube at level index k; index 0 is level -7.
use crate::grid::Grid;
use crate::rng::{fnv, Rng};
use alloc::vec;
use alloc::vec::Vec;

pub struct World {
    pub grid: Grid,
    pub levels: usize,
    pub mask: u16,
    /// 1 = the cube is solid (soil, stone, ore, crystal).
    pub solid: Vec<u16>,
    /// 1 = the cube is full of water (whole cubes, §7.1).
    pub water: Vec<u16>,
    /// 1 = a wall or a building stands on the surface of the cell: no unit enters it.
    pub blocked: Vec<u8>,
}

impl World {
    pub fn new(grid: Grid, levels: usize) -> World {
        let n = grid.cells();
        World {
            grid,
            levels,
            mask: ((1u32 << levels) - 1) as u16,
            solid: vec![0; n],
            water: vec![0; n],
            blocked: vec![0; n],
        }
    }
    #[inline]
    pub fn open(&self, c: usize) -> u16 {
        !self.solid[c] & self.mask
    }
    #[inline]
    pub fn dry_open(&self, c: usize) -> u16 {
        self.open(c) & !self.water[c]
    }
    /// Index of the highest solid cube plus 1: the level index on which a unit stands.
    #[inline]
    pub fn ground(&self, c: usize) -> i32 {
        16 - self.solid[c].leading_zeros() as i32
    }
    pub fn set_ground(&mut self, c: usize, top: usize) {
        self.solid[c] = ((1u32 << (top + 1)) - 1) as u16;
        self.water[c] = 0;
    }
    pub fn carve(&mut self, c: usize, from: usize, to: usize) {
        for k in from..=to {
            self.solid[c] &= !(1 << k);
        }
    }
    pub fn fill(&mut self, c: usize, from: usize, to: usize) {
        for k in from..=to {
            if self.open(c) & (1 << k) != 0 {
                self.water[c] |= 1 << k;
            }
        }
    }
    pub fn water_total(&self) -> u64 {
        self.water.iter().map(|w| w.count_ones() as u64).sum()
    }
    /// Bytes of the state of the map that the server holds for each cell.
    pub fn bytes_per_cell(&self) -> usize {
        2 + 2 + 1
    }
    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for c in 0..self.grid.cells() {
            fnv(&mut h, &self.solid[c].to_le_bytes());
            fnv(&mut h, &self.water[c].to_le_bytes());
            fnv(&mut h, &[self.blocked[c]]);
        }
        h
    }
}

/// Hilly ground for the route and sight scenarios: a coarse lattice of random heights every
/// 16 cells, interpolated in whole numbers, between level indices 4 and 12 (levels -3 to +5).
/// Walls: lines of blocked cells with a gap every 24 cells. Tunnels: straight passages cut
/// through every hill, lowered to the height of their start, every 40 rows.
pub fn hills(grid: Grid, levels: usize, seed: u64) -> World {
    let mut w = World::new(grid, levels);
    let step = 16usize;
    let lw = grid.width / step + 2;
    let lh = grid.height / step + 2;
    let mut rng = Rng::new(seed);
    let lattice: Vec<i64> = (0..lw * lh).map(|_| 4 + rng.below(9) as i64).collect();
    for c in 0..grid.cells() {
        let (col, row) = grid.col_row(c);
        let (col, row) = (col as usize, row as usize);
        let (gx, gy) = (col / step, row / step);
        let (fx, fy) = ((col % step) as i64, (row % step) as i64);
        let s = step as i64;
        let h00 = lattice[gy * lw + gx];
        let h10 = lattice[gy * lw + gx + 1];
        let h01 = lattice[(gy + 1) * lw + gx];
        let h11 = lattice[(gy + 1) * lw + gx + 1];
        let top = (h00 * (s - fx) * (s - fy) + h10 * fx * (s - fy) + h01 * (s - fx) * fy + h11 * fx * fy)
            / (s * s);
        w.set_ground(c, top as usize);
    }
    // Walls: every 64 columns a wall along the rows, every 64 rows a wall along the columns.
    for c in 0..grid.cells() {
        let (col, row) = grid.col_row(c);
        if (col % 64 == 32 && row % 24 != 0) || (row % 64 == 32 && col % 24 != 0) {
            w.blocked[c] = 1;
        }
    }
    // Tunnels: every 40 rows, a passage along the row at the height of its first cell.
    for row in (20..grid.height).step_by(40) {
        let first = w.ground(row * grid.width) as usize;
        for col in 0..grid.width {
            let c = row * grid.width + col;
            let g = w.ground(c) as usize;
            if g > first {
                w.carve(c, first, g - 1);
            } else if g < first {
                w.set_ground(c, first - 1);
            }
            w.blocked[c] = 0;
        }
    }
    w
}
