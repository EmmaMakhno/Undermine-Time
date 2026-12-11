//! The scripted fight of task PP2-05: map, things, water and soil, and each
//! player's map state (GDD §3.2, §7.1, §10.6). Every rule here uses whole and
//! fixed-point numbers only (§19.4, F-FIX.001).
//!
//! Sources: the map state of §10.6, the sight step and the dig job are copied
//! from `prototypes/PP2-03/src/state.rs`; the map generator from
//! `prototypes/PP2-03/src/server.rs`; water rule C and the pile rule from
//! `prototypes/PP2-03/src/water.rs` and `soil.rs`. New here: the river with a
//! spring and a drain, the reservoir whose bank is dug through, the armies
//! and their fight, and the replacement of destroyed things.

use crate::fixed;
use crate::params::Params;
use crate::soil::Soil;
use crate::water::{RuleC, Spring};
use crate::world::World;

/// Cell tables of one player's map state (§10.6), as in PP2-03. The six
/// "last" tables hold the player's last-seen copy of every cube: what a
/// fogged cube shows.
pub const F_LAST_CRYSTAL: usize = 0;
pub const F_LAST_ORE: usize = 1;
pub const F_LAST_SOIL: usize = 2;
pub const F_LAST_SOLID: usize = 3;
pub const F_LAST_STRUCTURE: usize = 4;
pub const F_LAST_WATER: usize = 5;
pub const F_SEEN: usize = 6;
pub const F_VISIBLE: usize = 7;

/// One player's map state: a cube is black if its bit of `seen` is 0,
/// visible if its bit of `visible` is 1, and fog otherwise (§10.6).
#[derive(Clone)]
pub struct Fog {
    pub t: [Vec<u16>; 8],
}

pub const KIND_WORKER: u8 = 0;
pub const KIND_UNIT: u8 = 1;

/// Phases of a worker's dig job (PP2-03).
pub const PH_IDLE: u8 = 0;
pub const PH_TO_DIG: u8 = 1;
pub const PH_DIGGING: u8 = 2;
pub const PH_TO_DUMP: u8 = 3;

/// A unit or worker, held in ascending order of its identifier. Positions
/// are fixed-point cells (F-FIX.002).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thing {
    pub id: u32,
    pub owner: u8,
    pub kind: u8,
    /// Soldiers in a unit; 0 for a worker.
    pub soldiers: u8,
    pub phase: u8,
    pub carry: u8,
    pub left: u8,
    pub depth: u8,
    pub hp: i64,
    pub x: i64,
    pub y: i64,
    pub tx: i64,
    pub ty: i64,
    pub rx: u16,
    pub ry: u16,
    pub rw: u16,
    pub rh: u16,
    pub rcur: u16,
    pub timer: u32,
    pub dump: u32,
    /// Identifier of the enemy thing that a unit attacks; 0 for none.
    pub target: u32,
}

/// A drain at the end of the river: removes water at a fixed outflow, as the
/// water that leaves the map. The GDD has no drain; the prototype needs one
/// so that the river flows without rising (task file, Deviations).
#[derive(Clone, Debug)]
pub struct Drain {
    pub col: usize,
    pub per_update: i64,
    pub acc: i64,
    pub removed: u64,
}

/// One entry of a sight disc (PP2-03): offset and the least height above the
/// target ground at which the observer sees the target cell (§10.6).
#[derive(Clone, Copy)]
struct SightCell {
    dx: i16,
    dy: i16,
    need: i16,
}

/// The 8 directions in which the armies start, in thousandths of the radius.
const DIRS: [(i64, i64); 8] = [(1000, 0), (-1000, 0), (0, -1000), (0, 1000), (707, 707), (-707, -707), (707, -707), (-707, 707)];

pub struct State {
    pub p: Params,
    pub w: World,
    pub fog: Vec<Fog>,
    pub things: Vec<Thing>,
    pub springs: Vec<Spring>,
    pub drains: Vec<Drain>,
    pub water: RuleC,
    pub soil: Soil,
    pub tick: u64,
    pub next_id: u32,
    /// The columns that each player sees now (a cube of the column is
    /// visible), in the order in which the sight step found them.
    pub vis_list: Vec<Vec<u32>>,
    disc_worker: Vec<SightCell>,
    disc_unit: Vec<Vec<SightCell>>,
    pub one: i64,
    /// Centre of the fight, cells.
    pub center: (i64, i64),
    /// First row of the river.
    pub river_y0: usize,
    /// Where a destroyed unit of each player is replaced, cells.
    pub rally: Vec<(i64, i64)>,
    /// Bank segment of each player's diggers: first column, width.
    pub seg: Vec<(usize, usize)>,
    /// Next dig region of each player.
    pub dig_cursor: Vec<u32>,
    /// Columns of the reservoir bank that are dug through, and the height
    /// (index of the highest solid cube plus 1) they get.
    pub gap: Vec<usize>,
    pub gap_height: usize,
    /// Counts for the report.
    pub destroyed: u64,
    pub cubes_dug: u64,
    pub water_moved: u64,
    /// Time in the steps (nanoseconds): things and fight, water and soil, sight.
    pub step_ns: [u128; 3],
    buckets: Vec<Vec<u32>>,
}

/// Sight disc for base radius r0 (fixed-point), copied from PP2-03.
fn disc(r0: i64, frac: u32, max_extra: i64) -> Vec<SightCell> {
    let one = 1i128 << frac;
    let rmax = ((r0 as i128 + max_extra as i128 * one) >> frac) as i64 + 1;
    let mut v = Vec::new();
    for dy in -rmax..=rmax {
        for dx in -rmax..=rmax {
            let d2 = ((dx * dx + dy * dy) as i128) << (2 * frac);
            let mut need = None;
            for e in 0..=max_extra {
                let r = r0 as i128 + e as i128 * one;
                if d2 <= r * r {
                    need = Some(e);
                    break;
                }
            }
            if let Some(e) = need {
                v.push(SightCell { dx: dx as i16, dy: dy as i16, need: e as i16 });
            }
        }
    }
    v.sort_by_key(|s| s.need);
    v
}

/// Stateless hash of whole numbers, for map generation (PP2-03).
pub fn mix(a: u64, b: u64) -> u64 {
    let mut z = a ^ b.wrapping_mul(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

/// Value noise on a grid of spacing `g` (PP2-03).
fn noise(seed: u64, x: usize, y: usize, g: usize, amp: u64) -> i64 {
    let gx = x / g;
    let gy = y / g;
    let fx = (x % g) as i64;
    let fy = (y % g) as i64;
    let v = |a: usize, b: usize| (mix(seed, ((a as u64) << 32) | b as u64) % (amp + 1)) as i64;
    let g = g as i64;
    let top = v(gx, gy) * (g - fx) + v(gx + 1, gy) * fx;
    let bot = v(gx, gy + 1) * (g - fx) + v(gx + 1, gy + 1) * fx;
    let s = top * (g - fy) + bot * fy;
    fixed::round_div(s as i128, (g * g) as i128) as i64
}

/// Sets column c to ground of height h (cubes 0..h solid; the top 3 soil),
/// with water from h up to and including `water_top` (none if below h).
fn set_column(w: &mut World, c: usize, h: usize, water_top: Option<usize>, seed: u64) {
    let l = w.l;
    let (mut solid, mut soil, mut ore, mut crystal) = (0u16, 0u16, 0u16, 0u16);
    for k in 0..h.min(l) {
        let b = 1u16 << k;
        solid |= b;
        if k + 3 >= h {
            soil |= b;
        } else {
            let r = mix(seed ^ 0xA5A5, (c * l + k) as u64);
            if r % 400 == 0 {
                crystal |= b;
            } else if r % 50 == 0 {
                ore |= b;
            }
        }
    }
    let mut water = 0u16;
    if let Some(t) = water_top {
        for k in h..=t.min(l - 1) {
            water |= 1 << k;
        }
    }
    w.solid[c] = solid;
    w.soil[c] = soil;
    w.ore[c] = ore;
    w.crystal[c] = crystal;
    w.water[c] = water;
}

impl State {
    /// Generates the map and places the things of the scripted fight.
    pub fn new(p: &Params) -> State {
        let n = p.side;
        let l = p.level_count;
        let mut w = World::new(n, l);
        let mid = l / 2;
        let water_top = mid - 1;
        // Ground from value noise and lakes up to water_top (PP2-03).
        for y in 0..n {
            for x in 0..n {
                let c = w.col(x, y);
                let top = (mid as i64 - 3 + noise(p.seed, x, y, 32, 6) + noise(p.seed ^ 0x55, x, y, 8, 2) - 1).clamp(2, l as i64 - 3) as usize;
                set_column(&mut w, c, top + 1, Some(water_top), p.seed);
                let r = mix(p.seed ^ 0x77, c as u64);
                w.fertility[c] = (r % 10) as u16;
                w.timber[c] = ((r >> 8) % 101) as u16;
            }
        }
        // The river: rows river_y0 .. river_y0 + width, bed of height 3.
        let rw = p.river_width.min(n / 4).max(1);
        let river_y0 = n / 2 - rw / 2;
        for y in river_y0..river_y0 + rw {
            for x in 0..n {
                let c = w.col(x, y);
                set_column(&mut w, c, 3, Some(water_top), p.seed);
            }
        }
        let center = ((n / 2) as i64, river_y0 as i64 - 16);
        // The reservoir north of the fight: floor of height mid + 1, water 3
        // levels deep, a bank of height mid + 5 around it.
        let s = p.reservoir_side.min(n / 4).max(8);
        let rx0 = n / 2 - s / 2;
        let ry1 = (center.1 as usize).saturating_sub(20).max(s + 1);
        let ry0 = ry1 + 1 - s;
        let floor_h = mid + 1;
        let bank_h = (floor_h + 4).min(l - 2);
        for y in ry0..=ry1 {
            for x in rx0..rx0 + s {
                let c = w.col(x, y);
                let border = y == ry0 || y == ry1 || x == rx0 || x == rx0 + s - 1;
                if border {
                    set_column(&mut w, c, bank_h, None, p.seed);
                } else {
                    set_column(&mut w, c, floor_h, Some(bank_h - 2), p.seed);
                }
            }
        }
        // The low strip from the bank to the river, 9 cells wide: ground of
        // height at most mid, so that the flood reaches the river through the
        // fight.
        for y in ry1 + 1..river_y0 {
            for x in n / 2 - 4..=n / 2 + 4 {
                let c = w.col(x, y);
                if w.height(c) > mid {
                    set_column(&mut w, c, mid, Some(water_top), p.seed);
                }
            }
        }
        let gap: Vec<usize> = (n / 2 - 2..=n / 2 + 2).map(|x| w.col(x, ry1)).collect();
        // Spring at the west end of the river, one level above the river
        // surface; drain at the east end.
        let sc = w.col(0, n / 2);
        set_column(&mut w, sc, water_top + 1, None, p.seed);
        let springs = vec![Spring { col: sc, k: water_top + 1, per_update: p.river_per_update, acc: 0, emitted: 0 }];
        let drains = vec![Drain { col: w.col(n - 1, n / 2), per_update: p.river_per_update, acc: 0, removed: 0 }];

        let cells = n * n;
        let fog = (0..p.players).map(|_| Fog { t: std::array::from_fn(|_| vec![0u16; cells]) }).collect();
        let max_extra = (l - 1) as i64;
        let disc_worker = disc(p.sight_worker, p.frac, max_extra);
        let disc_unit = (0..=p.soldiers_max).map(|k| disc(p.range(k) + p.sight_offset, p.frac, max_extra)).collect();
        let one = p.one();
        let mut st = State {
            p: p.clone(),
            fog,
            things: Vec::new(),
            springs,
            drains,
            water: RuleC::new(cells, l),
            soil: Soil::new(p, cells, p.slides_per_update),
            tick: 0,
            next_id: 1,
            vis_list: vec![Vec::new(); p.players],
            disc_worker,
            disc_unit,
            one,
            center,
            river_y0,
            rally: Vec::new(),
            seg: Vec::new(),
            dig_cursor: vec![0; p.players],
            gap,
            gap_height: floor_h,
            destroyed: 0,
            cubes_dug: 0,
            water_moved: 0,
            step_ns: [0; 3],
            buckets: Vec::new(),
            w,
        };
        for s in st.springs.clone() {
            st.water.touch(&st.w, s.col);
        }
        // Armies on a circle around the centre; diggers on the north bank.
        let r = p.army_radius.min(n / 3) as i64;
        let seg_w = ((n * 5 / 8) / p.players.max(1)).clamp(4, 40) & !1;
        let seg_x0 = n / 2 - p.players * seg_w / 2;
        for pl in 0..p.players {
            let (dx, dy) = DIRS[pl % DIRS.len()];
            let bx = center.0 + r * dx / 1000;
            let by = center.1 + r * dy / 1000;
            st.rally.push((center.0 + (r + 15) * dx / 1000, center.1 + (r + 15) * dy / 1000));
            st.seg.push((seg_x0 + pl * seg_w, seg_w));
            for (i, &size) in p.army().iter().enumerate() {
                let x = bx + (i % 10) as i64 * 2 - 9;
                let y = by + (i / 10) as i64 * 2 - 9;
                st.add_unit(pl as u8, size as u8, x, y);
            }
            for i in 0..p.workers {
                let x = (seg_x0 + pl * seg_w + i % seg_w) as i64;
                let y = river_y0 as i64 - 3 - (i / seg_w) as i64;
                st.add_worker(pl as u8, x, y);
            }
        }
        // The map starts black except what the starting things see (§10.6).
        st.sight();
        st
    }

    fn clamp_cell(&self, v: i64) -> i64 {
        v.clamp(0, self.w.n as i64 - 1)
    }

    /// F-STATE.010: a new thing takes the next identifier, so `things` stays
    /// in ascending order of identifiers.
    fn push_thing(&mut self, mut t: Thing) {
        t.id = self.next_id;
        self.next_id += 1;
        self.things.push(t);
    }

    pub fn add_unit(&mut self, owner: u8, soldiers: u8, x: i64, y: i64) {
        let (x, y) = (self.clamp_cell(x), self.clamp_cell(y));
        let half = self.one / 2;
        let (px, py) = (x * self.one + half, y * self.one + half);
        let hp = self.p.soldier_hp * soldiers as i64;
        self.push_thing(Thing {
            id: 0, owner, kind: KIND_UNIT, soldiers, phase: PH_IDLE, carry: 0, left: 0, depth: 0, hp,
            x: px, y: py, tx: px, ty: py, rx: 0, ry: 0, rw: 1, rh: 1, rcur: 0, timer: 0, dump: 0, target: 0,
        });
    }

    pub fn add_worker(&mut self, owner: u8, x: i64, y: i64) {
        let (x, y) = (self.clamp_cell(x), self.clamp_cell(y));
        let half = self.one / 2;
        let (px, py) = (x * self.one + half, y * self.one + half);
        let hp = self.p.worker_hp;
        self.push_thing(Thing {
            id: 0, owner, kind: KIND_WORKER, soldiers: 0, phase: PH_IDLE, carry: 0, left: 0, depth: 0, hp,
            x: px, y: py, tx: px, ty: py, rx: 0, ry: 0, rw: 1, rh: 1, rcur: 0, timer: 0, dump: 0, target: 0,
        });
    }

    /// Column of a position in fixed-point cells.
    pub fn col_of(&self, x: i64, y: i64) -> usize {
        let n = self.w.n as i64;
        let cx = (x / self.one).clamp(0, n - 1);
        let cy = (y / self.one).clamp(0, n - 1);
        (cy * n + cx) as usize
    }

    /// True if the open cube at the fixed-point position (x, y) is visible to
    /// player p now (§10.6): the cube of the column's ground height, as
    /// `sees` tests it for a thing that stands there.
    pub fn sees_pos(&self, p: usize, x: i64, y: i64) -> bool {
        let c = self.col_of(x, y);
        let k = self.w.height(c).min(self.w.l - 1);
        self.fog[p].t[F_VISIBLE][c] & (1u16 << k) != 0
    }

    /// True if player p sees thing t now: its own things always; another
    /// player's thing if the open cube in which it stands is visible to p
    /// (§10.6: an enemy appears only while it lies in sight).
    pub fn sees(&self, p: usize, t: &Thing) -> bool {
        if t.owner as usize == p {
            return true;
        }
        let c = self.col_of(t.x, t.y);
        let k = self.w.height(c).min(self.w.l - 1);
        self.fog[p].t[F_VISIBLE][c] & (1u16 << k) != 0
    }

    fn index_of(&self, id: u32) -> Option<usize> {
        self.things.binary_search_by_key(&id, |t| t.id).ok()
    }

    /// One tick: script orders, movement, work and fight, then water and soil
    /// every param:sim.slow_update.interval ticks (§19.4), then sight.
    pub fn step(&mut self) {
        let t0 = std::time::Instant::now();
        self.tick += 1;
        if self.tick == self.p.reservoir_break_tick {
            self.break_bank();
        }
        self.fight();
        for i in 0..self.things.len() {
            self.thing_tick(i);
        }
        let t1 = std::time::Instant::now();
        if self.tick % self.p.interval == 0 {
            self.slow_update();
        }
        let t2 = std::time::Instant::now();
        self.sight();
        let t3 = std::time::Instant::now();
        self.step_ns[0] += (t1 - t0).as_nanos();
        self.step_ns[1] += (t2 - t1).as_nanos();
        self.step_ns[2] += (t3 - t2).as_nanos();
    }

    /// The south bank of the reservoir is dug through at once (the script's
    /// stand-in for workers that dig a gap 5 cells wide).
    fn break_bank(&mut self) {
        let h = self.gap_height;
        for c in self.gap.clone() {
            let keep = ((1u32 << h) - 1) as u16;
            let removed = (self.w.solid[c] & !keep).count_ones() as u64;
            self.w.solid[c] &= keep;
            self.w.soil[c] &= keep;
            self.w.ore[c] &= keep;
            self.w.crystal[c] &= keep;
            self.cubes_dug += removed;
            self.touch(c);
        }
    }

    fn touch(&mut self, c: usize) {
        self.water.touch(&self.w, c);
        self.soil.touch_nb(&self.w, c);
    }

    fn slow_update(&mut self) {
        let one = self.one;
        for d in self.drains.iter_mut() {
            d.acc = d.acc.min(one) + d.per_update;
            while d.acc >= one && self.w.water[d.col] != 0 {
                let top = 15 - self.w.water[d.col].leading_zeros();
                self.w.water[d.col] &= !(1u16 << top);
                d.acc -= one;
                d.removed += 1;
                self.water.touch(&self.w, d.col);
            }
        }
        let mut springs = std::mem::take(&mut self.springs);
        for s in springs.iter_mut() {
            s.acc = s.acc.min(one) + s.per_update;
            if s.acc >= one {
                self.water.touch(&self.w, s.col);
            }
        }
        self.water_moved += self.water.update(&mut self.w, &mut springs, one, 0);
        self.springs = springs;
        let mut changed = Vec::new();
        self.soil.update(&mut self.w, &mut changed);
        for c in changed {
            self.water.touch(&self.w, c);
        }
    }

    /// Squared distance of two things, fixed-point squared.
    fn dist2(a: &Thing, b: &Thing) -> i128 {
        let dx = (a.x - b.x) as i128;
        let dy = (a.y - b.y) as i128;
        dx * dx + dy * dy
    }

    /// The fight of the script (a stand-in for the combat rules, which are
    /// not part of this task): each unit looks for the nearest enemy thing
    /// once in param proto.army.retarget_interval, walks toward it, stands
    /// when it is within its range (§10.2) and hits it once in
    /// param:soldier.hit.interval for param:soldier.base.damage_rate per
    /// soldier. A thing whose hit points reach 0 is destroyed and replaced by
    /// a new thing of the same owner and size at the owner's rally point, so
    /// that each player keeps param:population.player.target.
    fn fight(&mut self) {
        let n = self.w.n;
        let bs = 16usize;
        let nb = n.div_ceil(bs);
        if self.buckets.len() != nb * nb {
            self.buckets = vec![Vec::new(); nb * nb];
        }
        for b in self.buckets.iter_mut() {
            b.clear();
        }
        for (i, t) in self.things.iter().enumerate() {
            let c = self.col_of(t.x, t.y);
            let (x, y) = (c % n, c / n);
            self.buckets[(y / bs) * nb + x / bs].push(i as u32);
        }
        let reach = self.p.search_radius.div_ceil(bs) as i64;
        let search2 = ((self.p.search_radius as i128) << self.p.frac).pow(2);
        let rt = self.p.retarget_ticks.max(1);
        let ht = self.p.hit_ticks.max(1);
        let mut damage: Vec<(usize, i64)> = Vec::new();
        for i in 0..self.things.len() {
            if self.things[i].kind != KIND_UNIT {
                continue;
            }
            let id = self.things[i].id as u64;
            if (id + self.tick) % rt == 0 {
                // Look for the nearest enemy; a tie goes to the lower identifier.
                let me = &self.things[i];
                let c = self.col_of(me.x, me.y);
                let (bx, by) = (((c % n) / bs) as i64, ((c / n) / bs) as i64);
                let mut best: Option<(i128, u32)> = None;
                for yy in (by - reach).max(0)..=(by + reach).min(nb as i64 - 1) {
                    for xx in (bx - reach).max(0)..=(bx + reach).min(nb as i64 - 1) {
                        for &j in &self.buckets[yy as usize * nb + xx as usize] {
                            let o = &self.things[j as usize];
                            if o.owner == me.owner {
                                continue;
                            }
                            let d = Self::dist2(me, o);
                            if d > search2 {
                                continue;
                            }
                            if best.map_or(true, |(bd, bid)| d < bd || (d == bd && o.id < bid)) {
                                best = Some((d, o.id));
                            }
                        }
                    }
                }
                let one = self.one;
                let (cx, cy) = self.center;
                let t = &mut self.things[i];
                match best {
                    Some((_, eid)) => t.target = eid,
                    None => {
                        t.target = 0;
                        // Walk to the centre of the fight, spread by identifier.
                        let ox = (id % 17) as i64 - 8;
                        let oy = ((id / 17) % 17) as i64 - 8;
                        t.tx = (cx + ox) * one + one / 2;
                        t.ty = (cy + oy) * one + one / 2;
                    }
                }
            }
            let target = self.things[i].target;
            if target == 0 {
                continue;
            }
            let Some(j) = self.index_of(target) else {
                self.things[i].target = 0;
                continue;
            };
            let range = self.p.range(self.things[i].soldiers as usize) as i128;
            let d = Self::dist2(&self.things[i], &self.things[j]);
            let (ex, ey) = (self.things[j].x, self.things[j].y);
            let t = &mut self.things[i];
            if d <= range * range {
                t.tx = t.x;
                t.ty = t.y;
                if (id + self.tick) % ht == 0 {
                    damage.push((j, self.p.damage_per_hit * t.soldiers as i64));
                }
            } else {
                t.tx = ex;
                t.ty = ey;
            }
        }
        for (j, d) in damage {
            self.things[j].hp -= d;
        }
        // Destroyed things are replaced at the rally point of their owner.
        let dead: Vec<Thing> = self.things.iter().filter(|t| t.hp <= 0).cloned().collect();
        if dead.is_empty() {
            return;
        }
        self.things.retain(|t| t.hp > 0);
        for t in dead {
            self.destroyed += 1;
            let (rx, ry) = self.rally[t.owner as usize];
            let k = (t.id % 9) as i64;
            if t.kind == KIND_UNIT {
                self.add_unit(t.owner, t.soldiers, rx + k % 3 * 2 - 2, ry + k / 3 * 2 - 2);
            } else {
                let (sx, _) = self.seg[t.owner as usize];
                self.add_worker(t.owner, sx as i64 + k, self.river_y0 as i64 - 3);
            }
        }
    }

    /// Moves a thing one tick toward its target; true when it stands there
    /// (PP2-03).
    pub fn move_toward(t: &mut Thing, v: i64) -> bool {
        let dx = t.tx - t.x;
        let dy = t.ty - t.y;
        if dx == 0 && dy == 0 {
            return true;
        }
        let m = dx.abs().max(dy.abs());
        if m <= v {
            t.x = t.tx;
            t.y = t.ty;
            return true;
        }
        let sx = fixed::round_div(dx as i128 * v as i128, m as i128) as i64;
        let sy = fixed::round_div(dy as i128 * v as i128, m as i128) as i64;
        t.x += sx;
        t.y += sy;
        false
    }

    fn set_target_col(&mut self, i: usize, c: usize) {
        let (x, y) = self.w.xy(c);
        let half = self.one / 2;
        let t = &mut self.things[i];
        t.tx = x as i64 * self.one + half;
        t.ty = y as i64 * self.one + half;
    }

    fn dig_col(&self, i: usize) -> usize {
        let t = &self.things[i];
        let n = self.w.n;
        let x = (t.rx as usize + t.rcur as usize % t.rw.max(1) as usize).min(n - 1);
        let y = (t.ry as usize + t.rcur as usize / t.rw.max(1) as usize).min(n - 1);
        y * n + x
    }

    /// Gives an idle worker the next dig region of its player: regions of
    /// 2 x 2 cells, 3 levels deep, in rows that start at the north bank of
    /// the river and move north; the soil goes 6 cells north of the region.
    fn assign_dig(&mut self, i: usize) {
        let pl = self.things[i].owner as usize;
        let (sx, sw) = self.seg[pl];
        let cols = (sw / 2).max(1) as u32;
        let k = self.dig_cursor[pl];
        self.dig_cursor[pl] += 1;
        let n = self.w.n;
        let x = (sx + (k % cols) as usize * 2).min(n - 2);
        let y = (self.river_y0 as i64 - 2 - (k / cols) as i64 * 2).max(1) as usize;
        let dump = self.w.col(x, y.saturating_sub(6));
        let t = &mut self.things[i];
        t.rx = x as u16;
        t.ry = y as u16;
        t.rw = 2;
        t.rh = 2;
        t.rcur = 0;
        t.depth = 3;
        t.left = 3;
        t.dump = dump as u32;
        t.phase = PH_TO_DIG;
        let c = self.dig_col(i);
        self.set_target_col(i, c);
    }

    fn next_dig(&mut self, i: usize) {
        let t = &mut self.things[i];
        if t.left > 0 {
            t.phase = PH_TO_DIG;
        } else {
            t.rcur += 1;
            if t.rcur >= t.rw * t.rh {
                t.phase = PH_IDLE;
                return;
            }
            t.left = t.depth;
            t.phase = PH_TO_DIG;
        }
        let c = self.dig_col(i);
        self.set_target_col(i, c);
    }

    /// Movement and the dig job of PP2-03.
    fn thing_tick(&mut self, i: usize) {
        let v = self.p.move_per_tick;
        if self.things[i].kind == KIND_UNIT {
            Self::move_toward(&mut self.things[i], v);
            return;
        }
        match self.things[i].phase {
            PH_IDLE => self.assign_dig(i),
            PH_TO_DIG => {
                let c = self.dig_col(i);
                self.set_target_col(i, c);
                if Self::move_toward(&mut self.things[i], v) {
                    self.things[i].phase = PH_DIGGING;
                    self.things[i].timer = self.p.dig_ticks as u32;
                }
            }
            PH_DIGGING => {
                let t = &mut self.things[i];
                if t.timer > 1 {
                    t.timer -= 1;
                    return;
                }
                t.timer = 0;
                let c = self.dig_col(i);
                let h = self.w.height(c);
                if h <= 2 || (h < self.w.l && self.w.water[c] & (1u16 << h) != 0) {
                    self.things[i].left = 0;
                    self.next_dig(i);
                    return;
                }
                let b = 1u16 << (h - 1);
                let was_soil = self.w.soil[c] & b != 0;
                self.w.solid[c] &= !b;
                self.w.soil[c] &= !b;
                self.w.ore[c] &= !b;
                self.w.crystal[c] &= !b;
                self.cubes_dug += 1;
                self.touch(c);
                let t = &mut self.things[i];
                t.left = t.left.saturating_sub(1);
                if was_soil {
                    t.carry = 1;
                    t.phase = PH_TO_DUMP;
                    let d = t.dump as usize;
                    self.set_target_col(i, d);
                } else {
                    self.next_dig(i);
                }
            }
            PH_TO_DUMP => {
                let d = self.things[i].dump as usize;
                self.set_target_col(i, d);
                if !Self::move_toward(&mut self.things[i], v) {
                    return;
                }
                if self.things[i].carry != 0 {
                    let h = self.w.height(d);
                    let free = h < self.w.l && (self.w.water[d] | self.w.structure[d] | self.w.gate[d]) & (1u16 << h) == 0;
                    if !free {
                        let n = self.w.n;
                        let nd = if d % n + 1 < n { d + 1 } else { d - 1 };
                        self.things[i].dump = nd as u32;
                        return;
                    }
                    let b = 1u16 << h;
                    self.w.solid[d] |= b;
                    self.w.soil[d] |= b;
                    self.touch(d);
                    self.things[i].carry = 0;
                }
                self.next_dig(i);
            }
            _ => {}
        }
    }

    /// step_sight, copied from PP2-03: each player's map state (§10.6). A
    /// thing sees the cells of its disc whose ground is low enough; in such a
    /// cell it sees the top solid cube and every cube above it. The cubes it
    /// sees become visible and seen, and the player's last-seen copy of them
    /// takes their values. The test of blocking by higher ground between
    /// observer and cell is not part of the prototype.
    pub fn sight(&mut self) {
        let n = self.w.n as i64;
        let full = self.w.mask;
        let players = self.fog.len();
        for p in 0..players {
            let fog = &mut self.fog[p];
            let list = &mut self.vis_list[p];
            for &c in list.iter() {
                fog.t[F_VISIBLE][c as usize] = 0;
            }
            list.clear();
            for t in self.things.iter() {
                if t.owner as usize != p {
                    continue;
                }
                let tx = t.x / self.one;
                let ty = t.y / self.one;
                let oc = (ty.clamp(0, n - 1) * n + tx.clamp(0, n - 1)) as usize;
                let ho = 16 - self.w.solid[oc].leading_zeros() as i64;
                let disc = if t.kind == KIND_WORKER { &self.disc_worker } else { &self.disc_unit[t.soldiers as usize] };
                for s in disc.iter() {
                    let need = s.need as i64;
                    if need > ho {
                        break;
                    }
                    let x = tx + s.dx as i64;
                    let y = ty + s.dy as i64;
                    if x < 0 || y < 0 || x >= n || y >= n {
                        continue;
                    }
                    let c = (y * n + x) as usize;
                    let ht = 16 - self.w.solid[c].leading_zeros() as i64;
                    if ho - ht < need {
                        continue;
                    }
                    let vis = if ht <= 1 { full } else { full & !((1u16 << (ht - 1)) - 1) };
                    let cur = fog.t[F_VISIBLE][c];
                    if cur == 0 {
                        list.push(c as u32);
                    }
                    fog.t[F_VISIBLE][c] = cur | vis;
                }
            }
            let w = &self.w;
            for &c in list.iter() {
                let c = c as usize;
                let v = fog.t[F_VISIBLE][c];
                fog.t[F_SEEN][c] |= v;
                let upd = |dst: &mut u16, src: u16| *dst = (*dst & !v) | (src & v);
                upd(&mut fog.t[F_LAST_CRYSTAL][c], w.crystal[c]);
                upd(&mut fog.t[F_LAST_ORE][c], w.ore[c]);
                upd(&mut fog.t[F_LAST_SOIL][c], w.soil[c]);
                upd(&mut fog.t[F_LAST_SOLID][c], w.solid[c]);
                upd(&mut fog.t[F_LAST_STRUCTURE][c], w.structure[c]);
                upd(&mut fog.t[F_LAST_WATER][c], w.water[c]);
            }
        }
    }
}
