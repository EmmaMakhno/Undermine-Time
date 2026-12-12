//! Task HX-19: the fast methods give the same results as the direct methods on a smaller map
//! (`docs/measurements/hex-speed-gaps.md`, point 1 of the thresholds).
use hx_01_hex_vs_square::grid::{Grid, Shape};
use hx_01_hex_vs_square::sight::Observer;
use hx_01_hex_vs_square::sight2::SightTables;
use hx_01_hex_vs_square::sight3::{GroundChange, SightChange};
use hx_01_hex_vs_square::targets::{self, Blocks};
use hx_01_hex_vs_square::terrain;
use hx_01_hex_vs_square::units::{neighbour, Population, PLAYERS};

const SIDE: usize = 256;

#[test]
fn hex_directions_are_side_neighbours() {
    let g = Grid::new(Shape::Hex, 9, 8);
    for c in 0..g.cells() {
        for d in 0..6 {
            if let Some(n) = neighbour(&g, c, d) {
                assert_eq!(g.hex_steps(c, n), 1);
                // The opposite direction leads back.
                assert_eq!(neighbour(&g, n, (d + 3) % 6), Some(c));
            }
        }
    }
}

#[test]
fn block_list_targets_equal_direct_targets() {
    let g = Grid::new(Shape::Hex, SIDE, SIDE);
    let w = terrain::hills(g, 15, 7);
    let mut pop = Population::new(&w, 21);
    let mut blocks = Blocks::new(g.width, g.height, &pop.units);
    let (mut od, mut of, mut moved) = (Vec::new(), Vec::new(), Vec::new());
    let mut found = 0;
    for tick in 0..60 {
        pop.walk(&w, tick, &mut moved);
        for &(i, _) in &moved {
            blocks.update(i, &pop.units[i as usize]);
        }
        targets::direct(&pop.units, &mut od);
        targets::fast(&pop.units, &blocks, SIDE as i32, SIDE as i32, &mut of);
        assert_eq!(od, of, "tick {}", tick);
        found += od.iter().filter(|&&x| x != targets::NONE).count();
    }
    assert!(found > 0, "some units have targets");
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for c in (0..g.cells()).step_by(97) {
        let (col, row) = g.col_row(c);
        targets::blast_direct(&pop.units, col, row, 70, &mut a);
        targets::blast_fast(&pop.units, &blocks, col, row, 70, SIDE as i32, SIDE as i32, &mut b);
        assert_eq!(a, b);
    }
}

#[test]
fn sight_on_change_equals_full_computation() {
    let g = Grid::new(Shape::Hex, SIDE, SIDE);
    let mut w = terrain::hills(g, 15, 7);
    let mut pop = Population::new(&w, 21);
    let mut full = SightTables::new(Shape::Hex, 26);
    let mut part = SightTables::new(Shape::Hex, 26);
    let d = part.deltas(g.width);
    let mut sc = SightChange::new(&w, &mut part, &d, &pop.units, PLAYERS);
    let mut seen = Vec::new();
    let mut moved = Vec::new();
    let mut seed = 5u64;
    for tick in 0..40 {
        pop.walk(&w, tick, &mut moved);
        let mut changes = Vec::new();
        for _ in 0..20 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            // Dig near units so that changes fall within sight.
            let u = &pop.units[(seed >> 33) as usize % pop.units.len()];
            let cell = u.cell as usize + 1 + ((seed >> 20) % 3) as usize;
            if cell >= g.cells() {
                continue;
            }
            let gr = w.ground(cell);
            if gr < 3 {
                continue;
            }
            w.solid[cell] &= !(1u16 << (gr - 1));
            changes.push(GroundChange { cell: cell as u32, old: gr as i8, new: w.ground(cell) as i8 });
        }
        let obs: Vec<Observer> = pop.units.iter().map(|u| Observer { cell: u.cell as usize, player: u.player, r0: u.r0 as i32 }).collect();
        full.compute(&w, &obs, PLAYERS, &mut seen);
        sc.tick(&g, &mut part, &d, &pop.units, &moved, &changes);
        for i in 0..seen.len() {
            assert_eq!(seen[i] != 0, sc.counts[i] > 0, "tick {} index {}", tick, i);
        }
    }
}
