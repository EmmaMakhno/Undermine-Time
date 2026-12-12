//! Task HX-21 (`docs/measurements/hex-tick-fit.md`): the whole per-tick count of `HX-19` at one
//! map size and entity count, with sight on change and target search run as jobs on N threads.
//! Part of the timing binary only: threads and clocks need the standard library, which the
//! library of the prototype does not use.
use hx_01_hex_vs_square::fog::{Column, FogDirect, FogFast};
use hx_01_hex_vs_square::grid::{Grid, Shape};
use hx_01_hex_vs_square::hpa::Hpa;
use hx_01_hex_vs_square::params::Params;
use hx_01_hex_vs_square::path2::Walk;
use hx_01_hex_vs_square::rng::{fnv, Rng};
use hx_01_hex_vs_square::sight::Observer;
use hx_01_hex_vs_square::sight2::{Read, SightTables};
use hx_01_hex_vs_square::sight3::{GroundChange, SightChange};
use hx_01_hex_vs_square::targets::{self, Blocks};
use hx_01_hex_vs_square::terrain::{self, World};
use hx_01_hex_vs_square::units::{Population, PLAYERS};
use hx_01_hex_vs_square::water::{self, Water};
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

/// Ticks of the unit simulation and of the route searches.
const TICKS: u32 = 200;
/// Ticks of the water part, as in the second measurement.
const WATER_TICKS: u32 = 1200;
/// Terrain changes per tick (task PP2-02), each counted as one block rebuilt.
const CHANGES_PER_TICK: usize = 5;
/// Entities handed to a thread at a time by the target jobs, observers by the sight jobs.
const TARGET_CHUNK: usize = 64;
const SIGHT_CHUNK: usize = 4;
/// Side of a block of the route search.
const BLOCK: usize = 16;
const FNV0: u64 = 0xcbf2_9ce4_8422_2325;

// ---------------------------------------------------------------------------------------------
// Threads that run the jobs of one rule.

type Job = *const (dyn Fn(usize) + Sync);

struct Shared {
    job: UnsafeCell<Option<Job>>,
    generation: AtomicUsize,
    finished: AtomicUsize,
    stop: AtomicBool,
}
// The job pointer is written only by the main thread while no worker reads it (between the end
// of one generation and the start of the next), and read by workers only after they have seen
// the new generation.
unsafe impl Sync for Shared {}
unsafe impl Send for Shared {}

/// N threads: the main thread and N - 1 workers, started once per run. `run(f)` calls `f(id)`
/// on every thread, id 0 to N - 1, and returns when all calls have returned.
pub struct Pool {
    n: usize,
    shared: Arc<Shared>,
    handles: Vec<std::thread::JoinHandle<()>>,
}

fn wait_until<F: Fn() -> bool>(f: F) {
    let mut spins = 0u32;
    while !f() {
        if spins < 4000 {
            std::hint::spin_loop();
            spins += 1;
        } else {
            std::thread::yield_now();
        }
    }
}

impl Pool {
    pub fn new(n: usize) -> Pool {
        let shared = Arc::new(Shared {
            job: UnsafeCell::new(None),
            generation: AtomicUsize::new(0),
            finished: AtomicUsize::new(0),
            stop: AtomicBool::new(false),
        });
        let mut handles = Vec::new();
        for id in 1..n {
            let s = shared.clone();
            handles.push(std::thread::spawn(move || {
                let mut seen = 0usize;
                loop {
                    wait_until(|| s.generation.load(Ordering::Acquire) != seen || s.stop.load(Ordering::Acquire));
                    if s.stop.load(Ordering::Acquire) {
                        return;
                    }
                    seen = s.generation.load(Ordering::Acquire);
                    let f = unsafe { (*s.job.get()).unwrap() };
                    unsafe { (*f)(id) };
                    s.finished.fetch_add(1, Ordering::AcqRel);
                }
            }));
        }
        Pool { n, shared, handles }
    }

    pub fn run(&self, f: &(dyn Fn(usize) + Sync)) {
        if self.n == 1 {
            f(0);
            return;
        }
        // The pointer outlives this call only in the workers, which have finished with it before
        // this function returns.
        let p: Job = unsafe { std::mem::transmute::<&(dyn Fn(usize) + Sync), &'static (dyn Fn(usize) + Sync)>(f) };
        unsafe { *self.shared.job.get() = Some(p) };
        self.shared.finished.store(0, Ordering::Release);
        self.shared.generation.fetch_add(1, Ordering::AcqRel);
        f(0);
        let want = self.n - 1;
        wait_until(|| self.shared.finished.load(Ordering::Acquire) == want);
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        for h in self.handles.drain(..) {
            h.join().unwrap();
        }
    }
}

/// One value per index, written by at most one job at a time (each job writes only its own
/// indices), read after the jobs of the rule have ended.
struct Slots<T>(Vec<UnsafeCell<T>>);
unsafe impl<T: Send> Sync for Slots<T> {}
impl<T> Slots<T> {
    #[allow(clippy::mut_from_ref)]
    unsafe fn get(&self, i: usize) -> &mut T {
        &mut *self.0[i].get()
    }
}

// ---------------------------------------------------------------------------------------------

fn pairs(w: &World, n: usize, seed: u64) -> Vec<(usize, usize)> {
    let mut rng = Rng::new(seed);
    let cells = w.grid.cells() as u64;
    let mut v = Vec::new();
    while v.len() < n {
        let a = rng.below(cells) as usize;
        let b = rng.below(cells) as usize;
        if w.blocked[a] == 0 && w.blocked[b] == 0 && a != b {
            v.push((a, b));
        }
    }
    v
}

/// Water part: mean per tick over 1,200 ticks on the moving-water map, sorted pairing.
fn water_part(g: Grid, p: &Params) -> (f64, u64) {
    let l = p.levels as usize;
    let (mut w, mut springs) = water::scenario(g, l);
    let start = w.water_total();
    let mut rule = Water::new(g.cells(), l);
    rule.sort_lists = true;
    for c in 0..g.cells() {
        if w.water[c] != 0 {
            rule.touch(&w, c);
        }
    }
    let sc = springs[0].col;
    rule.touch(&w, sc);
    let t = Instant::now();
    for tick in 0..WATER_TICKS {
        if tick % p.slow_update_interval == 0 {
            rule.update(&mut w, &mut springs);
        }
    }
    let ms = t.elapsed().as_secs_f64() * 1000.0 / WATER_TICKS as f64;
    let emitted: u64 = springs.iter().map(|s| s.emitted).sum();
    assert_eq!(w.water_total(), start + emitted, "volume kept");
    (ms, w.hash() ^ rule.moves)
}

/// Route part: searches per tick for `entities` entities with a new order every 15 s, and the
/// block rebuilds of 5 terrain changes per tick estimated from the build of the whole graph.
fn route_part(g: Grid, p: &Params, entities: usize) -> (f64, f64, u64, u64) {
    let w = terrain::hills(g, p.levels as usize, 7);
    let walk = Walk::new(&w);
    let t0 = Instant::now();
    let mut h = Hpa::new(&walk, &g, BLOCK);
    let build_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let blocks = g.width.div_ceil(BLOCK) * g.height.div_ceil(BLOCK);
    let rebuild = CHANGES_PER_TICK as f64 * build_ms / blocks as f64;
    // 15 s at 20 ticks per second: entities / 300 searches per tick.
    let per = |t: u32| (t as usize) * entities / 300;
    let total = per(TICKS);
    let ps = pairs(&w, total, 11);
    let (mut hash, mut found) = (FNV0, 0u64);
    let mut k = 0;
    let mut secs = 0f64;
    for tick in 0..TICKS {
        let n = per(tick + 1) - per(tick);
        let t = Instant::now();
        let mut costs = [0i64; 64];
        for c in costs.iter_mut().take(n) {
            let (a, b) = ps[k];
            k += 1;
            *c = h.run(&walk, &g, a, b, p.node_max, p.estimate_weight_percent as i64).unwrap_or(-1);
        }
        secs += t.elapsed().as_secs_f64();
        for &c in &costs[..n] {
            fnv(&mut hash, &c.to_le_bytes());
            if c >= 0 {
                found += 1;
            }
        }
    }
    (secs * 1000.0 / TICKS as f64, rebuild, hash, found)
}

/// Digs the 5 prisms of one tick, as `HX-19` scenario 4.
fn dig(w: &mut World, places: &[usize], rng: &mut Rng, changes: &mut Vec<GroundChange>, colchanges: &mut Vec<(usize, Column, Column)>) {
    let g = w.grid;
    changes.clear();
    colchanges.clear();
    let mut dug = 0;
    while dug < CHANGES_PER_TICK {
        let place = places[rng.below(places.len() as u64) as usize];
        let (pc, pr) = g.col_row(place);
        let (c, rr) = (pc + rng.below(7) as i32 - 3, pr + rng.below(7) as i32 - 3);
        if c < 0 || rr < 0 || c >= g.width as i32 || rr >= g.height as i32 {
            continue;
        }
        let cell = rr as usize * g.width + c as usize;
        let gr = w.ground(cell);
        if gr < 3 {
            continue;
        }
        let old = Column::of(w, cell);
        w.solid[cell] &= !(1u16 << (gr - 1));
        changes.push(GroundChange { cell: cell as u32, old: gr as i8, new: w.ground(cell) as i8 });
        colchanges.push((cell, old, Column::of(w, cell)));
        dug += 1;
    }
}

/// Digging places: the starting cell of the first entity of group 3k, k = 0 to 39.
fn places(pop: &Population) -> Vec<usize> {
    (0..40u16)
        .map(|k| pop.units.iter().find(|u| u.group == 3 * k).expect("group").cell as usize)
        .collect()
}

pub struct Hashes {
    pub sight: u64,
    pub targets: u64,
    pub fog: u64,
    pub blast: u64,
    pub targets_found: u64,
}

/// The unit simulation with the fast methods, sight and targets as jobs on `pool`. Returns the
/// per-tick times of targets, sight, fog memory and blast query, the hashes and the observers
/// computed per tick.
fn units_fast(g: Grid, p: &Params, entities: usize, pool: &Pool, threads: usize) -> ([f64; 4], Hashes, f64) {
    let mut w = terrain::hills(g, p.levels as usize, 7);
    let mut pop = Population::mix(&w, 21, entities);
    let n_units = pop.units.len();
    let cells = g.cells();
    let (wd, ht) = (g.width as i32, g.height as i32);
    let places = places(&pop);
    let mut dig_rng = Rng::new(41);
    let mut blast_rng = Rng::new(31);
    let mut blocks = Blocks::new(g.width, g.height, &pop.units);
    let mut main_tables = SightTables::new(Shape::Hex, 26);
    let deltas = main_tables.deltas(g.width);
    let mut sc = SightChange::new(&w, &mut main_tables, &deltas, &pop.units, PLAYERS);
    let tables = Slots((0..threads).map(|_| UnsafeCell::new(main_tables.clone())).collect());
    let slots: Slots<(Vec<u32>, Read)> = Slots((0..n_units).map(|_| UnsafeCell::new((Vec::new(), Read::default()))).collect());
    let out: Slots<u32> = Slots((0..n_units).map(|_| UnsafeCell::new(targets::NONE)).collect());
    let mut ff = FogFast::new(PLAYERS, cells);
    let mut seen_ever = vec![false; PLAYERS * cells];
    for &(pl, c) in &sc.entered {
        seen_ever[pl as usize * cells + c as usize] = true;
    }
    let (mut moved, mut changes, mut colchanges) = (Vec::new(), Vec::new(), Vec::new());
    let mut flags = vec![0u8; PLAYERS * cells];
    let mut blast_out = Vec::new();
    let (mut tt, mut ts, mut tf, mut tb) = (0f64, 0f64, 0f64, 0f64);
    let mut hs = Hashes { sight: FNV0, targets: FNV0, fog: FNV0, blast: FNV0, targets_found: 0 };
    let r0 = sc.recomputed;
    for tick in 0..TICKS {
        pop.walk(&w, tick, &mut moved);
        dig(&mut w, &places, &mut dig_rng, &mut changes, &mut colchanges);
        // Targets: list upkeep on one core, searches as jobs.
        let t = Instant::now();
        for &(i, _) in &moved {
            blocks.update(i, &pop.units[i as usize]);
        }
        {
            let next = AtomicUsize::new(0);
            let (units, blocks, out) = (&pop.units, &blocks, &out);
            pool.run(&|_id| loop {
                let s = next.fetch_add(TARGET_CHUNK, Ordering::Relaxed);
                if s >= n_units {
                    break;
                }
                for i in s..(s + TARGET_CHUNK).min(n_units) {
                    unsafe { *out.get(i) = targets::fast_one(units, blocks, i, wd, ht) };
                }
            });
        }
        tt += t.elapsed().as_secs_f64();
        // Sight on change: marking on one core, computing as jobs, counts on one core in
        // ascending observer identifier.
        let t = Instant::now();
        sc.mark_changes(&g, &main_tables, &deltas, &pop.units, &moved, &changes);
        let list = sc.take_dirty();
        {
            let next = AtomicUsize::new(0);
            let (units, surface, low, list, slots, tables, deltas) = (&pop.units, sc.surface(), sc.low(), &list, &slots, &tables, &deltas);
            let n = list.len();
            pool.run(&|id| {
                let tb = unsafe { tables.get(id) };
                loop {
                    let s = next.fetch_add(SIGHT_CHUNK, Ordering::Relaxed);
                    if s >= n {
                        break;
                    }
                    for k in s..(s + SIGHT_CHUNK).min(n) {
                        let i = list[k] as usize;
                        let slot = unsafe { slots.get(k) };
                        slot.0.clear();
                        slot.1 = tb.observe(&g, surface, low, deltas, units[i].cell as usize, units[i].r0 as i32, &mut slot.0);
                    }
                }
            });
        }
        for (k, &i) in list.iter().enumerate() {
            let slot = unsafe { slots.get(k) };
            let rd = slot.1;
            sc.apply(i as usize, &pop.units[i as usize], &mut slot.0, rd);
        }
        sc.give_back(list);
        ts += t.elapsed().as_secs_f64();
        // Fog memory, fast method.
        let t = Instant::now();
        for &(c, old, _) in &colchanges {
            for pl in 0..PLAYERS {
                if !sc.visible(pl, c) && seen_ever[pl * cells + c] {
                    ff.changed_unseen(pl, c, old);
                }
            }
        }
        for &(pl, c) in &sc.entered {
            ff.seen(pl as usize, c as usize);
        }
        tf += t.elapsed().as_secs_f64();
        // One blast query.
        let bc = blast_rng.below(cells as u64) as usize;
        let (col, row) = g.col_row(bc);
        let t = Instant::now();
        targets::blast_fast(&pop.units, &blocks, col, row, 70, wd, ht, &mut blast_out);
        tb += t.elapsed().as_secs_f64();
        // Hashes, not timed.
        for i in 0..n_units {
            let x = unsafe { *out.get(i) };
            fnv(&mut hs.targets, &x.to_le_bytes());
            if x != targets::NONE {
                hs.targets_found += 1;
            }
        }
        for (f, &x) in flags.iter_mut().zip(sc.counts.iter()) {
            *f = (x > 0) as u8;
        }
        fnv(&mut hs.sight, &flags);
        for &x in &blast_out {
            fnv(&mut hs.blast, &x.to_le_bytes());
        }
        fnv(&mut hs.blast, &[0xff]);
        for &(pl, c) in &sc.entered {
            seen_ever[pl as usize * cells + c as usize] = true;
        }
    }
    for pl in 0..PLAYERS {
        for c in 0..cells {
            if seen_ever[pl * cells + c] {
                fnv(&mut hs.fog, &ff.view(&w, pl, c).bytes());
            }
        }
    }
    let n = TICKS as f64;
    let recomputed = (sc.recomputed - r0) as f64 / n;
    ([tt * 1000.0 / n, ts * 1000.0 / n, tf * 1000.0 / n, tb * 1000.0 / n], hs, recomputed)
}

/// The same simulation with the direct methods on one core: every observer computed in full,
/// every pair of entities compared, full fog copies, every entity tested by the blast query.
fn units_direct(g: Grid, p: &Params, entities: usize) -> Hashes {
    let mut w = terrain::hills(g, p.levels as usize, 7);
    let mut pop = Population::mix(&w, 21, entities);
    let cells = g.cells();
    let places = places(&pop);
    let mut dig_rng = Rng::new(41);
    let mut blast_rng = Rng::new(31);
    let mut tables = SightTables::new(Shape::Hex, 26);
    let obs = |pop: &Population| -> Vec<Observer> {
        pop.units.iter().map(|u| Observer { cell: u.cell as usize, player: u.player, r0: u.r0 as i32 }).collect()
    };
    let mut seen = Vec::new();
    tables.compute(&w, &obs(&pop), PLAYERS, &mut seen);
    let mut fd = FogDirect::new(PLAYERS, cells);
    let mut seen_ever = vec![false; PLAYERS * cells];
    for (k, &s) in seen.iter().enumerate() {
        if s != 0 {
            fd.write(k / cells, k % cells, Column::of(&w, k % cells));
            seen_ever[k] = true;
        }
    }
    let mut prev = seen.clone();
    let (mut moved, mut changes, mut colchanges) = (Vec::new(), Vec::new(), Vec::new());
    let (mut out, mut blast_out) = (Vec::new(), Vec::new());
    let mut hs = Hashes { sight: FNV0, targets: FNV0, fog: FNV0, blast: FNV0, targets_found: 0 };
    for tick in 0..TICKS {
        pop.walk(&w, tick, &mut moved);
        dig(&mut w, &places, &mut dig_rng, &mut changes, &mut colchanges);
        targets::direct(&pop.units, &mut out);
        tables.compute(&w, &obs(&pop), PLAYERS, &mut seen);
        for &(c, _, new) in &colchanges {
            for pl in 0..PLAYERS {
                if seen[pl * cells + c] != 0 {
                    fd.write(pl, c, new);
                }
            }
        }
        for k in 0..PLAYERS * cells {
            if seen[k] != 0 && prev[k] == 0 {
                fd.write(k / cells, k % cells, Column::of(&w, k % cells));
            }
        }
        let bc = blast_rng.below(cells as u64) as usize;
        let (col, row) = g.col_row(bc);
        targets::blast_direct(&pop.units, col, row, 70, &mut blast_out);
        for &x in &out {
            fnv(&mut hs.targets, &x.to_le_bytes());
            if x != targets::NONE {
                hs.targets_found += 1;
            }
        }
        fnv(&mut hs.sight, &seen);
        for &x in &blast_out {
            fnv(&mut hs.blast, &x.to_le_bytes());
        }
        fnv(&mut hs.blast, &[0xff]);
        for k in 0..PLAYERS * cells {
            if seen[k] != 0 {
                seen_ever[k] = true;
            }
        }
        prev.copy_from_slice(&seen);
    }
    for pl in 0..PLAYERS {
        for c in 0..cells {
            if seen_ever[pl * cells + c] {
                fnv(&mut hs.fog, &fd.view(pl, c).bytes());
            }
        }
    }
    hs
}

/// `tickfit <side> <entities> <threads> <runs>`: one line per run with every part per tick,
/// the total and the hashes.
pub fn run(p: &Params, side: usize, entities: usize, threads: usize, runs: usize) {
    let g = Grid::new(Shape::Hex, side, side);
    for r in 0..runs {
        let (water_ms, water_hash) = water_part(g, p);
        let (route_ms, rebuild_ms, route_hash, routes_found) = route_part(g, p, entities);
        let pool = Pool::new(threads);
        let ([t_ms, s_ms, f_ms, b_ms], hs, recomputed) = units_fast(g, p, entities, &pool, threads);
        drop(pool);
        let total = water_ms + route_ms + rebuild_ms + t_ms + s_ms + f_ms + b_ms;
        println!(
            "tickfit side={} entities={} threads={} run={} total_ms={:.4} water_ms={:.4} routes_ms={:.4} rebuild_ms={:.4} sight_ms={:.4} targets_ms={:.4} fog_ms={:.5} blast_ms={:.5} recomputed_per_tick={:.1} targets_found={} routes_found={} sight_hash={:016x} targets_hash={:016x} fog_hash={:016x} blast_hash={:016x} water_hash={:016x} route_hash={:016x}",
            side, entities, threads, r, total, water_ms, route_ms, rebuild_ms, s_ms, t_ms, f_ms, b_ms, recomputed, hs.targets_found, routes_found, hs.sight, hs.targets, hs.fog, hs.blast, water_hash, route_hash
        );
    }
}

/// `tickfit-direct <side> <entities>`: the hashes of the direct methods on one core.
pub fn run_direct(p: &Params, side: usize, entities: usize) {
    let g = Grid::new(Shape::Hex, side, side);
    let hs = units_direct(g, p, entities);
    println!(
        "direct side={} entities={} targets_found={} sight_hash={:016x} targets_hash={:016x} fog_hash={:016x} blast_hash={:016x}",
        side, entities, hs.targets_found, hs.sight, hs.targets, hs.fog, hs.blast
    );
}
