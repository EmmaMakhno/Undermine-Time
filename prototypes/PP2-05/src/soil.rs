//! The pile rule of GDD §6.3 with 8 neighbours, processed at most
//! param:soil.slide.tick_count_max slides per update (§19.4). Copied without
//! change from `prototypes/PP2-03/src/soil.rs` (from `prototypes/PP2-01/src/soil.rs`). Changes of PP2-03: a cube occupied by a structure
//! takes no slide, and the queue can be read and replaced, because it is part
//! of the reversible state (F-SNAP.001).

use crate::params::Params;
use crate::world::{World, DIRS8};
use std::collections::VecDeque;

pub struct Soil {
    /// Columns to check, first in first out: the fixed order of slides.
    queue: VecDeque<u32>,
    inq: Vec<bool>,
    /// Most slides per update.
    pub limit: usize,
    /// Slope limit along the grid and diagonally, in levels.
    slope: [i64; 8],
    /// Slides processed in all updates.
    pub slides: u64,
    /// Slides processed in the last update.
    pub last: usize,
    /// Columns checked in the last update.
    pub last_checks: usize,
}

impl Soil {
    pub fn new(p: &Params, cells: usize, limit: usize) -> Soil {
        let mut slope = [0; 8];
        for (i, s) in slope.iter_mut().enumerate() {
            *s = if i < 4 { p.slope_max } else { p.diagonal_slope_max };
        }
        Soil { queue: VecDeque::new(), inq: vec![false; cells], limit, slope, slides: 0, last: 0, last_checks: 0 }
    }

    #[inline]
    pub fn touch(&mut self, c: usize) {
        if !self.inq[c] {
            self.inq[c] = true;
            self.queue.push_back(c as u32);
        }
    }

    /// Marks a column and its 8 neighbours.
    pub fn touch_nb(&mut self, w: &World, c: usize) {
        self.touch(c);
        for &(dx, dy) in DIRS8.iter() {
            if let Some(n) = w.nb(c, dx, dy) {
                self.touch(n);
            }
        }
    }

    /// The queue in its order: the state value of the rule.
    pub fn queue(&self) -> Vec<u32> {
        self.queue.iter().copied().collect()
    }

    /// Replaces the queue (restoring a snapshot).
    pub fn set_queue(&mut self, q: &[u32]) {
        for &c in self.queue.iter() {
            self.inq[c as usize] = false;
        }
        self.queue.clear();
        for &c in q {
            self.touch(c as usize);
        }
    }

    /// Columns waiting to be checked.
    pub fn due(&self) -> usize {
        self.queue.len()
    }

    /// The neighbour that the top soil cube of column c slides to, if any:
    /// the lowest neighbour that c stands above by more than the slope limit;
    /// a tie goes to the first in the order of DIRS8 (§6.3).
    pub fn slide_target(&self, w: &World, c: usize) -> Option<(usize, usize)> {
        let h = w.height(c);
        if h == 0 {
            return None;
        }
        let top = h - 1;
        if w.soil[c] & (1 << top) == 0 {
            return None; // stone, ore and crystal never slide
        }
        let mut best: Option<(usize, usize)> = None;
        for (i, &(dx, dy)) in DIRS8.iter().enumerate() {
            let Some(n) = w.nb(c, dx, dy) else { continue };
            let hn = w.height(n);
            if (h as i64) - (hn as i64) <= self.slope[i] {
                continue;
            }
            if hn >= w.l || (w.gate[n] | w.structure[n]) & (1 << hn) != 0 {
                continue;
            }
            // Soil that lands in water pushes the water cube up to the
            // lowest dry open cube above it (question 2 of docs/tasks/PP2-01.md).
            if w.water[n] & (1 << hn) != 0 {
                let above = w.dry_open(n) & !(((1u32 << (hn + 1)) - 1) as u16);
                if above == 0 {
                    continue;
                }
            }
            match best {
                Some((_, bh)) if bh <= hn => {}
                _ => best = Some((n, hn)),
            }
        }
        best
    }

    /// One update: processes due columns until `limit` slides are done or no
    /// column is due. A column that still stands too steep is due again.
    pub fn update(&mut self, w: &mut World, changed: &mut Vec<usize>) {
        let mut done = 0;
        let mut checks = 0;
        while done < self.limit {
            let Some(c) = self.queue.pop_front() else { break };
            let c = c as usize;
            self.inq[c] = false;
            checks += 1;
            let Some((n, hn)) = self.slide_target(w, c) else { continue };
            let top = w.height(c) - 1;
            let bt = 1u16 << top;
            let bn = 1u16 << hn;
            if w.water[n] & bn != 0 {
                let above = w.dry_open(n) & !(((1u32 << (hn + 1)) - 1) as u16);
                let kup = above.trailing_zeros();
                w.water[n] &= !bn;
                w.water[n] |= 1 << kup;
            }
            w.solid[c] &= !bt;
            w.soil[c] &= !bt;
            w.solid[n] |= bn;
            w.soil[n] |= bn;
            done += 1;
            changed.push(c);
            changed.push(n);
            self.touch_nb(w, c);
            self.touch_nb(w, n);
        }
        self.slides += done as u64;
        self.last = done;
        self.last_checks = checks;
    }

    /// True if no soil surface stands steeper than the limit (§6.3).
    pub fn all_stable(&self, w: &World) -> bool {
        (0..w.n * w.n).all(|c| self.slide_target(w, c).is_none())
    }
}
