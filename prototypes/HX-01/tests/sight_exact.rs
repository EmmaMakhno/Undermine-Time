//! Task HX-23 (`docs/measurements/hex-sight-exact.md`): the line tree gives the marks of the
//! exact rule (§10.6, question Q-GEN-074 option 2) in every cell, and the properties of the
//! other sight lines that the report states.
use hx_01_hex_vs_square::grid::{Grid, Shape};
use hx_01_hex_vs_square::rng::Rng;
use hx_01_hex_vs_square::sight::{self, Observer};
use hx_01_hex_vs_square::sight_line::{self, Rule};
use hx_01_hex_vs_square::sight_tree::{LineTrees, EYE, JOIN, NO_BRANCH, PRELUDE, REACH};
use hx_01_hex_vs_square::terrain::{self, World};

/// Reads `value = "N"` of entry `[id]` from `spec/params.toml`.
fn param(id: &str) -> i64 {
    let text = std::fs::read_to_string("../../spec/params.toml").expect("spec/params.toml");
    let head = format!("[{}]", id);
    let at = text.find(&head).unwrap_or_else(|| panic!("no entry {}", id));
    let rest = &text[at..];
    let v = rest.find("value = \"").unwrap() + 9;
    let end = rest[v..].find('"').unwrap();
    rest[v..v + end].parse().unwrap()
}

fn levels() -> usize {
    (param("terrain.level.max") - param("terrain.level.min") + 1) as usize
}

/// The largest radius the trees are built for: base radius 10 plus an eye of up to 16 levels
/// above ground 0 (the prototype's sight tables use the same value).
const R_MAX: i32 = 26;

/// The observers of the sight scenario of `docs/measurements/hex-vs-square.md`.
fn observers(g: Grid, count: usize, seed: u64) -> Vec<Observer> {
    let mut rng = Rng::new(seed);
    let radii = [5, 6, 7, 8, 10];
    (0..count)
        .map(|i| Observer { cell: rng.below(g.cells() as u64) as usize, player: (i % 8) as u8, r0: radii[rng.below(5) as usize] })
        .collect()
}

/// Every variant of the line tree, by name.
fn variants(t: &mut LineTrees, w: &World, obs: &[Observer]) -> Vec<(&'static str, Vec<u8>)> {
    let mut out = Vec::new();
    let mut s = Vec::new();
    t.compute(w, obs, 8, &mut s);
    out.push(("compute", s.clone()));
    t.compute_per_node(w, obs, 8, &mut s);
    out.push(("per node", s.clone()));
    t.compute_cells(w, obs, 8, &mut s);
    out.push(("cells", s.clone()));
    t.compute_cut(w, obs, 8, &mut s);
    out.push(("cut", s.clone()));
    t.compute_layout(w, obs, 8, &mut s);
    out.push(("layout", s.clone()));
    for (name, f) in [("join", JOIN), ("prelude", PRELUDE), ("reach", REACH), ("no branch", NO_BRANCH), ("all", JOIN | PRELUDE | REACH | NO_BRANCH)] {
        t.compute_with(w, obs, 8, &mut s, f);
        out.push((name, s.clone()));
    }
    out
}

/// The check of task HX-23: on the sight scenario every variant of the line tree sets exactly
/// the marks of `sight::compute`, for every observer.
#[test]
fn line_tree_equals_exact_rule_in_every_mark() {
    let g = Grid::new(Shape::Hex, 512, 512);
    let w = terrain::hills(g, levels(), 7);
    let obs = observers(g, 2000, 13);
    let mut exact = Vec::new();
    sight::compute(&w, &obs, 8, &mut exact);
    let mut t = LineTrees::new(R_MAX);
    for (name, s) in variants(&mut t, &w, &obs) {
        let differ = s.iter().zip(exact.iter()).filter(|(a, b)| a != b).count();
        assert_eq!(differ, 0, "variant {}", name);
    }
}

/// A map with random ground in every cell, from the lowest to the highest level, so that
/// slopes, reaches and lines outside the map take all their values.
fn rough(side: usize, seed: u64) -> World {
    let g = Grid::new(Shape::Hex, side, side);
    let l = levels();
    let mut w = World::new(g, l);
    let mut rng = Rng::new(seed);
    for c in 0..g.cells() {
        w.set_ground(c, rng.below(l as u64 - 1) as usize);
    }
    w
}

/// On rough ground every cell of a small map is an observer, so the edges and corners are
/// covered; each variant matches the line-by-line reference of the exact rule.
#[test]
fn line_tree_equals_exact_rule_on_rough_ground_and_at_the_edges() {
    for seed in [3u64, 5] {
        let w = rough(48, seed);
        let g = w.grid;
        let radii = [5, 6, 7, 8, 10];
        let obs: Vec<Observer> = (0..g.cells()).map(|c| Observer { cell: c, player: (c % 8) as u8, r0: radii[c % 5] }).collect();
        let mut reference = Vec::new();
        sight_line::compute(&w, &obs, 8, &mut reference, Rule::Ground);
        let mut t = LineTrees::new(R_MAX);
        for (name, s) in variants(&mut t, &w, &obs) {
            let differ = s.iter().zip(reference.iter()).filter(|(a, b)| a != b).count();
            assert_eq!(differ, 0, "variant {} seed {}", name, seed);
        }
    }
}

/// The reference of `sight_line` gives the marks of `sight::compute` on the sight scenario.
#[test]
fn reference_equals_sight_rs_on_the_scenario() {
    let g = Grid::new(Shape::Hex, 512, 512);
    let w = terrain::hills(g, levels(), 7);
    let obs = observers(g, 2000, 13);
    let (mut a, mut b) = (Vec::new(), Vec::new());
    sight::compute(&w, &obs, 8, &mut a);
    sight_line::compute(&w, &obs, 8, &mut b, Rule::Ground);
    assert!(a == b);
}

/// The hex line from b to a holds the cells of the line from a to b in reverse order: the tie
/// nudge of `Grid::line` is a fixed shift of the whole line, so it breaks ties the same way in
/// both directions. Checked for every offset within the largest radius, both row parities.
#[test]
fn hex_line_reversed_is_the_same_cells() {
    let side = (2 * (R_MAX * 6 / 5 + 3) + 1) as usize;
    let g = Grid::new(Shape::Hex, side, side);
    for par in 0..2usize {
        let a = ((side / 2) & !1 | par) * side + side / 2;
        for b in 0..g.cells() {
            if b == a || !g.within(a, b, R_MAX) {
                continue;
            }
            let mut ab = sight_line::line_cells(&g, a, b);
            ab.reverse();
            assert_eq!(ab, sight_line::line_cells(&g, b, a), "offset to cell {}", b);
        }
    }
}

/// The proposed eye-to-eye line is symmetric: A's line to B clears exactly when B's line to A
/// clears, for all pairs of cells within the largest radius on rough ground.
#[test]
fn eye_to_eye_line_is_symmetric() {
    let w = rough(40, 9);
    let g = w.grid;
    for a in 0..g.cells() {
        for b in 0..g.cells() {
            if a == b || !g.within(a, b, R_MAX) {
                continue;
            }
            let (ea, eb) = (w.ground(a) as i64 + 1, w.ground(b) as i64 + 1);
            assert_eq!(sight_line::discrete_clear(&w, a, b, ea, eb), sight_line::discrete_clear(&w, b, a, eb, ea));
        }
    }
}

/// The line tree with the eye-to-eye line matches its line-by-line reference.
#[test]
fn eye_to_eye_tree_equals_reference() {
    let w = rough(48, 11);
    let g = w.grid;
    let obs = observers(g, 600, 17);
    let mut reference = Vec::new();
    sight_line::compute(&w, &obs, 8, &mut reference, Rule::EyeToEye);
    let mut t = LineTrees::new(R_MAX);
    let mut s = Vec::new();
    t.compute_with(&w, &obs, 8, &mut s, PRELUDE | REACH | NO_BRANCH | EYE);
    assert!(s == reference);
}

/// The continuous line tests every cell the segment crosses over its whole stretch, including
/// the cells of the hex line at their centres, so it never sees a cell the exact rule hides.
#[test]
fn continuous_line_never_sees_more_than_the_exact_rule() {
    let w = rough(48, 13);
    let obs = observers(w.grid, 300, 19);
    let (mut c, mut e) = (Vec::new(), Vec::new());
    sight_line::compute(&w, &obs, 8, &mut c, Rule::Continuous);
    sight_line::compute(&w, &obs, 8, &mut e, Rule::Ground);
    assert!(c.iter().zip(e.iter()).all(|(&x, &y)| x <= y));
}
