//! Task HX-19, diagnosis of scenario 3 (`docs/measurements/hex-speed-gaps.md`): the measured
//! fast water method did not give the same result as forming every body again, because the
//! pairing of donors and receivers follows the order in which the flood fill met them, which
//! depends on the prism the body was formed from. With the lists sorted by prism index before
//! pairing, both methods give the same water on both maps for 300 updates.
use hx_01_hex_vs_square::grid::{Grid, Shape};
use hx_01_hex_vs_square::terrain::World;
use hx_01_hex_vs_square::water::{self, Spring, Water};

fn run(still: bool, direct: bool, sort: bool) -> (Vec<u16>, u64) {
    let g = Grid::new(Shape::Hex, 512, 512);
    let l = 15;
    let (mut w, mut s): (World, Vec<Spring>) = if still { water::still_scenario(g, l) } else { water::scenario(g, l) };
    let mut r = Water::new(g.cells(), l);
    r.sort_lists = sort;
    for c in 0..g.cells() {
        if w.water[c] != 0 {
            r.touch(&w, c);
        }
    }
    r.touch(&w, s[0].col);
    r.update(&mut w, &mut s);
    for _ in 0..300 {
        if direct {
            r.touch_all_water(&w);
        }
        r.update(&mut w, &mut s);
    }
    (w.water, r.moves)
}

#[test]
fn fast_water_equals_direct_water_with_sorted_lists() {
    for still in [true, false] {
        assert!(run(still, true, true) == run(still, false, true), "still map {}", still);
    }
}

#[test]
fn unsorted_lists_differ_as_measured() {
    // The measured method: the fast and the direct method differ on the still map.
    assert!(run(true, true, false) != run(true, false, false));
}
