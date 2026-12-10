//! The update loop: springs, sluices, water flow, soil slides (GDD §7.1,
//! §7.8, §6.3, §19.4).

use crate::fixed;
use crate::params::Params;
use crate::soil::Soil;
use crate::world::World;

/// A spring (§7.1): adds water at a fixed inflow at the level of its cube.
/// It fills the cubes connected to it only up to its own level.
#[derive(Clone, Debug)]
pub struct Spring {
    /// Column of the spring cube.
    pub col: usize,
    /// Level index of the spring cube.
    pub k: usize,
    /// Inflow per update, fixed-point cubes (F-TICK.028).
    pub per_update: i64,
    /// Inflow counted up and not yet moved, fixed-point cubes.
    pub acc: i64,
    /// Whole cubes the spring has added.
    pub emitted: u64,
}

/// A water rule: one of the three candidates.
pub trait WaterRule {
    fn name(&self) -> &'static str;
    /// Marks a column whose cubes changed outside the rule.
    fn touch(&mut self, w: &World, c: usize);
    /// One update of water flow. Returns the count of cube moves.
    fn update(&mut self, w: &mut World, springs: &mut [Spring], one: i64, upd: u64) -> u64;
}

/// Record of one update of a sluice, for the test of §7.8.
#[derive(Clone, Copy, Debug)]
pub struct SluiceLog {
    /// Water surface on the side of `up` minus that on the side of `down`.
    pub dh: i64,
    /// Open area: gate cubes below the higher of the two surfaces.
    pub area: i64,
    /// Flow per update, fixed-point cubes, signed: above 0 from up to down.
    pub q: i64,
    /// Whole cubes moved in this update, signed.
    pub moved: i64,
    /// True if a cube was due and could not move.
    pub blocked: bool,
    /// True if the cause was a source column without water. The other cause
    /// is §7.1: no dry cube of the target column lies below the source
    /// surface.
    pub blocked_empty: bool,
    /// Flow counted up before and after this update, fixed-point cubes.
    pub acc_before: i64,
    pub acc_after: i64,
}

/// A sluice gate (§7.8) on cell `gate` between channel cells `up` and `down`.
#[derive(Clone, Debug)]
pub struct Sluice {
    pub gate: usize,
    pub up: usize,
    pub down: usize,
    pub open: bool,
    /// Flow counted up and not yet moved, fixed-point cubes, signed.
    pub acc: i64,
    pub log: Vec<SluiceLog>,
}

impl Sluice {
    /// Orifice equation of §7.8: Q = C_d * A * sqrt(2 g dh), in cubes per
    /// second, as a fixed-point number. Each product is rounded by F-FIX.005,
    /// the root by F-FIX.014.
    pub fn flow_per_s(p: &Params, area: i64, dh: i64) -> i64 {
        let f = p.frac;
        let two_g_dh = fixed::mul(fixed::mul(fixed::from_int(2, f), p.g, f), fixed::from_int(dh, f), f);
        let v = fixed::sqrt(two_g_dh, f);
        fixed::mul(fixed::mul(p.cd, fixed::from_int(area, f), f), v, f)
    }

    /// One update of the sluice. Moves whole cubes from the higher side to
    /// the lower side. Returns the changed columns.
    pub fn update(&mut self, p: &Params, w: &mut World, changed: &mut Vec<usize>) {
        if !self.open {
            return;
        }
        let one = p.one();
        let su = w.surface(self.up);
        let sd = w.surface(self.down);
        let dh = su - sd;
        let high = su.max(sd);
        let gate_bits = w.gate[self.gate];
        let area = (0..w.l).filter(|&k| gate_bits & (1 << k) != 0 && (k as i64) < high).count() as i64;
        let q_abs = p.per_update(Sluice::flow_per_s(p, area, dh.abs()));
        let q = if dh >= 0 { q_abs } else { -q_abs };
        // A change of direction drops what was counted for the other direction.
        if (q > 0 && self.acc < 0) || (q < 0 && self.acc > 0) || q == 0 {
            self.acc = 0;
        }
        let acc_before = self.acc;
        self.acc += q;
        let (src, dst) = if q >= 0 { (self.up, self.down) } else { (self.down, self.up) };
        let mut moved = 0i64;
        let mut blocked = false;
        let mut blocked_empty = false;
        while self.acc.abs() >= one {
            let ws = w.water[src];
            if ws == 0 {
                blocked = true;
                blocked_empty = true;
                break;
            }
            let ks = 15 - ws.leading_zeros() as usize;
            let free = w.dry_open(dst);
            // Lowest dry open cube of dst below the surface that the source
            // side had at the start of the update (§7.1: water does not rise
            // above its source by flowing).
            let s_src = if q >= 0 { su } else { sd };
            let mut kd = None;
            for k in 0..(s_src.max(0) as usize).min(w.l) {
                if free & (1 << k) != 0 {
                    kd = Some(k);
                    break;
                }
            }
            let Some(kd) = kd else {
                blocked = true;
                break;
            };
            w.water[src] &= !(1 << ks);
            w.water[dst] |= 1 << kd;
            moved += 1;
            if q > 0 { self.acc -= one } else { self.acc += one }
        }
        if blocked {
            // Inflow that cannot move is not stored beyond one cube.
            self.acc = self.acc.clamp(-one, one);
        }
        if moved > 0 {
            changed.push(src);
            changed.push(dst);
        }
        self.log.push(SluiceLog { dh, area, q, moved: if q >= 0 { moved } else { -moved }, blocked, blocked_empty, acc_before, acc_after: self.acc });
    }
}

/// The prototype simulation.
pub struct Sim {
    pub p: Params,
    pub w: World,
    pub rule: Box<dyn WaterRule>,
    pub springs: Vec<Spring>,
    pub sluices: Vec<Sluice>,
    pub soil: Soil,
    /// Pile sites: one soil cube is put on each per update (workers dumping).
    pub dumps: Vec<usize>,
    pub tick: u64,
    pub updates: u64,
    pub water_moves: u64,
    /// Water count at the start plus everything springs added.
    pub water_start: u64,
    pub soil_start: u64,
    pub dumped: u64,
    changed: Vec<usize>,
}

impl Sim {
    pub fn new(p: Params, w: World, rule: Box<dyn WaterRule>) -> Sim {
        let water_start = w.water_total();
        let soil_start = w.soil_total();
        let cells = w.n * w.n;
        let slides = p.slides_per_update;
        Sim {
            soil: Soil::new(&p, cells, slides),
            p,
            w,
            rule,
            springs: Vec::new(),
            sluices: Vec::new(),
            dumps: Vec::new(),
            tick: 0,
            updates: 0,
            water_moves: 0,
            water_start,
            soil_start,
            dumped: 0,
            changed: Vec::new(),
        }
    }

    pub fn add_spring(&mut self, col: usize, k: usize) {
        let per_update = self.p.per_update(self.p.spring_inflow);
        self.springs.push(Spring { col, k, per_update, acc: 0, emitted: 0 });
        self.rule.touch(&self.w, col);
    }

    /// Marks every column for both rules: used once after a scenario is built.
    pub fn touch_all(&mut self) {
        for c in 0..self.w.n * self.w.n {
            self.rule.touch(&self.w, c);
            self.soil.touch(c);
        }
    }

    /// Marks one column for both rules after a change of terrain.
    pub fn touch(&mut self, c: usize) {
        self.rule.touch(&self.w, c);
        self.soil.touch_nb(&self.w, c);
    }

    /// Water the world should hold: start plus spring inflow.
    pub fn water_expected(&self) -> u64 {
        self.water_start + self.springs.iter().map(|s| s.emitted).sum::<u64>()
    }

    /// Soil the world should hold: start plus dumped cubes.
    pub fn soil_expected(&self) -> u64 {
        self.soil_start + self.dumped
    }

    /// One tick (F-TICK.027): water and soil change only in update ticks.
    /// Returns true if the tick was an update tick.
    pub fn step_tick(&mut self) -> bool {
        self.tick += 1;
        if self.tick % self.p.interval as u64 != 0 {
            return false;
        }
        self.update();
        true
    }

    /// One update of water flow and terrain settling.
    pub fn update(&mut self) {
        self.updates += 1;
        let one = self.p.one();
        // Springs: inflow counted up (§7.1). What cannot move is not stored
        // beyond one cube.
        for s in self.springs.iter_mut() {
            s.acc = s.acc.min(one) + s.per_update;
            if s.acc >= one {
                self.rule.touch(&self.w, s.col);
            }
        }
        // Sluices (§7.8).
        self.changed.clear();
        for sl in self.sluices.iter_mut() {
            sl.update(&self.p, &mut self.w, &mut self.changed);
        }
        for i in 0..self.changed.len() {
            let c = self.changed[i];
            self.rule.touch(&self.w, c);
        }
        // Water flow.
        self.water_moves += self.rule.update(&mut self.w, &mut self.springs, one, self.updates);
        // Pile sites.
        for i in 0..self.dumps.len() {
            let c = self.dumps[i];
            let h = self.w.height(c);
            if h < self.w.l && self.w.water[c] & (1 << h) == 0 && self.w.gate[c] & (1 << h) == 0 {
                self.w.solid[c] |= 1 << h;
                self.w.soil[c] |= 1 << h;
                self.dumped += 1;
                self.soil.touch_nb(&self.w, c);
                self.rule.touch(&self.w, c);
            }
        }
        // Soil slides (§6.3, §19.4).
        self.changed.clear();
        self.soil.update(&mut self.w, &mut self.changed);
        for i in 0..self.changed.len() {
            let c = self.changed[i];
            self.rule.touch(&self.w, c);
        }
    }
}
