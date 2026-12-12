//! Sight (GDD §10.6): an observer sees a cell if the cell's centre lies within R0 + h cell
//! widths, where h is how many levels the observer's eye stands above the cell's ground (at
//! least 0), and no ground along the straight line between them rises above the sight line.
//! The eye stands 1 level above the observer's ground. Heights compare in whole numbers: a cell
//! at step i of n blocks if its ground times n is above eye times (n - i) plus target times i.
use crate::terrain::World;
use alloc::vec;
use alloc::vec::Vec;

pub struct Observer {
    pub cell: usize,
    pub player: u8,
    pub r0: i32,
}

/// Marks in `seen[player * cells + cell]` every cell the observers see. Returns the count of
/// line-of-sight tests made.
pub fn compute(w: &World, observers: &[Observer], players: usize, seen: &mut Vec<u8>) -> u64 {
    let g = &w.grid;
    let cells = g.cells();
    if seen.len() != players * cells {
        *seen = vec![0; players * cells];
    } else {
        seen.iter_mut().for_each(|s| *s = 0);
    }
    let mut tests = 0u64;
    for o in observers {
        let eye = w.ground(o.cell) as i64 + 1;
        let lowest = 0i64;
        let reach = o.r0 + (eye - lowest) as i32;
        let (oc, or) = g.col_row(o.cell);
        let base = o.player as usize * cells;
        seen[base + o.cell] = 1;
        for row in (or - reach).max(0)..=(or + reach).min(g.height as i32 - 1) {
            for col in (oc - reach - 1).max(0)..=(oc + reach + 1).min(g.width as i32 - 1) {
                let t = row as usize * g.width + col as usize;
                if t == o.cell {
                    continue;
                }
                let tg = w.ground(t) as i64;
                let h = (eye - tg).max(0) as i32;
                if !g.within(o.cell, t, o.r0 + h) {
                    continue;
                }
                tests += 1;
                let visible = g.line(o.cell, t, |c, i, n| {
                    let gc = w.ground(c) as i64;
                    gc * n <= eye * (n - i) + tg * i
                });
                if visible {
                    seen[base + t] = 1;
                }
            }
        }
    }
    tests
}
