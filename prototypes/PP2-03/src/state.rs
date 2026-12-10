//! The reversible state of a match (GDD §15.2, §19.5; F-STATE.004) and the
//! steps of one tick (F-TICK.009). Every rule here uses whole and fixed-point
//! numbers only (§19.4, F-FIX.001).

use crate::fixed;
use crate::params::Params;
use crate::soil::Soil;
use crate::water::{RuleC, Spring};
use crate::world::World;

/// Cell tables of one player's map state (§10.6), in ascending order of
/// their names (F-SNAP.023). The six "last" tables are the player's
/// last-seen copy of the cubes: what a fogged cube shows.
pub const FOG_TABLES: [&str; 8] = [
    "last_crystal",
    "last_ore",
    "last_soil",
    "last_solid",
    "last_structure",
    "last_water",
    "seen",
    "visible",
];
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

/// Kind of a thing.
pub const KIND_WORKER: u8 = 0;
pub const KIND_UNIT: u8 = 1;

/// Phases of a worker's dig job.
pub const PH_IDLE: u8 = 0;
pub const PH_TO_DIG: u8 = 1;
pub const PH_DIGGING: u8 = 2;
pub const PH_TO_DUMP: u8 = 3;

/// A unit or worker: one thing of F-STATE.010, held in ascending order of
/// its identifier. Positions are fixed-point cells (F-FIX.002).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thing {
    pub id: u32,
    pub owner: u8,
    pub kind: u8,
    /// Soldiers in a unit; 0 for a worker.
    pub soldiers: u8,
    pub phase: u8,
    /// Material carried: 0 nothing, 1 soil (param:worker.carry.cubes_max is 1).
    pub carry: u8,
    /// Levels still to dig in the current column.
    pub left: u8,
    /// Levels to dig in each column of the region.
    pub depth: u8,
    pub hp: i32,
    pub x: i64,
    pub y: i64,
    /// Target of the movement, fixed-point cells.
    pub tx: i64,
    pub ty: i64,
    /// Dig region: corner, width, height, index of the current column.
    pub rx: u16,
    pub ry: u16,
    pub rw: u16,
    pub rh: u16,
    pub rcur: u16,
    /// Ticks left of the current dig.
    pub timer: u32,
    /// Column on which the worker puts the soil it digs.
    pub dump: u32,
}

/// A command of a player (F-TICK.005): stamp, player number, arrival number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub stamp: u64,
    pub player: u8,
    pub arrival: u32,
    pub kind: CommandKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandKind {
    /// Dig the region (x, y, w, h) down by `depth` levels; put the soil on `dump`.
    Dig { worker: u32, x: u16, y: u16, w: u8, h: u8, depth: u8, dump: u32 },
    /// Move a soldier unit to the cell (x, y).
    Move { unit: u32, x: u16, y: u16 },
}

/// One entry of a sight disc: offset and the least height above the target
/// ground at which the observer sees the target cell (§10.6).
#[derive(Clone, Copy)]
struct SightCell {
    dx: i16,
    dy: i16,
    need: i16,
}

/// Values of the reversible state that exist once for the match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scalars {
    /// `sim.tick`
    pub tick: u64,
    /// `random.state`
    pub rng: u64,
    /// `state.next_identifier`
    pub next_id: u32,
    /// Soil cubes dug and stone, ore and crystal cubes mined (bookkeeping of
    /// the prototype for the conservation test).
    pub soil_dug: u64,
    pub soil_put: u64,
    pub rock_mined: u64,
}

/// The reversible state.
pub struct State {
    pub w: World,
    pub fog: Vec<Fog>,
    pub things: Vec<Thing>,
    pub springs: Vec<Spring>,
    pub water: RuleC,
    pub soil: Soil,
    pub sc: Scalars,
    /// Not state: the columns that each player sees now, so that the next
    /// sight step can clear them. Rebuilt from `visible` after a restore.
    vis_list: Vec<Vec<u32>>,
    /// Not state: the sight discs, one for each base radius.
    disc_worker: Vec<SightCell>,
    disc_unit: Vec<Vec<SightCell>>,
    /// Not state: time spent in the steps, for the report (nanoseconds):
    /// commands and things, water and soil, sight.
    pub step_ns: [u128; 3],
    one: i64,
    move_per_tick: i64,
    dig_ticks: u32,
    interval: u64,
}

/// Count of cell tables of the reversible state for `players` players: the
/// map states of the players first, then the world (ascending names).
pub fn table_count(players: usize) -> usize {
    players * FOG_TABLES.len() + crate::world::WORLD_TABLES.len()
}

/// Name of cell table i.
pub fn table_name(players: usize, i: usize) -> String {
    let f = FOG_TABLES.len();
    if i < players * f {
        format!("fog.p{}.{}", i / f, FOG_TABLES[i % f])
    } else {
        crate::world::WORLD_TABLES[i - players * f].to_string()
    }
}

/// Sight disc for base radius r0 (fixed-point): every cell within
/// r0 + (largest extra height), with the least extra height `need` at which
/// it lies within the radius R = R0 + h of §10.6.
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
    // Ascending need, so that a walk can stop at the first cell out of reach.
    v.sort_by_key(|s| s.need);
    v
}

/// Hash of the random generator: one draw of `random.state` (F-TICK.025 in
/// spirit; the prototype uses xorshift64).
pub fn draw(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

/// Stateless hash of whole numbers, for map generation and the script.
pub fn mix(a: u64, b: u64) -> u64 {
    let mut z = a ^ b.wrapping_mul(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

impl State {
    pub fn new(p: &Params, w: World) -> State {
        let cells = w.n * w.n;
        let l = w.l;
        let fog = (0..p.players)
            .map(|_| Fog { t: std::array::from_fn(|_| vec![0u16; cells]) })
            .collect();
        let max_extra = (l - 1) as i64;
        let disc_worker = disc(p.sight_worker, p.frac, max_extra);
        let disc_unit = (0..=p.soldiers_max)
            .map(|n| {
                let r0 = p.range_base + p.range_per_soldier * n as i64 + p.sight_offset;
                disc(r0, p.frac, max_extra)
            })
            .collect();
        State {
            fog,
            things: Vec::new(),
            springs: Vec::new(),
            water: RuleC::new(cells, l),
            soil: Soil::new(p, cells, p.slides_per_update),
            sc: Scalars { tick: 0, rng: p.seed | 1, next_id: 1, soil_dug: 0, soil_put: 0, rock_mined: 0 },
            vis_list: vec![Vec::new(); p.players],
            disc_worker,
            disc_unit,
            step_ns: [0; 3],
            one: p.one(),
            move_per_tick: p.move_per_tick,
            dig_ticks: p.dig_ticks as u32,
            interval: p.interval,
            w,
        }
    }

    pub fn players(&self) -> usize {
        self.fog.len()
    }

    /// Cell table i (see `table_count`).
    pub fn table(&self, i: usize) -> &Vec<u16> {
        let f = FOG_TABLES.len();
        let pf = self.fog.len() * f;
        if i < pf {
            &self.fog[i / f].t[i % f]
        } else {
            self.w.table(i - pf)
        }
    }

    pub fn table_mut(&mut self, i: usize) -> &mut Vec<u16> {
        let f = FOG_TABLES.len();
        let pf = self.fog.len() * f;
        if i < pf {
            &mut self.fog[i / f].t[i % f]
        } else {
            self.w.table_mut(i - pf)
        }
    }

    /// Mutable references of all cell tables, in the order of `table`.
    pub fn tables_mut(&mut self) -> Vec<&mut Vec<u16>> {
        let mut v: Vec<&mut Vec<u16>> = Vec::new();
        for f in self.fog.iter_mut() {
            for t in f.t.iter_mut() {
                v.push(t);
            }
        }
        v.extend(self.w.tables_mut());
        v
    }

    /// F-STATE.010: creates a thing with the next identifier.
    pub fn create(&mut self, mut t: Thing) {
        t.id = self.sc.next_id;
        self.sc.next_id += 1;
        self.things.push(t);
    }

    /// After a restore: rebuilds the values that are not state.
    pub fn rebuild_caches(&mut self) {
        for (p, f) in self.fog.iter().enumerate() {
            let v = &mut self.vis_list[p];
            v.clear();
            for (c, &m) in f.t[F_VISIBLE].iter().enumerate() {
                if m != 0 {
                    v.push(c as u32);
                }
            }
        }
    }

    /// Marks a column whose cubes changed for the water rule and the pile rule.
    fn touch(&mut self, c: usize) {
        self.water.touch(&self.w, c);
        self.soil.touch_nb(&self.w, c);
    }

    /// The thing with identifier id (things are held in ascending order).
    fn thing_index(&self, id: u32) -> Option<usize> {
        self.things.binary_search_by_key(&id, |t| t.id).ok()
    }

    /// One tick (F-TICK.009) with the commands stamped with its number, in
    /// the order of F-TICK.008.
    pub fn step(&mut self, cmds: &[Command]) {
        let t0 = std::time::Instant::now();
        self.sc.tick += 1;
        // step_commands
        for c in cmds {
            debug_assert_eq!(c.stamp, self.sc.tick);
            self.apply(c);
        }
        // step_movement and step_work
        for i in 0..self.things.len() {
            self.thing_tick(i);
        }
        let t1 = std::time::Instant::now();
        // step_terrain and step_water: slow systems every interval (§19.4).
        if self.sc.tick % self.interval == 0 {
            let one = self.one;
            let mut springs = std::mem::take(&mut self.springs);
            for s in springs.iter_mut() {
                s.acc = s.acc.min(one) + s.per_update;
                if s.acc >= one {
                    self.water.touch(&self.w, s.col);
                }
            }
            self.water.update(&mut self.w, &mut springs, one, 0);
            self.springs = springs;
            let mut changed = Vec::new();
            self.soil.update(&mut self.w, &mut changed);
            for c in changed {
                self.water.touch(&self.w, c);
            }
        }
        let t2 = std::time::Instant::now();
        // step_sight
        self.sight();
        // One draw of random.state each tick, so that the generator state
        // changes as it would in a match.
        draw(&mut self.sc.rng);
        let t3 = std::time::Instant::now();
        self.step_ns[0] += (t1 - t0).as_nanos();
        self.step_ns[1] += (t2 - t1).as_nanos();
        self.step_ns[2] += (t3 - t2).as_nanos();
    }

    fn apply(&mut self, c: &Command) {
        match c.kind {
            CommandKind::Dig { worker, x, y, w, h, depth, dump } => {
                let Some(i) = self.thing_index(worker) else { return };
                let t = &mut self.things[i];
                if t.owner != c.player || t.kind != KIND_WORKER {
                    return;
                }
                if t.carry != 0 {
                    // A worker that carries soil first puts it down (below).
                    t.phase = PH_TO_DUMP;
                } else {
                    t.phase = PH_TO_DIG;
                }
                t.rx = x;
                t.ry = y;
                t.rw = w as u16;
                t.rh = h as u16;
                t.rcur = 0;
                t.depth = depth;
                t.left = depth;
                t.dump = dump;
                t.timer = 0;
                let n = self.w.n as i64;
                let half = self.one / 2;
                t.tx = (x as i64).min(n - 1) * self.one + half;
                t.ty = (y as i64).min(n - 1) * self.one + half;
            }
            CommandKind::Move { unit, x, y } => {
                let Some(i) = self.thing_index(unit) else { return };
                let t = &mut self.things[i];
                if t.owner != c.player || t.kind != KIND_UNIT {
                    return;
                }
                let half = self.one / 2;
                t.tx = x as i64 * self.one + half;
                t.ty = y as i64 * self.one + half;
            }
        }
    }

    /// Moves a thing one tick toward its target; true when it stands there.
    fn move_toward(t: &mut Thing, v: i64) -> bool {
        let dx = t.tx - t.x;
        let dy = t.ty - t.y;
        if dx == 0 && dy == 0 {
            return true;
        }
        let ax = dx.abs();
        let ay = dy.abs();
        let m = ax.max(ay);
        if m <= v {
            t.x = t.tx;
            t.y = t.ty;
            return true;
        }
        // Step of length v along the larger axis, the other axis in
        // proportion, rounded by F-FIX.004.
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

    /// Column of the current dig of worker i.
    fn dig_col(&self, i: usize) -> usize {
        let t = &self.things[i];
        let n = self.w.n;
        let x = (t.rx as usize + t.rcur as usize % t.rw.max(1) as usize).min(n - 1);
        let y = (t.ry as usize + t.rcur as usize / t.rw.max(1) as usize).min(n - 1);
        y * n + x
    }

    /// Advances worker i to its next dig, or makes it idle.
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

    fn thing_tick(&mut self, i: usize) {
        let v = self.move_per_tick;
        if self.things[i].kind == KIND_UNIT {
            Self::move_toward(&mut self.things[i], v);
            return;
        }
        match self.things[i].phase {
            PH_TO_DIG => {
                let c = self.dig_col(i);
                self.set_target_col(i, c);
                if Self::move_toward(&mut self.things[i], v) {
                    self.things[i].phase = PH_DIGGING;
                    self.things[i].timer = self.dig_ticks;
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
                // Keep the two lowest levels; no digging under water.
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
                self.touch(c);
                let t = &mut self.things[i];
                t.left = t.left.saturating_sub(1);
                if was_soil {
                    self.sc.soil_dug += 1;
                    t.carry = 1;
                    t.phase = PH_TO_DUMP;
                    let d = t.dump as usize;
                    self.set_target_col(i, d);
                } else {
                    self.sc.rock_mined += 1;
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
                        // The dump column is full: the next column east (or
                        // west at the edge) becomes the dump column.
                        let n = self.w.n;
                        let nd = if d % n + 1 < n { d + 1 } else { d - 1 };
                        self.things[i].dump = nd as u32;
                        return;
                    }
                    let b = 1u16 << h;
                    self.w.solid[d] |= b;
                    self.w.soil[d] |= b;
                    self.touch(d);
                    self.sc.soil_put += 1;
                    self.things[i].carry = 0;
                }
                self.next_dig(i);
            }
            _ => {}
        }
    }

    /// The sight step alone, used once at match setup (§10.6, Map states).
    pub fn step_sight_only(&mut self) {
        self.sight();
    }

    /// step_sight: each player's map state (§10.6). A thing sees the cells of
    /// its disc whose ground is low enough; in such a cell it sees the top
    /// solid cube and every cube above it. The cubes it sees become visible
    /// and seen, and the player's last-seen copy of them takes their values.
    /// The test of blocking by higher ground between observer and cell is
    /// not part of the prototype.
    fn sight(&mut self) {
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

    /// FNV-1a hash of the whole reversible state, for the tests of F-SNAP.016.
    pub fn hash(&self) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        let mut eat = |b: u64| {
            h ^= b;
            h = h.wrapping_mul(0x100000001b3);
        };
        for i in 0..table_count(self.players()) {
            for &x in self.table(i).iter() {
                eat(x as u64);
            }
        }
        for t in &self.things {
            for v in [t.id as u64, t.owner as u64, t.kind as u64, t.soldiers as u64, t.phase as u64, t.carry as u64, t.left as u64, t.depth as u64, t.hp as u64, t.x as u64, t.y as u64, t.tx as u64, t.ty as u64, t.rx as u64, t.ry as u64, t.rw as u64, t.rh as u64, t.rcur as u64, t.timer as u64, t.dump as u64] {
                eat(v);
            }
        }
        for s in &self.springs {
            eat(s.acc as u64);
            eat(s.emitted);
        }
        for c in self.water.pending() {
            eat(c as u64);
        }
        eat(u64::MAX);
        for c in self.soil.queue() {
            eat(c as u64);
        }
        let s = &self.sc;
        for v in [s.tick, s.rng, s.next_id as u64, s.soil_dug, s.soil_put, s.rock_mined] {
            eat(v);
        }
        h
    }

    /// Soil cubes in the world plus soil carried.
    pub fn soil_now(&self) -> u64 {
        self.w.soil_total() + self.things.iter().filter(|t| t.carry != 0).count() as u64
    }

    /// Spring water added so far.
    pub fn water_emitted(&self) -> u64 {
        self.springs.iter().map(|s| s.emitted).sum()
    }

    /// Bytes of the reversible state as held in memory.
    pub fn bytes(&self) -> u64 {
        let cells = (self.w.n * self.w.n) as u64;
        let tables = table_count(self.players()) as u64 * cells * 2;
        tables
            + (self.things.capacity() * std::mem::size_of::<Thing>()) as u64
            + (self.springs.capacity() * std::mem::size_of::<Spring>()) as u64
            + self.water.pending().len() as u64 * 4
            + self.soil.queue().len() as u64 * 4
    }
}
