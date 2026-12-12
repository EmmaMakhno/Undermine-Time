//! Task HX-27 (`docs/measurements/hex-tick-exact.md`, pass condition point 6): every method of
//! the tick loop of `src/tick_exact.rs` gives the exact result of its rule, and 1, 2 and 4
//! threads give the same state. Run with `cargo test --release`.
use hx_01_hex_vs_square::alt::Alt as AltSeq;
use hx_01_hex_vs_square::alt_par::{self, Alt, BlockData, Local, RepairWork, Work};
use hx_01_hex_vs_square::fog::{Column, FogDirect};
use hx_01_hex_vs_square::grid::{Grid, Shape};
use hx_01_hex_vs_square::lgraph::{self, LGraph, Reference};
use hx_01_hex_vs_square::rng::Rng;
use hx_01_hex_vs_square::sight::Observer;
use hx_01_hex_vs_square::sight_obs::GROUND;
use hx_01_hex_vs_square::sight_tree::{LineTrees, EYE};
use hx_01_hex_vs_square::targets::NONE;
use hx_01_hex_vs_square::terrain;
use hx_01_hex_vs_square::tick_exact::{self, target_direct, Config, Host, Sim};
use hx_01_hex_vs_square::units::PLAYERS;
use hx_01_hex_vs_square::water3::Water3;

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

fn config(side: usize, entities: usize, every_body: bool) -> Config {
    Config { side, entities, levels: LEVELS, slow_interval: 4, join_step: 8, every_body, fast: false }
}

/// The overlay copy of `alt_par.rs`, updated with its jobs (blocks and landmarks taken one at a
/// time here), gives the blocks, area numbers and landmark values of `alt.rs` after the same
/// terrain changes, and the same route times as Dijkstra's search.
#[test]
fn overlay_copy_equals_alt() {
    let g = Grid::new(Shape::Hex, 256, 256);
    let w = terrain::hills(g, LEVELS, 7);
    let mut lg = LGraph::new(&w);
    let mut seq = AltSeq::new(&lg, 8, 16);
    let mut par = Alt::new(&lg, 8, 16);
    let mut rng = Rng::new(29);
    let mut local = Local::new(par.cells);
    let mut rw = RepairWork::default();
    for _tick in 0..40 {
        let mut cells = Vec::new();
        while cells.len() < 5 {
            let c = rng.below(g.cells() as u64) as usize;
            let dz = if rng.below(2) == 0 { 1 } else { -1 };
            if w.blocked[c] == 0 {
                cells.push(lg.change_surface(c, dz));
            }
        }
        seq.update(&lg, &cells);
        let (blocks, slots) = par.plan_update(&lg, &cells);
        let mut out: Vec<BlockData> = blocks.iter().map(|_| BlockData::default()).collect();
        for (j, &b) in blocks.iter().enumerate().rev() {
            par.block_data(&lg, b as usize, &mut local, &mut out[j]);
        }
        let comps = par.install_blocks(&blocks, &mut out);
        par.update_areas(&blocks, &slots, &comps);
        let seeds = par.seeds(&blocks, &slots);
        let mut lm = par.take_lm();
        let view = Alt::lm_view(&mut lm);
        for i in (0..par.k).rev() {
            par.repair_one(&view, i, &seeds, &mut rw);
        }
        par.put_lm(lm);
        assert_eq!(seq.lm, par.lm, "landmark values");
        assert_eq!(seq.label, par.label, "area numbers");
        for b in 0..seq.data.len() {
            let (x, y) = (&seq.data[b], &par.data[b]);
            assert!(x.bnd == y.bnd && x.off == y.off && x.adj == y.adj && x.pred == y.pred && x.comp == y.comp && x.up == y.up, "block {}", b);
        }
    }
    let mut work = Work::new(&par);
    let mut reference = Reference::new(&lg);
    let mut route = Vec::new();
    for _ in 0..300 {
        let a = lg.surface(rng.below(g.cells() as u64) as usize);
        let b = lg.surface(rng.below(g.cells() as u64) as usize);
        let got = par.run(&lg, &mut work, a, b, &mut route);
        assert_eq!(got, reference.run(&lg, a, b), "route time");
        if let Some(t) = got {
            assert_eq!(lgraph::route_time(&lg, a, b, &route), Some(t), "route is a chain of allowed steps");
        }
    }
    let _ = alt_par::KMAX;
}

/// Taking only the due bodies gives the same water and counted inflows as taking every body
/// (the every-body probe of `W2-water.md`), with terrain changes next to the water; the volume
/// is kept.
#[test]
fn water_due_equals_every_body() {
    let (w0, springs0, lake) = tick_exact::world(256, LEVELS);
    let total0 = w0.water_total();
    let mut runs = Vec::new();
    for every in [false, true] {
        let (mut w, mut springs, _) = tick_exact::world(256, LEVELS);
        let mut water = Water3::new(&w);
        water.every_body = every;
        let mut rng = Rng::new(5);
        for t in 0..400 {
            // Lower one rim cell of a lake now and then, so that water leaves it.
            if t % 10 == 5 {
                loop {
                    let c = rng.below(w.grid.cells() as u64) as usize;
                    let mut nb = [0usize; 8];
                    let n = w.grid.sides(c, &mut nb);
                    if !lake[c] && nb[..n].iter().any(|&x| lake[x]) && w.ground(c) > 3 {
                        let gr = w.ground(c);
                        w.solid[c] &= !(1 << (gr - 1));
                        water.touch(c);
                        break;
                    }
                }
            }
            if t % 4 == 0 {
                water.update(&mut w, &mut springs);
            }
        }
        let emitted: u64 = springs.iter().map(|s| s.emitted).sum();
        assert_eq!(w.water_total(), total0 + emitted, "volume kept");
        assert!(water.moves > 1000, "the water moved");
        runs.push((w.water.clone(), springs.iter().map(|s| (s.owed, s.emitted)).collect::<Vec<_>>()));
    }
    assert!(runs[0] == runs[1], "due bodies only gives the water of every body");
    let _ = springs0;
}

/// The tick loop on a map of 256 x 256 cells: in every tick the targets equal those of the rule
/// applied to every pair of units; after the run the sight counts equal a full computation,
/// the observer computation equals `sight_tree.rs` (line to the ground, and with `EYE` eye to
/// eye), the fog memory equals full copies, the overlay gives Dijkstra's route times; and 1, 2
/// and 4 threads give the same state hash.
#[test]
fn tick_loop_exact_and_same_for_every_thread_count() {
    let side = 256;
    let cells = side * side;
    let ticks = 80;
    let mut hashes = Vec::new();
    for threads in [1usize, 2, 4] {
        let host = Threads(threads);
        let mut sim = Sim::new(config(side, 1000, false), threads);
        let check = threads == 2;
        let mut fd = FogDirect::new(PLAYERS, cells);
        let mut seen_ever = vec![false; PLAYERS * cells];
        let fog_tick = |sim: &Sim, fd: &mut FogDirect, seen_ever: &mut Vec<bool>| {
            for p in 0..PLAYERS {
                for c in 0..cells {
                    if sim.counts_ground[p * cells + c] > 0 {
                        fd.write(p, c, Column::of(&sim.w, c));
                        seen_ever[p * cells + c] = true;
                    }
                }
            }
        };
        if check {
            fog_tick(&sim, &mut fd, &mut seen_ever);
        }
        for _ in 0..ticks {
            let prev = sim.target.clone();
            sim.step(&host);
            if check {
                for i in 0..sim.pop.units.len() {
                    assert_eq!(sim.target[i], target_direct(&sim.pop.units, &sim.counts_unit, cells, prev[i], i), "target of unit {}", i);
                }
                fog_tick(&sim, &mut fd, &mut seen_ever);
            }
        }
        if check {
            assert!(sim.counts.targeted > 0 && sim.counts.steps > 0 && sim.counts.water_moves > 0 && sim.counts.join_searches > 0);
            assert!(sim.sight_full_check(), "sight counts equal a full computation");
            for p in 0..PLAYERS {
                for c in 0..cells {
                    let want = if seen_ever[p * cells + c] { Some(fd.view(p, c)) } else { None };
                    assert_eq!(sim.fog_view(p, c), want, "fog memory of player {} cell {}", p, c);
                }
            }
            // The observer computation against sight_tree.rs on the final map.
            let obs: Vec<Observer> = sim.pop.units.iter().map(|u| Observer { cell: u.cell as usize, player: u.player, r0: u.r0 as i32 }).collect();
            let mut lt = LineTrees::new(tick_exact::SIGHT_R_MAX);
            let (mut ground, mut eye) = (Vec::new(), Vec::new());
            lt.compute(&sim.w, &obs, PLAYERS, &mut ground);
            lt.compute_with(&sim.w, &obs, PLAYERS, &mut eye, EYE);
            for p in 0..PLAYERS {
                for c in 0..cells {
                    let k = p * cells + c;
                    assert_eq!(ground[k] != 0, sim.counts_ground[k] > 0, "ground sight");
                    assert_eq!(eye[k] != 0, sim.counts_unit[k] > 0, "unit sight");
                }
            }
            // Route times on the final map.
            let mut work = Work::new(&sim.alt);
            let mut reference = Reference::new(&sim.lg);
            let mut rng = Rng::new(77);
            let mut route = Vec::new();
            for _ in 0..200 {
                let a = sim.lg.surface(rng.below(cells as u64) as usize);
                let b = sim.lg.surface(rng.below(cells as u64) as usize);
                assert_eq!(sim.alt.run(&sim.lg, &mut work, a, b, &mut route), reference.run(&sim.lg, a, b), "route time");
            }
            let _ = GROUND;
        }
        let some = sim.target.iter().filter(|&&t| t != NONE).count();
        assert!(some > 0, "some units have targets");
        hashes.push(sim.state_hash());
    }
    assert_eq!(hashes[0], hashes[1], "2 threads");
    assert_eq!(hashes[0], hashes[2], "4 threads");
}
