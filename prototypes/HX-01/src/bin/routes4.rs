//! Timing binary of task HX-25: exact route search over an overlay of blocks with landmark
//! estimates (`src/alt.rs`) on hexagonal cells (`docs/measurements/hex-routes-fast.md`).
//! Usage, from `prototypes/HX-01`: `routes4 <scenario> <block side> <runs> [options]`, with
//! scenario one of
//! - `check`: exactness against Dijkstra's search of `src/path2.rs` (estimate weight 0) on the
//!   1,000 pairs of seed 11, after every tick of the terrain change scenario (25 pairs per
//!   tick) and after its last tick (all 1,000 pairs), and the area numbers against a labelling
//!   of the whole map;
//! - `search`: 1,000 searches of the pairs of seed 11 (threshold 2);
//! - `tick`: 200 terrain changes of seed 29, 5 per tick; the update of the overlay, the area
//!   numbers and the landmark values per tick (threshold 3);
//! - `after`: the 1,000 searches after the 200 terrain changes (information);
//! - `short`: 1,000 searches between cells at most 40 steps apart (seed 31, information);
//! - `tunnels`: exactness and time on the map with tunnels at two depths (`add_tunnels`),
//!   against Dijkstra's search over the same positions;
//! - `upper`: cost of building a second overlay level of blocks of `4 x side` cells from the
//!   first level (method point 3, information).
//! Options: `k=N` landmarks (default 16), `active=N` landmarks per search (default 4), `both`
//! (search from both ends), `search_routes` (cells of kept pairs by a search inside the block,
//! not from stored trees), `hex` (hex distance estimate only).
//! Map: `hills` of 512 x 512 cells, seed 7, levels read from `spec/params.toml`.
use hx_01_hex_vs_square::alt::Alt;
use hx_01_hex_vs_square::crp;
use hx_01_hex_vs_square::grid::{Grid, Shape};
use hx_01_hex_vs_square::lgraph::{self, LGraph, Reference};
use hx_01_hex_vs_square::path2::Walk;
use hx_01_hex_vs_square::rng::Rng;
use hx_01_hex_vs_square::terrain::{self, World};
use std::time::Instant;

const SIDE: usize = 512;

/// Reads `value = "N"` of entry `[id]` from `spec/params.toml`.
fn param(text: &str, id: &str) -> i64 {
    let head = format!("[{}]", id);
    let at = text.find(&head).unwrap_or_else(|| panic!("no entry {}", id));
    let rest = &text[at..];
    let v = rest.find("value = \"").unwrap() + 9;
    let end = rest[v..].find('"').unwrap();
    rest[v..v + end].parse().unwrap()
}

fn levels() -> usize {
    let text = std::fs::read_to_string("../../spec/params.toml").expect("spec/params.toml");
    (param(&text, "terrain.level.max") - param(&text, "terrain.level.min") + 1) as usize
}

/// The pairs of `src/main.rs` (`pairs`), same seed and order.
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

/// Pairs at most 40 steps apart (seed 31, as `routes3 short`).
fn short_pairs(w: &World) -> Vec<(usize, usize)> {
    let g = w.grid;
    let mut rng = Rng::new(31);
    let mut ps = Vec::new();
    while ps.len() < 1000 {
        let a = rng.below(g.cells() as u64) as usize;
        let b = rng.below(g.cells() as u64) as usize;
        if w.blocked[a] == 0 && w.blocked[b] == 0 && a != b && g.hex_steps(a, b) <= 40 {
            ps.push((a, b));
        }
    }
    ps
}

/// The terrain changes of `routes3`: (map cell, +1 or -1), at passable cells.
fn changes(w: &World, seed: u64) -> Vec<(usize, i8)> {
    let mut rng = Rng::new(seed);
    let mut v = Vec::new();
    while v.len() < 200 {
        let c = rng.below(w.grid.cells() as u64) as usize;
        let dz = if rng.below(2) == 0 { 1 } else { -1 };
        if w.blocked[c] == 0 {
            v.push((c, dz));
        }
    }
    v
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

struct Opt {
    k: usize,
    active: usize,
    both: bool,
    stored: bool,
    lm: bool,
    upper: usize,
}

fn parse(args: &[String]) -> Opt {
    let mut o = Opt { k: 16, active: 4, both: false, stored: true, lm: true, upper: 0 };
    for a in args {
        if let Some(v) = a.strip_prefix("k=") {
            o.k = v.parse().unwrap();
        } else if let Some(v) = a.strip_prefix("active=") {
            o.active = v.parse().unwrap();
        } else if let Some(v) = a.strip_prefix("upper=") {
            o.upper = v.parse().unwrap();
        } else if a == "both" {
            o.both = true;
        } else if a == "search_routes" {
            o.stored = false;
        } else if a == "hex" {
            o.lm = false;
        } else {
            panic!("option {}", a);
        }
    }
    o
}

fn make(lg: &LGraph, size: usize, o: &Opt) -> (Alt, f64) {
    let t = Instant::now();
    let mut a = Alt::new(lg, size, o.k);
    let build = ms(t);
    a.opt.active = o.active;
    a.opt.both = o.both;
    a.opt.stored_routes = o.stored;
    a.opt.landmarks = o.lm;
    if o.upper > 0 {
        let t = Instant::now();
        a.build_upper(o.upper);
        println!("upper_build_ms {:.1} upper_bytes {:?}", ms(t), a.upper_bytes());
    }
    (a, build)
}

fn label(o: &Opt, size: usize) -> String {
    format!(
        "size {} k {} active {} both {} stored_routes {} landmarks {} upper {}",
        size, o.k, o.active, o.both, o.stored, o.lm, o.upper
    )
}

/// Times the searches of `ps` (surface positions) and prints one line.
fn time_searches(name: &str, lg: &LGraph, a: &mut Alt, ps: &[(usize, usize)], o: &Opt, size: usize, run: usize) -> f64 {
    let mut route = Vec::new();
    let (c0, r0, p0, l0) = (a.closed, a.relaxed, a.pushes, a.local_searches);
    let (mut reached, mut hash, mut cells) = (0u64, 0u64, 0u64);
    let t = Instant::now();
    for &(x, y) in ps {
        if let Some(v) = a.run(lg, lg.surface(x), lg.surface(y), &mut route) {
            reached += 1;
            hash = hash.wrapping_mul(31).wrapping_add(v as u64);
            cells += route.len() as u64;
        }
    }
    let e = ms(t);
    let n = ps.len() as f64;
    println!(
        "{} {} run {} ms {:.3} reached {} hash {:016x} closed_per_search {:.1} relaxed_per_search {:.1} pushes_per_search {:.1} local_searches_per_search {:.2} route_cells {}",
        name,
        label(o, size),
        run,
        e,
        reached,
        hash,
        (a.closed - c0) as f64 / n,
        (a.relaxed - r0) as f64 / n,
        (a.pushes - p0) as f64 / n,
        (a.local_searches - l0) as f64 / n,
        cells
    );
    e
}

fn memory(a: &Alt, lg: &LGraph) {
    let (blocks, lm, areas, work) = a.bytes();
    println!(
        "memory overlay_bytes {} of_which_trees {} landmark_bytes {} area_bytes {} work_bytes {} graph_bytes {} boundary {} kept_pairs {}",
        blocks,
        a.pred_bytes(),
        lm,
        areas,
        work,
        lg.bytes(),
        a.data.iter().map(|d| d.bnd.iter().map(|&x| x as usize).sum::<usize>()).sum::<usize>(),
        a.data.iter().map(|d| d.adj.len()).sum::<usize>()
    );
}

/// Same partition of positions into areas as a labelling of the whole graph.
fn same_areas(lg: &LGraph, a: &Alt) -> bool {
    let full = lgraph::label_all(lg);
    let mut map: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
    let mut back: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
    for x in 0..full.len() {
        let (f, m) = (full[x], a.area(lg, x));
        if (f == 0) != (m == 0) {
            return false;
        }
        if f == 0 {
            continue;
        }
        if *map.entry(f).or_insert(m) != m || *back.entry(m).or_insert(f) != f {
            return false;
        }
    }
    true
}

fn check(g: Grid, w: &World, size: usize, o: &Opt) {
    let mut lg = LGraph::new(w);
    let mut dij = Walk::new(w);
    let mut refr = Reference::new(&lg);
    let ps = pairs(w, 1000, 11);
    let (mut a, _) = make(&lg, size, o);
    println!("check layers {} areas_equal_full_labelling {}", lg.layers, same_areas(&lg, &a));
    let mut route = Vec::new();
    let (mut equal, mut none, mut diff, mut bad, mut ref_diff) = (0, 0, 0, 0, 0);
    for &(x, y) in &ps {
        let (s, t) = (lg.surface(x), lg.surface(y));
        let v = a.run(&lg, s, t, &mut route);
        let d = dij.run(&g, x, y, u32::MAX, 0);
        if refr.run(&lg, s, t) != d {
            ref_diff += 1;
        }
        match (v, d) {
            (None, None) => none += 1,
            (Some(v), Some(d)) if v == d => {
                equal += 1;
                if lgraph::route_time(&lg, s, t, &route) != Some(v) {
                    bad += 1;
                }
            }
            _ => diff += 1,
        }
    }
    println!(
        "check searches {} equal {} both_unreachable {} different {} bad_route {} reference_differs_from_path2 {}",
        label(o, size),
        equal,
        none,
        diff,
        bad,
        ref_diff
    );
    // Terrain changes, 5 per tick; 25 pairs after every tick.
    let ch = changes(w, 29);
    let (mut te, mut td, mut tb, mut area_bad) = (0, 0, 0, 0);
    let mut cells = Vec::new();
    for (k, &(c, dz)) in ch.iter().enumerate() {
        cells.push(lg.change_surface(c, dz));
        crp::change_ground(&mut dij, &g, c, dz);
        if k % 5 != 4 {
            continue;
        }
        a.update(&lg, &cells);
        cells.clear();
        let tick = k / 5;
        crp::relabel(&mut dij);
        if !same_areas(&lg, &a) {
            area_bad += 1;
        }
        for j in 0..25 {
            let (x, y) = ps[(tick * 25 + j) % ps.len()];
            let (s, t) = (lg.surface(x), lg.surface(y));
            let v = a.run(&lg, s, t, &mut route);
            let d = dij.run(&g, x, y, u32::MAX, 0);
            if v == d {
                te += 1;
                if let Some(v) = v {
                    if lgraph::route_time(&lg, s, t, &route) != Some(v) {
                        tb += 1;
                    }
                }
            } else {
                td += 1;
            }
        }
    }
    println!("check per_tick {} equal {} different {} bad_route {} ticks_with_wrong_areas {}", label(o, size), te, td, tb, area_bad);
    let (mut e2, mut d2, mut b2) = (0, 0, 0);
    for &(x, y) in &ps {
        let (s, t) = (lg.surface(x), lg.surface(y));
        let v = a.run(&lg, s, t, &mut route);
        let d = dij.run(&g, x, y, u32::MAX, 0);
        if v == d {
            e2 += 1;
            if let Some(v) = v {
                if lgraph::route_time(&lg, s, t, &route) != Some(v) {
                    b2 += 1;
                }
            }
        } else {
            d2 += 1;
        }
    }
    println!("check after_changes {} equal {} different {} bad_route {}", label(o, size), e2, d2, b2);
}

fn search(w: &World, size: usize, run: usize, o: &Opt) {
    let lg = LGraph::new(w);
    let ps = pairs(w, 1000, 11);
    let (mut a, build) = make(&lg, size, o);
    time_searches("search", &lg, &mut a, &ps, o, size, run);
    println!("build_ms {:.1}", build);
    if run == 0 {
        memory(&a, &lg);
    }
}

fn short(w: &World, size: usize, run: usize, o: &Opt) {
    let lg = LGraph::new(w);
    let ps = short_pairs(w);
    let (mut a, _) = make(&lg, size, o);
    time_searches("short", &lg, &mut a, &ps, o, size, run);
}

fn tick(w: &World, size: usize, run: usize, o: &Opt) {
    let mut lg = LGraph::new(w);
    let (mut a, _) = make(&lg, size, o);
    let ch = changes(w, 29);
    let mut cells = Vec::new();
    let (mut total, mut worst, mut ticks, mut blocks) = (0.0, 0.0f64, 0, 0);
    let (p0, r0) = (a.propagated, a.relabels);
    for (k, &(c, dz)) in ch.iter().enumerate() {
        cells.push(lg.change_surface(c, dz));
        if k % 5 != 4 {
            continue;
        }
        let t = Instant::now();
        blocks += a.update(&lg, &cells);
        let e = ms(t);
        cells.clear();
        total += e;
        worst = worst.max(e);
        ticks += 1;
    }
    println!(
        "tick {} run {} ticks {} per_tick_ms {:.4} worst_tick_ms {:.4} blocks {} propagated_per_tick {:.1} upper_relabels {}",
        label(o, size),
        run,
        ticks,
        total / ticks as f64,
        worst,
        blocks,
        (a.propagated - p0) as f64 / ticks as f64,
        a.relabels - r0
    );
}

/// The parts of the update per tick, timed apart (information).
fn tick_parts(w: &World, size: usize, run: usize, o: &Opt) {
    let mut lg = LGraph::new(w);
    let (mut a, _) = make(&lg, size, o);
    let ch = changes(w, 29);
    let (mut t1, mut t2, mut t3, mut t4, mut t5, mut ticks) = (0.0, 0.0, 0.0, 0.0, 0.0, 0);
    let mut cells = Vec::new();
    for (k, &(c, dz)) in ch.iter().enumerate() {
        cells.push(lg.change_surface(c, dz));
        if k % 5 != 4 {
            continue;
        }
        let t = Instant::now();
        let (blocks, slots, cc) = a.update_blocks(&lg, &cells);
        t1 += ms(t);
        let t = Instant::now();
        a.update_upper(&blocks, &slots);
        t5 += ms(t);
        let t = Instant::now();
        a.update_areas(&blocks, &slots, &cc);
        t2 += ms(t);
        let t = Instant::now();
        a.update_landmarks(&blocks, &slots);
        t3 += ms(t);
        let t = Instant::now();
        a.relabel_all();
        t4 += ms(t);
        cells.clear();
        ticks += 1;
    }
    let n = ticks as f64;
    println!(
        "tick_parts {} run {} blocks_ms {:.4} second_level_ms {:.4} areas_ms {:.4} landmarks_ms {:.4} full_upper_relabel_ms {:.4}",
        label(o, size),
        run,
        t1 / n,
        t5 / n,
        t2 / n,
        t3 / n,
        t4 / n
    );
}

fn after(w: &World, size: usize, run: usize, o: &Opt) {
    let mut lg = LGraph::new(w);
    let ps = pairs(w, 1000, 11);
    let (mut a, _) = make(&lg, size, o);
    let ch = changes(w, 29);
    let mut cells = Vec::new();
    for (k, &(c, dz)) in ch.iter().enumerate() {
        cells.push(lg.change_surface(c, dz));
        if k % 5 == 4 {
            a.update(&lg, &cells);
            cells.clear();
        }
    }
    time_searches("after", &lg, &mut a, &ps, o, size, run);
}

/// Random position pairs of the tunnel map with at least one end under ground (seed 37).
fn tunnel_pairs(lg: &LGraph, n: usize) -> Vec<(usize, usize)> {
    let mut rng = Rng::new(37);
    let m = lg.layers * lg.n;
    let under: Vec<usize> = (lg.n..m).filter(|&x| lg.z[x] != lgraph::NO).collect();
    let all: Vec<usize> = (0..m).filter(|&x| lg.z[x] != lgraph::NO).collect();
    let mut v = Vec::new();
    while v.len() < n {
        let a = under[rng.below(under.len() as u64) as usize];
        let b = all[rng.below(all.len() as u64) as usize];
        if a != b {
            v.push((a, b));
        }
    }
    v
}

fn tunnels(w: &World, size: usize, runs: usize, o: &Opt) {
    let mut wt = World::new(w.grid, w.levels);
    wt.solid = w.solid.clone();
    wt.water = w.water.clone();
    wt.blocked = w.blocked.clone();
    lgraph::add_tunnels(&mut wt);
    let lg = LGraph::new(&wt);
    let surface_only = LGraph::new(w);
    let under = (lg.n..lg.layers * lg.n).filter(|&x| lg.z[x] != lgraph::NO).count();
    let (mut a, _) = make(&lg, size, o);
    let mut refr = Reference::new(&lg);
    let mut route = Vec::new();
    // Surface pairs of seed 11, and pairs with an end under ground.
    let sp: Vec<(usize, usize)> = pairs(&wt, 1000, 11).iter().map(|&(x, y)| (lg.surface(x), lg.surface(y))).collect();
    let tp = tunnel_pairs(&lg, 1000);
    let mut faster = 0;
    let mut r0 = Reference::new(&surface_only);
    for (name, list) in [("surface_pairs", &sp), ("underground_pairs", &tp)] {
        let (mut eq, mut none, mut diff, mut bad) = (0, 0, 0, 0);
        for &(s, t) in list.iter() {
            let v = a.run(&lg, s, t, &mut route);
            let d = refr.run(&lg, s, t);
            match (v, d) {
                (None, None) => none += 1,
                (Some(v), Some(d)) if v == d => {
                    eq += 1;
                    if lgraph::route_time(&lg, s, t, &route) != Some(v) {
                        bad += 1;
                    }
                }
                _ => diff += 1,
            }
            if name == "surface_pairs" {
                if let (Some(d), Some(d0)) = (d, r0.run(&surface_only, s, t)) {
                    if d < d0 {
                        faster += 1;
                    }
                }
            }
        }
        println!(
            "tunnels check {} {} layers {} underground_positions {} equal {} both_unreachable {} different {} bad_route {}",
            name,
            label(o, size),
            lg.layers,
            under,
            eq,
            none,
            diff,
            bad
        );
    }
    println!("tunnels surface_pairs_faster_than_without_tunnels {}", faster);
    for run in 0..runs {
        for (name, list) in [("surface_pairs", &sp), ("underground_pairs", &tp)] {
            let t = Instant::now();
            let c0 = a.closed;
            for &(s, t2) in list.iter() {
                a.run(&lg, s, t2, &mut route);
            }
            println!(
                "tunnels time {} {} run {} ms {:.3} closed_per_search {:.1}",
                name,
                label(o, size),
                run,
                ms(t),
                (a.closed - c0) as f64 / list.len() as f64
            );
        }
    }
    memory(&a, &lg);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let size: usize = a[2].parse().unwrap();
    let runs: usize = a[3].parse().unwrap();
    let o = parse(&a[4..]);
    let g = Grid::new(Shape::Hex, SIDE, SIDE);
    let w = terrain::hills(g, levels(), 7);
    match a[1].as_str() {
        "check" => check(g, &w, size, &o),
        "tunnels" => tunnels(&w, size, runs, &o),
        "bounds" | "bounds_flat" | "bounds_nowalls" => {
            let mut w = w;
            if a[1] == "bounds_flat" {
                for c in 0..w.grid.cells() {
                    w.set_ground(c, 7);
                }
            }
            if a[1] == "bounds_nowalls" {
                for c in 0..w.grid.cells() {
                    w.blocked[c] = 0;
                }
            }
            let lg = LGraph::new(&w);
            let (mut a, _) = make(&lg, size, &o);
            let mut refr = Reference::new(&lg);
            let (mut sh, mut sa, mut sx, mut n) = (0f64, 0f64, 0f64, 0);
            for &(x, y) in pairs(&w, 1000, 11).iter().take(200) {
                let (s, t) = (lg.surface(x), lg.surface(y));
                if let Some(d) = refr.run(&lg, s, t) {
                    let sym = (d - lgraph::HALF * (lg.z[t] as i64 - lg.z[s] as i64)) as f64;
                    let (h, al, ac) = a.bounds(&lg, s, t);
                    sh += h as f64 / sym;
                    sa += al as f64 / sym;
                    sx += ac as f64 / sym;
                    n += 1;
                }
            }
            println!("{} hex {:.4} all_landmarks {:.4} active {:.4}", std::env::args().nth(1).unwrap(), sh / n as f64, sa / n as f64, sx / n as f64);
            let ps = pairs(&w, 1000, 11);
            time_searches("search", &lg, &mut a, &ps, &o, size, 0);
        }
        s => {
            for r in 0..runs {
                match s {
                    "search" => search(&w, size, r, &o),
                    "short" => short(&w, size, r, &o),
                    "tick" => tick(&w, size, r, &o),
                    "tick_parts" => tick_parts(&w, size, r, &o),
                    "after" => after(&w, size, r, &o),
                    _ => panic!("scenario"),
                }
            }
        }
    }
}
