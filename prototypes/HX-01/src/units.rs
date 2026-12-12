//! Units of task HX-19 on the hex grid: 2,400 units of 8 players in groups, walking at 2 cells
//! per second (GDD §9.2, §10.2, §10.5). Used by the target, sight and fog scenarios
//! (`docs/measurements/hex-speed-gaps.md`, "Counting").
use crate::grid::Grid;
use crate::rng::Rng;
use crate::terrain::World;
use alloc::vec;
use alloc::vec::Vec;

/// Side neighbours of a hex cell in odd-r offset coordinates, in the order of the six
/// directions east, north-east, north-west, west, south-west, south-east, for even rows and
/// for odd rows (Red Blob Games, "Hexagonal Grids", "Neighbors", odd-r).
const DIR_EVEN: [(i32, i32); 6] = [(1, 0), (0, -1), (-1, -1), (-1, 0), (-1, 1), (0, 1)];
const DIR_ODD: [(i32, i32); 6] = [(1, 0), (1, -1), (0, -1), (-1, 0), (0, 1), (1, 1)];

/// The neighbour of cell `c` in direction `d` (0 to 5), or None off the map.
#[inline]
pub fn neighbour(g: &Grid, c: usize, d: usize) -> Option<usize> {
    let (col, row) = g.col_row(c);
    let (dc, dr) = if row & 1 == 0 { DIR_EVEN[d] } else { DIR_ODD[d] };
    let (nc, nr) = (col + dc, row + dr);
    if nc < 0 || nr < 0 || nc >= g.width as i32 || nr >= g.height as i32 {
        None
    } else {
        Some(nr as usize * g.width + nc as usize)
    }
}

#[derive(Clone, Copy)]
pub struct Unit {
    pub cell: u32,
    pub col: i16,
    pub row: i16,
    pub player: u8,
    /// Attack range in tenths of a cell width: 46 + 4 n for a unit of n soldiers (§10.2).
    pub range10: u16,
    /// Base sight radius R0 in cells (§10.6), as in the second measurement of HX-01.
    pub r0: u8,
    pub group: u16,
}

pub struct Population {
    pub units: Vec<Unit>,
    pub group_dir: Vec<u8>,
    rng: Rng,
}

pub const PLAYERS: usize = 8;
pub const GROUP_SIZE: usize = 20;
pub const GROUPS_PER_AREA: usize = 4;
pub const AREAS: usize = 30;
/// Ticks between two steps of one unit: 2 cells per second at 20 ticks per second (§19.4).
pub const TICKS_PER_STEP: u32 = 10;
/// Ticks between two choices of a group's direction.
pub const TICKS_PER_TURN: u32 = 50;

impl Population {
    /// `AREAS` battle areas of `GROUPS_PER_AREA` groups of `GROUP_SIZE` units. The groups of an
    /// area belong to different players. Units of a group fill the open cells nearest the
    /// group's centre, one unit per cell.
    pub fn new(w: &World, seed: u64) -> Population {
        let g = &w.grid;
        let mut rng = Rng::new(seed);
        let radii = [5u8, 6, 7, 8, 10];
        let mut taken = vec![false; g.cells()];
        let mut units = Vec::new();
        let offsets = [(-8i32, -7i32), (8, -7), (-8, 7), (8, 7)];
        let margin = 40u64;
        for a in 0..AREAS {
            let ac = (margin + rng.below(g.width as u64 - 2 * margin)) as i32;
            let ar = (margin + rng.below(g.height as u64 - 2 * margin)) as i32;
            for (k, &(dc, dr)) in offsets.iter().enumerate().take(GROUPS_PER_AREA) {
                let group = (a * GROUPS_PER_AREA + k) as u16;
                let player = (group as usize % PLAYERS) as u8;
                let centre = (ar + dr) as usize * g.width + (ac + dc) as usize;
                // Cells around the centre by hex distance, then index.
                let mut near: Vec<(i32, usize)> = Vec::new();
                for row in (ar + dr - 8).max(0)..=(ar + dr + 8).min(g.height as i32 - 1) {
                    for col in (ac + dc - 8).max(0)..=(ac + dc + 8).min(g.width as i32 - 1) {
                        let c = row as usize * g.width + col as usize;
                        near.push((g.hex_steps(centre, c), c));
                    }
                }
                near.sort_unstable();
                let mut placed = 0;
                for &(_, c) in &near {
                    if placed == GROUP_SIZE {
                        break;
                    }
                    if taken[c] || w.blocked[c] != 0 {
                        continue;
                    }
                    taken[c] = true;
                    let (col, row) = g.col_row(c);
                    let n = 1 + rng.below(6) as u16;
                    units.push(Unit {
                        cell: c as u32,
                        col: col as i16,
                        row: row as i16,
                        player,
                        range10: 46 + 4 * n,
                        r0: radii[rng.below(5) as usize],
                        group,
                    });
                    placed += 1;
                }
                assert_eq!(placed, GROUP_SIZE, "group placed");
            }
        }
        let groups = AREAS * GROUPS_PER_AREA;
        Population { units, group_dir: vec![0; groups], rng }
    }

    /// Task HX-21 (`docs/measurements/hex-tick-fit.md`, "Placement and movement"): `entities`
    /// entities in the battle areas of `new`, of the mix of soldier units, workers and spies
    /// that the report states for that count (GDD §4.4, §9.2, §10.1). Player p has T =
    /// entities / 8 entities, W workers and spies, U soldier units holding S soldiers; its group
    /// k of 15 holds floor((k+1) T / 15) - floor(k T / 15) entities. Range: 4.6 + 0.4 n for a
    /// unit of n soldiers (§10.2), 5 for a worker or spy (§9.1). Base sight radius: 5.6 + 0.4 n
    /// rounded up for a soldier unit, 5 for a worker, 10 for a spy (§10.6).
    pub fn mix(w: &World, seed: u64, entities: usize) -> Population {
        let g = &w.grid;
        let (t, wk, s) = match entities {
            2400 => (300usize, 100usize, 200usize),
            1600 => (200, 100, 200),
            1000 => (125, 50, 250),
            600 => (75, 30, 270),
            _ => panic!("entity count of the report"),
        };
        let u_count = t - wk;
        let groups_per_player = AREAS * GROUPS_PER_AREA / PLAYERS;
        let mut rng = Rng::new(seed);
        let mut taken = vec![false; g.cells()];
        let mut units = Vec::new();
        let offsets = [(-8i32, -7i32), (8, -7), (-8, 7), (8, 7)];
        let margin = 40u64;
        // Per player: entities placed, workers and spies placed, soldier units placed.
        let mut placed_of = [0usize; PLAYERS];
        let mut workers_of = [0usize; PLAYERS];
        let mut units_of = [0usize; PLAYERS];
        let mut groups_of = [0usize; PLAYERS];
        for a in 0..AREAS {
            let ac = (margin + rng.below(g.width as u64 - 2 * margin)) as i32;
            let ar = (margin + rng.below(g.height as u64 - 2 * margin)) as i32;
            for (k, &(dc, dr)) in offsets.iter().enumerate().take(GROUPS_PER_AREA) {
                let group = (a * GROUPS_PER_AREA + k) as u16;
                let player = group as usize % PLAYERS;
                let gk = groups_of[player];
                groups_of[player] += 1;
                let size = (gk + 1) * t / groups_per_player - gk * t / groups_per_player;
                let centre = (ar + dr) as usize * g.width + (ac + dc) as usize;
                let mut near: Vec<(i32, usize)> = Vec::new();
                for row in (ar + dr - 8).max(0)..=(ar + dr + 8).min(g.height as i32 - 1) {
                    for col in (ac + dc - 8).max(0)..=(ac + dc + 8).min(g.width as i32 - 1) {
                        let c = row as usize * g.width + col as usize;
                        near.push((g.hex_steps(centre, c), c));
                    }
                }
                near.sort_unstable();
                let mut placed = 0;
                for &(_, c) in &near {
                    if placed == size {
                        break;
                    }
                    if taken[c] || w.blocked[c] != 0 {
                        continue;
                    }
                    taken[c] = true;
                    let (col, row) = g.col_row(c);
                    let j = placed_of[player];
                    placed_of[player] += 1;
                    let (range10, r0) = if (j + 1) * wk / t > j * wk / t {
                        let m = workers_of[player];
                        workers_of[player] += 1;
                        if m % 10 == 0 { (50u16, 10u8) } else { (50, 5) }
                    } else {
                        let u = units_of[player];
                        units_of[player] += 1;
                        let n = ((u + 1) * s / u_count - u * s / u_count) as u16;
                        // 5.6 + 0.4 n cells, rounded up: (56 + 4 n + 9) / 10.
                        (46 + 4 * n, ((56 + 4 * n + 9) / 10) as u8)
                    };
                    units.push(Unit { cell: c as u32, col: col as i16, row: row as i16, player: player as u8, range10, r0, group });
                    placed += 1;
                }
                assert_eq!(placed, size, "group placed");
            }
        }
        for p in 0..PLAYERS {
            assert_eq!((placed_of[p], workers_of[p], units_of[p]), (t, wk, u_count), "mix of player");
        }
        let groups = AREAS * GROUPS_PER_AREA;
        Population { units, group_dir: vec![0; groups], rng }
    }

    /// One tick of walking. Every `TICKS_PER_TURN` ticks each group draws a new direction. Unit
    /// i steps in the ticks t with (t + i) mod `TICKS_PER_STEP` = 0, in its group's direction,
    /// or the next direction that is on the map, not a wall and not a cliff of 2 levels or more
    /// (§10.5). Pushes (unit, old cell) for every unit that moved.
    pub fn walk(&mut self, w: &World, tick: u32, moved: &mut Vec<(u32, u32)>) {
        moved.clear();
        if tick % TICKS_PER_TURN == 0 {
            for d in self.group_dir.iter_mut() {
                *d = self.rng.below(6) as u8;
            }
        }
        let g = &w.grid;
        for (i, u) in self.units.iter_mut().enumerate() {
            if (tick + i as u32) % TICKS_PER_STEP != 0 {
                continue;
            }
            let c = u.cell as usize;
            let here = w.ground(c);
            let d0 = self.group_dir[u.group as usize] as usize;
            for k in 0..6 {
                if let Some(n) = neighbour(g, c, (d0 + k) % 6) {
                    if w.blocked[n] == 0 && (w.ground(n) - here).abs() <= 1 {
                        moved.push((i as u32, u.cell));
                        let (col, row) = g.col_row(n);
                        u.cell = n as u32;
                        u.col = col as i16;
                        u.row = row as i16;
                        break;
                    }
                }
            }
        }
    }
}
