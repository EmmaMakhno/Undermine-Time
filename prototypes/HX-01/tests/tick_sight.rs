//! Task HX-30 (`docs/measurements/hex-tick-exact.md`, section "Fourth run: sight"): the sight
//! of `sight_keep.rs` and `tick_exact/sight.rs` gives the same ground sets, eye-to-eye sets,
//! per-player counts and fog memory as the sight of task HX-29 (§10.6; Q-GEN-074; Q-GEN-084,
//! recommended option 1), after every tick of the tick scenario on 256 x 256 cells and after
//! every 20th tick on the workload map of 512 x 512 cells; the state hash equals that of task
//! HX-29 on 1, 2 and 4 threads. Run with `cargo test --release`.
use hx_01_hex_vs_square::rng::Rng;
use hx_01_hex_vs_square::sight_keep::{self, diff, lane_masks, lane_masks_portable, Bits, Pass3, ADD_GROUND, ADD_UNIT, CELL, LANES, MID, ROWS, SUB_GROUND, SUB_UNIT};
use hx_01_hex_vs_square::tick_exact::rules::RulesCfg;
use hx_01_hex_vs_square::tick_exact::{Config, Host, Sim};
use hx_01_hex_vs_square::units::PLAYERS;
use std::collections::BTreeMap;

const LEVELS: usize = 15;

/// A host whose `run` starts N - 1 scoped threads for each call.
struct Threads(usize);
impl Host for Threads {
    fn threads(&self) -> usize {
        self.0
    }
    fn run(&self, f: &(dyn Fn(usize) + Sync)) {
        std::thread::scope(|s| {
            for id in 1..self.0 {
                s.spawn(move || f(id));
            }
            f(0);
        });
    }
    fn now(&self) -> u64 {
        0
    }
}

fn config(side: usize, entities: usize) -> Config {
    Config { side, entities, levels: LEVELS, slow_interval: 4, join_step: 8, every_body: false, fast: true }
}

/// Values of `spec/params.toml`, as in `tests/tick_rules.rs`.
fn rules_cfg() -> RulesCfg {
    RulesCfg { height_base: 1, per_level: 3, size_max: 6, wait_ticks: 20, detour_max: 5, check: false }
}

/// Whether the sight state of `a` (task HX-29) and `b` (task HX-30) is the same: both counts
/// of every player and cell, whether each player has seen each cell, the fog memory of every
/// player and cell, and, if `sets`, the two sets of every observer.
fn same_sight(a: &Sim, b: &Sim, sets: bool) -> Result<(), String> {
    if a.counts_ground != b.counts_ground {
        return Err("ground counts differ".into());
    }
    if a.counts_unit != b.counts_unit {
        return Err("unit counts differ".into());
    }
    if a.seen_ever != b.seen_ever {
        return Err("cells seen differ".into());
    }
    let cells = a.g.cells();
    for p in 0..PLAYERS {
        for c in 0..cells {
            if a.fog_view(p, c) != b.fog_view(p, c) {
                return Err(format!("fog memory of player {} cell {} differs", p, c));
            }
        }
    }
    if sets {
        for i in 0..a.pop.units.len() {
            if a.observer_sets(i) != b.observer_sets(i) {
                return Err(format!("sets of observer {} differ", i));
            }
        }
    }
    Ok(())
}

/// On 256 x 256 cells with 1,000 entities, 150 ticks: after every tick the sight of task HX-30
/// equals the sight of task HX-29 in both sets of every observer, both counts, the cells seen
/// and the fog memory, and the sets of every observer equal the observer computed in full on
/// the present map; the state hashes are equal after the run.
#[test]
fn sight_equals_hx29_every_tick_256() {
    let mut a = Sim::new_rules(config(256, 1000), rules_cfg(), 1);
    let mut b = Sim::new_sight(config(256, 1000), rules_cfg(), 3);
    let (ha, hb) = (Threads(1), Threads(3));
    same_sight(&a, &b, true).unwrap();
    let (mut computed, mut changed) = (0u64, 0u64);
    for t in 0..150 {
        a.step(&ha);
        b.step(&hb);
        same_sight(&a, &b, true).unwrap_or_else(|e| panic!("tick {}: {}", t, e));
        let full = b.observers_full();
        for (i, f) in full.iter().enumerate() {
            assert_eq!(&b.observer_sets(i), f, "tick {}: observer {} differs from the full computation", t, i);
        }
        let sk = b.sight_keep.as_ref().unwrap();
        (computed, changed) = (b.counts.observers, sk.sc.changed);
    }
    assert!(computed > 0 && changed > 0);
    eprintln!("256 x 256: {} observers computed, {} difference entries, fog entries {}, col_max {}", computed, changed, b.fog_entries(), b.sight_keep.as_ref().unwrap().kt.col_max);
    assert!(b.fog_entries() > 0, "the test meets fog memory");
    assert_eq!(a.state_hash(), b.state_hash());
}

/// The state hash of the sight of task HX-30 after 150 ticks on 256 x 256 cells is that of
/// task HX-29, on 1, 2 and 4 threads.
#[test]
fn same_hash_as_hx29_for_every_thread_count() {
    let mut a = Sim::new_rules(config(256, 1000), rules_cfg(), 1);
    let h1 = Threads(1);
    for _ in 0..150 {
        a.step(&h1);
    }
    let want = a.state_hash();
    for threads in [1, 2, 4] {
        let mut b = Sim::new_sight(config(256, 1000), rules_cfg(), threads);
        let h = Threads(threads);
        for _ in 0..150 {
            b.step(&h);
        }
        assert_eq!(b.state_hash(), want, "{} threads", threads);
    }
}

/// On the workload map of 512 x 512 cells, 700 ticks with 1,000 and with 2,400 entities: after
/// every 20th tick the sight of task HX-30 equals that of task HX-29 in both sets of every
/// observer, both counts, the cells seen and the fog memory; the state hash after the run is
/// the hash of task HX-29 (`docs/measurements/hex-tick-exact.md`, third run).
#[test]
fn sight_equals_hx29_every_20th_tick_512() {
    for (entities, want) in [(1000usize, 0x0a61_6da0_45750c38u64), (2400, 0x17c7_6138_2d84ee46)] {
        let mut a = Sim::new_rules(config(512, entities), rules_cfg(), 4);
        let mut b = Sim::new_sight(config(512, entities), rules_cfg(), 4);
        let h = Threads(4);
        for t in 0..700 {
            a.step(&h);
            b.step(&h);
            if t % 20 == 0 {
                same_sight(&a, &b, true).unwrap_or_else(|e| panic!("{} entities, tick {}: {}", entities, t, e));
            }
        }
        same_sight(&a, &b, true).unwrap();
        assert_eq!(a.state_hash(), want, "hash of task HX-29, {} entities", entities);
        assert_eq!(b.state_hash(), want, "{} entities", entities);
    }
}

/// `lane_masks` gives the bits of `lane_masks_portable` for random values, among them grounds
/// of 16 (outside the map), reaches of -1 (empty lanes), equal slopes and horizons, and the
/// slope of a cell outside the map.
#[test]
fn lane_masks_equal_portable() {
    let mut rng = Rng::new(5);
    let mut pick = |n: u64| rng.below(n) as i16;
    for _ in 0..200_000 {
        let mut p = Pass3::default();
        p.need = pick(28);
        for l in 0..LANES {
            p.ground[l] = pick(18) as u8;
            p.eye[l] = 1 + pick(16);
            p.r0[l] = 5 + pick(6);
            p.reach[l] = pick(28) - 1;
            p.hor[l] = pick(40);
            p.slope[l] = if pick(10) == 0 { i16::MAX } else { pick(40) };
            p.eslope[l] = if pick(10) == 0 { i16::MAX } else { p.slope[l] + pick(4) };
        }
        assert_eq!(lane_masks(&p), lane_masks_portable(&p), "{:?}", p);
    }
}

/// Applies entries to counts as `Sim::sight` order of work does for one observer of player 0,
/// returning the cells whose ground count rose from 0.
fn apply(counts: &mut BTreeMap<u32, (u16, u16)>, entries: &[u32]) -> Vec<u32> {
    let mut entered = Vec::new();
    for &e in entries {
        let c = e & CELL;
        let x = counts.entry(c).or_insert((0, 0));
        if e & ADD_UNIT != 0 {
            x.0 += 1;
        }
        if e & SUB_UNIT != 0 {
            x.0 -= 1;
        }
        if e & ADD_GROUND != 0 {
            if x.1 == 0 {
                entered.push(c);
            }
            x.1 += 1;
        }
        if e & SUB_GROUND != 0 {
            x.1 -= 1;
        }
    }
    entered.sort_unstable();
    entered
}

/// The cells of bit sets made at `cell`, as entries with the given bits.
fn cells_of(b: &Bits, cell: usize, width: usize, span: i32, unit: u32, ground: u32) -> Vec<u32> {
    let mut v = Vec::new();
    let (oc, or) = ((cell % width) as i64, (cell / width) as i64);
    for k in (MID - span)..=(MID + span) {
        for bit in 0..64 {
            let c = ((or - MID as i64 + k as i64) * width as i64 + oc - MID as i64 + bit) as u32;
            if b[0][k as usize] >> bit & 1 != 0 {
                v.push(c | unit);
            }
            if b[1][k as usize] >> bit & 1 != 0 {
                v.push(c | ground);
            }
        }
    }
    v
}

/// `diff` gives the counts and the cells whose ground came into sight of `Sim::sight` (every
/// new cell added, then every old cell removed), for observers that keep their cell, step to a
/// neighbouring cell, or move far (the second way of `diff`); words outside the spans hold
/// values that must be ignored.
#[test]
fn diff_gives_the_counts_of_adding_then_removing() {
    let width = 512usize;
    let col_max = 27;
    let mut rng = Rng::new(9);
    let mut far = 0;
    for case in 0..20_000 {
        let span_o = 1 + rng.below(30) as i32;
        let span_n = 1 + rng.below(30) as i32;
        let oc = 40 + rng.below(400) as usize;
        let or = 40 + rng.below(400) as usize;
        let (dc, dr) = match case % 4 {
            0 => (0i64, 0i64),
            1 => (rng.below(3) as i64 - 1, rng.below(3) as i64 - 1),
            2 => (rng.below(9) as i64 - 4, rng.below(9) as i64 - 4),
            _ => (rng.below(80) as i64 - 40, rng.below(80) as i64 - 40),
        };
        let old_cell = or * width + oc;
        let new_cell = ((or as i64 + dr) as usize) * width + (oc as i64 + dc) as usize;
        let mut old: Bits = [[0; ROWS]; 2];
        let mut new: Bits = [[0; ROWS]; 2];
        // Garbage outside the spans.
        for k in 0..ROWS {
            for s in 0..2 {
                if (k as i32 - MID).abs() > span_o {
                    old[s][k] = rng.next();
                }
                if (k as i32 - MID).abs() > span_n {
                    new[s][k] = rng.next();
                }
            }
        }
        let cols = (MID - col_max)..=(MID + col_max);
        for (b, span) in [(&mut old, span_o), (&mut new, span_n)] {
            for k in (MID - span)..=(MID + span) {
                let mut u = 0u64;
                for bit in cols.clone() {
                    if rng.below(3) == 0 {
                        u |= 1 << bit;
                    }
                }
                let g = u & rng.next();
                b[sight_keep::UNIT][k as usize] = u;
                b[sight_keep::GROUND][k as usize] = g;
            }
        }
        // Moving the new sets toward the old ones makes most cells common.
        if case % 4 != 3 && rng.below(2) == 0 {
            for k in (MID - span_n)..=(MID + span_n) {
                let ko = k as i64 + dr;
                if (ko - MID as i64).abs() <= span_o as i64 {
                    for s in 0..2 {
                        let x = old[s][ko as usize];
                        let x = if dc <= 0 { x << -dc } else { x >> dc };
                        new[s][k as usize] = x & (((1u64 << (2 * col_max + 1)) - 1) << (MID - col_max));
                    }
                }
            }
            for s in 0..2 {
                new[s][MID as usize] |= 1 << MID;
            }
        }
        if dc.abs() > (MID - col_max) as i64 {
            far += 1;
        }
        let mut base: BTreeMap<u32, (u16, u16)> = BTreeMap::new();
        for e in cells_of(&old, old_cell, width, span_o, ADD_UNIT, ADD_GROUND) {
            let x = base.entry(e & CELL).or_insert((0, 0));
            if e & ADD_UNIT != 0 {
                x.0 += 1 + (case % 2) as u16;
            } else {
                x.1 += 1;
            }
        }
        let mut want = base.clone();
        let mut entries = cells_of(&new, new_cell, width, span_n, ADD_UNIT, ADD_GROUND);
        entries.extend(cells_of(&old, old_cell, width, span_o, SUB_UNIT, SUB_GROUND));
        let want_entered = apply(&mut want, &entries);
        let mut got = base;
        let mut d = Vec::new();
        diff(&old, old_cell, span_o, &new, new_cell, span_n, width, col_max, &mut d);
        let got_entered = apply(&mut got, &d);
        want.retain(|_, v| *v != (0, 0));
        got.retain(|_, v| *v != (0, 0));
        assert_eq!(got, want, "case {}", case);
        assert_eq!(got_entered, want_entered, "case {}", case);
    }
    assert!(far > 0);
}
