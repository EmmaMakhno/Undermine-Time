//! Tests of the prototype PP2-01. Each test names the GDD section it checks.

use pp2_01_water_soil::bench;
use pp2_01_water_soil::params::Params;
use pp2_01_water_soil::scenarios;
use pp2_01_water_soil::sim::Sim;
use pp2_01_water_soil::soil::Soil;
use pp2_01_water_soil::world::World;
use pp2_01_water_soil::make_rule;

fn p() -> Params {
    Params::load()
}

/// RT-02, §7.1, §7.8: candidates B and C pass all four scenario tests.
#[test]
fn candidates_b_and_c_pass_all_four_scenarios() {
    let p = p();
    for rule in ["B", "C"] {
        for o in scenarios::all(&p, rule) {
            assert!(o.pass, "rule {rule} {}: {}", o.name, o.detail);
        }
    }
}

/// RT-02, §7.1: candidate A conserves volume but does not level out; it
/// fails the U-shaped tunnel and the pond.
#[test]
fn candidate_a_conserves_but_fails_levelling() {
    let p = p();
    for o in scenarios::all(&p, "A") {
        assert!(o.conserved, "rule A {} lost or made water", o.name);
    }
    assert!(!scenarios::u_tube(&p, "A").pass);
    assert!(!scenarios::pond(&p, "A").pass);
}

/// §19.4: the same start gives the same state, bit for bit.
#[test]
fn determinism_same_start_same_state() {
    let p = p();
    for rule in ["A", "B", "C"] {
        let run = || {
            let (mut sim, _) = bench::bench_sim(&p, rule, 128);
            for _ in 0..200 {
                sim.step_tick();
            }
            sim.w.hash()
        };
        assert_eq!(run(), run(), "rule {rule}");
    }
}

/// §7.1, RT-02: the benchmark map keeps its volume exactly with every rule
/// (water and soil, springs and pile sites counted).
#[test]
fn benchmark_map_conserves_volume() {
    let p = p();
    for rule in ["A", "B", "C"] {
        let (r, _) = bench::bench_run(&p, rule, 128, 400);
        assert!(r.conserved, "rule {rule}");
        assert!(r.water_moves > 0 && r.slides > 0, "rule {rule}: nothing happened");
    }
}

/// F-TICK.027: water and soil change only in update ticks.
#[test]
fn water_changes_only_in_update_ticks() {
    let p = p();
    let (mut sim, _) = bench::bench_sim(&p, "C", 128);
    for _ in 0..40 {
        let h = sim.w.hash();
        let upd = sim.step_tick();
        if !upd {
            assert_eq!(h, sim.w.hash());
        }
    }
    assert_eq!(sim.updates, 40 / p.interval as u64);
}

fn flat_stone(p: &Params, n: usize) -> World {
    let mut w = World::new(n, p.level_count);
    for c in 0..n * n {
        w.set_ground(c, p.idx(-5), p.level_count);
    }
    w
}

/// §6.3: soil dumped on one cell settles so that no cell stands more than
/// 1 level above a neighbour along the grid or 2 above a diagonal one; the
/// volume is kept; a pile 3 levels high reaches 2 cells out in every grid
/// direction.
#[test]
fn pile_rule_with_8_neighbours() {
    let p = p();
    let n = 32;
    let w = flat_stone(&p, n);
    let mut sim = Sim::new(p.clone(), w, make_rule("C", &p, n));
    let c = sim.w.col(16, 16);
    sim.dumps.push(c);
    let base = sim.w.height(c);
    // Dump until the top stands 3 levels above the ground.
    let mut guard = 0;
    while sim.w.height(c) < base + 3 || sim.soil.due() > 0 {
        if sim.w.height(c) >= base + 3 {
            sim.dumps.clear();
        }
        sim.update();
        guard += 1;
        assert!(guard < 10_000);
    }
    assert!(sim.soil.all_stable(&sim.w));
    assert_eq!(sim.w.soil_total(), sim.dumped);
    for (dx, dy) in [(0i32, -1i32), (1, 0), (0, 1), (-1, 0)] {
        let n2 = sim.w.nb(c, 2 * dx, 2 * dy).unwrap();
        assert!(sim.w.height(n2) > base, "pile does not reach 2 cells out");
    }
    for y in 0..n {
        for x in 0..n {
            let a = sim.w.col(x, y);
            for (i, (dx, dy)) in pp2_01_water_soil::world::DIRS8.iter().enumerate() {
                if let Some(b) = sim.w.nb(a, *dx, *dy) {
                    let lim = if i < 4 { p.slope_max } else { p.diagonal_slope_max };
                    assert!(sim.w.height(a) as i64 - sim.w.height(b) as i64 <= lim);
                }
            }
        }
    }
}

/// §19.4: one update processes at most param:soil.slide.tick_count_max
/// slides; the rest stay due and are processed in later updates.
#[test]
fn slides_per_update_are_limited() {
    let p = p();
    let n = 64;
    let mut w = flat_stone(&p, n);
    let mut soil = Soil::new(&p, n * n, p.slides_per_update);
    for y in 16..48 {
        for x in 16..48 {
            let c = w.col(x, y);
            w.set_ground(c, p.level_count - 1, p.idx(-4));
            soil.touch(c);
        }
    }
    let start = w.soil_total();
    let mut changed = Vec::new();
    let mut updates = 0;
    loop {
        soil.update(&mut w, &mut changed);
        assert!(soil.last <= p.slides_per_update);
        updates += 1;
        if soil.last == 0 {
            break;
        }
    }
    assert!(updates > 2, "the collapse should take several updates");
    assert_eq!(w.soil_total(), start);
    assert!(soil.all_stable(&w));
}

/// §6.3, §7.7: soil that slides into water pushes the water up; no water is
/// lost.
#[test]
fn soil_into_water_keeps_water() {
    let p = p();
    let n = 16;
    let mut w = flat_stone(&p, n);
    let c = w.col(8, 8);
    w.set_ground(c, p.idx(2), p.idx(-4));
    let nb = w.col(9, 8);
    w.fill(nb, p.idx(-4), p.idx(-4));
    let water = w.water_total();
    let mut sim = Sim::new(p.clone(), w, make_rule("C", &p, n));
    sim.touch_all();
    for _ in 0..50 {
        sim.update();
    }
    assert!(sim.soil.slides > 0);
    assert_eq!(sim.w.water_total(), water);
}

/// §7.8: the flow of the sluice is the orifice equation in fixed point: the
/// square root is that of F-FIX.014 and products round by F-FIX.005.
#[test]
fn sluice_flow_values() {
    let p = p();
    let one = p.one() as f64;
    for (a, dh) in [(1, 1), (4, 4), (3, 2), (8, 7)] {
        let q = pp2_01_water_soil::sim::Sluice::flow_per_s(&p, a, dh) as f64 / one;
        let cd = p.cd as f64 / one;
        let g = p.g as f64 / one;
        let expect = cd * a as f64 * (2.0 * g * dh as f64).sqrt();
        assert!((q - expect).abs() < 1e-6, "A {a} dh {dh}: {q} against {expect}");
    }
    assert_eq!(pp2_01_water_soil::sim::Sluice::flow_per_s(&p, 4, 0), 0);
}

/// §7.1, §7.8: in the sluice scenario, B and C hold a cube back only when
/// no dry cube of the target cell lies below the source surface. This
/// happens only at a level difference of 1, and never by an empty source.
#[test]
fn sluice_cubes_held_back_only_at_level_difference_one() {
    let p = p();
    for rule in ["B", "C"] {
        let (count, dh) = scenarios::sluice_held_back(&p, rule);
        assert!(count > 0, "rule {rule}: no cube held back");
        assert_eq!(dh, vec![1], "rule {rule}: level differences {dh:?}");
    }
}
