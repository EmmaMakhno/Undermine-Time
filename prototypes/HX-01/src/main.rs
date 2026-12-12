//! Timing binary of task HX-01. Usage: `hx-01 <scenario> <shape> <side> <runs>` with scenario
//! one of water, routes, sight, memory, determinism and shape one of square, hex.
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
use std::time::Instant;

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

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let p = params();
    let shape = if a[2] == "hex" { Shape::Hex } else { Shape::Square };
    let side: usize = a[3].parse().unwrap();
    let runs: usize = a[4].parse().unwrap();
    let g = Grid::new(shape, side, side);
    match a[1].as_str() {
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
