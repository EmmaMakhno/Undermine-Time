//! Task HX-22: the overlay search of `src/crp.rs` returns the time of the fastest route
//! (`docs/measurements/hex-routes-exact.md`, threshold 1; owner's decision on Q-GEN-075; the
//! route search of U-MOVE.027). The reference is Dijkstra's search over single cells
//! (`path2.rs` with estimate weight 0 and no node limit). Run with `cargo test --release`:
//! the scenario map has 512 x 512 cells.
use hx_01_hex_vs_square::crp::{self, Crp, DOWN, UP};
use hx_01_hex_vs_square::grid::{Grid, Shape, ONE};
use hx_01_hex_vs_square::path2::Walk;
use hx_01_hex_vs_square::rng::Rng;
use hx_01_hex_vs_square::terrain::{self, World};

const LEVELS: usize = 15;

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

/// U-MOVE.027, Q-GEN-075: for every search of the route scenario, with blocks of 8, 16 and 32
/// cells, the overlay search reaches the goal exactly when Dijkstra's search does, with the
/// same time, and its cell route is a chain of allowed steps whose step times sum to it.
#[test]
fn overlay_time_equals_exact_time_on_route_scenario() {
    let g = Grid::new(Shape::Hex, 512, 512);
    let w = terrain::hills(g, LEVELS, 7);
    let walk = Walk::new(&w);
    let mut dij = Walk::new(&w);
    let ps = pairs(&w, 1000, 11);
    let exact: Vec<Option<i64>> = ps.iter().map(|&(a, b)| dij.run(&g, a, b, u32::MAX, 0)).collect();
    assert_eq!(exact.iter().filter(|x| x.is_some()).count(), 968);
    let mut route = Vec::new();
    for size in [8, 16, 32] {
        let mut c = Crp::new(&walk, &g, size);
        for (k, &(a, b)) in ps.iter().enumerate() {
            let t = c.run(&walk, &g, a, b, &mut route);
            assert_eq!(t, exact[k], "block side {}, search {}", size, k);
            if let Some(t) = t {
                assert_eq!(crp::route_time(&walk, &g, a, b, &route), Some(t), "route of search {}", k);
            }
        }
    }
}

/// U-MOVE.018, U-MOVE.027: a command of 50 units with one goal gives every unit the time of
/// its fastest route (20 commands, as the `command` scenario of `routes3`).
#[test]
fn command_times_equal_exact_times() {
    let g = Grid::new(Shape::Hex, 512, 512);
    let w = terrain::hills(g, LEVELS, 7);
    let walk = Walk::new(&w);
    let mut dij = Walk::new(&w);
    let mut c = Crp::new(&walk, &g, 16);
    let mut rng = Rng::new(23);
    let (mut routes, mut times) = (Vec::new(), Vec::new());
    let mut done = 0;
    while done < 20 {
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
            let (col, row) = (cc + rng.below(15) as i32 - 7, cr + rng.below(15) as i32 - 7);
            if col < 0 || row < 0 || col >= 512 || row >= 512 {
                continue;
            }
            let x = row as usize * 512 + col as usize;
            if w.blocked[x] == 0 && !starts.contains(&x) {
                starts.push(x);
            }
        }
        if starts.len() < 50 {
            continue;
        }
        done += 1;
        c.command(&walk, &g, &starts, goal, &mut routes, &mut times);
        for (k, &s) in starts.iter().enumerate() {
            let d = dij.run(&g, s, goal, u32::MAX, 0);
            assert_eq!(times[k], d, "command {}, unit {}", done, k);
            if let Some(t) = d {
                assert_eq!(crp::route_time(&walk, &g, s, goal, &routes[k]), Some(t));
            }
        }
    }
}

/// U-MOVE.027: after 200 terrain changes, rebuilding only the blocks that `blocks_to_rebuild`
/// names gives the same overlay as building it again, and the searches stay exact.
#[test]
fn rebuild_after_changes_stays_exact() {
    let g = Grid::new(Shape::Hex, 512, 512);
    let w = terrain::hills(g, LEVELS, 7);
    let mut walk = Walk::new(&w);
    let mut dij = Walk::new(&w);
    let mut c = Crp::new(&walk, &g, 16);
    let mut rng = Rng::new(29);
    let mut list = Vec::new();
    let mut k = 0;
    while k < 200 {
        let cell = rng.below(g.cells() as u64) as usize;
        let dz = if rng.below(2) == 0 { 1 } else { -1 };
        if w.blocked[cell] != 0 {
            continue;
        }
        let p = crp::change_ground(&mut walk, &g, cell, dz);
        crp::change_ground(&mut dij, &g, cell, dz);
        c.blocks_to_rebuild(&walk, p, &mut list);
        k += 1;
        if k % 5 == 0 {
            for &b in &list {
                c.rebuild(&walk, b as usize);
            }
            list.clear();
            crp::relabel(&mut walk);
            crp::relabel(&mut dij);
        }
    }
    let fresh = Crp::new(&walk, &g, 16);
    for b in 0..fresh.geo.blocks() {
        assert_eq!(fresh.data[b].boundary, c.data[b].boundary, "block {}", b);
        assert_eq!(fresh.data[b].fwd, c.data[b].fwd, "block {}", b);
    }
    let mut route = Vec::new();
    for &(a, b) in pairs(&w, 200, 11).iter() {
        let t = c.run(&walk, &g, a, b, &mut route);
        assert_eq!(t, dij.run(&g, a, b, u32::MAX, 0));
        if let Some(t) = t {
            assert_eq!(crp::route_time(&walk, &g, a, b, &route), Some(t));
        }
    }
}

/// Method point 6: two searches with the same input give the same route, cell by cell.
#[test]
fn same_input_gives_same_route() {
    let g = Grid::new(Shape::Hex, 256, 256);
    let w = terrain::hills(g, LEVELS, 7);
    let walk = Walk::new(&w);
    let mut c1 = Crp::new(&walk, &g, 16);
    let mut c2 = Crp::new(&walk, &g, 16);
    let (mut r1, mut r2) = (Vec::new(), Vec::new());
    for &(a, b) in pairs(&w, 200, 5).iter() {
        assert_eq!(c1.run(&walk, &g, a, b, &mut r1), c2.run(&walk, &g, a, b, &mut r2));
        assert_eq!(r1, r2);
    }
}

/// The relation the rebuild relies on: a step up costs one flat step more than the step down,
/// so the fastest time from a to b equals the fastest time from b to a plus ONE times the rise
/// from a to b.
#[test]
fn reversed_time_differs_by_the_rise() {
    assert_eq!(UP - DOWN, ONE);
    let g = Grid::new(Shape::Hex, 64, 64);
    let w = terrain::hills(g, LEVELS, 7);
    let mut dij = Walk::new(&w);
    for &(a, b) in pairs(&w, 100, 3).iter() {
        let (ab, ba) = (dij.run(&g, a, b, u32::MAX, 0), dij.run(&g, b, a, u32::MAX, 0));
        match (ab, ba) {
            (Some(x), Some(y)) => assert_eq!(x - y, ONE * (w.ground(b) - w.ground(a)) as i64),
            (None, None) => {}
            _ => panic!("reachability must be the same both ways"),
        }
    }
}
