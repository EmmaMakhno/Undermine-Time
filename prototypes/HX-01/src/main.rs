//! Timing binary of task HX-01. Usage: `hx-01 <scenario> <shape> <side> <runs>` with scenario
//! one of water, routes, sight, memory, determinism and shape one of square, hex.
use hx_01_hex_vs_square::grid::{Grid, Shape};
use hx_01_hex_vs_square::params::Params;
use hx_01_hex_vs_square::path::Search;
use hx_01_hex_vs_square::rng::Rng;
use hx_01_hex_vs_square::sight::{self, Observer};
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
            let per_cell = w.bytes_per_cell() + Water::bytes_per_cell(p.levels as usize) + Search::bytes_per_cell();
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
                    _ => panic!("scenario"),
                };
                println!("{} {:?} {} run {} ms {:.4} count {} hash {:016x}", name, shape, side, r, ms, count, hash);
            }
        }
    }
}
