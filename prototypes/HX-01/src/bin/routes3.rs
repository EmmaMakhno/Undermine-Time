//! Timing binary of task HX-22: the exact route search over an overlay of blocks (`src/crp.rs`)
//! on hexagonal cells. Usage, from `prototypes/HX-01`:
//! `routes3 <scenario> <block side> <runs> [jobs]` with scenario one of
//! - `search`: 1,000 searches of the pairs of seed 11 (as `routes2` and `hpa` of `src/main.rs`);
//! - `check`: exactness of the same searches, of the command scenario and of searches after
//!   the terrain changes, against Dijkstra's search of `src/path2.rs` (estimate weight 0);
//! - `rebuild`: 200 terrain changes of seed 29, 5 per tick, rebuilding the blocks they touch,
//!   in one job or in `jobs` parallel jobs;
//! - `command`: 20 commands of 50 units with one goal (seed 23);
//! - `short`: for information, outside the thresholds: 1,000 searches between cells at most 40
//!   steps apart (seed 31), the order length that `PP2-02` gives for 70 % of orders;
//! - `hpa_exact`: for information, the route times of the block search `src/hpa.rs` (as run
//!   by `hpa` of `src/main.rs`) against Dijkstra's search, and those of `path2.rs` at the
//!   estimate weight 100 %.
//! Map: `hills` of 512 x 512 cells, seed 7, levels read from `spec/params.toml`.
use hx_01_hex_vs_square::crp::{self, build_block, Crp, Scratch};
use hx_01_hex_vs_square::grid::{Grid, Shape};
use hx_01_hex_vs_square::hpa::Hpa;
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

/// The commands: for each, a goal and 50 distinct passable starts in the 15 x 15 square
/// around a centre cell.
fn commands(w: &World, seed: u64) -> Vec<(Vec<usize>, usize)> {
    let g = w.grid;
    let mut rng = Rng::new(seed);
    let mut out = Vec::new();
    while out.len() < 20 {
        let centre = rng.below(g.cells() as u64) as usize;
        let goal = rng.below(g.cells() as u64) as usize;
        if w.blocked[centre] != 0 || w.blocked[goal] != 0 {
            continue;
        }
        let (cc, cr) = g.col_row(centre);
        let mut starts: Vec<usize> = Vec::new();
        let mut tries = 0;
        while starts.len() < 50 && tries < 10_000 {
            tries += 1;
            let dc = rng.below(15) as i32 - 7;
            let dr = rng.below(15) as i32 - 7;
            let (c, r) = (cc + dc, cr + dr);
            if c < 0 || r < 0 || c >= g.width as i32 || r >= g.height as i32 {
                continue;
            }
            let x = r as usize * g.width + c as usize;
            if w.blocked[x] == 0 && !starts.contains(&x) {
                starts.push(x);
            }
        }
        if starts.len() == 50 {
            out.push((starts, goal));
        }
    }
    out
}

/// The terrain changes: (map cell, +1 or -1), at passable cells.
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

fn search(g: Grid, w: &World, size: usize, run: usize, plain: bool) {
    let walk = Walk::new(w);
    let ps = pairs(w, 1000, 11);
    let t0 = Instant::now();
    let mut c = Crp::new(&walk, &g, size);
    c.plain_estimate = plain;
    let build = ms(t0);
    let blocks = c.geo.blocks();
    let mut route = Vec::new();
    let (mut reached, mut hash, mut cells) = (0u64, 0u64, 0u64);
    let t = Instant::now();
    for &(a, b) in &ps {
        if let Some(x) = c.run(&walk, &g, a, b, &mut route) {
            reached += 1;
            hash = hash.wrapping_mul(31).wrapping_add(x as u64);
            cells += route.len() as u64;
        }
    }
    let time = ms(t);
    println!(
        "plain_estimate {} pushes {} search size {} run {} ms {:.3} reached {} hash {:016x} closed {} relaxed {} route_cells {} build_ms {:.1} per_block_ms {:.4} boundary {} pairs {} stored_bytes {} bytes {} closed_slots {} relaxed_slots {}",
        plain, c.pushes, size, run, time, reached, hash, c.closed_total, c.relaxed_total, cells, build, build / blocks as f64,
        c.boundary_cells(), c.pairs(), c.stored_bytes(), c.bytes(), c.closed_slots, c.relaxed_slots
    );
}

fn check(g: Grid, w: &World, size: usize) {
    let mut walk = Walk::new(w);
    let mut dij = Walk::new(w);
    let ps = pairs(w, 1000, 11);
    let mut c = Crp::new(&walk, &g, size);
    let mut route = Vec::new();
    let (mut equal, mut both_none, mut longer, mut bad_route, mut w100_slower) = (0, 0, 0, 0, 0);
    for &(a, b) in &ps {
        let x = c.run(&walk, &g, a, b, &mut route);
        let d = dij.run(&g, a, b, u32::MAX, 0);
        let h = dij.run(&g, a, b, u32::MAX, 100);
        if h != d {
            w100_slower += 1;
        }
        match (x, d) {
            (None, None) => both_none += 1,
            (Some(x), Some(d)) if x == d => {
                equal += 1;
                if crp::route_time(&walk, &g, a, b, &route) != Some(x) {
                    bad_route += 1;
                }
            }
            _ => longer += 1,
        }
    }
    println!("check searches size {} equal {} both_unreachable {} different {} bad_route {} path2_weight100_not_fastest {}", size, equal, both_none, longer, bad_route, w100_slower);
    // Commands.
    let (mut ce, mut cd, mut cbad) = (0, 0, 0);
    let mut routes = Vec::new();
    let mut times = Vec::new();
    for (starts, goal) in commands(w, 23) {
        c.command(&walk, &g, &starts, goal, &mut routes, &mut times);
        for (k, &s) in starts.iter().enumerate() {
            let d = dij.run(&g, s, goal, u32::MAX, 0);
            if times[k] == d {
                ce += 1;
                if let Some(x) = d {
                    if crp::route_time(&walk, &g, s, goal, &routes[k]) != Some(x) {
                        cbad += 1;
                    }
                }
            } else {
                cd += 1;
            }
        }
    }
    println!("check commands size {} equal {} different {} bad_route {}", size, ce, cd, cbad);
    // Terrain changes, then the searches again on the changed map.
    let mut list = Vec::new();
    for (k, &(cell, dz)) in changes(w, 29).iter().enumerate() {
        let p = crp::change_ground(&mut walk, &g, cell, dz);
        crp::change_ground(&mut dij, &g, cell, dz);
        c.blocks_to_rebuild(&walk, p, &mut list);
        if k % 5 == 4 {
            for &b in &list {
                c.rebuild(&walk, b as usize);
            }
            list.clear();
            crp::relabel(&mut walk);
            crp::relabel(&mut dij);
        }
    }
    let fresh = Crp::new(&walk, &g, size);
    let same_overlay = (0..fresh.geo.blocks()).all(|b| fresh.data[b].fwd == c.data[b].fwd && fresh.data[b].boundary == c.data[b].boundary);
    let (mut eq2, mut diff2, mut bad2) = (0, 0, 0);
    for &(a, b) in &ps {
        let x = c.run(&walk, &g, a, b, &mut route);
        let d = dij.run(&g, a, b, u32::MAX, 0);
        if x == d {
            eq2 += 1;
            if let Some(x) = x {
                if crp::route_time(&walk, &g, a, b, &route) != Some(x) {
                    bad2 += 1;
                }
            }
        } else {
            diff2 += 1;
        }
    }
    println!("check after_changes size {} overlay_equal_to_fresh_build {} equal {} different {} bad_route {}", size, same_overlay, eq2, diff2, bad2);
}

fn rebuild(g: Grid, w: &World, size: usize, run: usize, jobs: usize) {
    let mut walk = Walk::new(w);
    let mut c = Crp::new(&walk, &g, size);
    let mut scratch: Vec<Scratch> = (0..jobs).map(|_| Scratch::new(size)).collect();
    let mut list: Vec<u32> = Vec::new();
    let (mut blocks, mut ticks) = (0usize, 0usize);
    let (mut rebuild_ms, mut relabel_ms, mut worst_tick) = (0.0, 0.0, 0.0f64);
    let ch = changes(w, 29);
    for (k, &(cell, dz)) in ch.iter().enumerate() {
        let p = crp::change_ground(&mut walk, &g, cell, dz);
        c.blocks_to_rebuild(&walk, p, &mut list);
        if k % 5 != 4 {
            continue;
        }
        ticks += 1;
        blocks += list.len();
        let t = Instant::now();
        if jobs <= 1 {
            for &b in &list {
                build_block(&walk, &c.geo, b as usize, &mut c.data[b as usize], &mut scratch[0]);
            }
        } else {
            let geo = &c.geo;
            let wr = &walk;
            let mut work: Vec<(usize, &mut crp::BlockData)> =
                c.data.iter_mut().enumerate().filter(|(b, _)| list.contains(&(*b as u32))).collect();
            let per = work.len().div_ceil(jobs).max(1);
            std::thread::scope(|sc| {
                for (part, s) in work.chunks_mut(per).zip(scratch.iter_mut()) {
                    sc.spawn(move || {
                        for (b, d) in part.iter_mut() {
                            build_block(wr, geo, *b, d, s);
                        }
                    });
                }
            });
        }
        for &b in &list {
            c.refresh_slots(&walk, b as usize);
        }
        let e = ms(t);
        rebuild_ms += e;
        worst_tick = worst_tick.max(e);
        list.clear();
        let t = Instant::now();
        crp::relabel(&mut walk);
        relabel_ms += ms(t);
    }
    println!(
        "rebuild size {} jobs {} run {} ticks {} blocks {} total_ms {:.3} per_block_ms {:.4} per_tick_ms {:.4} worst_tick_ms {:.4} relabel_per_tick_ms {:.3}",
        size, jobs, run, ticks, blocks, rebuild_ms, rebuild_ms / blocks as f64, rebuild_ms / ticks as f64, worst_tick, relabel_ms / ticks as f64
    );
}

fn command(g: Grid, w: &World, size: usize, run: usize) {
    let walk = Walk::new(w);
    let mut c = Crp::new(&walk, &g, size);
    let cmds = commands(w, 23);
    let mut routes = Vec::new();
    let mut times = Vec::new();
    let mut hash = 0u64;
    let t = Instant::now();
    for (starts, goal) in &cmds {
        c.command(&walk, &g, starts, *goal, &mut routes, &mut times);
        for x in times.iter().flatten() {
            hash = hash.wrapping_mul(31).wrapping_add(*x as u64);
        }
    }
    let per_cmd = ms(t) / cmds.len() as f64;
    let mut route = Vec::new();
    let mut hash2 = 0u64;
    let t = Instant::now();
    for (starts, goal) in &cmds {
        for &s in starts {
            if let Some(x) = c.run(&walk, &g, s, *goal, &mut route) {
                hash2 = hash2.wrapping_mul(31).wrapping_add(x as u64);
            }
        }
    }
    let per_single = ms(t) / cmds.len() as f64;
    println!(
        "command size {} run {} per_command_ms {:.4} fifty_single_searches_ms {:.4} hash {:016x} same_times {}",
        size, run, per_cmd, per_single, hash, hash == hash2
    );
}

fn short(g: Grid, w: &World, size: usize, run: usize) {
    let walk = Walk::new(w);
    let mut c = Crp::new(&walk, &g, size);
    let mut rng = Rng::new(31);
    let mut ps = Vec::new();
    while ps.len() < 1000 {
        let a = rng.below(g.cells() as u64) as usize;
        let b = rng.below(g.cells() as u64) as usize;
        if w.blocked[a] == 0 && w.blocked[b] == 0 && a != b && g.hex_steps(a, b) <= 40 {
            ps.push((a, b));
        }
    }
    let mut route = Vec::new();
    let mut reached = 0;
    let t = Instant::now();
    for &(a, b) in &ps {
        if c.run(&walk, &g, a, b, &mut route).is_some() {
            reached += 1;
        }
    }
    println!("short size {} run {} ms {:.3} reached {}", size, run, ms(t), reached);
}

fn hpa_exact(g: Grid, w: &World) {
    let text = std::fs::read_to_string("../../spec/params.toml").expect("spec/params.toml");
    let node_max = param(&text, "unit.route.node_max") as u32;
    let weight = param(&text, "unit.route.estimate_weight_percent");
    let walk = Walk::new(w);
    let mut dij = Walk::new(w);
    let mut h = Hpa::new(&walk, &g, 16);
    let (mut n, mut sum, mut worst, mut longer) = (0u64, 0f64, 0f64, 0u64);
    let (mut sum100, mut worst100, mut longer100) = (0f64, 0f64, 0u64);
    for &(a, b) in &pairs(w, 1000, 11) {
        let d = match dij.run(&g, a, b, u32::MAX, 0) {
            Some(d) => d,
            None => continue,
        };
        n += 1;
        let x = h.run(&walk, &g, a, b, node_max, weight).expect("hpa reaches") as f64 / d as f64;
        let y = dij.run(&g, a, b, u32::MAX, 100).expect("path2 reaches") as f64 / d as f64;
        sum += x;
        worst = worst.max(x);
        longer += (x > 1.0) as u64;
        sum100 += y;
        worst100 = worst100.max(y);
        longer100 += (y > 1.0) as u64;
    }
    println!(
        "hpa_exact searches {} hpa_mean {:.4} hpa_worst {:.4} hpa_slower {} path2_w100_mean {:.4} path2_w100_worst {:.4} path2_w100_slower {}",
        n, sum / n as f64, worst, longer, sum100 / n as f64, worst100, longer100
    );
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let size: usize = a[2].parse().unwrap();
    let runs: usize = a[3].parse().unwrap();
    let jobs: usize = a.get(4).map_or(1, |x| x.parse().unwrap());
    let g = Grid::new(Shape::Hex, SIDE, SIDE);
    let w = terrain::hills(g, levels(), 7);
    for r in 0..runs {
        match a[1].as_str() {
            "search" => search(g, &w, size, r, false),
            "search_plain" => search(g, &w, size, r, true),
            "check" => check(g, &w, size),
            "rebuild" => rebuild(g, &w, size, r, jobs),
            "command" => command(g, &w, size, r),
            "short" => short(g, &w, size, r),
            "hpa_exact" => hpa_exact(g, &w),
            _ => panic!("scenario"),
        }
    }
}
