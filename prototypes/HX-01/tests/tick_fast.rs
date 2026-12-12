//! Task HX-28 (`docs/measurements/hex-tick-exact.md`, section "Second run"): the water of
//! `water_keep.rs` and the upkeep of `alt_par::keep` give the same results as the methods of
//! task HX-27 after every update and every tick. Run with `cargo test --release`.
use hx_01_hex_vs_square::alt_par::Alt;
use hx_01_hex_vs_square::rng::Rng;
use hx_01_hex_vs_square::tick_exact::{self, Config, Host, Sim};
use hx_01_hex_vs_square::water3::Water3;
use hx_01_hex_vs_square::water_keep::WaterKeep;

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

fn config(side: usize, entities: usize, every_body: bool, fast: bool) -> Config {
    Config { side, entities, levels: LEVELS, slow_interval: 4, join_step: 8, every_body, fast }
}

/// W-WATER.009 to W-WATER.016: the kept bodies give, after every update, the water and the
/// counted inflows of `water3.rs` with due bodies only and with every body due (the every-body
/// probe), on the lakes and springs of the workload with rim cells lowered (water runs out of
/// a lake and splits off) and ground raised and lowered next to the water; the kept bodies and
/// receiver sets equal those formed from scratch.
#[test]
fn kept_bodies_equal_due_and_every_body() {
    let (w0, _, lake) = tick_exact::world(256, LEVELS);
    let total0 = w0.water_total();
    let (mut wa, mut sa, _) = tick_exact::world(256, LEVELS);
    let (mut wb, mut sb, _) = tick_exact::world(256, LEVELS);
    let (mut wk, mut sk, _) = tick_exact::world(256, LEVELS);
    let mut due = Water3::new(&wa);
    let mut every = Water3::new(&wb);
    every.every_body = true;
    let mut keep = WaterKeep::new(&wk);
    let mut rng = Rng::new(5);
    let cells = wa.grid.cells();
    let mut updates = 0;
    for t in 0..800 {
        // Lower one rim cell of a lake now and then; raise or lower the ground of a cell next
        // to a lake or a cell holding water in other ticks.
        if t % 10 == 5 || t % 7 == 3 {
            loop {
                let c = rng.below(cells as u64) as usize;
                let mut nb = [0usize; 8];
                let n = wa.grid.sides(c, &mut nb);
                let near = nb[..n].iter().any(|&x| lake[x] || wa.water[x] != 0);
                if lake[c] || !near {
                    continue;
                }
                let gr = wa.ground(c);
                let up = t % 7 == 3 && rng.below(2) == 0;
                if up {
                    if gr >= 13 || wa.water[c] & (1 << gr) != 0 {
                        continue;
                    }
                    for w in [&mut wa, &mut wb, &mut wk] {
                        w.solid[c] |= 1 << gr;
                    }
                } else {
                    if gr <= 3 {
                        continue;
                    }
                    for w in [&mut wa, &mut wb, &mut wk] {
                        w.solid[c] &= !(1 << (gr - 1));
                    }
                }
                due.touch(c);
                every.touch(c);
                keep.touch(c);
                break;
            }
        }
        if t % 4 == 0 {
            due.update(&mut wa, &mut sa);
            every.update(&mut wb, &mut sb);
            keep.update(&mut wk, &mut sk);
            updates += 1;
            assert!(wa.water == wb.water, "due bodies equal every body, update {}", updates);
            assert!(wk.water == wa.water, "kept bodies equal due bodies, update {}", updates);
            let f = |s: &[hx_01_hex_vs_square::water::Spring]| s.iter().map(|x| (x.owed, x.emitted)).collect::<Vec<_>>();
            assert_eq!(f(&sk), f(&sa), "counted inflows");
            assert_eq!(f(&sb), f(&sa), "counted inflows, every body");
            if updates % 10 == 1 {
                assert!(keep.check(&wk), "kept bodies and receivers equal those formed from scratch, update {}", updates);
            }
        }
    }
    let emitted: u64 = sk.iter().map(|s| s.emitted).sum();
    assert_eq!(wk.water_total(), total0 + emitted, "volume kept");
    assert_eq!(keep.moves, due.moves, "same moves");
    assert!(keep.moves > 2000 && keep.splits > 0 && keep.reforms > 0 && keep.distance_searches > 0, "water moved, bodies split and formed again, distances computed: {} {} {} {}", keep.moves, keep.splits, keep.reforms, keep.distance_searches);
}

/// The tick loop with `Config::fast` on a map of 256 x 256 cells: after every tick the water,
/// the counted inflows, the walk graph, the overlay blocks and cross steps, the area numbers
/// and the landmark values equal those of the methods of task HX-27, and the water equals that
/// of the every-body probe; after the run the blocks, cross steps and area numbers equal a full
/// rebuild of the overlay on the changed map, and the kept water equals its bodies formed from
/// scratch. 1, 2 and 4 threads give the state hash of task HX-27.
#[test]
fn fast_tick_equals_hx27_and_same_for_every_thread_count() {
    let side = 256;
    let ticks = 120;
    let host2 = Threads(2);
    let mut old = Sim::new(config(side, 1000, false, false), 2);
    let mut every = Sim::new(config(side, 1000, true, false), 2);
    let mut fast = Sim::new(config(side, 1000, false, true), 2);
    for t in 0..ticks {
        old.step(&host2);
        every.step(&host2);
        fast.step(&host2);
        assert!(fast.w.water == old.w.water && fast.w.solid == old.w.solid, "map, tick {}", t);
        assert!(every.w.water == old.w.water, "every body, tick {}", t);
        let f = |s: &Sim| s.springs.iter().map(|x| (x.owed, x.emitted)).collect::<Vec<_>>();
        assert_eq!(f(&fast), f(&old), "counted inflows, tick {}", t);
        assert!(fast.lg.z == old.lg.z, "walk graph, tick {}", t);
        assert!(fast.alt.label == old.alt.label, "area numbers, tick {}", t);
        assert!(fast.alt.lm == old.alt.lm, "landmark values, tick {}", t);
        assert!(fast.alt.cross == old.alt.cross, "cross steps, tick {}", t);
        for b in 0..old.alt.data.len() {
            let (x, y) = (&old.alt.data[b], &fast.alt.data[b]);
            assert!(x.bnd == y.bnd && x.off == y.off && x.adj == y.adj && x.pred == y.pred && x.comp == y.comp && x.ncomp == y.ncomp && x.up == y.up, "block {}, tick {}", b, t);
        }
        if t % 4 == 0 {
            assert!(fast.keep.as_ref().unwrap().check(&fast.w), "kept water, tick {}", t);
        }
    }
    let ak = fast.area_keep.as_ref().unwrap();
    assert!(ak.kept > 0 && ak.full > 0, "area numbers kept and numbered again: {} {}", ak.kept, ak.full);
    assert!(fast.counts.water_moves > 0 && fast.counts.seeds > 0);
    // A full rebuild of the overlay on the changed walk graph.
    let full = Alt::new(&fast.lg, tick_exact::BLOCK, tick_exact::LANDMARKS);
    assert!(full.label == fast.alt.label, "area numbers equal a full rebuild");
    assert!(full.cross == fast.alt.cross, "cross steps equal a full rebuild");
    for b in 0..full.data.len() {
        let (x, y) = (&full.data[b], &fast.alt.data[b]);
        assert!(x.bnd == y.bnd && x.off == y.off && x.adj == y.adj && x.pred == y.pred && x.comp == y.comp && x.up == y.up, "block {} equals a full rebuild", b);
    }
    let want = old.state_hash();
    assert_eq!(fast.state_hash(), want, "state hash of task HX-27");
    for threads in [1usize, 4] {
        let host = Threads(threads);
        let mut sim = Sim::new(config(side, 1000, false, true), threads);
        for _ in 0..ticks {
            sim.step(&host);
        }
        assert_eq!(sim.state_hash(), want, "{} threads", threads);
    }
}

/// The workload of `docs/measurements/hex-tick-exact.md` (512 x 512 cells, 100 warm-up and 600
/// measured ticks) with `Config::fast`: the water and the overlay equal those of the methods of
/// task HX-27 after every tick, and the state hash equals the hash that task HX-27 measured for
/// each entity count (2,400: `b4d31709411fba1b`; 1,000: `f1d853b9269ced18`).
#[test]
fn fast_tick_512_gives_the_hash_of_hx27() {
    let one = tick_exact::One;
    let ticks = tick_exact::WARMUP + 600;
    for (entities, want) in [(2400usize, 0xb4d3_1709_411f_ba1bu64), (1000, 0xf1d8_53b9_269c_ed18)] {
        let mut fast = Sim::new(config(512, entities, false, true), 1);
        let mut old = if entities == 2400 { Some(Sim::new(config(512, entities, false, false), 1)) } else { None };
        for t in 0..ticks {
            fast.step(&one);
            if let Some(o) = old.as_mut() {
                o.step(&one);
                assert!(fast.w.water == o.w.water, "water, tick {}", t);
                assert!(fast.alt.label == o.alt.label && fast.alt.lm == o.alt.lm, "overlay, tick {}", t);
            }
        }
        assert_eq!(fast.state_hash(), want, "{} entities", entities);
    }
}
