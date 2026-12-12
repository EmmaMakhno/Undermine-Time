//! Checks that the geometry of both grids is consistent before any time is measured.
use hx_01_hex_vs_square::grid::{Grid, Shape, ONE};

#[test]
fn hex_neighbours_are_symmetric_and_at_distance_one() {
    let g = Grid::new(Shape::Hex, 9, 8);
    let mut nb = [0usize; 8];
    for c in 0..g.cells() {
        let k = g.sides(c, &mut nb);
        for &n in &nb[..k] {
            assert_eq!(g.hex_steps(c, n), 1);
            let mut back = [0usize; 8];
            let kb = g.sides(n, &mut back);
            assert!(back[..kb].contains(&c));
        }
        let (col, row) = g.col_row(c);
        if col > 0 && row > 0 && col < 8 && row < 7 {
            assert_eq!(k, 6);
        }
    }
}

#[test]
fn hex_lines_join_side_neighbours_and_keep_order() {
    let g = Grid::new(Shape::Hex, 40, 40);
    for &(a, b) in &[(0usize, 1599usize), (45, 1210), (39, 1560), (820, 821), (100, 1300)] {
        let mut prev = a;
        let mut count = 0;
        g.line(a, b, |c, i, _| {
            assert_eq!(g.hex_steps(prev, c), 1, "consecutive cells touch");
            assert_eq!(g.hex_steps(a, c), i as i32);
            prev = c;
            count += 1;
            true
        });
        if count > 0 {
            assert_eq!(g.hex_steps(prev, b), 1);
        }
        assert_eq!(count, (g.hex_steps(a, b) - 1).max(0));
    }
}

#[test]
fn distances() {
    let s = Grid::new(Shape::Square, 10, 10);
    assert_eq!(s.distance(0, 11), 92_682);
    assert_eq!(s.distance(0, 3), 3 * ONE);
    let h = Grid::new(Shape::Hex, 10, 10);
    // (0,0) to (0,2): two rows down in odd-r is 2 steps.
    assert_eq!(h.distance(0, 20), 2 * ONE);
    // (0,0) to (3,0): 3 steps along the row.
    assert_eq!(h.distance(0, 3), 3 * ONE);
    assert!(h.within(0, 1, 1));
    assert!(h.within(0, 10, 1));
    assert!(!h.within(0, 20, 1));
}

#[test]
fn hex_line_predecessor_is_one_step_nearer() {
    let side = 57usize;
    let g = Grid::new(Shape::Hex, side, side);
    for par in [0usize, 1] {
        let orow = (side / 2) & !1 | par;
        let o = orow * side + side / 2;
        for t in 0..g.cells() {
            if t == o || !g.within(o, t, 26) { continue; }
            let n = g.hex_steps(o, t);
            let mut last = usize::MAX;
            let mut ok = true;
            let mut prev = o;
            g.line(o, t, |c, i, _| {
                assert_eq!(g.hex_steps(o, c), i as i32, "step i lies i steps from the observer");
                assert_eq!(g.hex_steps(prev, c), 1, "consecutive cells touch");
                prev = c;
                last = c;
                true
            });
            if n >= 2 {
                let d = g.hex_steps(o, last);
                if d != n - 1 { ok = false; }
                assert!(ok, "par {} target {:?} n {} last {:?} d {}", par, g.col_row(t), n, g.col_row(last), d);
            }
        }
    }
}
