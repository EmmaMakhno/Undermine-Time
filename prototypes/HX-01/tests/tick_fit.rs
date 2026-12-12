//! Task HX-21 (`docs/measurements/hex-tick-fit.md`): the entity mix of each case, and sight on
//! change split into marking, computing and counting gives the same counts as `SightChange::tick`.
use hx_01_hex_vs_square::grid::{Grid, Shape};
use hx_01_hex_vs_square::sight2::SightTables;
use hx_01_hex_vs_square::sight3::{GroundChange, SightChange};
use hx_01_hex_vs_square::targets::{self, Blocks};
use hx_01_hex_vs_square::terrain;
use hx_01_hex_vs_square::units::{Population, PLAYERS};

const SIDE: usize = 256;

#[test]
fn entity_mix_matches_the_report() {
    let g = Grid::new(Shape::Hex, SIDE, SIDE);
    let w = terrain::hills(g, 15, 7);
    // (entities, workers and spies, spies, soldiers) per match, from the report's table.
    for &(e, wk, spies, soldiers) in &[(2400usize, 800usize, 80usize, 1600usize), (1600, 800, 80, 1600), (1000, 400, 40, 2000), (600, 240, 24, 2160)] {
        let pop = Population::mix(&w, 21, e);
        assert_eq!(pop.units.len(), e);
        let workers = pop.units.iter().filter(|u| u.range10 == 50 && (u.r0 == 5 || u.r0 == 10)).count();
        let spy = pop.units.iter().filter(|u| u.r0 == 10).count();
        // A unit of n soldiers has range10 = 46 + 4 n (GDD §10.2); a worker or spy 50.
        let s: usize = pop.units.iter().filter(|u| u.r0 != 5 && u.r0 != 10).map(|u| ((u.range10 - 46) / 4) as usize).sum();
        assert_eq!((workers, spy, s), (wk, spies, soldiers), "entities {}", e);
        // Population per player: 300 (§9.2).
        for p in 0..PLAYERS as u8 {
            let pop_p: usize = pop.units.iter().filter(|u| u.player == p).map(|u| if u.r0 == 5 || u.r0 == 10 { 1 } else { ((u.range10 - 46) / 4) as usize }).sum();
            assert_eq!(pop_p, 300);
        }
        // Sight 5.6 + 0.4 n rounded up (§10.6).
        for u in pop.units.iter().filter(|u| u.r0 != 5 && u.r0 != 10) {
            let n = ((u.range10 - 46) / 4) as u32;
            assert_eq!(u.r0 as u32 * 10 >= 56 + 4 * n && (u.r0 as u32 - 1) * 10 < 56 + 4 * n, true);
        }
    }
}

#[test]
fn split_sight_equals_tick() {
    let g = Grid::new(Shape::Hex, SIDE, SIDE);
    let mut w = terrain::hills(g, 15, 7);
    let mut pop = Population::mix(&w, 21, 1000);
    let mut ta = SightTables::new(Shape::Hex, 26);
    let mut tb = SightTables::new(Shape::Hex, 26);
    let d = ta.deltas(g.width);
    let mut a = SightChange::new(&w, &mut ta, &d, &pop.units, PLAYERS);
    let mut b = SightChange::new(&w, &mut tb, &d, &pop.units, PLAYERS);
    let mut job = tb.clone();
    let mut moved = Vec::new();
    let mut out = Vec::new();
    for tick in 0..40u32 {
        pop.walk(&w, tick, &mut moved);
        let cell = (tick as usize * 7919) % g.cells();
        let gr = w.ground(cell);
        let mut changes = Vec::new();
        if gr >= 3 {
            w.solid[cell] &= !(1u16 << (gr - 1));
            changes.push(GroundChange { cell: cell as u32, old: gr as i8, new: w.ground(cell) as i8 });
        }
        a.tick(&g, &mut ta, &d, &pop.units, &moved, &changes);
        b.mark_changes(&g, &tb, &d, &pop.units, &moved, &changes);
        let list = b.take_dirty();
        for &i in &list {
            let u = pop.units[i as usize];
            out.clear();
            let rd = job.observe(&g, b.surface(), b.low(), &d, u.cell as usize, u.r0 as i32, &mut out);
            b.apply(i as usize, &u, &mut out, rd);
        }
        b.give_back(list);
        assert!(a.counts == b.counts, "tick {}", tick);
        assert_eq!(a.entered, b.entered, "tick {}", tick);
    }
}

#[test]
fn single_target_search_equals_fast() {
    let g = Grid::new(Shape::Hex, SIDE, SIDE);
    let w = terrain::hills(g, 15, 7);
    let pop = Population::mix(&w, 21, 600);
    let blocks = Blocks::new(g.width, g.height, &pop.units);
    let mut all = Vec::new();
    targets::fast(&pop.units, &blocks, SIDE as i32, SIDE as i32, &mut all);
    let mut direct = Vec::new();
    targets::direct(&pop.units, &mut direct);
    assert_eq!(all, direct);
    for i in 0..pop.units.len() {
        assert_eq!(targets::fast_one(&pop.units, &blocks, i, SIDE as i32, SIDE as i32), all[i]);
    }
}
