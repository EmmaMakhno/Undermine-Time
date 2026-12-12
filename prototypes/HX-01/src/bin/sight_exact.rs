//! Task HX-23 (`docs/measurements/hex-sight-exact.md`): exact sight by the line tree, timed on
//! the sight scenario of `docs/measurements/hex-vs-square.md`, hex grid only.
//! Usage: `sight_exact <scenario> <side> <runs>`, scenario one of tree (final layout),
//! cells (second version, cell passes), layout (fourth version),
//! node (first version, per node), cut (depth-first order with cut-off), sight2 (approximate method), count (tree sizes), rounds (all variants in
//! turn), lines (continuous and eye-to-eye lines against the exact rule), sym (seeing
//! without being seen).
use hx_01_hex_vs_square::grid::{Grid, Shape};
use hx_01_hex_vs_square::rng::{fnv, Rng};
use hx_01_hex_vs_square::sight::{self, Observer};
use hx_01_hex_vs_square::sight2::SightTables;
use hx_01_hex_vs_square::sight_line::{self, Rule};
use hx_01_hex_vs_square::sight_tree::{LineTrees, EYE, JOIN, NO_BRANCH, PRELUDE, REACH};
use hx_01_hex_vs_square::terrain;
use std::time::Instant;

/// Reads `value = "N"` of entry `[id]` from `spec/params.toml`.
fn param(text: &str, id: &str) -> i64 {
    let head = format!("[{}]", id);
    let at = text.find(&head).unwrap_or_else(|| panic!("no entry {}", id));
    let rest = &text[at..];
    let v = rest.find("value = \"").unwrap() + 9;
    let end = rest[v..].find('"').unwrap();
    rest[v..v + end].parse().unwrap()
}

/// The observers of the sight scenario (`src/main.rs`, `observers`).
fn observers(g: Grid) -> Vec<Observer> {
    let mut rng = Rng::new(13);
    let radii = [5, 6, 7, 8, 10];
    (0..2000)
        .map(|i| Observer { cell: rng.below(g.cells() as u64) as usize, player: (i % 8) as u8, r0: radii[rng.below(5) as usize] })
        .collect()
}

fn hash(seen: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    fnv(&mut h, seen);
    h
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string("../../spec/params.toml").expect("spec/params.toml");
    let levels = (param(&text, "terrain.level.max") - param(&text, "terrain.level.min") + 1) as usize;
    let side: usize = a[2].parse().unwrap();
    let runs: usize = a[3].parse().unwrap();
    let g = Grid::new(Shape::Hex, side, side);
    let w = terrain::hills(g, levels, 7);
    let obs = observers(g);
    let mut exact = Vec::new();
    sight::compute(&w, &obs, 8, &mut exact);
    let he = hash(&exact);
    match a[1].as_str() {
        "count" => {
            let t = LineTrees::new(26);
            for (p, tr) in t.trees.iter().enumerate() {
                let targets = tr.need.iter().filter(|&&n| n != u8::MAX).count();
                let mut s = String::new();
                for r in [5usize, 10, 15, 20, 26] {
                    let cells = tr.need.iter().filter(|&&n| n != u8::MAX && n as usize <= r).count();
                    s += &format!(" R{}: nodes {} cells {};", r, tr.upto[r], cells);
                }
                let mut inner = vec![false; tr.parent.len()];
                for &q in &tr.parent {
                    if q != u32::MAX {
                        inner[q as usize] = true;
                    }
                }
                let leaves = inner.iter().filter(|&&x| !x).count();
                let mut nch = vec![0u32; tr.parent.len()];
                for &q in &tr.parent {
                    if q != u32::MAX {
                        nch[q as usize] += 1;
                    }
                }
                let chain = (0..tr.upto[20] as usize).filter(|&k| nch[k] == 1 && tr.need[k] == u8::MAX).count();
                println!("  within reach 20: single-child nodes that are not target nodes {}", chain);
                let leaves20 = (0..tr.upto[20] as usize).filter(|&k| !inner[k]).count();
                println!("parity {} nodes {} leaves {} (within reach 20: {}) target cells {} max depth {};{}", p, tr.dcol.len(), leaves, leaves20, targets, tr.depth.iter().max().unwrap(), s);
            }
            println!("bytes {} joined nodes {} {} (reach 20: {} {})", t.bytes(), t.joined[0].len(), t.joined[1].len(), t.jupto[0][20], t.jupto[1][20]);
        }
        "tree" | "node" | "cut" | "cells" | "layout" => {
            let t0 = Instant::now();
            let mut t = LineTrees::new(26);
            let build = t0.elapsed().as_secs_f64() * 1000.0;
            let per_node = a[1] == "node";
            let bytes = if per_node { t.bytes_per_node() } else { t.bytes() };
            for r in 0..runs {
                let mut seen = Vec::new();
                let t1 = Instant::now();
                let nodes = match a[1].as_str() {
                    "node" => t.compute_per_node(&w, &obs, 8, &mut seen),
                    "cut" => t.compute_cut(&w, &obs, 8, &mut seen),
                    "cells" => t.compute_cells(&w, &obs, 8, &mut seen),
                    "layout" => t.compute_layout(&w, &obs, 8, &mut seen),
                    _ => t.compute(&w, &obs, 8, &mut seen),
                };
                let ms = t1.elapsed().as_secs_f64() * 1000.0;
                let differ = seen.iter().zip(exact.iter()).filter(|(x, y)| x != y).count();
                println!("{} run {} ms {:.4} nodes {} hash {:016x} exact {:016x} differ {} build_ms {:.2} bytes {}", a[1], r, ms, nodes, hash(&seen), he, differ, build, bytes);
            }
        }
        "sight2" => {
            let mut t = SightTables::new(Shape::Hex, 26);
            for r in 0..runs {
                let mut seen = Vec::new();
                let t1 = Instant::now();
                let n = t.compute(&w, &obs, 8, &mut seen);
                let ms = t1.elapsed().as_secs_f64() * 1000.0;
                let differ = seen.iter().zip(exact.iter()).filter(|(x, y)| x != y).count();
                println!("sight2 run {} ms {:.4} examined {} hash {:016x} differ {}", r, ms, n, hash(&seen), differ);
            }
        }
        "rounds" | "final" => {
            // The variants in turn, one run each per round, so that all of them meet the same
            // load of the shared machine; per variant the median, lowest and highest run.
            let all = ["sight2", "node", "cells", "cut", "layout", "j", "p", "pr", "prb", "jp", "jpr", "jprb", "prbe", "tree"];
            let names: &[&str] = if a[1] == "final" { &["sight2", "tree"] } else { &all };
            let mut t = LineTrees::new(26);
            let mut s2 = SightTables::new(Shape::Hex, 26);
            let mut times: Vec<Vec<f64>> = vec![Vec::new(); names.len()];
            for _ in 0..runs {
                for (v, name) in names.iter().enumerate() {
                    let mut seen = Vec::new();
                    let t1 = Instant::now();
                    match *name {
                        "sight2" => s2.compute(&w, &obs, 8, &mut seen),
                        "node" => t.compute_per_node(&w, &obs, 8, &mut seen),
                        "cells" => t.compute_cells(&w, &obs, 8, &mut seen),
                        "cut" => t.compute_cut(&w, &obs, 8, &mut seen),
                        "layout" => t.compute_layout(&w, &obs, 8, &mut seen),
                        "tree" => t.compute(&w, &obs, 8, &mut seen),
                        o => {
                            let mut f = 0;
                            for ch in o.chars() {
                                f |= match ch {
                                    'j' => JOIN,
                                    'p' => PRELUDE,
                                    'r' => REACH,
                                    'e' => EYE,
                                    _ => NO_BRANCH,
                                };
                            }
                            t.compute_with(&w, &obs, 8, &mut seen, f)
                        }
                    };
                    times[v].push(t1.elapsed().as_secs_f64() * 1000.0);
                    let differ = seen.iter().zip(exact.iter()).filter(|(x, y)| x != y).count();
                    assert!(*name == "sight2" || name.contains('e') || differ == 0, "{} differs from the exact rule", name);
                }
            }
            for (v, name) in names.iter().enumerate() {
                let mut x = times[v].clone();
                x.sort_by(|a, b| a.partial_cmp(b).unwrap());
                println!("{} {} runs {} median {:.4} low {:.4} high {:.4} all {:?}", a[1], name, x.len(), x[x.len() / 2], x[0], x[x.len() - 1], times[v].iter().map(|t| (t * 100.0).round() / 100.0).collect::<Vec<_>>());
            }
        }
        "lines" => {
            // The marks of the continuous line and of the eye-to-eye line against the exact
            // rule, and the eye-to-eye rule of the line tree against its line-by-line reference.
            let mut ground = Vec::new();
            sight_line::compute(&w, &obs, 8, &mut ground, Rule::Ground);
            let same = ground.iter().zip(exact.iter()).filter(|(x, y)| x != y).count();
            println!("lines: line-by-line reference of the exact rule differs from sight.rs in {} marks", same);
            for (name, rule) in [("continuous", Rule::Continuous), ("eye-to-eye", Rule::EyeToEye)] {
                let mut other = Vec::new();
                sight_line::compute(&w, &obs, 8, &mut other, rule);
                let more = other.iter().zip(exact.iter()).filter(|(x, y)| **x == 1 && **y == 0).count();
                let fewer = other.iter().zip(exact.iter()).filter(|(x, y)| **x == 0 && **y == 1).count();
                let vis_exact: usize = exact.iter().map(|&x| x as usize).sum();
                let vis: usize = other.iter().map(|&x| x as usize).sum();
                println!(
                    "lines: {} marks {} (exact {}), visible only here {}, visible only by the exact rule {}, differ {} ({:.2} % of the exact marks)",
                    name, vis, vis_exact, more, fewer, more + fewer, 100.0 * (more + fewer) as f64 / vis_exact as f64
                );
                if rule == Rule::EyeToEye {
                    let mut t = LineTrees::new(26);
                    let mut seen = Vec::new();
                    t.compute_with(&w, &obs, 8, &mut seen, PRELUDE | REACH | NO_BRANCH | EYE);
                    let d = seen.iter().zip(other.iter()).filter(|(x, y)| x != y).count();
                    println!("lines: eye-to-eye by the line tree differs from its reference in {} marks", d);
                }
            }
        }
        "sym" => {
            // (i) Every cell B an observer A of the scenario sees: does an observer at B with
            // the same base radius see A? (ii) Pairs of observers of different players.
            for (name, rule) in [("exact", Rule::Ground), ("eye-to-eye", Rule::EyeToEye), ("continuous", Rule::Continuous)] {
                let (mut seen_pairs, mut not_back_radius, mut not_back_line) = (0u64, 0u64, 0u64);
                for o in &obs {
                    let mut one = Vec::new();
                    sight_line::compute(&w, std::slice::from_ref(&Observer { cell: o.cell, player: 0, r0: o.r0 }), 1, &mut one, rule);
                    for (b, &v) in one.iter().enumerate() {
                        if v == 0 || b == o.cell {
                            continue;
                        }
                        seen_pairs += 1;
                        if !sight_line::sees(&w, b, o.r0, o.cell, rule) {
                            let eye_b = w.ground(b) + 1;
                            if !g.within(b, o.cell, o.r0 + (eye_b - w.ground(o.cell)).max(0)) {
                                not_back_radius += 1;
                            } else {
                                not_back_line += 1;
                            }
                        }
                    }
                }
                println!(
                    "sym cells {}: A sees B {} pairs; B does not see A {} ({:.2} %): outside B's radius {}, line blocked {} ({:.2} %)",
                    name, seen_pairs, not_back_radius + not_back_line, 100.0 * (not_back_radius + not_back_line) as f64 / seen_pairs as f64,
                    not_back_radius, not_back_line, 100.0 * not_back_line as f64 / seen_pairs as f64
                );
                let (mut pairs, mut one_way_radius, mut one_way_line) = (0u64, 0u64, 0u64);
                for a in &obs {
                    for b in &obs {
                        if a.player == b.player || a.cell == b.cell || !sight_line::sees(&w, a.cell, a.r0, b.cell, rule) {
                            continue;
                        }
                        pairs += 1;
                        if !sight_line::sees(&w, b.cell, b.r0, a.cell, rule) {
                            let eye_b = w.ground(b.cell) + 1;
                            if !g.within(b.cell, a.cell, b.r0 + (eye_b - w.ground(a.cell)).max(0)) {
                                one_way_radius += 1;
                            } else {
                                one_way_line += 1;
                            }
                        }
                    }
                }
                println!(
                    "sym units {}: A sees enemy B {} pairs; B does not see A {}: outside B's radius {}, line blocked {}",
                    name, pairs, one_way_radius + one_way_line, one_way_radius, one_way_line
                );
            }
        }
        _ => panic!("scenario"),
    }
}
