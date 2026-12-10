//! Speed measurements of risk RT-01. Floating point is used here only to
//! report times.

use crate::make_rule;
use crate::params::Params;
use crate::sim::{Sim, Sluice};
use crate::soil::Soil;
use crate::world::World;
use std::time::Instant;

/// Builds the benchmark map of side n: stone ground with its top at level
/// -1; a reservoir of n/4 x n/4 cells behind a stone dam, 3 levels deep, with
/// an 8-cell gap in the dam; a tunnel network at level -6 under the whole map
/// (one tunnel every 32 cells in each direction, a shaft every 64 cells, one
/// shaft under the reservoir); one spring pit and one sluice with two basins
/// in each block of 128 x 128 cells; one pile site that receives one soil
/// cube per update in each block of 64 x 64 cells. Returns the simulation and
/// a description.
pub fn bench_sim(p: &Params, rule: &str, n: usize) -> (Sim, String) {
    let l = p.level_count;
    let mut w = World::new(n, l);
    let g = p.idx(-1);
    let stone_top = |w: &mut World, c: usize, top: usize| w.set_ground(c, top, l);
    for c in 0..n * n {
        stone_top(&mut w, c, g);
    }
    let mut occupied = vec![false; n * n];
    let mut touch: Vec<usize> = Vec::new();
    // Reservoir.
    let r = n / 4;
    let (r0, r1) = (8, 8 + r);
    for y in r0..r1 {
        for x in r0..r1 {
            let c = w.col(x, y);
            if x == r0 || y == r0 || x == r1 - 1 || y == r1 - 1 {
                stone_top(&mut w, c, p.idx(3));
            } else {
                w.fill(c, p.idx(0), p.idx(2));
            }
        }
    }
    for y in r0.saturating_sub(4)..(r1 + 4).min(n) {
        for x in r0.saturating_sub(4)..(r1 + 4).min(n) {
            occupied[y * n + x] = true;
        }
    }
    let mid = (r0 + r1) / 2;
    for y in mid - 4..mid + 4 {
        let c = w.col(r1 - 1, y);
        stone_top(&mut w, c, g);
        touch.push(c);
    }
    // Tunnel network and shafts.
    let t = p.idx(-6);
    let mut tunnel_cubes = 0;
    for y in 0..n {
        for x in 4..n.saturating_sub(4) {
            if y % 32 == 16 {
                let c = w.col(x, y);
                w.carve(c, t, t);
                tunnel_cubes += 1;
            }
        }
    }
    for x in 0..n {
        for y in 4..n.saturating_sub(4) {
            if x % 32 == 16 && y % 32 != 16 {
                let c = w.col(x, y);
                w.carve(c, t, t);
                tunnel_cubes += 1;
            }
        }
    }
    let mut shafts = 0;
    for y in (16..n).step_by(64) {
        for x in (16..n).step_by(64) {
            let c = w.col(x, y);
            w.carve(c, t, g);
            touch.push(c);
            shafts += 1;
        }
    }
    let free = |occ: &Vec<bool>, x0: usize, y0: usize, x1: usize, y1: usize| -> bool {
        if x1 > n || y1 > n {
            return false;
        }
        (y0..y1).all(|y| (x0..x1).all(|x| !occ[y * n + x]))
    };
    let mark = |occ: &mut Vec<bool>, x0: usize, y0: usize, x1: usize, y1: usize| {
        for y in y0..y1.min(n) {
            for x in x0..x1.min(n) {
                occ[y * n + x] = true;
            }
        }
    };
    let floor = p.idx(-5);
    let bed = floor + 1;
    let mut springs = Vec::new();
    let mut sluices = Vec::new();
    for by in (0..n).step_by(128) {
        for bx in (0..n).step_by(128) {
            // Spring pit 8 x 8, spring at the level of the ground top.
            let (sx, sy) = (bx + 100, by + 100);
            if free(&occupied, sx - 2, sy - 2, sx + 10, sy + 10) {
                for y in sy..sy + 8 {
                    for x in sx..sx + 8 {
                        let c = w.col(x, y);
                        stone_top(&mut w, c, floor);
                    }
                }
                mark(&mut occupied, sx - 2, sy - 2, sx + 10, sy + 10);
                springs.push(w.col(sx, sy));
            }
            // Sluice: basins of 16 x 16 cells, the upstream one full to
            // level -1, a channel of 5 cells with the gate in its middle.
            let (ux, uy) = (bx + 44, by + 52);
            if free(&occupied, ux - 2, uy - 2, ux + 39, uy + 18) {
                for y in uy..uy + 16 {
                    for x in ux..ux + 16 {
                        let c = w.col(x, y);
                        stone_top(&mut w, c, floor);
                        w.fill(c, bed, g);
                        let c2 = w.col(x + 21, y);
                        stone_top(&mut w, c2, floor);
                    }
                }
                let cy = uy + 8;
                for x in ux + 16..ux + 21 {
                    let c = w.col(x, cy);
                    stone_top(&mut w, c, floor);
                    if x < ux + 18 {
                        w.fill(c, bed, g);
                    }
                }
                let gate = w.col(ux + 18, cy);
                for k in bed..=g {
                    w.gate[gate] |= 1 << k;
                }
                mark(&mut occupied, ux - 2, uy - 2, ux + 39, uy + 18);
                sluices.push(Sluice { gate, up: gate - 1, down: gate + 1, open: true, acc: 0, log: Vec::new() });
                touch.push(gate - 1);
                touch.push(gate + 1);
            }
        }
    }
    let mut dumps = Vec::new();
    for by in (0..n).step_by(64) {
        for bx in (0..n).step_by(64) {
            let (x, y) = (bx + 40, by + 24);
            if x >= 10 && y >= 10 && free(&occupied, x - 10, y - 10, x + 10, y + 10) {
                mark(&mut occupied, x - 10, y - 10, x + 10, y + 10);
                dumps.push(w.col(x, y));
            }
        }
    }
    let desc = format!(
        "map {n} x {n}: reservoir {r} x {r} cells ({} water cubes), tunnel cubes {tunnel_cubes}, shafts {shafts}, springs {}, sluices {}, pile sites {}",
        w.water_total(),
        springs.len(),
        sluices.len(),
        dumps.len()
    );
    let mut sim = Sim::new(p.clone(), w, make_rule(rule, p, n));
    for c in springs {
        sim.add_spring(c, g);
    }
    sim.sluices = sluices;
    sim.dumps = dumps;
    for c in touch {
        sim.touch(c);
    }
    (sim, desc)
}

/// Result of one benchmark run.
pub struct BenchRun {
    pub ticks: u64,
    pub total_ns: u128,
    pub max_update_ns: u128,
    pub first_10s_ns: u128,
    pub water_moves: u64,
    pub slides: u64,
    pub conserved: bool,
}

/// Runs `ticks` ticks and times every tick: water flow and terrain settling
/// together. Ticks that are not update ticks cost nothing but the test of
/// the tick number, and are timed as well.
pub fn bench_run(p: &Params, rule: &str, n: usize, ticks: u64) -> (BenchRun, String) {
    let (mut sim, desc) = bench_sim(p, rule, n);
    let mut total = 0u128;
    let mut max_u = 0u128;
    let mut first = 0u128;
    let ticks_10s = 10 * p.tick_rate as u64;
    for t in 1..=ticks {
        let s = Instant::now();
        let upd = sim.step_tick();
        let ns = s.elapsed().as_nanos();
        total += ns;
        if t <= ticks_10s {
            first += ns;
        }
        if upd && ns > max_u {
            max_u = ns;
        }
    }
    let conserved = sim.w.water_total() == sim.water_expected() && sim.w.soil_total() == sim.soil_expected();
    (
        BenchRun {
            ticks,
            total_ns: total,
            max_update_ns: max_u,
            first_10s_ns: first,
            water_moves: sim.water_moves,
            slides: sim.soil.slides,
            conserved,
        },
        desc,
    )
}

/// The soil slide measurement: soil towers 8 levels above stone ground (top
/// at level +7), one on every 6th cell in each direction, all collapse at
/// once. Each update processes at most `limit` slides. Returns (slides,
/// columns checked, ns spent in slides, updates, largest update ns).
pub fn slides_run(p: &Params, n: usize, limit: usize, updates: u64) -> (u64, u64, u128, u64, u128) {
    let l = p.level_count;
    let mut w = World::new(n, l);
    let g = p.idx(-1);
    for c in 0..n * n {
        w.set_ground(c, g, l);
    }
    let mut soil = Soil::new(p, n * n, limit);
    for y in (3..n - 3).step_by(6) {
        for x in (3..n - 3).step_by(6) {
            let c = w.col(x, y);
            w.set_ground(c, l - 1, g + 1);
            soil.touch(c);
        }
    }
    let mut changed = Vec::new();
    let mut ns = 0u128;
    let mut max_u = 0u128;
    let mut u = 0;
    let mut checks = 0u64;
    let start_soil = w.soil_total();
    while u < updates {
        changed.clear();
        let s = Instant::now();
        soil.update(&mut w, &mut changed);
        let e = s.elapsed().as_nanos();
        ns += e;
        max_u = max_u.max(e);
        checks += soil.last_checks as u64;
        u += 1;
        if soil.last == 0 {
            break;
        }
    }
    assert_eq!(w.soil_total(), start_soil, "soil volume changed");
    (soil.slides, checks, ns, u, max_u)
}
