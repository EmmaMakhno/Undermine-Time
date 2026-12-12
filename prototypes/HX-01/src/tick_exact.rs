//! Task HX-27 (`docs/measurements/hex-tick-exact.md`): one tick of the server with every exact
//! method, on hexagonal cells. The parts, in this order: upkeep of the route overlay after the
//! terrain changes (`alt_par.rs`, design D1), route searches of the orders (U-MOVE.018,
//! U-MOVE.019), walking (U-MOVE.022), water (`water3.rs`, `W2-water.md` version 3), sight
//! (`sight_obs.rs`: line tree, ground and eye-to-eye sets, per-player counts, fog memory as
//! changes) and targets (per 8-block and per player lists, method C of task HX-24, with the
//! rule of Q-GEN-083 option 2). The report's sections "Workload" and "The parts of a tick" state
//! every value used here.
//!
//! The library has no clock and no threads. The caller passes a `Host`, which runs jobs on its
//! threads and reads the clock. Each job reads the state and writes only its own output slot or
//! its thread's work arrays, and the results are taken in a fixed order, so the state after
//! every tick is the same for any thread count (§19.4).
use crate::alt_par::{self, Alt, BlockData, Local, RepairWork, Work};
use crate::fog::{Column, FogFast};
use crate::grid::{Grid, Shape};
use crate::lgraph::LGraph;
use crate::rng::{fnv, Rng};
use crate::sight_obs::{ObsTables, ObsWork, B as SB, GROUND};
use crate::sight_tree::LineTrees;
use crate::targets::{d4, NONE};
use crate::targets2::{block_lb, in_range, limit, rect, B8, RANGE10_MAX};
use crate::terrain::{self, World};
use crate::units::{Population, Unit, PLAYERS};
use crate::water::Spring;
use crate::water3::Water3;
use crate::water_keep::WaterKeep;
use crate::alt_par::keep::AreaKeep;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicUsize, Ordering};

/// Terrain changes per tick: 100 per second (task PP2-02).
pub const CHANGES_PER_TICK: usize = 5;
/// Ticks in which each entity receives one order on average: 15 s (task PP2-02).
pub const ORDER_TICKS: usize = 300;
/// Share of orders whose goal lies near the lead entity, and that distance (task PP2-02).
pub const SHORT_PERCENT: u64 = 70;
pub const SHORT_MAX: i32 = 40;
/// Hex distance from a random entity of the terrain changes near entities.
pub const NEAR: i32 = 8;
/// Warm-up ticks; group g receives one order in warm-up tick g x WARMUP / groups.
pub const WARMUP: usize = 100;
/// Ground limits of a terrain change (level indices).
pub const GROUND_MIN: i32 = 3;
pub const GROUND_MAX: i32 = 13;
/// Inflow of a spring per water update, in prisms.
pub const SPRING_INFLOW: u32 = 20;
/// Overlay of design D1: blocks of 8 x 8 cells, 16 landmarks.
pub const BLOCK: usize = 8;
pub const LANDMARKS: usize = 16;
/// Largest sight radius of the line trees (base radius 10 plus an eye 16 levels above ground 0).
pub const SIGHT_R_MAX: i32 = 26;
/// Entities handed to a thread at a time by the target jobs, observers by the sight jobs.
pub const TARGET_CHUNK: usize = 64;
pub const SIGHT_CHUNK: usize = 4;
/// Seeds.
pub const MAP_SEED: u64 = 7;
pub const POP_SEED: u64 = 21;
pub const CHANGE_SEED: u64 = 29;
pub const ORDER_SEED: u64 = 43;
const FNV0: u64 = 0xcbf2_9ce4_8422_2325;

/// Task HX-29: the tick loop with the route rules of `spec/U2-movement.md` version 4.
pub mod rules;
/// Task HX-30: part 5 (sight) with the observer computation of `sight_keep.rs`.
pub mod sight;

// ---------------------------------------------------------------------------------------------
// Jobs.

/// What the caller provides: threads that run jobs, and a clock.
pub trait Host: Sync {
    /// The thread count N.
    fn threads(&self) -> usize;
    /// Calls `f(thread)` on every thread, 0 to N - 1, and returns when all calls returned.
    fn run(&self, f: &(dyn Fn(usize) + Sync));
    /// The clock, in nanoseconds.
    fn now(&self) -> u64;
}

/// Calls `f(thread, i)` once for every i in 0..n, handing out chunks of `chunk` indices to the
/// threads in whichever order they take them.
pub fn each(host: &dyn Host, n: usize, chunk: usize, f: &(dyn Fn(usize, usize) + Sync)) {
    if n == 0 {
        return;
    }
    if host.threads() == 1 {
        for i in 0..n {
            f(0, i);
        }
        return;
    }
    let next = AtomicUsize::new(0);
    host.run(&|tid| loop {
        let s = next.fetch_add(chunk, Ordering::Relaxed);
        if s >= n {
            break;
        }
        for i in s..(s + chunk).min(n) {
            f(tid, i);
        }
    });
}

/// Values of which each is written by at most one job at a time: an output slot per item, or
/// the work arrays of one thread.
pub struct Slots<T>(Vec<UnsafeCell<T>>);
unsafe impl<T: Send> Sync for Slots<T> {}
impl<T> Slots<T> {
    pub fn new(v: Vec<T>) -> Slots<T> {
        Slots(v.into_iter().map(UnsafeCell::new).collect())
    }
    /// # Safety
    /// No other reference to entry `i` may exist while the result lives.
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn get(&self, i: usize) -> &mut T {
        &mut *self.0[i].get()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn at(&mut self, i: usize) -> &mut T {
        self.0[i].get_mut()
    }
    pub fn push(&mut self, x: T) {
        self.0.push(UnsafeCell::new(x));
    }
}

// ---------------------------------------------------------------------------------------------
// Targets: method C of HX-24 with the rule of Q-GEN-083 option 2.

/// Per 8-block k and player p, `lists[k * PLAYERS + p]` holds every unit of another player whose
/// centre lies within `RANGE10_MAX` of some point of the block (a copy of `targets2::Reach8`,
/// with a search that takes only units at cells where the unit's player sees a unit).
pub struct TargetLists {
    bw: i32,
    bh: i32,
    reach: i64,
    lists: Vec<Vec<u32>>,
}

impl TargetLists {
    pub fn new(width: usize, height: usize, units: &[Unit]) -> TargetLists {
        let bw = (width as i32 + B8 - 1) / B8;
        let bh = (height as i32 + B8 - 1) / B8;
        let mut r = TargetLists { bw, bh, reach: limit(RANGE10_MAX as i64), lists: vec![Vec::new(); (bw * bh) as usize * PLAYERS] };
        for (j, u) in units.iter().enumerate() {
            let (col, row) = (u.col as i32, u.row as i32);
            let (b0, b1, c0, c1) = r.blocks_near(col, row);
            for by in b0..=b1 {
                for bx in c0..=c1 {
                    if block_lb(col, row, bx, by, B8) <= r.reach {
                        r.add(bx, by, j as u32, u.player);
                    }
                }
            }
        }
        r
    }
    #[inline]
    fn blocks_near(&self, col: i32, row: i32) -> (i32, i32, i32, i32) {
        let (dr, dc) = rect(RANGE10_MAX);
        ((row - dr).max(0) / B8, (row + dr).min(self.bh * B8 - 1) / B8, (col - dc).max(0) / B8, (col + dc).min(self.bw * B8 - 1) / B8)
    }
    fn add(&mut self, bx: i32, by: i32, j: u32, player: u8) {
        let k = (by * self.bw + bx) as usize * PLAYERS;
        for p in 0..PLAYERS {
            if p != player as usize {
                self.lists[k + p].push(j);
            }
        }
    }
    fn remove(&mut self, bx: i32, by: i32, j: u32, player: u8) {
        let k = (by * self.bw + bx) as usize * PLAYERS;
        for p in 0..PLAYERS {
            if p != player as usize {
                let l = &mut self.lists[k + p];
                let at = l.iter().position(|&x| x == j).unwrap();
                l.swap_remove(at);
            }
        }
    }
    /// Unit `j` stepped from cell `old` to the cell of `u`.
    pub fn update(&mut self, j: u32, old: u32, u: &Unit, width: usize) {
        let (oc, or) = ((old as usize % width) as i32, (old as usize / width) as i32);
        let (nc, nr) = (u.col as i32, u.row as i32);
        let (a0, a1, a2, a3) = self.blocks_near(oc, or);
        let (b0, b1, b2, b3) = self.blocks_near(nc, nr);
        for by in a0.min(b0)..=a1.max(b1) {
            for bx in a2.min(b2)..=a3.max(b3) {
                let was = block_lb(oc, or, bx, by, B8) <= self.reach;
                let is = block_lb(nc, nr, bx, by, B8) <= self.reach;
                if was && !is {
                    self.remove(bx, by, j, u.player);
                } else if is && !was {
                    self.add(bx, by, j, u.player);
                }
            }
        }
    }
    /// The nearest unit of another player within the range of unit `i` at a cell where the
    /// player of `i` sees a unit (`seen[player * cells + cell] > 0`); of equally near units the
    /// one with the lowest identifier; `NONE` if there is none.
    pub fn search(&self, units: &[Unit], seen: &[u16], cells: usize, i: usize) -> u32 {
        let u = &units[i];
        let (uc, ur) = (u.col as i32, u.row as i32);
        let k = ((ur / B8) * self.bw + uc / B8) as usize * PLAYERS + u.player as usize;
        let base = u.player as usize * cells;
        let mut best = (limit(u.range10 as i64), NONE);
        for &j in &self.lists[k] {
            let e = &units[j as usize];
            let d = d4(uc, ur, e.col as i32, e.row as i32);
            if (d < best.0 || (d == best.0 && j < best.1)) && seen[base + e.cell as usize] > 0 {
                best = (d, j);
            }
        }
        best.1
    }
}

/// The target of unit `i` in this tick under the rule of Q-GEN-083 option 2: its target of the
/// previous tick `prev` if that unit lies within its range and its player sees a unit at that
/// unit's cell; otherwise the result of `TargetLists::search`.
#[inline]
pub fn target_of(units: &[Unit], lists: &TargetLists, seen: &[u16], cells: usize, prev: u32, i: usize) -> u32 {
    let u = &units[i];
    if prev != NONE {
        let t = &units[prev as usize];
        if in_range(u, t) && seen[u.player as usize * cells + t.cell as usize] > 0 {
            return prev;
        }
    }
    lists.search(units, seen, cells, i)
}

/// The same rule by comparing unit `i` with every unit (reference of the tests).
pub fn target_direct(units: &[Unit], seen: &[u16], cells: usize, prev: u32, i: usize) -> u32 {
    let u = &units[i];
    let base = u.player as usize * cells;
    if prev != NONE {
        let t = &units[prev as usize];
        if in_range(u, t) && seen[base + t.cell as usize] > 0 {
            return prev;
        }
    }
    let mut best = (i64::MAX, NONE);
    for (j, e) in units.iter().enumerate() {
        if in_range(u, e) && seen[base + e.cell as usize] > 0 {
            let d = d4(u.col as i32, u.row as i32, e.col as i32, e.row as i32);
            if d < best.0 {
                best = (d, j as u32);
            }
        }
    }
    best.1
}

// ---------------------------------------------------------------------------------------------
// The simulation.

/// Values read from `spec/params.toml` by the caller, and the case.
#[derive(Clone, Copy)]
pub struct Config {
    pub side: usize,
    pub entities: usize,
    /// `terrain.level.count`.
    pub levels: usize,
    /// `sim.slow_update.interval`.
    pub slow_interval: u32,
    /// `unit.route.join_step_count`.
    pub join_step: usize,
    /// Every-body probe of the water (tests only).
    pub every_body: bool,
    /// Task HX-28: the water of `water_keep.rs` (bodies kept between updates) and the upkeep of
    /// `alt_par::keep` (area numbers kept, seeds of the propagation only where an edge became
    /// faster) instead of `water3.rs` and the upkeep of task HX-27. Both give the same state.
    pub fast: bool,
}

/// Time of each part of one tick and of the whole tick, in nanoseconds.
#[derive(Clone, Copy, Default, Debug)]
pub struct Times {
    pub upkeep: u64,
    pub routes: u64,
    pub walking: u64,
    pub water: u64,
    pub sight: u64,
    pub targets: u64,
    pub total: u64,
}

/// Counts of the work done, for the report.
#[derive(Clone, Copy, Default, Debug)]
pub struct Counts {
    pub orders: u64,
    pub searches: u64,
    pub join_searches: u64,
    pub routes_found: u64,
    pub closed: u64,
    pub blocks_rebuilt: u64,
    pub propagated: u64,
    pub steps: u64,
    pub broken_steps: u64,
    pub observers: u64,
    pub water_moves: u64,
    pub water_bodies: u64,
    pub water_prisms: u64,
    /// Task HX-28: bodies taken, prisms visited by searches that formed a body again in full,
    /// searches for distances, upkeeps that numbered every area again, seeds of the propagation.
    pub water_taken: u64,
    pub water_reformed: u64,
    pub water_distance: u64,
    pub areas_full: u64,
    pub seeds: u64,
    pub fog_entries: u64,
    pub targeted: u64,
}

/// The work arrays of one thread.
pub struct ThreadWork {
    pub search: Work,
    pub local: Local,
    pub repair: RepairWork,
    pub obs: ObsWork,
}

/// A route search request: entity, start position, goal position.
#[derive(Clone, Copy)]
struct Request {
    unit: u32,
    from: u32,
    to: u32,
}

/// An order of this tick: group and goal cell.
#[derive(Clone, Copy)]
struct Order {
    group: u32,
    goal: u32,
}

pub struct Sim {
    pub cfg: Config,
    pub g: Grid,
    pub w: World,
    pub lg: LGraph,
    pub alt: Alt,
    pub water: Water3,
    /// Task HX-28 (`Config::fast`).
    pub keep: Option<WaterKeep>,
    pub area_keep: Option<AreaKeep>,
    pub springs: Vec<Spring>,
    pub lt: LineTrees,
    pub ot: ObsTables,
    pub pop: Population,
    /// Units of each group, in ascending identifier.
    groups: Vec<Vec<u32>>,
    lake: Vec<bool>,
    /// Per entity: goal cell (NONE: no order), route (positions after the start) and the index
    /// of its next place.
    pub goal: Vec<u32>,
    pub route: Vec<Vec<u32>>,
    pub next: Vec<u32>,
    // Sight.
    pub surface: Vec<u8>,
    pub low: Vec<i32>,
    bw: i32,
    pub counts_ground: Vec<u16>,
    pub counts_unit: Vec<u16>,
    lists: Vec<Vec<u32>>,
    at: Vec<u32>,
    reach: Vec<i32>,
    eye: Vec<i32>,
    obs_lists: Vec<Vec<u32>>,
    obs_block: Vec<u32>,
    dirty: Vec<bool>,
    dirty_list: Vec<u32>,
    entered: Vec<(u8, u32)>,
    window: i32,
    // Fog memory.
    pub fog: FogFast,
    pub seen_ever: Vec<bool>,
    // Targets.
    pub tlists: TargetLists,
    pub target: Vec<u32>,
    target_next: Slots<u32>,
    // Per tick.
    moved: Vec<(u32, u32)>,
    ground_changes: Vec<(u32, i8)>,
    col_changes: Vec<(u32, Column)>,
    bcells: Vec<usize>,
    change_rng: Rng,
    order_rng: Rng,
    pub tick: usize,
    work: Slots<ThreadWork>,
    block_out: Slots<BlockData>,
    results: Slots<(Option<i64>, Vec<u32>)>,
    obs_out: Slots<(Vec<u32>, i32)>,
    pub counts: Counts,
    /// Running hash of every route time found and every target, per tick.
    pub run_hash: u64,
    /// Task HX-29: the state of the route rules (`Sim::new_rules`), None for tasks HX-27 and
    /// HX-28.
    pub rules: Option<alloc::boxed::Box<rules::RulesState>>,
    /// Task HX-30: the state of the sight of `Sim::new_sight`, None for tasks HX-27 to HX-29.
    pub sight_keep: Option<alloc::boxed::Box<sight::SightKeep>>,
}

/// The cell of map `g` of a position of `lg`.
#[inline]
fn map_cell(lg: &LGraph, x: u32) -> u32 {
    let b = x as usize % lg.n;
    ((b / lg.pw - 1) * lg.width + b % lg.pw - 1) as u32
}

/// Nominal top-left corners (column, row) and side of the lakes, scaled from the 512 map.
pub fn lakes_nominal(side: usize) -> [(usize, usize, usize); 4] {
    let (a, b, s) = (side * 13 / 64, side * 45 / 64, side * 3 / 32);
    [(a, a, s), (b, a, s), (a, b, s), (b, b, s)]
}

/// Cells around a lake that hold no entity at the start, and the step and largest count of
/// steps of the candidate corners.
pub const LAKE_RING: usize = 8;
pub const LAKE_STEP: i32 = 8;
pub const LAKE_STEPS: i32 = 6;

/// The lakes of the workload: lake k takes the first corner (c_k + 8 i, r_k + 8 j) of its
/// nominal corner (c_k, r_k), in ascending order of max(|i|, |j|), then j, then i, for i and j
/// from -6 to 6, at which the lake with a ring of 8 cells lies inside the map, does not meet an
/// earlier lake with its ring, and holds no start cell of `starts` (the 2,400 entities that
/// `Population::mix` places with seed 21 on the hills map).
pub fn lakes(side: usize, starts: &[usize]) -> Vec<(usize, usize, usize)> {
    let mut taken = vec![false; side * side];
    for &c in starts {
        taken[c] = true;
    }
    let mut cand: Vec<(i32, i32, i32)> = Vec::new();
    for j in -LAKE_STEPS..=LAKE_STEPS {
        for i in -LAKE_STEPS..=LAKE_STEPS {
            cand.push((i.abs().max(j.abs()), j, i));
        }
    }
    cand.sort_unstable();
    let ring = LAKE_RING as i32;
    let mut out: Vec<(usize, usize, usize)> = Vec::new();
    for &(c0, r0, s) in &lakes_nominal(side) {
        let s_i = s as i32;
        let mut found = None;
        for &(_, j, i) in &cand {
            let (c, r) = (c0 as i32 + LAKE_STEP * i, r0 as i32 + LAKE_STEP * j);
            if c - ring < 0 || r - ring < 0 || c + s_i + ring > side as i32 || r + s_i + ring > side as i32 {
                continue;
            }
            let meets = out.iter().any(|&(oc, or, os)| {
                let (oc, or, os) = (oc as i32, or as i32, os as i32);
                c - ring < oc + os + ring && oc - ring < c + s_i + ring && r - ring < or + os + ring && or - ring < r + s_i + ring
            });
            if meets {
                continue;
            }
            let mut free = true;
            'scan: for row in (r - ring)..(r + s_i + ring) {
                for col in (c - ring)..(c + s_i + ring) {
                    if taken[row as usize * side + col as usize] {
                        free = false;
                        break 'scan;
                    }
                }
            }
            if free {
                found = Some((c as usize, r as usize, s));
                break;
            }
        }
        out.push(found.expect("a place for the lake"));
    }
    out
}

/// The map of the workload: hills, 4 lakes full to the brim, 2 springs. Returns the map, the
/// springs in ascending order of their keys, and which cells belong to a lake.
pub fn world(side: usize, levels: usize) -> (World, Vec<Spring>, Vec<bool>) {
    let g = Grid::new(Shape::Hex, side, side);
    let mut w = terrain::hills(g, levels, MAP_SEED);
    let starts: Vec<usize> = Population::mix(&w, POP_SEED, 2400).units.iter().map(|u| u.cell as usize).collect();
    let mut lake = vec![false; g.cells()];
    let ls = lakes(side, &starts);
    for &(c0, r0, s) in &ls {
        let mut low = i32::MAX;
        for row in r0 - 1..=r0 + s {
            for col in c0 - 1..=c0 + s {
                low = low.min(w.ground(row * side + col));
            }
        }
        assert!(low >= 4, "lake floor above level index 0");
        let l = low as usize;
        for row in r0..r0 + s {
            for col in c0..c0 + s {
                let c = row * side + col;
                w.set_ground(c, l - 4);
                w.fill(c, l - 3, l - 1);
                lake[c] = true;
            }
        }
    }
    let mut springs = Vec::new();
    for &(c0, r0, s) in &ls[..2] {
        let c = (r0 + s / 2) * side + c0 + s;
        let k = w.ground(c) as usize;
        assert!(k < levels && !lake[c]);
        springs.push(Spring { col: c, k, inflow: SPRING_INFLOW, owed: 0, emitted: 0 });
    }
    springs.sort_by_key(|s| s.col * levels + s.k);
    (w, springs, lake)
}

impl Sim {
    /// Builds the map, the walk graph, the overlay, the line trees and the entities, and computes
    /// every observer once (not timed). `threads` is the largest thread count of the host.
    pub fn new(cfg: Config, threads: usize) -> Sim {
        let side = cfg.side;
        let g = Grid::new(Shape::Hex, side, side);
        let cells = g.cells();
        let (w, springs, lake) = world(side, cfg.levels);
        // Placement on the hills map without lakes, as in task HX-21; no lake lies within 8
        // cells of a start cell.
        let pop = Population::mix(&terrain::hills(g, cfg.levels, MAP_SEED), POP_SEED, cfg.entities);
        for u in &pop.units {
            assert!(!lake[u.cell as usize], "no entity starts in a lake");
        }
        let n = pop.units.len();
        let ngroups = pop.group_dir.len();
        let mut groups = vec![Vec::new(); ngroups];
        for (i, u) in pop.units.iter().enumerate() {
            groups[u.group as usize].push(i as u32);
        }
        let lg = LGraph::new(&w);
        assert_eq!(lg.layers, 1, "the workload map has no positions under ground");
        let alt = Alt::new(&lg, BLOCK, LANDMARKS);
        let mut water = Water3::new(&w);
        water.every_body = cfg.every_body;
        let keep = if cfg.fast { Some(WaterKeep::new(&w)) } else { None };
        let area_keep = if cfg.fast { Some(AreaKeep::new(&alt)) } else { None };
        let lt = LineTrees::new(SIGHT_R_MAX);
        let ot = ObsTables::new(&lt, side);
        let surface: Vec<u8> = (0..cells).map(|c| w.ground(c) as u8).collect();
        let bw = (side as i32 + SB - 1) / SB;
        let bh = bw;
        let mut low = vec![i32::MAX; (bw * bh) as usize];
        for c in 0..cells {
            let (col, row) = g.col_row(c);
            let k = ((row / SB) * bw + col / SB) as usize;
            low[k] = low[k].min(surface[c] as i32);
        }
        let window = ot.max_depth[SIGHT_R_MAX as usize].max(SIGHT_R_MAX * 7 / 6 + 1) + 1;
        let work = Slots::new(
            (0..threads)
                .map(|_| ThreadWork { search: Work::new(&alt), local: Local::new(alt.cells), repair: RepairWork::default(), obs: ObsWork::new() })
                .collect(),
        );
        let tlists = TargetLists::new(side, side, &pop.units);
        let mut s = Sim {
            cfg,
            g,
            w,
            lg,
            alt,
            water,
            keep,
            area_keep,
            springs,
            lt,
            ot,
            groups,
            lake,
            goal: vec![NONE; n],
            route: vec![Vec::new(); n],
            next: vec![0; n],
            surface,
            low,
            bw,
            counts_ground: vec![0; PLAYERS * cells],
            counts_unit: vec![0; PLAYERS * cells],
            lists: vec![Vec::new(); n],
            at: vec![0; n],
            reach: vec![0; n],
            eye: vec![0; n],
            obs_lists: vec![Vec::new(); (bw * bh) as usize],
            obs_block: vec![0; n],
            dirty: vec![false; n],
            dirty_list: Vec::new(),
            entered: Vec::new(),
            window,
            fog: FogFast::new(PLAYERS, cells),
            seen_ever: vec![false; PLAYERS * cells],
            tlists,
            target: vec![NONE; n],
            target_next: Slots::new(vec![NONE; n]),
            moved: Vec::new(),
            ground_changes: Vec::new(),
            col_changes: Vec::new(),
            bcells: Vec::new(),
            change_rng: Rng::new(CHANGE_SEED),
            order_rng: Rng::new(ORDER_SEED),
            tick: 0,
            work,
            block_out: Slots::new(Vec::new()),
            results: Slots::new(Vec::new()),
            obs_out: Slots::new(Vec::new()),
            counts: Counts::default(),
            run_hash: FNV0,
            rules: None,
            sight_keep: None,
            pop,
        };
        for i in 0..n {
            let k = s.sight_block(s.pop.units[i].cell as usize);
            s.obs_lists[k].push(i as u32);
            s.obs_block[i] = k as u32;
            s.dirty[i] = true;
            s.dirty_list.push(i as u32);
        }
        let host = One;
        s.sight_compute(&host);
        for &(p, c) in &s.entered {
            s.seen_ever[p as usize * cells + c as usize] = true;
        }
        s.entered.clear();
        s
    }

    #[inline]
    fn sight_block(&self, c: usize) -> usize {
        let (col, row) = self.g.col_row(c);
        ((row / SB) * self.bw + col / SB) as usize
    }

    /// One tick. Returns the time of each part.
    pub fn step(&mut self, host: &dyn Host) -> Times {
        if self.rules.is_some() {
            return self.step_rules(host);
        }
        let mut t = Times::default();
        let t0 = host.now();
        match &mut self.keep {
            Some(k) => k.new_log(),
            None => self.water.new_log(),
        }
        if self.cfg.fast {
            self.upkeep_fast(host);
        } else {
            self.upkeep(host);
        }
        let t1 = host.now();
        self.routes(host);
        let t2 = host.now();
        self.walk();
        let t3 = host.now();
        if self.tick % self.cfg.slow_interval as usize == 0 && self.keep.is_some() {
            let k = self.keep.as_mut().unwrap();
            let (m, b, p, d) = (k.moves, k.taken, k.reformed_prisms, k.distance_searches);
            k.update(&mut self.w, &mut self.springs);
            self.counts.water_moves += k.moves - m;
            self.counts.water_taken += k.taken - b;
            self.counts.water_reformed += k.reformed_prisms - p;
            self.counts.water_distance += k.distance_searches - d;
        } else if self.tick % self.cfg.slow_interval as usize == 0 {
            let (m, b, p) = (self.water.moves, self.water.bodies, self.water.body_prisms);
            self.water.update(&mut self.w, &mut self.springs);
            self.counts.water_moves += self.water.moves - m;
            self.counts.water_bodies += self.water.bodies - b;
            self.counts.water_prisms += self.water.body_prisms - p;
        }
        let t4 = host.now();
        self.sight(host);
        let t5 = host.now();
        self.targets(host);
        let t6 = host.now();
        t.upkeep = t1 - t0;
        t.routes = t2 - t1;
        t.walking = t3 - t2;
        t.water = t4 - t3;
        t.sight = t5 - t4;
        t.targets = t6 - t5;
        t.total = t6 - t0;
        // Not timed: the running hash of the targets.
        for &x in &self.target {
            fnv(&mut self.run_hash, &x.to_le_bytes());
            if x != NONE {
                self.counts.targeted += 1;
            }
        }
        self.tick += 1;
        t
    }

    // ----- Part 1: terrain changes and upkeep of the overlay -----

    fn draw_change(&mut self) -> (usize, i32) {
        let g = self.g;
        let n = self.pop.units.len() as u64;
        let j = self.ground_changes.len();
        let near = (CHANGES_PER_TICK * self.tick + j) % 2 == 0;
        loop {
            let c = if near {
                let u = self.pop.units[self.change_rng.below(n) as usize].cell as usize;
                let (q, r) = g.axial(u);
                let dq = self.change_rng.below(2 * NEAR as u64 + 1) as i32 - NEAR;
                let dr = self.change_rng.below(2 * NEAR as u64 + 1) as i32 - NEAR;
                if (dq.abs() + dr.abs() + (dq + dr).abs()) / 2 > NEAR {
                    continue;
                }
                let (q2, r2) = (q + dq, r + dr);
                let col = q2 + ((r2 - (r2 & 1)) >> 1);
                if col < 0 || r2 < 0 || col >= g.width as i32 || r2 >= g.height as i32 {
                    continue;
                }
                r2 as usize * g.width + col as usize
            } else {
                self.change_rng.below(g.cells() as u64) as usize
            };
            let dz = if self.change_rng.below(2) == 0 { 1 } else { -1 };
            if self.w.blocked[c] != 0 {
                continue;
            }
            let gr = self.w.ground(c);
            let after = gr + dz;
            if !(GROUND_MIN..=GROUND_MAX).contains(&after) {
                continue;
            }
            if dz > 0 && self.w.water[c] & (1 << gr) != 0 {
                continue;
            }
            return (c, dz);
        }
    }

    fn upkeep(&mut self, host: &dyn Host) {
        self.ground_changes.clear();
        self.col_changes.clear();
        self.bcells.clear();
        for _ in 0..CHANGES_PER_TICK {
            let (c, dz) = self.draw_change();
            let old = Column::of(&self.w, c);
            let gr = self.w.ground(c);
            if dz > 0 {
                self.w.solid[c] |= 1 << gr;
            } else {
                self.w.solid[c] &= !(1 << (gr - 1));
            }
            debug_assert_eq!(self.w.ground(c), gr + dz);
            match &mut self.keep {
                Some(k) => k.touch(c),
                None => self.water.touch(c),
            }
            self.ground_changes.push((c as u32, (gr + dz) as i8));
            self.col_changes.push((c as u32, old));
            let p = self.lg.change_surface(c, dz as i8);
            debug_assert_eq!(self.lg.z[p] as i32, gr + dz);
            self.bcells.push(p);
        }
        let Sim { alt, lg, work, block_out, bcells, counts, .. } = self;
        let (blocks, slots) = alt.plan_update(lg, bcells);
        while block_out.len() < blocks.len() {
            block_out.push(BlockData::default());
        }
        {
            let (alt_r, lg_r, work_r, out_r, blocks_r): (&Alt, &LGraph, &Slots<ThreadWork>, &Slots<BlockData>, &[u32]) = (alt, lg, work, block_out, &blocks);
            each(host, blocks_r.len(), 1, &|tid, j| {
                let tw = unsafe { work_r.get(tid) };
                alt_r.block_data(lg_r, blocks_r[j] as usize, &mut tw.local, unsafe { out_r.get(j) });
            });
        }
        let mut outs: Vec<BlockData> = (0..blocks.len()).map(|j| core::mem::take(block_out.at(j))).collect();
        let comps = alt.install_blocks(&blocks, &mut outs);
        for (j, d) in outs.into_iter().enumerate() {
            *block_out.at(j) = d;
        }
        alt.update_areas(&blocks, &slots, &comps);
        let seeds = alt.seeds(&blocks, &slots);
        let mut lm = alt.take_lm();
        {
            let view = alt_par::Alt::lm_view(&mut lm);
            let (alt_r, work_r, seeds_r): (&Alt, &Slots<ThreadWork>, &[u32]) = (alt, work, &seeds);
            each(host, alt_r.k, 1, &|tid, i| {
                let tw = unsafe { work_r.get(tid) };
                alt_r.repair_one(&view, i, seeds_r, &mut tw.repair);
            });
        }
        alt.put_lm(lm);
        counts.blocks_rebuilt += blocks.len() as u64;
    }

    /// Part 1 with the upkeep of `alt_par::keep` (task HX-28): the same terrain changes, block
    /// rebuilds as jobs, area numbers kept where the test of `keep.rs` allows, and the landmark
    /// propagation as jobs from the slots whose edges became faster.
    fn upkeep_fast(&mut self, host: &dyn Host) {
        self.ground_changes.clear();
        self.col_changes.clear();
        self.bcells.clear();
        for _ in 0..CHANGES_PER_TICK {
            let (c, dz) = self.draw_change();
            let old = Column::of(&self.w, c);
            let gr = self.w.ground(c);
            if dz > 0 {
                self.w.solid[c] |= 1 << gr;
            } else {
                self.w.solid[c] &= !(1 << (gr - 1));
            }
            match &mut self.keep {
                Some(k) => k.touch(c),
                None => self.water.touch(c),
            }
            self.ground_changes.push((c as u32, (gr + dz) as i8));
            self.col_changes.push((c as u32, old));
            let p = self.lg.change_surface(c, dz as i8);
            self.bcells.push(p);
        }
        let Sim { alt, lg, work, block_out, bcells, counts, area_keep, .. } = self;
        let plan = alt.plan_update_keep(lg, bcells);
        let blocks = &plan.blocks;
        while block_out.len() < blocks.len() {
            block_out.push(BlockData::default());
        }
        {
            let (alt_r, lg_r, work_r, out_r, blocks_r): (&Alt, &LGraph, &Slots<ThreadWork>, &Slots<BlockData>, &[u32]) = (alt, lg, work, block_out, blocks);
            each(host, blocks_r.len(), 1, &|tid, j| {
                let tw = unsafe { work_r.get(tid) };
                alt_r.block_data(lg_r, blocks_r[j] as usize, &mut tw.local, unsafe { out_r.get(j) });
            });
        }
        let mut outs: Vec<BlockData> = (0..blocks.len()).map(|j| core::mem::take(block_out.at(j))).collect();
        let comps = alt.install_blocks(blocks, &mut outs);
        let ak = area_keep.as_mut().unwrap();
        let full0 = ak.full;
        alt.update_areas_keep(ak, blocks, &plan.slots, &comps, &outs);
        counts.areas_full += ak.full - full0;
        let seeds = alt.seeds_keep(&plan, &outs);
        for (j, d) in outs.into_iter().enumerate() {
            *block_out.at(j) = d;
        }
        counts.seeds += seeds.len() as u64;
        if !seeds.is_empty() {
            let mut lm = alt.take_lm();
            {
                let view = alt_par::Alt::lm_view(&mut lm);
                let (alt_r, work_r, seeds_r): (&Alt, &Slots<ThreadWork>, &[u32]) = (alt, work, &seeds);
                each(host, alt_r.k, 1, &|tid, i| {
                    let tw = unsafe { work_r.get(tid) };
                    alt_r.repair_one(&view, i, seeds_r, &mut tw.repair);
                });
            }
            alt.put_lm(lm);
        }
        counts.blocks_rebuilt += blocks.len() as u64;
    }

    // ----- Part 2: orders and route searches -----

    fn draw_goal(&mut self, lead: usize) -> u32 {
        let g = self.g;
        let short = self.order_rng.below(100) < SHORT_PERCENT;
        loop {
            let c = if short {
                let (q, r) = g.axial(lead);
                let dq = self.order_rng.below(2 * SHORT_MAX as u64 + 1) as i32 - SHORT_MAX;
                let dr = self.order_rng.below(2 * SHORT_MAX as u64 + 1) as i32 - SHORT_MAX;
                let d = (dq.abs() + dr.abs() + (dq + dr).abs()) / 2;
                if d < 1 || d > SHORT_MAX {
                    continue;
                }
                let (q2, r2) = (q + dq, r + dr);
                let col = q2 + ((r2 - (r2 & 1)) >> 1);
                if col < 0 || r2 < 0 || col >= g.width as i32 || r2 >= g.height as i32 {
                    continue;
                }
                r2 as usize * g.width + col as usize
            } else {
                self.order_rng.below(g.cells() as u64) as usize
            };
            if self.w.blocked[c] == 0 {
                return c as u32;
            }
        }
    }

    /// Runs the searches of `reqs` as jobs; result j goes to `results[j]`.
    fn search_all(&mut self, host: &dyn Host, reqs: &[Request]) {
        while self.results.len() < reqs.len() {
            self.results.push((None, Vec::new()));
        }
        let (alt, lg, work, results) = (&self.alt, &self.lg, &self.work, &self.results);
        each(host, reqs.len(), 1, &|tid, j| {
            let tw = unsafe { work.get(tid) };
            let r = unsafe { results.get(j) };
            r.0 = alt.run(lg, &mut tw.search, reqs[j].from as usize, reqs[j].to as usize, &mut r.1);
        });
        for (j, rq) in reqs.iter().enumerate() {
            let r = self.results.at(j);
            let v = r.0.unwrap_or(-1);
            fnv(&mut self.run_hash, &rq.unit.to_le_bytes());
            fnv(&mut self.run_hash, &v.to_le_bytes());
            self.counts.searches += 1;
            if r.0.is_some() {
                self.counts.routes_found += 1;
            }
        }
    }

    /// Gives unit `u` the route of result `j` (without its start) toward `goal`, or ends its
    /// order if there is none or it is empty.
    fn take_route(&mut self, u: usize, j: usize, goal: u32) {
        let (found, route) = {
            let r = self.results.at(j);
            (r.0.is_some(), core::mem::take(&mut r.1))
        };
        self.route[u].clear();
        self.next[u] = 0;
        if found && route.len() > 1 {
            self.route[u].extend_from_slice(&route[1..]);
            self.goal[u] = goal;
        } else {
            self.goal[u] = NONE;
        }
        self.results.at(j).1 = route;
    }

    fn routes(&mut self, host: &dyn Host) {
        let ng = self.groups.len();
        let t = self.tick;
        let mut orders: Vec<Order> = Vec::new();
        let mut pending: Vec<usize> = Vec::new();
        if t < WARMUP {
            for grp in 0..ng {
                if grp * WARMUP / ng == t {
                    pending.push(grp);
                }
            }
        }
        let k = (t + 1) * ng / ORDER_TICKS - t * ng / ORDER_TICKS;
        for _ in 0..k {
            pending.push(self.order_rng.below(ng as u64) as usize);
        }
        for &grp in &pending {
            let lead = self.groups[grp][0] as usize;
            let goal = self.draw_goal(self.pop.units[lead].cell as usize);
            let group = grp as u32;
            // A later order of the same tick replaces an earlier one.
            orders.retain(|o| o.group != group);
            orders.push(Order { group, goal });
        }
        self.counts.orders += orders.len() as u64;
        // Phase A: lead searches and the searches of U-MOVE.019.
        let mut ordered = vec![false; self.pop.units.len()];
        for o in &orders {
            for &u in &self.groups[o.group as usize] {
                ordered[u as usize] = true;
            }
        }
        let pos = |s: &Self, c: u32| s.lg.surface(c as usize) as u32;
        let mut reqs: Vec<Request> = Vec::new();
        for o in &orders {
            let lead = self.groups[o.group as usize][0];
            reqs.push(Request { unit: lead, from: pos(self, self.pop.units[lead as usize].cell), to: pos(self, o.goal) });
        }
        let n_lead = reqs.len();
        for u in 0..self.pop.units.len() {
            if !ordered[u] && self.goal[u] != NONE && self.next[u] as usize >= self.route[u].len() {
                reqs.push(Request { unit: u as u32, from: pos(self, self.pop.units[u].cell), to: pos(self, self.goal[u]) });
            }
        }
        self.search_all(host, &reqs);
        // Lead routes, kept for the join searches.
        let mut lead_routes: Vec<Option<Vec<u32>>> = Vec::new();
        for j in 0..n_lead {
            let r = self.results.at(j);
            if r.0.is_some() && r.1.len() > 1 {
                lead_routes.push(Some(r.1[1..].to_vec()));
            } else {
                lead_routes.push(None);
            }
        }
        for (j, rq) in reqs.iter().enumerate() {
            let goal = if j < n_lead { orders[j].goal } else { self.goal[rq.unit as usize] };
            self.take_route(rq.unit as usize, j, goal);
        }
        // Phase B: join searches, or own searches if the lead found no route.
        let js = self.cfg.join_step;
        let mut reqs_b: Vec<Request> = Vec::new();
        let mut join_at: Vec<(usize, usize)> = Vec::new(); // (order, join index) or usize::MAX
        for (oi, o) in orders.iter().enumerate() {
            let members = &self.groups[o.group as usize];
            for &u in &members[1..] {
                let from = pos(self, self.pop.units[u as usize].cell);
                match &lead_routes[oi] {
                    Some(lr) => {
                        let ji = js.min(lr.len()) - 1;
                        reqs_b.push(Request { unit: u, from, to: lr[ji] });
                        join_at.push((oi, ji));
                    }
                    None => {
                        reqs_b.push(Request { unit: u, from, to: pos(self, o.goal) });
                        join_at.push((oi, usize::MAX));
                    }
                }
            }
        }
        self.search_all(host, &reqs_b);
        let mut reqs_c: Vec<Request> = Vec::new();
        let mut order_c: Vec<usize> = Vec::new();
        for (j, rq) in reqs_b.iter().enumerate() {
            let (oi, ji) = join_at[j];
            let u = rq.unit as usize;
            let goal = orders[oi].goal;
            if ji == usize::MAX {
                self.take_route(u, j, goal);
                continue;
            }
            self.counts.join_searches += 1;
            let found = self.results.at(j).0.is_some();
            if found {
                let lr = lead_routes[oi].as_ref().unwrap();
                let jr = core::mem::take(&mut self.results.at(j).1);
                self.route[u].clear();
                self.route[u].extend_from_slice(&jr[1..]);
                self.route[u].extend_from_slice(&lr[ji + 1..]);
                self.next[u] = 0;
                self.goal[u] = if self.route[u].is_empty() { NONE } else { goal };
                self.results.at(j).1 = jr;
            } else {
                reqs_c.push(Request { unit: rq.unit, from: rq.from, to: pos(self, goal) });
                order_c.push(oi);
            }
        }
        // Phase C: own searches of the entities whose join search found no route.
        if !reqs_c.is_empty() {
            self.search_all(host, &reqs_c);
            for (j, rq) in reqs_c.iter().enumerate() {
                let goal = orders[order_c[j]].goal;
                self.take_route(rq.unit as usize, j, goal);
            }
        }
    }

    // ----- Part 3: walking -----

    fn walk(&mut self) {
        self.moved.clear();
        let tps = crate::units::TICKS_PER_STEP as usize;
        let width = self.g.width;
        for i in 0..self.pop.units.len() {
            if (self.tick + i) % tps != 0 || self.next[i] as usize >= self.route[i].len() {
                continue;
            }
            let nx = self.route[i][self.next[i] as usize];
            let u = &mut self.pop.units[i];
            let cur = self.lg.surface(u.cell as usize);
            if self.lg.step_ok(cur, nx as usize) {
                let old = u.cell;
                let c = map_cell(&self.lg, nx);
                u.cell = c;
                u.col = (c as usize % width) as i16;
                u.row = (c as usize / width) as i16;
                self.moved.push((i as u32, old));
                self.next[i] += 1;
                self.counts.steps += 1;
                if self.next[i] as usize == self.route[i].len() {
                    self.goal[i] = NONE;
                    self.route[i].clear();
                    self.next[i] = 0;
                }
            } else {
                // U-MOVE.022: the step is broken off; the order stays.
                self.route[i].clear();
                self.next[i] = 0;
                self.counts.broken_steps += 1;
            }
        }
    }

    // ----- Part 5: sight and fog memory -----

    #[inline]
    fn mark(&mut self, i: u32) {
        if !self.dirty[i as usize] {
            self.dirty[i as usize] = true;
            self.dirty_list.push(i);
        }
    }

    /// Whether a ground change of cell `c` to ground `gn` can change what observer `i` sees: `c`
    /// lies within the cells its last computation read, or the change brings `c` within its
    /// radius R0 + h (§10.6).
    #[inline]
    fn affects(&self, i: usize, c: usize, gn: i32) -> bool {
        let (aq, ar) = self.g.axial(self.at[i] as usize);
        let (cq, cr) = self.g.axial(c);
        let (dq, dr) = (cq - aq, cr - ar);
        let d = (dq.abs() + dr.abs() + (dq + dr).abs()) / 2;
        if d <= self.ot.max_depth[self.reach[i] as usize] {
            return true;
        }
        let lim = self.pop.units[i].r0 as i32 + (self.eye[i] - gn).max(0);
        let x = 2 * dq + dr;
        (x * x + 3 * dr * dr) as i64 <= 4 * (lim as i64) * (lim as i64)
    }

    fn sight(&mut self, host: &dyn Host) {
        self.entered.clear();
        let moved = core::mem::take(&mut self.moved);
        for &(i, _) in &moved {
            let k = self.sight_block(self.pop.units[i as usize].cell as usize);
            let old = self.obs_block[i as usize] as usize;
            if k != old {
                let l = &mut self.obs_lists[old];
                let p = l.iter().position(|&x| x == i).unwrap();
                l.swap_remove(p);
                self.obs_lists[k].push(i);
                self.obs_block[i as usize] = k as u32;
            }
            self.mark(i);
        }
        self.moved = moved;
        let (wd, ht) = (self.g.width as i32, self.g.height as i32);
        let bh = (ht + SB - 1) / SB;
        let wb = (self.window + SB - 1) / SB;
        for gi in 0..self.ground_changes.len() {
            let (c, gn) = self.ground_changes[gi];
            let (c, gn) = (c as usize, gn as i32);
            let old = self.surface[c] as i32;
            self.surface[c] = gn as u8;
            let k = self.sight_block(c);
            if gn < self.low[k] {
                self.low[k] = gn;
            } else if old == self.low[k] && gn > old {
                let (col, row) = self.g.col_row(c);
                let (c0, r0) = (col / SB * SB, row / SB * SB);
                let mut m = i32::MAX;
                for r in r0..(r0 + SB).min(ht) {
                    for cc in c0..(c0 + SB).min(wd) {
                        m = m.min(self.surface[r as usize * self.g.width + cc as usize] as i32);
                    }
                }
                self.low[k] = m;
            }
            let (kx, ky) = ((k as i32) % self.bw, (k as i32) / self.bw);
            for by in (ky - wb).max(0)..=(ky + wb).min(bh - 1) {
                for bx in (kx - wb).max(0)..=(kx + wb).min(self.bw - 1) {
                    let b = (by * self.bw + bx) as usize;
                    for j in 0..self.obs_lists[b].len() {
                        let i = self.obs_lists[b][j];
                        if !self.dirty[i as usize] && self.affects(i as usize, c, gn) {
                            self.mark(i);
                        }
                    }
                }
            }
        }
        self.sight_compute(host);
        // Fog memory: column changes of this tick (terrain, then water), then cells seen.
        let cells = self.g.cells();
        let water_log = match &mut self.keep {
            Some(k) => core::mem::take(&mut k.log),
            None => core::mem::take(&mut self.water.log),
        };
        for &(c, wold) in &water_log {
            let c = c as usize;
            self.col_changes.push((c as u32, Column { solid: self.w.solid[c], water: wold, blocked: self.w.blocked[c] }));
        }
        match &mut self.keep {
            Some(k) => k.log = water_log,
            None => self.water.log = water_log,
        }
        for &(c, old) in &self.col_changes {
            let c = c as usize;
            for p in 0..PLAYERS {
                if self.seen_ever[p * cells + c] && self.counts_ground[p * cells + c] == 0 {
                    self.fog.changed_unseen(p, c, old);
                }
            }
        }
        for &(p, c) in &self.entered {
            self.fog.seen(p as usize, c as usize);
            self.seen_ever[p as usize * cells + c as usize] = true;
        }
    }

    /// Computes the marked observers as jobs and counts them in ascending identifier.
    fn sight_compute(&mut self, host: &dyn Host) {
        let mut list = core::mem::take(&mut self.dirty_list);
        list.sort_unstable();
        while self.obs_out.len() < list.len() {
            self.obs_out.push((Vec::new(), 0));
        }
        {
            let (ot, lt, g, surface, low, bw, units, work, out, list_r) = (&self.ot, &self.lt, &self.g, &self.surface, &self.low, self.bw, &self.pop.units, &self.work, &self.obs_out, &list);
            each(host, list_r.len(), SIGHT_CHUNK, &|tid, k| {
                let tw = unsafe { work.get(tid) };
                let o = unsafe { out.get(k) };
                let u = &units[list_r[k] as usize];
                o.0.clear();
                o.1 = ot.observe(lt, g, surface, low, bw, u.cell as usize, u.r0 as i32, &mut tw.obs, &mut o.0);
            });
        }
        let cells = self.g.cells();
        for (k, &i) in list.iter().enumerate() {
            let i = i as usize;
            let (mut new, reach) = core::mem::take(self.obs_out.at(k));
            let u = self.pop.units[i];
            let base = u.player as usize * cells;
            // New cells are counted before the old ones are removed.
            for &e in &new {
                let c = (e & !GROUND) as usize;
                self.counts_unit[base + c] += 1;
                if e & GROUND != 0 {
                    let x = &mut self.counts_ground[base + c];
                    if *x == 0 {
                        self.entered.push((u.player, c as u32));
                    }
                    *x += 1;
                }
            }
            for &e in &self.lists[i] {
                let c = (e & !GROUND) as usize;
                self.counts_unit[base + c] -= 1;
                if e & GROUND != 0 {
                    self.counts_ground[base + c] -= 1;
                }
            }
            core::mem::swap(&mut self.lists[i], &mut new);
            *self.obs_out.at(k) = (new, 0);
            self.at[i] = u.cell;
            self.reach[i] = reach;
            self.eye[i] = self.surface[u.cell as usize] as i32 + 1;
            self.dirty[i] = false;
        }
        self.counts.observers += list.len() as u64;
        list.clear();
        self.dirty_list = list;
    }

    // ----- Part 6: targets -----

    fn targets(&mut self, host: &dyn Host) {
        let width = self.g.width;
        for &(i, old) in &self.moved {
            self.tlists.update(i, old, &self.pop.units[i as usize], width);
        }
        let cells = self.g.cells();
        {
            let (units, lists, seen, prev, out) = (&self.pop.units, &self.tlists, &self.counts_unit, &self.target, &self.target_next);
            each(host, units.len(), TARGET_CHUNK, &|_, i| {
                unsafe { *out.get(i) = target_of(units, lists, seen, cells, prev[i], i) };
            });
        }
        for i in 0..self.target.len() {
            self.target[i] = *self.target_next.at(i);
        }
    }

    // ----- Checks and hashes -----

    /// The state hash of the report (pass condition, point 5).
    pub fn state_hash(&self) -> u64 {
        let mut h = FNV0;
        fnv(&mut h, &self.w.hash().to_le_bytes());
        for s in &self.springs {
            fnv(&mut h, &s.owed.to_le_bytes());
            fnv(&mut h, &s.emitted.to_le_bytes());
        }
        for &z in &self.lg.z {
            fnv(&mut h, &[z as u8]);
        }
        let mut b = Vec::with_capacity(4 * self.alt.lm.len());
        for &x in &self.alt.lm {
            b.extend_from_slice(&x.to_le_bytes());
        }
        for &x in &self.alt.label {
            b.extend_from_slice(&x.to_le_bytes());
        }
        fnv(&mut h, &b);
        for (i, u) in self.pop.units.iter().enumerate() {
            fnv(&mut h, &u.cell.to_le_bytes());
            fnv(&mut h, &self.goal[i].to_le_bytes());
            for &x in &self.route[i][self.next[i] as usize..] {
                fnv(&mut h, &x.to_le_bytes());
            }
            fnv(&mut h, &self.target[i].to_le_bytes());
        }
        let mut b = Vec::with_capacity(4 * self.counts_ground.len());
        for (&a, &c) in self.counts_ground.iter().zip(self.counts_unit.iter()) {
            b.extend_from_slice(&a.to_le_bytes());
            b.extend_from_slice(&c.to_le_bytes());
        }
        fnv(&mut h, &b);
        let cells = self.g.cells();
        for p in 0..PLAYERS {
            for c in 0..cells {
                if self.seen_ever[p * cells + c] {
                    fnv(&mut h, &self.fog.view(&self.w, p, c).bytes());
                }
            }
        }
        fnv(&mut h, &self.run_hash.to_le_bytes());
        self.rules_hash(&mut h);
        h
    }

    /// Whether the sight counts equal those of every observer computed in full on the present
    /// map (the reference of the tests).
    pub fn sight_full_check(&self) -> bool {
        let cells = self.g.cells();
        let mut cg = vec![0u16; PLAYERS * cells];
        let mut cu = vec![0u16; PLAYERS * cells];
        let surface: Vec<u8> = (0..cells).map(|c| self.w.ground(c) as u8).collect();
        let mut low = vec![i32::MAX; self.low.len()];
        for c in 0..cells {
            let k = self.sight_block(c);
            low[k] = low[k].min(surface[c] as i32);
        }
        if surface != self.surface || low != self.low {
            return false;
        }
        let mut wk = ObsWork::new();
        let mut out = Vec::new();
        for u in &self.pop.units {
            out.clear();
            self.ot.observe(&self.lt, &self.g, &surface, &low, self.bw, u.cell as usize, u.r0 as i32, &mut wk, &mut out);
            let base = u.player as usize * cells;
            for &e in &out {
                let c = (e & !GROUND) as usize;
                cu[base + c] += 1;
                if e & GROUND != 0 {
                    cg[base + c] += 1;
                }
            }
        }
        cg == self.counts_ground && cu == self.counts_unit
    }

    /// The fog memory of player `p` for cell `c`, or None if the player has never seen it.
    pub fn fog_view(&self, p: usize, c: usize) -> Option<Column> {
        if self.seen_ever[p * self.g.cells() + c] {
            Some(self.fog.view(&self.w, p, c))
        } else {
            None
        }
    }

    /// Fog memory entries kept.
    pub fn fog_entries(&self) -> usize {
        self.fog.entries()
    }

    /// Whether a cell belongs to a lake of the workload.
    pub fn is_lake(&self, c: usize) -> bool {
        self.lake[c]
    }
}

/// A host with one thread and no clock (used by `Sim::new`).
pub struct One;
impl Host for One {
    fn threads(&self) -> usize {
        1
    }
    fn run(&self, f: &(dyn Fn(usize) + Sync)) {
        f(0);
    }
    fn now(&self) -> u64 {
        0
    }
}
