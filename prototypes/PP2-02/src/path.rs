//! Route search: A* for one unit, and a shared route field for a group.
//! Ties in the open list are broken by node number, so the result is the same
//! on every run (§19.4).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::fixed::Fx;
use crate::graph::{for_each_pred, for_each_step, UnitSpec};
use crate::map::{Map, NONE};
use crate::rules::CostTable;

/// Search state of one node: cost so far, parent, and a stamp that says in
/// which search the record was written (2 * search, +1 once closed).
#[derive(Clone, Copy)]
struct Rec {
    g: i64,
    parent: u32,
    stamp: u32,
}

pub struct Searcher {
    rec: Vec<Rec>,
    cur: u32,
    heap: BinaryHeap<Reverse<(i64, i64, u32)>>,
    /// Nodes taken from the open list, summed over all searches.
    pub expanded: u64,
    pub searches: u64,
}

pub struct Route {
    pub nodes: Vec<u32>,
    /// False if the goal was not reached; the route then ends at the reached
    /// node closest to the goal.
    pub complete: bool,
    /// True if the search stopped at its limit of expanded nodes. The goal may
    /// then still be reachable; the unit searches again from the route's end.
    pub capped: bool,
}

impl Searcher {
    pub fn new(nodes: u32) -> Searcher {
        Searcher {
            rec: vec![Rec { g: 0, parent: NONE, stamp: 0 }; nodes as usize],
            cur: 0,
            heap: BinaryHeap::new(),
            expanded: 0,
            searches: 0,
        }
    }

    fn begin(&mut self) {
        // Stamps 2c (open) and 2c+1 (closed) belong to search c.
        self.cur += 1;
        if self.cur >= u32::MAX / 2 - 1 {
            self.rec.iter_mut().for_each(|r| r.stamp = 0);
            self.cur = 1;
        }
        self.heap.clear();
        self.searches += 1;
    }

    #[inline]
    fn h(m: &Map, ct: &CostTable, a: u32, goal_xy: (i32, i32)) -> i64 {
        let (x, y) = m.xy(m.cell_of(a));
        let dx = (x - goal_xy.0).abs() as i64;
        let dy = (y - goal_xy.1).abs() as i64;
        let (lo, hi) = if dx < dy { (dx, dy) } else { (dy, dx) };
        (hi - lo) * ct.min_per_cell.0 + lo * ct.min_per_diag.0
    }

    /// A* from start to goal for unit u. `avoid(n)` marks nodes the search must
    /// not enter (other than the goal), for example nodes held by enemy units.
    /// The search expands at most `limit` nodes.
    #[allow(clippy::too_many_arguments)]
    pub fn astar(
        &mut self,
        m: &Map,
        ct: &CostTable,
        start: u32,
        goal: u32,
        u: UnitSpec,
        avoid: &dyn Fn(u32) -> bool,
        limit: u32,
    ) -> Route {
        self.begin();
        let gxy = m.xy(m.cell_of(goal));
        let open = self.cur * 2;
        let closed = open + 1;
        self.rec[start as usize] = Rec { g: 0, parent: NONE, stamp: open };
        let h0 = Self::h(m, ct, start, gxy);
        self.heap.push(Reverse((h0, h0, start)));
        let mut best = (h0, 0i64, start);
        let mut found = false;
        let mut capped = false;
        let mut count = 0u32;
        while let Some(Reverse((_f, ha, a))) = self.heap.pop() {
            if self.rec[a as usize].stamp == closed {
                continue;
            }
            if count >= limit {
                capped = true;
                break;
            }
            count += 1;
            self.rec[a as usize].stamp = closed;
            self.expanded += 1;
            if a == goal {
                found = true;
                break;
            }
            let ga = self.rec[a as usize].g;
            if (ha, ga) < (best.0, best.1) {
                best = (ha, ga, a);
            }
            let (rec, heap) = (&mut self.rec, &mut self.heap);
            for_each_step(m, ct, a, u, |s| {
                let b = s.to;
                let r = &mut rec[b as usize];
                if r.stamp == closed {
                    return;
                }
                let nb = ga + s.cost.0;
                if r.stamp != open || nb < r.g {
                    if b != goal && avoid(b) {
                        return;
                    }
                    *r = Rec { g: nb, parent: a, stamp: open };
                    let hb = Self::h(m, ct, b, gxy);
                    heap.push(Reverse((nb + hb, hb, b)));
                }
            });
        }
        let end = if found { goal } else { best.2 };
        Route { nodes: self.trace(end), complete: found, capped }
    }

    fn trace(&self, end: u32) -> Vec<u32> {
        let mut nodes = Vec::new();
        let mut n = end;
        while n != NONE {
            nodes.push(n);
            n = self.rec[n as usize].parent;
        }
        nodes.reverse();
        nodes
    }

    /// Shared route field (mitigation of `RT-04`): one search backwards from all
    /// goal nodes of a group, stopped when every start node is settled. The
    /// search is ordered by cost plus the distance to the box around the start
    /// nodes, so it grows toward the group. Returns for each start its route to
    /// the nearest goal, or None if the search ended before it reached that start.
    pub fn field(
        &mut self,
        m: &Map,
        ct: &CostTable,
        goals: &[u32],
        starts: &[u32],
        u: UnitSpec,
        limit: u32,
    ) -> Vec<Option<Vec<u32>>> {
        self.begin();
        let open = self.cur * 2;
        let closed = open + 1;
        let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for &s in starts {
            let (x, y) = m.xy(m.cell_of(s));
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
        let hb = |n: u32| -> i64 {
            let (x, y) = m.xy(m.cell_of(n));
            let dx = (x0 - x).max(x - x1).max(0) as i64;
            let dy = (y0 - y).max(y - y1).max(0) as i64;
            let (lo, hi) = if dx < dy { (dx, dy) } else { (dy, dx) };
            (hi - lo) * ct.min_per_cell.0 + lo * ct.min_per_diag.0
        };
        for &gl in goals {
            self.rec[gl as usize] = Rec { g: 0, parent: NONE, stamp: open };
            self.heap.push(Reverse((hb(gl), 0, gl)));
        }
        // Count the distinct start nodes that remain to be settled.
        let mut want: Vec<u32> = starts.to_vec();
        want.sort_unstable();
        want.dedup();
        let mut left = want.len();
        let mut count = 0u32;
        while let Some(Reverse((_f, _, b))) = self.heap.pop() {
            if self.rec[b as usize].stamp == closed {
                continue;
            }
            if count >= limit {
                break;
            }
            count += 1;
            let d = self.rec[b as usize].g;
            self.rec[b as usize].stamp = closed;
            self.expanded += 1;
            if want.binary_search(&b).is_ok() {
                left -= 1;
                if left == 0 {
                    break;
                }
            }
            let (rec, heap) = (&mut self.rec, &mut self.heap);
            for_each_pred(m, ct, b, u, |a, cost: Fx| {
                let r = &mut rec[a as usize];
                if r.stamp == closed {
                    return;
                }
                let na = d + cost.0;
                if r.stamp != open || na < r.g {
                    *r = Rec { g: na, parent: b, stamp: open };
                    heap.push(Reverse((na + hb(a), 0, a)));
                }
            });
        }
        starts
            .iter()
            .map(|&s| {
                if self.rec[s as usize].stamp != closed {
                    return None;
                }
                let mut nodes = Vec::new();
                let mut n = s;
                while n != NONE {
                    nodes.push(n);
                    n = self.rec[n as usize].parent;
                }
                Some(nodes)
            })
            .collect()
    }
}
