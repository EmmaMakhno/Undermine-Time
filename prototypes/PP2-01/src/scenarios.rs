//! The four scenario tests of risk RT-02 and the checks they use.
//! Map geometry here is test layout, not a rule of the game. Levels are
//! written as level numbers of GDD §3.1 and converted by `Params::idx`.

use crate::make_rule;
use crate::params::Params;
use crate::sim::{Sim, Sluice};
use crate::world::World;

/// Stone ground: solid up to and including level `top`, no soil.
fn stone(w: &mut World, c: usize, top: usize) {
    w.set_ground(c, top, w.l);
}

/// Outcome of a scenario.
#[derive(Debug, Clone)]
pub struct Outcome {
    pub name: &'static str,
    pub rule: &'static str,
    pub pass: bool,
    pub updates: u64,
    /// Volume conserved exactly in every update.
    pub conserved: bool,
    /// The update after which no cube moved any more, if any.
    pub rest_at: Option<u64>,
    pub detail: String,
}

/// "Levels out": no dry open cube touches a body of water at a level below
/// the highest top cube of that body. Returns the count of bodies that fail.
pub fn unlevelled_bodies(w: &World) -> usize {
    let l = w.l;
    let mut label = vec![0u32; w.n * w.n * l];
    let mut id = 0u32;
    let mut bad = 0;
    let mut stack = Vec::new();
    for c in 0..w.n * w.n {
        for k in 0..l {
            if w.water[c] & (1 << k) == 0 || label[c * l + k] != 0 {
                continue;
            }
            id += 1;
            let mut top: i64 = -1;
            let mut low_dry: i64 = i64::MAX;
            stack.push(c * l + k);
            label[c * l + k] = id;
            while let Some(v) = stack.pop() {
                let (cv, kv) = (v / l, v % l);
                if kv + 1 == l || w.dry_open(cv) & (1 << (kv + 1)) != 0 {
                    top = top.max(kv as i64);
                }
                let mut nbs = Vec::with_capacity(6);
                for d in 0..4 {
                    if let Some(n) = w.nb4(cv, d) {
                        nbs.push((n, kv));
                    }
                }
                if kv > 0 {
                    nbs.push((cv, kv - 1));
                }
                if kv + 1 < l {
                    nbs.push((cv, kv + 1));
                }
                for (n, kn) in nbs {
                    let b = 1u16 << kn;
                    if w.water[n] & b != 0 {
                        if label[n * l + kn] == 0 {
                            label[n * l + kn] = id;
                            stack.push(n * l + kn);
                        }
                    } else if w.open(n) & b != 0 {
                        low_dry = low_dry.min(kn as i64);
                    }
                }
            }
            if low_dry < top {
                bad += 1;
            }
        }
    }
    bad
}

/// Runs updates until no water moves for `quiet` updates or `max` updates
/// pass. Checks the volume after every update.
fn run(sim: &mut Sim, max: u64, quiet: u64) -> (bool, Option<u64>) {
    let mut conserved = true;
    let mut last_move_at = 0;
    let mut prev = sim.water_moves;
    for u in 1..=max {
        sim.update();
        if sim.w.water_total() != sim.water_expected() {
            conserved = false;
        }
        let sl: i64 = sim.sluices.iter().map(|s| s.log.last().map(|e| e.moved.abs()).unwrap_or(0)).sum();
        if sim.water_moves != prev || sl != 0 {
            last_move_at = u;
        }
        prev = sim.water_moves;
        if u - last_move_at >= quiet {
            return (conserved, Some(last_move_at));
        }
    }
    (conserved, None)
}

/// Scenario 1, dam break: a reservoir 3 levels deep behind a stone dam, a gap
/// in the dam, a shaft beside the gap and a tunnel network at level -4.
pub fn dam_break(p: &Params, rule: &str) -> Outcome {
    let n = 48;
    let mut w = World::new(n, p.level_count);
    let g = p.idx(-1);
    for c in 0..n * n {
        stone(&mut w, c, g);
    }
    for y in 1..=14 {
        for x in 1..=14 {
            let c = w.col(x, y);
            if x == 1 || x == 14 || y == 1 || y == 14 {
                stone(&mut w, c, p.idx(3));
            } else {
                w.fill(c, p.idx(0), p.idx(2));
            }
        }
    }
    // The gap: the dam is broken over 8 cells.
    for y in 4..12 {
        let c = w.col(14, y);
        stone(&mut w, c, g);
    }
    let t = p.idx(-4);
    let mut tunnel = Vec::new();
    for x in 17..=44 {
        let c = w.col(x, 8);
        w.carve(c, t, t);
        tunnel.push((c, t));
    }
    for y in 4..=44 {
        let c = w.col(30, y);
        w.carve(c, t, t);
        tunnel.push((c, t));
    }
    let shaft = w.col(17, 8);
    w.carve(shaft, t, g);
    for k in t..=g {
        tunnel.push((shaft, k));
    }
    let mut sim = Sim::new(p.clone(), w, make_rule(rule, p, n));
    sim.touch_all();
    let (conserved, rest) = run(&mut sim, 3000, 20);
    let unfilled = tunnel.iter().filter(|&&(c, k)| sim.w.water[c] & (1 << k) == 0).count();
    let unlevel = unlevelled_bodies(&sim.w);
    let pass = conserved && rest.is_some() && unfilled == 0 && unlevel == 0;
    Outcome {
        name: "dam break",
        rule: sim.rule.name(),
        pass,
        updates: sim.updates,
        conserved,
        rest_at: rest,
        detail: format!(
            "water {} of {}; tunnel and shaft cubes dry: {} of {}; bodies not level: {}",
            sim.w.water_total(),
            sim.water_expected(),
            unfilled,
            tunnel.len(),
            unlevel
        ),
    }
}

/// Scenario 2, U-shaped tunnel: two shafts of 3 x 3 cells joined at the
/// bottom by a tunnel. The left shaft starts full to level +2; the right
/// shaft starts dry. Pass: both surfaces end within 1 level of each other.
pub fn u_tube(p: &Params, rule: &str) -> Outcome {
    let n = 16;
    let mut w = World::new(n, p.level_count);
    for c in 0..n * n {
        stone(&mut w, c, p.idx(4));
    }
    let bottom = p.idx(-5);
    let top = p.level_count - 1;
    for y in 7..=9 {
        for x in (2..=4).chain(11..=13) {
            let c = w.col(x, y);
            w.carve(c, bottom, top);
        }
    }
    for x in 2..=13 {
        let c = w.col(x, 8);
        w.carve(c, bottom, bottom);
    }
    for y in 7..=9 {
        for x in 2..=4 {
            let c = w.col(x, y);
            w.fill(c, bottom, p.idx(2));
        }
    }
    let mut sim = Sim::new(p.clone(), w, make_rule(rule, p, n));
    sim.touch_all();
    let (conserved, rest) = run(&mut sim, 3000, 20);
    let surf = |w: &World, xs: std::ops::RangeInclusive<usize>| -> i64 {
        let mut s = -1;
        for y in 7..=9 {
            for x in xs.clone() {
                let c = w.col(x, y);
                if w.water[c] != 0 {
                    s = s.max(15 - w.water[c].leading_zeros() as i64);
                }
            }
        }
        s
    };
    let left = surf(&sim.w, 2..=4);
    let right = surf(&sim.w, 11..=13);
    let unlevel = unlevelled_bodies(&sim.w);
    let pass = conserved && rest.is_some() && (left - right).abs() <= 1 && unlevel == 0;
    Outcome {
        name: "U-shaped tunnel",
        rule: sim.rule.name(),
        pass,
        updates: sim.updates,
        conserved,
        rest_at: rest,
        detail: format!(
            "top water level left {} right {} (levels of §3.1); bodies not level: {}",
            left + p.level_min,
            right + p.level_min,
            unlevel
        ),
    }
}

/// Scenario 3, pond from a spring: a bowl 12 x 12 cells, 4 levels deep, with
/// a spring at its rim level. Pass: the bowl fills exactly to the spring's
/// level, nothing above it, and the spring then stops.
pub fn pond(p: &Params, rule: &str) -> Outcome {
    let n = 24;
    let mut w = World::new(n, p.level_count);
    let g = p.idx(-1);
    let floor = p.idx(-5);
    for c in 0..n * n {
        stone(&mut w, c, g);
    }
    for y in 6..=17 {
        for x in 6..=17 {
            let c = w.col(x, y);
            stone(&mut w, c, floor);
        }
    }
    let spring_col = w.col(6, 6);
    let mut sim = Sim::new(p.clone(), w, make_rule(rule, p, n));
    sim.add_spring(spring_col, g);
    sim.touch_all();
    let (conserved, _) = run(&mut sim, 1500, 1500);
    // Rest: the spring added nothing in the last 100 updates.
    let before = sim.springs[0].emitted;
    let (c2, _) = run(&mut sim, 100, 1000);
    let after = sim.springs[0].emitted;
    let mut empty_below = 0;
    let mut above = 0;
    for c in 0..n * n {
        let (x, y) = sim.w.xy(c);
        let inside = (6..=17).contains(&x) && (6..=17).contains(&y);
        for k in 0..p.level_count {
            let b = 1u16 << k;
            if sim.w.water[c] & b != 0 && k > g {
                above += 1;
            }
            if inside && k > floor && k <= g && sim.w.water[c] & b == 0 {
                empty_below += 1;
            }
        }
    }
    let unlevel = unlevelled_bodies(&sim.w);
    let pass = conserved && c2 && before == after && empty_below == 0 && above == 0 && unlevel == 0;
    Outcome {
        name: "pond from a spring",
        rule: sim.rule.name(),
        pass,
        updates: sim.updates,
        conserved: conserved && c2,
        rest_at: if before == after { Some(sim.updates - 100) } else { None },
        detail: format!(
            "spring added {} cubes (capacity 576); dry cubes at or below the spring level: {}; full cubes above it: {}; bodies not level: {}",
            after, empty_below, above, unlevel
        ),
    }
}

/// Builds the sluice scenario: two basins joined by a channel with a sluice.
/// `up_top` and `down_top` are the highest full level of each basin, or None
/// for a dry basin.
pub fn sluice_world(p: &Params, rule: &str, up_top: Option<i64>, down_top: Option<i64>) -> Sim {
    let n = 40;
    let mut w = World::new(n, p.level_count);
    let g = p.idx(-1);
    let floor = p.idx(-5);
    for c in 0..n * n {
        stone(&mut w, c, g);
    }
    let bed = floor + 1;
    for y in 2..=17 {
        for x in 2..=17 {
            let c = w.col(x, y);
            stone(&mut w, c, floor);
            if let Some(t) = up_top {
                w.fill(c, bed, p.idx(t));
            }
        }
        for x in 23..=37 {
            let c = w.col(x, y);
            stone(&mut w, c, floor);
            if let Some(t) = down_top {
                w.fill(c, bed, p.idx(t));
            }
        }
    }
    for x in 18..=22 {
        let c = w.col(x, 10);
        stone(&mut w, c, floor);
        let t = if x < 20 { up_top } else if x > 20 { down_top } else { None };
        if let Some(t) = t {
            w.fill(c, bed, p.idx(t));
        }
    }
    let gate = w.col(20, 10);
    for k in bed..=g {
        w.gate[gate] |= 1 << k;
    }
    let up = w.col(19, 10);
    let down = w.col(21, 10);
    let mut sim = Sim::new(p.clone(), w, make_rule(rule, p, n));
    sim.sluices.push(Sluice { gate, up, down, open: true, acc: 0, log: Vec::new() });
    sim.touch_all();
    sim
}

/// Scenario 4, sluice opening: the upstream basin is full to level -1, the
/// downstream basin is dry. Pass: the flow of every update follows the
/// orifice equation of §7.8, the whole cubes moved match the flow counted up,
/// the volume is conserved, the flow falls as the levels approach each other
/// and stops when they are equal.
pub fn sluice(p: &Params, rule: &str) -> Outcome {
    let mut sim = sluice_world(p, rule, Some(-1), None);
    let (conserved, rest) = run(&mut sim, 3000, 20);
    let log = sim.sluices[0].log.clone();
    let one = p.one() as f64;
    let cd = p.cd as f64 / one;
    let g = p.g as f64 / one;
    let per_update = p.interval as f64 / p.tick_rate as f64;
    let mut max_err: f64 = 0.0;
    for e in &log {
        let q = cd * e.area as f64 * (2.0 * g * e.dh.abs() as f64).sqrt() * per_update;
        max_err = max_err.max((e.q.abs() as f64 / one - q).abs());
    }
    // Whole cubes against the flow counted up: in every update in which no
    // cube was blocked, the cubes moved are the whole part of the flow
    // counted up, and the rest is kept.
    let one_i = p.one();
    let mut counted_ok = true;
    let mut checked = 0;
    for e in &log {
        if e.blocked {
            continue;
        }
        checked += 1;
        let total = e.acc_before + e.q;
        if e.moved != total / one_i || e.acc_after != total - e.moved * one_i {
            counted_ok = false;
        }
    }
    let first_q = log.first().map(|e| e.q).unwrap_or(0);
    let last_flow = log.iter().rev().find(|e| e.q != 0).map(|e| e.q.abs()).unwrap_or(0);
    let falls = last_flow < first_q.abs();
    let final_dh = log.last().map(|e| e.dh).unwrap_or(99);
    let blocked = log.iter().filter(|e| e.blocked).count();
    let blocked_empty = log.iter().filter(|e| e.blocked_empty).count();
    let held_dh = held_back_dh(&log);
    // Equal levels: no flow.
    let mut eq = sluice_world(p, rule, Some(-4), Some(-4));
    let _ = run(&mut eq, 100, 1000);
    let eq_moved: i64 = eq.sluices[0].log.iter().map(|e| e.moved.abs()).sum();
    let pass = conserved && rest.is_some() && max_err < 1e-6 && counted_ok && falls && final_dh.abs() <= 1 && eq_moved == 0 && blocked_empty == 0;
    Outcome {
        name: "sluice opening",
        rule: sim.rule.name(),
        pass,
        updates: sim.updates,
        conserved,
        rest_at: rest,
        detail: format!(
            "largest difference to the orifice equation {:.2e} cubes per update; whole cubes moved equal the flow counted up in {} updates without a blocked cube: {}; first flow {:.3}, last flow {:.3} cubes per update; final level difference {}; updates with a cube held back by §7.1 {}, at level differences {:?}, by an empty source column {}; flow at equal levels {} cubes",
            max_err,
            checked,
            counted_ok,
            first_q as f64 / one,
            last_flow as f64 / one,
            final_dh,
            blocked - blocked_empty,
            held_dh,
            blocked_empty,
            eq_moved
        ),
    }
}

/// The distinct level differences (absolute, in whole levels) of the
/// updates in which a cube was held back by §7.1: no dry cube of the target
/// cell lies below the source surface.
pub fn held_back_dh(log: &[crate::sim::SluiceLog]) -> Vec<i64> {
    let mut v: Vec<i64> = log.iter().filter(|e| e.blocked && !e.blocked_empty).map(|e| e.dh.abs()).collect();
    v.sort();
    v.dedup();
    v
}

/// Runs the sluice scenario and returns the count of updates with a cube
/// held back by §7.1 and their distinct level differences.
pub fn sluice_held_back(p: &Params, rule: &str) -> (usize, Vec<i64>) {
    let mut sim = sluice_world(p, rule, Some(-1), None);
    let _ = run(&mut sim, 3000, 20);
    let log = &sim.sluices[0].log;
    (log.iter().filter(|e| e.blocked && !e.blocked_empty).count(), held_back_dh(log))
}

/// All four scenarios for one rule.
pub fn all(p: &Params, rule: &str) -> Vec<Outcome> {
    vec![dam_break(p, rule), u_tube(p, rule), pond(p, rule), sluice(p, rule)]
}
