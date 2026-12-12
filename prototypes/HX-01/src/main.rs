//! Timing binary of task HX-01. Usage: `hx-01 <scenario> <shape> <side> <runs>` with scenario
//! one of water, routes, sight, memory, determinism and shape one of square, hex. Task HX-21
//! adds `tickfit` and `tickfit-direct` (`src/tickfit.rs`).
use hx_01_hex_vs_square::grid::{Grid, Shape};
use hx_01_hex_vs_square::params::Params;
use hx_01_hex_vs_square::path::Search;
use hx_01_hex_vs_square::rng::Rng;
use hx_01_hex_vs_square::sight::{self, Observer};
use hx_01_hex_vs_square::sight2::SightTables;
use hx_01_hex_vs_square::path2::Walk;
use hx_01_hex_vs_square::hpa::Hpa;
use hx_01_hex_vs_square::terrain::{self, World};
use hx_01_hex_vs_square::water::{self, Water};
use hx_01_hex_vs_square::fog::{Column, FogDirect, FogFast};
use hx_01_hex_vs_square::rng::fnv;
use hx_01_hex_vs_square::sight3::{GroundChange, SightChange};
use hx_01_hex_vs_square::targets::{self, Blocks, NONE};
use hx_01_hex_vs_square::units::{Population, PLAYERS};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

mod tickfit;

/// Counts the bytes allocated by the binary, so that task HX-19 can report the bytes of a
/// structure: the growth of the count while the structure is cloned.
struct Counting;
static ALLOCATED: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = System.alloc(l);
        if !p.is_null() {
            ALLOCATED.fetch_add(l.size(), Ordering::Relaxed);
        }
        p
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let p = System.alloc_zeroed(l);
        if !p.is_null() {
            ALLOCATED.fetch_add(l.size(), Ordering::Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l);
        ALLOCATED.fetch_sub(l.size(), Ordering::Relaxed);
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let q = System.realloc(p, l, n);
        if !q.is_null() {
            ALLOCATED.fetch_sub(l.size(), Ordering::Relaxed);
            ALLOCATED.fetch_add(n, Ordering::Relaxed);
        }
        q
    }
}
#[global_allocator]
static GLOBAL: Counting = Counting;

fn bytes_of<T: Clone>(x: &T) -> usize {
    let before = ALLOCATED.load(Ordering::Relaxed);
    let c = x.clone();
    let b = ALLOCATED.load(Ordering::Relaxed) - before;
    drop(c);
    b
}

/// Reads `value = "N"` of entry `[id]` from `spec/params.toml`.
fn param(text: &str, id: &str) -> i64 {
    let head = format!("[{}]", id);
    let at = text.find(&head).unwrap_or_else(|| panic!("no entry {}", id));
    let rest = &text[at..];
    let v = rest.find("value = \"").unwrap() + 9;
    let end = rest[v..].find('"').unwrap();
    rest[v..v + end].parse().unwrap()
}

fn params() -> Params {
    let text = std::fs::read_to_string("../../spec/params.toml").expect("spec/params.toml");
    Params {
        node_max: param(&text, "unit.route.node_max") as u32,
        estimate_weight_percent: param(&text, "unit.route.estimate_weight_percent") as u32,
        slow_update_interval: param(&text, "sim.slow_update.interval") as u32,
        // terrain.level.count is a formula: levels from terrain.level.min to terrain.level.max.
        levels: (param(&text, "terrain.level.max") - param(&text, "terrain.level.min") + 1) as u32,
    }
}

const TICKS: u32 = 1200;

fn run_water(g: Grid, p: &Params) -> (f64, u64, u64) {
    let l = p.levels as usize;
    let (mut w, mut springs) = water::scenario(g, l);
    let start = w.water_total();
    let mut rule = Water::new(g.cells(), l);
    for c in 0..g.cells() {
        if w.water[c] != 0 {
            rule.touch(&w, c);
        }
    }
    let spring_cell = springs[0].col;
    rule.touch(&w, spring_cell);
    let t = Instant::now();
    for tick in 0..TICKS {
        if tick % p.slow_update_interval == 0 {
            rule.update(&mut w, &mut springs);
        }
    }
    let ms = t.elapsed().as_secs_f64() * 1000.0 / TICKS as f64;
    let emitted: u64 = springs.iter().map(|s| s.emitted).sum();
    assert_eq!(w.water_total(), start + emitted, "volume kept");
    (ms, rule.moves, w.hash() ^ rule.body_cubes)
}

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

fn run_routes(g: Grid, p: &Params) -> (f64, u64, u64) {
    let w = terrain::hills(g, p.levels as usize, 7);
    let ps = pairs(&w, 1000, 11);
    let mut s = Search::new(g.cells());
    let mut reached = 0u64;
    let mut h = 0u64;
    let t = Instant::now();
    for &(a, b) in &ps {
        let f = s.run(&w, a, b, p.node_max, p.estimate_weight_percent as i64);
        if f.reached {
            reached += 1;
        }
        h = h.wrapping_mul(31).wrapping_add(f.cost as u64);
    }
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    eprintln!("  routes reached {} of 1000, places closed {}", reached, s.closed_total);
    (ms, reached, h ^ s.closed_total)
}

fn run_sight(g: Grid, p: &Params) -> (f64, u64, u64) {
    let w = terrain::hills(g, p.levels as usize, 7);
    let mut rng = Rng::new(13);
    let radii = [5, 6, 7, 8, 10];
    let obs: Vec<Observer> = (0..2000)
        .map(|i| Observer {
            cell: rng.below(g.cells() as u64) as usize,
            player: (i % 8) as u8,
            r0: radii[rng.below(5) as usize],
        })
        .collect();
    let mut seen = Vec::new();
    let t = Instant::now();
    let tests = sight::compute(&w, &obs, 8, &mut seen);
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    let visible: u64 = seen.iter().map(|&s| s as u64).sum();
    eprintln!("  sight tests {}, visible cell marks {}", tests, visible);
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    hx_01_hex_vs_square::rng::fnv(&mut h, &seen);
    (ms, tests, h)
}

fn run_routes2(g: Grid, p: &Params) -> (f64, u64, u64) {
    let w = terrain::hills(g, p.levels as usize, 7);
    let ps = pairs(&w, 1000, 11);
    let t0 = Instant::now();
    let mut s = Walk::new(&w);
    let build = t0.elapsed().as_secs_f64() * 1000.0;
    let mut reached = 0u64;
    let mut h = 0u64;
    let t = Instant::now();
    for &(a, b) in &ps {
        if let Some(c) = s.run(&g, a, b, p.node_max, p.estimate_weight_percent as i64) {
            reached += 1;
            h = h.wrapping_mul(31).wrapping_add(c as u64);
        }
    }
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    eprintln!("  routes2 reached {} of 1000, refused by area {}, places closed {}, area build {:.2} ms", reached, s.refused, s.closed_total, build);
    (ms, reached, h ^ s.closed_total)
}

fn run_hpa(g: Grid, p: &Params) -> (f64, u64, u64) {
    let w = terrain::hills(g, p.levels as usize, 7);
    let ps = pairs(&w, 1000, 11);
    let walk = Walk::new(&w);
    let t0 = Instant::now();
    let mut h = Hpa::new(&walk, &g, 16);
    let build = t0.elapsed().as_secs_f64() * 1000.0;
    let blocks = (g.width / 16) * (g.height / 16);
    let mut flat = Walk::new(&w);
    let mut reached = 0u64;
    let mut hash = 0u64;
    let mut costs = Vec::new();
    let t = Instant::now();
    for &(a, b) in &ps {
        let c = h.run(&walk, &g, a, b, p.node_max, p.estimate_weight_percent as i64);
        if let Some(c) = c {
            reached += 1;
            hash = hash.wrapping_mul(31).wrapping_add(c as u64);
        }
        costs.push(c);
    }
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    // Route quality against the flat search with no node limit and an exact estimate.
    let (mut both, mut ratio_sum, mut worst, mut flat_found) = (0u64, 0f64, 0f64, 0u64);
    for (k, &(a, b)) in ps.iter().enumerate() {
        if let Some(f) = flat.run(&g, a, b, u32::MAX, 100) {
            flat_found += 1;
            if let Some(c) = costs[k] {
                both += 1;
                let r = c as f64 / f as f64;
                ratio_sum += r;
                if r > worst { worst = r; }
            }
        }
    }
    eprintln!("  hpa nodes {}, build {:.1} ms ({:.4} ms per block), reached {} of 1000 (fastest route exists for {}), route time / fastest: mean {:.4}, worst {:.4}, local places closed {}, graph nodes closed {}, route cells {}, stored route cells {}",
        h.node_count(), build, build / blocks as f64, reached, flat_found, ratio_sum / both as f64, worst, h.local_closed, h.graph_closed, h.route_cells, h.pool_len());
    (ms, reached, hash)
}

fn observers(g: Grid) -> Vec<Observer> {
    let mut rng = Rng::new(13);
    let radii = [5, 6, 7, 8, 10];
    (0..2000)
        .map(|i| Observer {
            cell: rng.below(g.cells() as u64) as usize,
            player: (i % 8) as u8,
            r0: radii[rng.below(5) as usize],
        })
        .collect()
}

fn run_sight2(g: Grid, p: &Params) -> (f64, u64, u64) {
    let w = terrain::hills(g, p.levels as usize, 7);
    let obs = observers(g);
    let t0 = Instant::now();
    let mut tables = SightTables::new(g.shape, 26);
    let build = t0.elapsed().as_secs_f64() * 1000.0;
    let mut seen = Vec::new();
    let t = Instant::now();
    let examined = tables.compute(&w, &obs, 8, &mut seen);
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    // Agreement with the exact walk of every line (measurement 1).
    let mut exact = Vec::new();
    sight::compute(&w, &obs, 8, &mut exact);
    let differ = seen.iter().zip(exact.iter()).filter(|(a, b)| a != b).count();
    let visible: u64 = seen.iter().map(|&s| s as u64).sum();
    let visible_exact: u64 = exact.iter().map(|&s| s as u64).sum();
    eprintln!("  sight2 cells examined {}, visible marks {} (exact walk {}), marks that differ {}, table build {:.2} ms", examined, visible, visible_exact, differ, build);
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    hx_01_hex_vs_square::rng::fnv(&mut h, &seen);
    (ms, examined, h)
}

// ---------------------------------------------------------------------------------------------
// Task HX-19 (`docs/measurements/hex-speed-gaps.md`). Hex grid only.

const HX19_TICKS: u32 = 200;

/// Scenario 1: targets and blast queries. Prints one line per run.
fn run_targets(g: Grid, p: &Params, r: usize) {
    let w = terrain::hills(g, p.levels as usize, 7);
    let mut pop = Population::new(&w, 21);
    let mut blocks = Blocks::new(g.width, g.height, &pop.units);
    let (wd, ht) = (g.width as i32, g.height as i32);
    let mut moved = Vec::new();
    let (mut od, mut of) = (Vec::new(), Vec::new());
    let (mut td, mut tf) = (0f64, 0f64);
    let (mut hd, mut hf) = (0xcbf2_9ce4_8422_2325u64, 0xcbf2_9ce4_8422_2325u64);
    let mut found = 0u64;
    for tick in 0..HX19_TICKS {
        pop.walk(&w, tick, &mut moved);
        let t = Instant::now();
        targets::direct(&pop.units, &mut od);
        td += t.elapsed().as_secs_f64();
        let t = Instant::now();
        for &(i, _) in &moved {
            blocks.update(i, &pop.units[i as usize]);
        }
        targets::fast(&pop.units, &blocks, wd, ht, &mut of);
        tf += t.elapsed().as_secs_f64();
        for &x in &od {
            fnv(&mut hd, &x.to_le_bytes());
            if x != NONE {
                found += 1;
            }
        }
        for &x in &of {
            fnv(&mut hf, &x.to_le_bytes());
        }
    }
    // Blast queries at 1,000 random cells, radius 7 cell widths.
    let mut rng = Rng::new(31);
    let centres: Vec<(i32, i32)> = (0..1000)
        .map(|_| {
            let c = rng.below(g.cells() as u64) as usize;
            let (col, row) = g.col_row(c);
            (col, row)
        })
        .collect();
    let mut out = Vec::new();
    let (mut bd, mut bf) = (0xcbf2_9ce4_8422_2325u64, 0xcbf2_9ce4_8422_2325u64);
    let mut hits = 0u64;
    let t = Instant::now();
    for &(col, row) in &centres {
        targets::blast_direct(&pop.units, col, row, 70, &mut out);
        for &x in &out {
            fnv(&mut bd, &x.to_le_bytes());
        }
        fnv(&mut bd, &[0xff]);
        hits += out.len() as u64;
    }
    let bdt = t.elapsed().as_secs_f64();
    let t = Instant::now();
    for &(col, row) in &centres {
        targets::blast_fast(&pop.units, &blocks, col, row, 70, wd, ht, &mut out);
        for &x in &out {
            fnv(&mut bf, &x.to_le_bytes());
        }
        fnv(&mut bf, &[0xff]);
    }
    let bft = t.elapsed().as_secs_f64();
    let n = HX19_TICKS as f64;
    println!(
        "targets run {} direct_tick_ms={:.4} fast_tick_ms={:.4} hash_direct={:016x} hash_fast={:016x} targets_found={} blast_direct_query_ms={:.5} blast_fast_query_ms={:.5} blast_hash_direct={:016x} blast_hash_fast={:016x} blast_units_found={}",
        r, td * 1000.0 / n, tf * 1000.0 / n, hd, hf, found, bdt, bft, bd, bf, hits
    );
}

/// Scenarios 4 and 2: sight on change and fog memory, in one run of 200 ticks with walking and
/// digging. Prints one line per run.
fn run_sight_fog(g: Grid, p: &Params, r: usize) {
    let mut w = terrain::hills(g, p.levels as usize, 7);
    let mut pop = Population::new(&w, 21);
    let cells = g.cells();
    // 40 digging places: the starting cell of the first unit of every third group.
    let places: Vec<usize> = (0..40).map(|k| pop.units[k * 3 * 20].cell as usize).collect();
    let mut rng = Rng::new(41);
    let mut td_tables = SightTables::new(Shape::Hex, 26);
    let mut tf_tables = SightTables::new(Shape::Hex, 26);
    let deltas = tf_tables.deltas(g.width);
    let mut sc = SightChange::new(&w, &mut tf_tables, &deltas, &pop.units, PLAYERS);
    let mut fd = FogDirect::new(PLAYERS, cells);
    let mut ff = FogFast::new(PLAYERS, cells);
    let mut seen_ever = vec![false; PLAYERS * cells];
    for &(pl, c) in &sc.entered {
        fd.write(pl as usize, c as usize, Column::of(&w, c as usize));
        seen_ever[pl as usize * cells + c as usize] = true;
    }
    let mut seen = Vec::new();
    let mut moved = Vec::new();
    let mut changes: Vec<GroundChange> = Vec::new();
    let mut colchanges: Vec<(usize, Column, Column)> = Vec::new();
    let (mut tsd, mut tsf, mut tfd, mut tff) = (0f64, 0f64, 0f64, 0f64);
    let (mut hsd, mut hsf) = (0xcbf2_9ce4_8422_2325u64, 0xcbf2_9ce4_8422_2325u64);
    let mut flags = vec![0u8; PLAYERS * cells];
    let mut entered_total = 0u64;
    let r0 = sc.recomputed;
    for tick in 0..HX19_TICKS {
        pop.walk(&w, tick, &mut moved);
        changes.clear();
        colchanges.clear();
        let mut dug = 0;
        while dug < 5 {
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
            let old = Column::of(&w, cell);
            w.solid[cell] &= !(1u16 << (gr - 1));
            changes.push(GroundChange { cell: cell as u32, old: gr as i8, new: w.ground(cell) as i8 });
            colchanges.push((cell, old, Column::of(&w, cell)));
            dug += 1;
        }
        // Scenario 4, direct: every observer computed in full.
        let obs: Vec<Observer> = pop.units.iter().map(|u| Observer { cell: u.cell as usize, player: u.player, r0: u.r0 as i32 }).collect();
        let t = Instant::now();
        td_tables.compute(&w, &obs, PLAYERS, &mut seen);
        tsd += t.elapsed().as_secs_f64();
        // Scenario 4, fast: only observers whose inputs changed.
        let t = Instant::now();
        sc.tick(&g, &mut tf_tables, &deltas, &pop.units, &moved, &changes);
        tsf += t.elapsed().as_secs_f64();
        fnv(&mut hsd, &seen);
        for (f, &x) in flags.iter_mut().zip(sc.counts.iter()) {
            *f = (x > 0) as u8;
        }
        fnv(&mut hsf, &flags);
        // Scenario 2, direct: full copies.
        let t = Instant::now();
        for &(c, _, new) in &colchanges {
            for pl in 0..PLAYERS {
                if sc.visible(pl, c) {
                    fd.write(pl, c, new);
                }
            }
        }
        for &(pl, c) in &sc.entered {
            fd.write(pl as usize, c as usize, Column::of(&w, c as usize));
        }
        tfd += t.elapsed().as_secs_f64();
        // Scenario 2, fast: changes only.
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
        tff += t.elapsed().as_secs_f64();
        entered_total += sc.entered.len() as u64;
        for &(pl, c) in &sc.entered {
            seen_ever[pl as usize * cells + c as usize] = true;
        }
    }
    let (mut hfd, mut hff) = (0xcbf2_9ce4_8422_2325u64, 0xcbf2_9ce4_8422_2325u64);
    let mut seen_cells = 0u64;
    for pl in 0..PLAYERS {
        for c in 0..cells {
            if seen_ever[pl * cells + c] {
                seen_cells += 1;
                fnv(&mut hfd, &fd.view(pl, c).bytes());
                fnv(&mut hff, &ff.view(&w, pl, c).bytes());
            }
        }
    }
    let n = HX19_TICKS as f64;
    println!(
        "sightfog run {} sight_direct_tick_ms={:.4} sight_fast_tick_ms={:.4} sight_hash_direct={:016x} sight_hash_fast={:016x} recomputed_per_tick={:.1} sight_fast_bytes={} fog_direct_tick_ms={:.5} fog_fast_tick_ms={:.5} fog_hash_direct={:016x} fog_hash_fast={:016x} fog_direct_bytes={} fog_fast_bytes={} fog_entries={} entered_per_tick={:.1} seen_cells={}",
        r, tsd * 1000.0 / n, tsf * 1000.0 / n, hsd, hsf, (sc.recomputed - r0) as f64 / n, sc.bytes(),
        tfd * 1000.0 / n, tff * 1000.0 / n, hfd, hff, bytes_of(&fd), bytes_of(&ff), ff.entries(), entered_total as f64 / n, seen_cells
    );
}

/// Scenario 3: still water, and the identity check on the moving-water map.
fn run_still_water(g: Grid, p: &Params, r: usize) {
    let l = p.levels as usize;
    let run = |still: bool, direct: bool| -> (f64, u64, u64) {
        let (mut w, mut springs) = if still { water::still_scenario(g, l) } else { water::scenario(g, l) };
        let start = w.water_total();
        let mut rule = Water::new(g.cells(), l);
        for c in 0..g.cells() {
            if w.water[c] != 0 {
                rule.touch(&w, c);
            }
        }
        let sc = springs[0].col;
        rule.touch(&w, sc);
        rule.update(&mut w, &mut springs);
        let mut total = 0f64;
        for tick in 0..TICKS {
            if tick % p.slow_update_interval == 0 {
                let t = Instant::now();
                if direct {
                    rule.touch_all_water(&w);
                }
                rule.update(&mut w, &mut springs);
                total += t.elapsed().as_secs_f64();
            }
        }
        let emitted: u64 = springs.iter().map(|s| s.emitted).sum();
        assert_eq!(w.water_total(), start + emitted, "volume kept");
        (total * 1000.0 / TICKS as f64, rule.moves, w.hash())
    };
    let (sd, md, hd) = run(true, true);
    let (sf, mf, hf) = run(true, false);
    let (_, mmd, hmd) = run(false, true);
    let (_, mmf, hmf) = run(false, false);
    println!(
        "stillwater run {} direct_tick_ms={:.4} fast_tick_ms={:.4} hash_direct={:016x} hash_fast={:016x} moves_direct={} moves_fast={} moving_hash_direct={:016x} moving_hash_fast={:016x} moving_moves_direct={} moving_moves_fast={}",
        r, sd, sf, hd, hf, md, mf, hmd, hmf, mmd, mmf
    );
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let p = params();
    // Task HX-21: `tickfit <side> <entities> <threads> <runs>`, `tickfit-direct <side> <entities>`.
    if a[1] == "tickfit" {
        let n = |k: usize| a[k].parse::<usize>().unwrap();
        tickfit::run(&p, n(2), n(3), n(4), n(5));
        return;
    }
    if a[1] == "tickfit-direct" {
        let n = |k: usize| a[k].parse::<usize>().unwrap();
        tickfit::run_direct(&p, n(2), n(3));
        return;
    }
    let shape = if a[2] == "hex" { Shape::Hex } else { Shape::Square };
    let side: usize = a[3].parse().unwrap();
    let runs: usize = a[4].parse().unwrap();
    let g = Grid::new(shape, side, side);
    match a[1].as_str() {
        "targets" | "sightfog" | "stillwater" => {
            assert!(shape == Shape::Hex, "task HX-19 measures hex cells only");
            for r in 0..runs {
                match a[1].as_str() {
                    "targets" => run_targets(g, &p, r),
                    "sightfog" => run_sight_fog(g, &p, r),
                    _ => run_still_water(g, &p, r),
                }
            }
        }
        "memory" => {
            let w = World::new(g, p.levels as usize);
            // Terrain, water rule, bordered walk map and hierarchical search, per cell. The
            // stored routes and the graph of the hierarchical search are reported by `hpa`.
            let per_cell = w.bytes_per_cell() + Water::bytes_per_cell(p.levels as usize) + Walk::bytes_per_cell() + 32;
            let map = per_cell * g.cells();
            // A snapshot entry of a changed column: column index (4 bytes) plus its masks.
            let snap = 4 + w.bytes_per_cell();
            println!("memory {:?} {} bytes_per_cell {} map_bytes {} snapshot_bytes_per_changed_cell {}", shape, side, per_cell, map, snap);
        }
        name => {
            for r in 0..runs {
                let (ms, count, hash) = match name {
                    "water" => run_water(g, &p),
                    "routes" => run_routes(g, &p),
                    "sight" => run_sight(g, &p),
                    "routes2" => run_routes2(g, &p),
                    "hpa" => run_hpa(g, &p),
                    "sight2" => run_sight2(g, &p),
                    _ => panic!("scenario"),
                };
                println!("{} {:?} {} run {} ms {:.4} count {} hash {:016x}", name, shape, side, r, ms, count, hash);
            }
        }
    }
}
