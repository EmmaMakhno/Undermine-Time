//! Route search: A* for one unit, and a shared route field for a group.
//! Ties in the open list are broken by node number, so the result is the same
//! on every run (§19.4).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::fixed::Fx;
use crate::graph::{for_each_pred, for_each_step, UnitSpec};
use crate::map::{Map, NONE};
use crate::rules::CostTable;

pub struct Searcher {
    g: Vec<i64>,
    parent: Vec<u32>,
    stamp: Vec<u32>,
    closed: Vec<u32>,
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
}

impl Searcher {
    pub fn new(nodes: u32) -> Searcher {
        Searcher {
            g: vec![0; nodes as usize],
            parent: vec![NONE; nodes as usize],
            stamp: vec![0; nodes as usize],
            closed: vec![0; nodes as usize],
            cur: 0,
            heap: BinaryHeap::new(),
            expanded: 0,
            searches: 0,
        }
    }

    fn begin(&mut self) {
        self.cur = self.cur.wrapping_add(1);
        if self.cur == 0 {
            self.stamp.iter_mut().for_each(|s| *s = 0);
            self.closed.iter_mut().for_each(|s| *s = 0);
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
    pub fn astar(
        &mut self,
        m: &Map,
        ct: &CostTable,
        start: u32,
        goal: u32,
        u: UnitSpec,
        avoid: &dyn Fn(u32) -> bool,
    ) -> Route {
        self.begin();
        let gxy = m.xy(m.cell_of(goal));
        let cur = self.cur;
        self.g[start as usize] = 0;
        self.parent[start as usize] = NONE;
        self.stamp[start as usize] = cur;
        let h0 = Self::h(m, ct, start, gxy);
        self.heap.push(Reverse((h0, h0, start)));
        let mut best = (h0, 0i64, start);
        let mut found = false;
        while let Some(Reverse((_f, _h, a))) = self.heap.pop() {
            if self.closed[a as usize] == cur {
                continue;
            }
            self.closed[a as usize] = cur;
            self.expanded += 1;
            if a == goal {
                found = true;
                break;
            }
            let ga = self.g[a as usize];
            let ha = Self::h(m, ct, a, gxy);
            if (ha, ga) < (best.0, best.1) {
                best = (ha, ga, a);
            }
            let (g, parent, stamp, closed, heap) =
                (&mut self.g, &mut self.parent, &mut self.stamp, &self.closed, &mut self.heap);
            for_each_step(m, ct, a, u, |s| {
                let b = s.to;
                if closed[b as usize] == cur || (b != goal && avoid(b)) {
                    return;
                }
                let nb = ga + s.cost.0;
                if stamp[b as usize] != cur || nb < g[b as usize] {
                    stamp[b as usize] = cur;
                    g[b as usize] = nb;
                    parent[b as usize] = a;
                    let hb = Self::h(m, ct, b, gxy);
                    heap.push(Reverse((nb + hb, hb, b)));
                }
            });
        }
        let end = if found { goal } else { best.2 };
        let mut nodes = Vec::new();
        let mut n = end;
        while n != NONE {
            nodes.push(n);
            n = self.parent[n as usize];
        }
        nodes.reverse();
        Route { nodes, complete: found }
    }

    /// Shared route field (mitigation of `RT-04`): one Dijkstra search backwards
    /// from all goal nodes of a group, stopped when every start node is settled.
    /// Returns for each start its route to the nearest goal, or None if the
    /// search ran out of nodes before it reached that start.
    pub fn field(
        &mut self,
        m: &Map,
        ct: &CostTable,
        goals: &[u32],
        starts: &[u32],
        u: UnitSpec,
    ) -> Vec<Option<Vec<u32>>> {
        self.begin();
        let cur = self.cur;
        for &gl in goals {
            self.g[gl as usize] = 0;
            self.parent[gl as usize] = NONE;
            self.stamp[gl as usize] = cur;
            self.heap.push(Reverse((0, 0, gl)));
        }
        // Count the distinct start nodes that remain to be settled.
        let mut want: Vec<u32> = starts.to_vec();
        want.sort_unstable();
        want.dedup();
        let mut left = want.len();
        while let Some(Reverse((d, _, b))) = self.heap.pop() {
            if self.closed[b as usize] == cur {
                continue;
            }
            self.closed[b as usize] = cur;
            self.expanded += 1;
            if want.binary_search(&b).is_ok() {
                left -= 1;
                if left == 0 {
                    break;
                }
            }
            let (g, parent, stamp, closed, heap) =
                (&mut self.g, &mut self.parent, &mut self.stamp, &self.closed, &mut self.heap);
            for_each_pred(m, ct, b, u, |a, cost: Fx| {
                if closed[a as usize] == cur {
                    return;
                }
                let na = d + cost.0;
                if stamp[a as usize] != cur || na < g[a as usize] {
                    stamp[a as usize] = cur;
                    g[a as usize] = na;
                    parent[a as usize] = b;
                    heap.push(Reverse((na, 0, a)));
                }
            });
        }
        starts
            .iter()
            .map(|&s| {
                if self.closed[s as usize] != cur {
                    return None;
                }
                let mut nodes = Vec::new();
                let mut n = s;
                while n != NONE {
                    nodes.push(n);
                    n = self.parent[n as usize];
                }
                Some(nodes)
            })
            .collect()
    }
}
