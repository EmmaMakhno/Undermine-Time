//! Task HX-25: the overlay search with landmark estimates of `src/alt.rs` returns the time of
//! the fastest route (`docs/measurements/hex-routes-fast.md`, threshold 1; owner's decision on
//! Q-GEN-075; the route search of U-MOVE.027). The reference is Dijkstra's search over single
//! cells (`path2.rs` with estimate weight 0 and no node limit) and, on the map with tunnels,
//! Dijkstra's search over the same positions (`lgraph::Reference`). Run with
//! `cargo test --release`: the scenario map has 512 x 512 cells.
use hx_01_hex_vs_square::alt::Alt;
use hx_01_hex_vs_square::crp::{self, DOWN, UP};
use hx_01_hex_vs_square::grid::{Grid, Shape, ONE};
use hx_01_hex_vs_square::lgraph::{self, LGraph, Reference, HALF, S1};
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

fn scenario() -> (Grid, World) {
    let g = Grid::new(Shape::Hex, 512, 512);
    let w = terrain::hills(g, LEVELS, 7);
    (g, w)
}

/// Checks `n` searches of `a` against `path2.rs`; each route is a chain of allowed steps whose
/// times sum to the returned time.
fn assert_exact(g: &Grid, lg: &LGraph, a: &mut Alt, dij: &mut Walk, ps: &[(usize, usize)], what: &str) {
    let mut route = Vec::new();
    for (k, &(x, y)) in ps.iter().enumerate() {
        let (s, t) = (lg.surface(x), lg.surface(y));
        let v = a.run(lg, s, t, &mut route);
        assert_eq!(v, dij.run(g, x, y, u32::MAX, 0), "{}: search {}", what, k);
        if let Some(v) = v {
            assert_eq!(lgraph::route_time(lg, s, t, &route), Some(v), "{}: route of search {}", what, k);
        }
    }
}

/// U-MOVE.027: the symmetric times of `lgraph.rs`. A step up and a step down average to S1,
/// and the time of a step is its symmetric time plus HALF times the change of floor.
#[test]
fn symmetric_step_times_give_the_step_times() {
    assert_eq!(UP - DOWN, ONE);
    assert_eq!(2 * S1 as i64, UP + DOWN);
    assert_eq!(S1 as i64 + HALF, UP);
    assert_eq!(S1 as i64 - HALF, DOWN);
}

/// U-MOVE.027, Q-GEN-075: the layered walk graph without tunnels is the walk map of `path2.rs`:
/// the reference search over positions gives the times of Dijkstra's search over cells.
#[test]
fn layered_reference_equals_path2() {
    let (g, w) = scenario();
    let lg = LGraph::new(&w);
    assert_eq!(lg.layers, 1);
    let mut dij = Walk::new(&w);
    let mut r = Reference::new(&lg);
    for &(x, y) in pairs(&w, 1000, 11).iter().take(100) {
        assert_eq!(r.run(&lg, lg.surface(x), lg.surface(y)), dij.run(&g, x, y, u32::MAX, 0));
    }
}

/// U-MOVE.027, Q-GEN-075: one level of blocks of 8 cells with 16 landmarks gives the fastest
/// time in every search of the route scenario (300 of the 1,000 pairs here; the binary
/// `routes4 check` runs all 1,000), from one end and from both ends, and with the cells of
/// kept pairs found by a search inside the block.
#[test]
fn landmark_search_equals_exact_search() {
    let (g, w) = scenario();
    let lg = LGraph::new(&w);
    let mut dij = Walk::new(&w);
    let ps = pairs(&w, 1000, 11);
    let mut a = Alt::new(&lg, 8, 16);
    assert_exact(&g, &lg, &mut a, &mut dij, &ps[..300], "one end");
    a.opt.both = true;
    assert_exact(&g, &lg, &mut a, &mut dij, &ps[300..450], "both ends");
    a.opt.both = false;
    a.opt.stored_routes = false;
    assert_exact(&g, &lg, &mut a, &mut dij, &ps[450..550], "routes by search");
}

/// U-MOVE.027: the second level of large blocks of 4 x 4 blocks gives the fastest time.
#[test]
fn two_level_search_equals_exact_search() {
    let (g, w) = scenario();
    let lg = LGraph::new(&w);
    let mut dij = Walk::new(&w);
    let ps = pairs(&w, 1000, 11);
    let mut a = Alt::new(&lg, 8, 16);
    a.build_upper(4);
    assert_exact(&g, &lg, &mut a, &mut dij, &ps[..300], "two levels");
}

/// U-MOVE.027, Q-GEN-075: after terrain changes, applied 5 per tick with the per-tick update
/// only (rebuilt blocks, landmark propagation, two-level area numbers), the search still gives
/// the fastest time, and the area numbers give the same areas as a labelling of the whole map.
#[test]
fn update_after_terrain_changes_stays_exact() {
    let (g, w) = scenario();
    let mut lg = LGraph::new(&w);
    let mut dij = Walk::new(&w);
    let ps = pairs(&w, 1000, 11);
    let mut a = Alt::new(&lg, 8, 16);
    a.build_upper(4);
    // Searches with cells found by a search inside the block between the ticks, so that the
    // update runs after such searches.
    a.opt.stored_routes = false;
    let mut rng = Rng::new(29);
    let mut cells = Vec::new();
    let mut k = 0;
    while k < 200 {
        let c = rng.below(g.cells() as u64) as usize;
        let dz = if rng.below(2) == 0 { 1 } else { -1 };
        if w.blocked[c] != 0 {
            continue;
        }
        cells.push(lg.change_surface(c, dz));
        crp::change_ground(&mut dij, &g, c, dz);
        k += 1;
        if k % 5 == 0 {
            a.update(&lg, &cells);
            cells.clear();
            let mut route = Vec::new();
            let (x, y) = ps[k / 5];
            a.run(&lg, lg.surface(x), lg.surface(y), &mut route);
        }
    }
    crp::relabel(&mut dij);
    // Same partition into areas.
    let full = lgraph::label_all(&lg);
    let mut map = std::collections::BTreeMap::new();
    for x in 0..full.len() {
        assert_eq!(full[x] == 0, a.area(&lg, x) == 0);
        if full[x] != 0 {
            assert_eq!(*map.entry(full[x]).or_insert(a.area(&lg, x)), a.area(&lg, x), "areas");
        }
    }
    assert_exact(&g, &lg, &mut a, &mut dij, &ps[..150], "two levels after changes");
    a.upper = None;
    assert_exact(&g, &lg, &mut a, &mut dij, &ps[150..300], "one level after changes");
}

/// U-MOVE.027, §6.1: on the map with tunnels at two depths, the search over positions in
/// layers gives the time of Dijkstra's search over the same positions, between surface cells
/// and between positions under ground.
#[test]
fn tunnels_search_equals_exact_search() {
    let (_g, mut w) = scenario();
    lgraph::add_tunnels(&mut w);
    let lg = LGraph::new(&w);
    assert_eq!(lg.layers, 3);
    let mut a = Alt::new(&lg, 8, 16);
    let mut r = Reference::new(&lg);
    let under: Vec<usize> = (lg.n..3 * lg.n).filter(|&x| lg.z[x] != lgraph::NO).collect();
    let mut rng = Rng::new(41);
    let mut route = Vec::new();
    let mut reached = 0;
    for _ in 0..200 {
        let s = under[rng.below(under.len() as u64) as usize];
        let t = if rng.below(2) == 0 {
            under[rng.below(under.len() as u64) as usize]
        } else {
            let c = rng.below(512 * 512) as usize;
            lg.surface(c)
        };
        if lg.z[t] == lgraph::NO {
            continue;
        }
        let v = a.run(&lg, s, t, &mut route);
        assert_eq!(v, r.run(&lg, s, t));
        if let Some(v) = v {
            reached += 1;
            assert_eq!(lgraph::route_time(&lg, s, t, &route), Some(v));
        }
    }
    assert!(reached > 100);
}
