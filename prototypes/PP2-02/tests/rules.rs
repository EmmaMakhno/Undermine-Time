//! Tests of the movement rules on small hand-built maps, and of the scenario.

use pp2_02_path::fixed::Fx;
use pp2_02_path::graph::{step_between, UnitSpec};
use pp2_02_path::map::{Builder, Map, F_WATER};
use pp2_02_path::path::{Route, Searcher};
use pp2_02_path::rules::CostTable;
use pp2_02_path::sim::{Config, Strategy, World};

fn spec(player: u8, soldiers: u8) -> UnitSpec {
    UnitSpec { player, soldiers }
}

fn route(m: &Map, from: (i32, i32), to: (i32, i32), u: UnitSpec) -> Route {
    let ct = CostTable::admissible();
    let mut s = Searcher::new(m.node_count());
    let a = m.cell(from.0, from.1).unwrap();
    let b = m.cell(to.0, to.1).unwrap();
    s.astar(m, &ct, a, b, u, &|_| false, 1_000_000)
}

/// Time of a route in ticks, summed from the steps the movement takes.
fn route_time(m: &Map, r: &Route, u: UnitSpec) -> Fx {
    let ct = CostTable::new();
    let mut t = Fx::ZERO;
    for w in r.nodes.windows(2) {
        t = t.add(step_between(m, &ct, w[0], w[1], u).expect("step").cost);
    }
    t
}

/// A 32 x 32 flat map at level 0 with a wall of height 4 along x = 16, owned by player 0.
fn walled() -> Builder {
    let mut b = Builder::flat(32, 0);
    for y in 0..32 {
        b.wall(16, y, 4, 0);
    }
    b
}

#[test]
fn a_wall_without_opening_blocks() {
    let m = walled().freeze();
    let r = route(&m, (4, 10), (28, 10), spec(0, 1));
    assert!(!r.complete);
}

#[test]
fn gate_passing_rule_and_closing() {
    // §5.5: a gate of height 1 passes 1 soldier, ducks 2, blocks 3.
    let mut b = walled();
    b.gate(16, 10, 1, 4, 0);
    let mut m = b.freeze();
    let r1 = route(&m, (4, 10), (28, 10), spec(1, 1));
    assert!(r1.complete, "an open gate lets any unit pass, also an enemy");
    let r2 = route(&m, (4, 10), (28, 10), spec(0, 2));
    assert!(r2.complete);
    assert!(route_time(&m, &r2, spec(0, 2)) > route_time(&m, &r1, spec(0, 1)), "the 2-soldier unit ducks");
    let r3 = route(&m, (4, 10), (28, 10), spec(0, 3));
    assert!(!r3.complete, "height 2 does not pass a gate of height 1");
    // A closed gate blocks every unit.
    let c = m.cell(16, 10).unwrap();
    m.set_clear(c, 0);
    assert!(!route(&m, (4, 10), (28, 10), spec(0, 1)).complete);
}

#[test]
fn ducking_time_is_v0_e_minus_k() {
    let mut b = walled();
    b.gate(16, 10, 2, 4, 0);
    let m = b.freeze();
    let ct = CostTable::new();
    let a = m.cell(15, 10).unwrap();
    let g = m.cell(16, 10).unwrap();
    let t3 = step_between(&m, &ct, a, g, spec(0, 3)).unwrap().cost.to_f64();
    let t4 = step_between(&m, &ct, a, g, spec(0, 4)).unwrap().cost.to_f64();
    let t5 = step_between(&m, &ct, a, g, spec(0, 5)).unwrap().cost.to_f64();
    assert!(step_between(&m, &ct, a, g, spec(0, 6)).is_none());
    assert!((t3 - 10.0).abs() < 1e-6);
    assert!((t3 / t4 - 0.3679).abs() < 1e-4, "37% speed");
    assert!((t3 / t5 - 0.1353).abs() < 1e-4, "14% speed");
}

#[test]
fn ramp_leads_onto_the_wall_top_and_down_the_other_side() {
    // §6.4: soil piled up to the wall's height on both sides.
    let mut b = walled();
    for d in 1..=4 {
        let lvl = 4 - (d as i8 - 1);
        let (x1, x2) = (16 - d, 16 + d);
        let c1 = b.c(x1, 10) as usize;
        let c2 = b.c(x2, 10) as usize;
        b.ground_z[c1] = lvl;
        b.ground_z[c2] = lvl;
    }
    let m = b.freeze();
    let r = route(&m, (4, 10), (28, 10), spec(1, 6));
    assert!(r.complete);
    let top = r.nodes.iter().any(|&n| m.kind(n) == pp2_02_path::map::Kind::WallTop);
    assert!(top, "the route runs over the wall top");
}

#[test]
fn a_one_level_step_is_walked_and_two_levels_are_a_cliff() {
    let mut b = Builder::flat(16, 0);
    for y in 0..16 {
        let c = b.c(8, y) as usize;
        b.ground_z[c] = 2;
    }
    let m = b.freeze();
    assert!(!route(&m, (2, 5), (8, 5), spec(0, 1)).complete, "a step of 2 levels is a cliff (§10.5)");
    let mut b = Builder::flat(16, 0);
    for y in 0..16 {
        for x in 8..16 {
            let c = b.c(x, y) as usize;
            b.ground_z[c] = if x == 8 { 1 } else { 2 };
        }
    }
    let m = b.freeze();
    let r = route(&m, (2, 5), (12, 5), spec(0, 1));
    assert!(r.complete);
}

#[test]
fn ladder_carries_units_up_to_its_size_over_the_wall() {
    let mut b = walled();
    b.ladder(16, 10, (15, 10), (17, 10), 3);
    let m = b.freeze();
    let r = route(&m, (15, 10), (17, 10), spec(1, 3));
    assert!(r.complete);
    // 4-level wall: 4/1.8 s up and 4/2.2 s down = 80.8 ticks, 4.0 s (§5.6, §19.7).
    let t = route_time(&m, &r, spec(1, 3)).to_f64();
    assert!((t - 80.808).abs() < 0.01, "{t}");
    assert!(!route(&m, (15, 10), (17, 10), spec(1, 4)).complete, "4 soldiers do not climb a ladder for 3");
}

#[test]
fn towers_let_only_their_owner_onto_the_walls() {
    let mut b = walled();
    b.tower(16, 4, 0); // cells (16..18, 4..6) replace part of the wall
    let m = b.freeze();
    let top = m.floors(m.cell(16, 12).unwrap()).1.start;
    let ct = CostTable::new();
    let mut s = Searcher::new(m.node_count());
    let a = m.cell(10, 12).unwrap();
    let own = s.astar(&m, &ct, a, top, spec(0, 1), &|_| false, 1_000_000);
    assert!(own.complete, "the owner reaches the wall top through its tower (§5.1)");
    let enemy = s.astar(&m, &ct, a, top, spec(1, 1), &|_| false, 1_000_000);
    assert!(!enemy.complete, "an enemy cannot enter the tower");
}

#[test]
fn tunnel_height_limits_units() {
    // §6.1: the passing rule applies with tunnel height in place of gate height.
    let mut b = walled();
    // Open cuts down to level -3 on both sides, then a tunnel of height 1 under the wall.
    for (i, x) in [(0, 12), (1, 11), (2, 10)] {
        let c = b.c(x, 10) as usize;
        b.ground_z[c] = -3 + i as i8;
        let c = b.c(32 - x, 10) as usize;
        b.ground_z[c] = -3 + i as i8;
    }
    for x in 13..=19 {
        b.tunnel(x, 10, -3, 1);
    }
    let m = b.freeze();
    let r1 = route(&m, (4, 10), (28, 10), spec(0, 1));
    assert!(r1.complete);
    assert!(r1.nodes.iter().any(|&n| m.kind(n) == pp2_02_path::map::Kind::Tunnel));
    assert!(route(&m, (4, 10), (28, 10), spec(0, 2)).complete, "2 soldiers duck through");
    assert!(!route(&m, (4, 10), (28, 10), spec(0, 3)).complete, "3 soldiers are too tall");
}

#[test]
fn no_corner_cutting_through_a_diagonal_wall() {
    // A diagonal wall drawn as every cell its line touches (§5.1).
    let mut b = Builder::flat(16, 0);
    for i in 0..15 {
        b.wall(i, i, 2, 0);
        b.wall(i + 1, i, 2, 0);
    }
    let m = b.freeze();
    assert!(!route(&m, (10, 2), (2, 10), spec(0, 1)).complete);
}

#[test]
fn water_doubles_speed_and_the_route_uses_it() {
    let mut b = Builder::flat(40, 0);
    // A channel along y = 20, the direct line y = 5 is land.
    for x in 0..40 {
        let c = b.c(x, 20) as usize;
        b.flags[c] |= F_WATER;
    }
    let m = b.freeze();
    let r = route(&m, (0, 20), (39, 20), spec(0, 1));
    let t = route_time(&m, &r, spec(0, 1)).to_f64();
    assert!((t - 39.0 * 5.0).abs() < 1e-6, "{t}");
}

#[test]
fn scenario_keeps_one_unit_per_cell_and_is_deterministic() {
    let cfg = |strategy| Config {
        side: 256,
        players: 4,
        units: 400,
        warm_ticks: 20,
        active_ticks: 300,
        drain_ticks: 8000,
        // The same density of terrain changes as 100 per second on 512 x 512 cells.
        changes_per_s: 25,
        ..Config::standard(400, 5, strategy)
    };
    for strategy in [Strategy::PerUnit, Strategy::Shared, Strategy::Field] {
        let mut a = World::new(cfg(strategy));
        let mut b = World::new(cfg(strategy));
        for t in 0..400 {
            a.step();
            b.step();
            if t % 50 == 0 {
                a.check_invariants();
            }
        }
        assert_eq!(a.state_hash(), b.state_hash(), "same seed, same state (§19.4)");
        let mut w = World::new(cfg(strategy));
        w.run();
        w.check_invariants();
        let s = &w.stats;
        assert!(s.ordered > 200, "{}", s.ordered);
        let counted = s.ordered - s.superseded;
        let na = w.not_arrived();
        // The `RT-04` limit of 1% is checked by the measurement on the full map;
        // this small map has few orders, so the test allows 3%.
        assert!(na * 100 <= 3 * counted, "{strategy:?}: {na} of {counted} did not arrive: {:?}", s);
        assert_eq!(w.open_orders(), 0, "{strategy:?}: {:?}", w.open_report());
    }
}

#[test]
fn gate_closes_in_3_s_and_opens_in_1_s() {
    use pp2_02_path::map::GateState;
    // §5.5: T_close = 3 s = 60 ticks, T_open = T_close / 3 = 1 s = 20 ticks.
    // No units and no terrain changes: only the gate orders change the map.
    let cfg = Config { units: 0, changes_per_s: 0, ..Config::standard(0, 1, Strategy::Shared) };
    let mut w = World::new(cfg);
    let c = w.map.gates[0].cell as usize;
    let h = w.map.gates[0].height;
    assert_eq!(w.map.ground_clear[c], h);
    // Tick 0 orders gate 0 to close. It stays passable for 60 ticks.
    for _ in 0..59 {
        w.step();
    }
    assert_eq!(w.map.gates[0].state, GateState::Closing(1));
    assert_eq!(w.map.ground_clear[c], h, "a closing gate is passable");
    w.step();
    assert_eq!(w.map.gates[0].state, GateState::Closed);
    assert_eq!(w.map.ground_clear[c], 0);
    // 16 gates, one order every 40 ticks: tick 640 orders gate 0 to open.
    while w.tick < 640 {
        w.step();
    }
    for _ in 0..19 {
        w.step();
    }
    assert!(matches!(w.map.gates[0].state, GateState::Opening(1)));
    assert_eq!(w.map.ground_clear[c], 0, "an opening gate is not passable yet");
    w.step();
    assert_eq!(w.map.gates[0].state, GateState::Open);
    assert_eq!(w.map.ground_clear[c], h);
}
