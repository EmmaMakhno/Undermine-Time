//! Task HX-29 (`docs/measurements/hex-tick-exact.md`, section "Third run: route rules"): the
//! tick loop of `tick_exact.rs` with the route rules of `spec/U2-movement.md` version 4. A
//! child module of `tick_exact`; a `Sim` made by `Sim::new_rules` runs `step_rules` instead of
//! the parts of tasks HX-27 and HX-28, which stay as they were.
//!
//! Changed parts (the report's sections "Workload of the third run" and "Parts of a tick in the
//! third run" state every value):
//!
//! 1. Upkeep: the upkeep of task HX-28, then the class tables (`alt_par::rules`) of the rebuilt
//!    blocks that hold an opening that changes a step of a class, as jobs.
//! 2. Routes: (i) for every order and U-MOVE.019 search, the target (the goal place, or the
//!    substitute place of U-MOVE.028 if the goal lies in another area); the searches grouped by
//!    class and target; (ii) the groups of the orders (U-MOVE.018) as jobs, (iii) the groups of
//!    the U-MOVE.019 searches as jobs (`Alt::group_routes`).
//! 3. Walking: U-MOVE.024 with held places and the detour search of U-MOVE.032 (`detour`).
use super::*;
use crate::alt_par::rules::{detour, Class, DWork, RWork, Rules};
use crate::lgraph::NO;
use alloc::boxed::Box;

/// Values of the route rules read from `spec/params.toml` by the caller.
#[derive(Clone, Copy)]
pub struct RulesCfg {
    /// `unit.height.base`, `unit.height.soldiers_per_level`, `unit.size.soldiers_max`.
    pub height_base: u32,
    pub per_level: u32,
    pub size_max: u32,
    /// `unit.detour.wait_time` converted to ticks (F-TICK.003 (a)).
    pub wait_ticks: u32,
    /// `unit.detour.distance_max`.
    pub detour_max: i32,
    /// Keep the log of every route of a tick for the tests.
    pub check: bool,
}

/// Kinds of searches in the log.
pub const ORDER: u8 = 0;
pub const AGAIN: u8 = 1;
pub const DETOUR: u8 = 2;

/// One route search of the last tick, for the tests.
#[derive(Clone, Debug)]
pub struct Logged {
    pub kind: u8,
    pub unit: u32,
    pub class: u8,
    /// The start place.
    pub start: u32,
    /// Order and U-MOVE.019 searches: the goal place.
    pub goal: u32,
    /// Detour searches: the route before the search, and the places of the units of other
    /// players (taken from the places of all units at the moment of the search).
    pub rest: Vec<u32>,
    pub held: Vec<u32>,
    /// The route given (detour: None if the route kept its places).
    pub route: Option<Vec<u32>>,
}

/// Times of the parts of the routes and walking in the last tick, in nanoseconds.
#[derive(Clone, Copy, Default, Debug)]
pub struct SubTimes {
    pub tables: u64,
    pub plan: u64,
    pub orders: u64,
    pub again: u64,
    pub detours: u64,
}

/// Counts of the route rules, summed over the run.
#[derive(Clone, Copy, Default, Debug)]
pub struct RuleCounts {
    pub order_searches: u64,
    pub again_searches: u64,
    pub groups: u64,
    pub other_area: u64,
    pub start_is_target: u64,
    pub unreached: u64,
    pub routes_found: u64,
    pub waits: u64,
    pub detours: u64,
    pub detours_found: u64,
    pub tables: u64,
    pub closed: u64,
    pub block_times: u64,
    pub places: u64,
    pub exhausted: u64,
    pub local_searches: u64,
}

/// A search request of the routes part.
#[derive(Clone, Copy)]
struct Req {
    unit: u32,
    class: u8,
    start: u32,
    goal: u32,
    target: u32,
    phase: u8,
    /// Index of the job and of the start within it, or u32::MAX if no search is needed.
    job: u32,
    at: u32,
}

/// The state of the route rules.
pub struct RulesState {
    pub cfg: RulesCfg,
    pub ru: Rules,
    /// Class of each entity, and its wait count (ticks).
    pub cls: Vec<u8>,
    pub wait: Vec<u32>,
    /// Units of each player holding each place: `hold[place * PLAYERS + player]`; `hmask` the
    /// players with a count above 0.
    hold: Vec<u16>,
    hmask: Vec<u8>,
    work: Slots<RWork>,
    jout: Slots<(Vec<Vec<u32>>, Vec<bool>)>,
    tab_out: Slots<Vec<u32>>,
    dw: DWork,
    pub log: Vec<Logged>,
    pub sub: SubTimes,
    pub rc: RuleCounts,
    /// Openings of each height 1 to 3 (index 0: others).
    pub openings: [u32; 4],
}

/// The openings of the workload: the surface place of every cell of a wall line of
/// `terrain::hills` (column or row number = 32 mod 64) that holds no wall, with the heights
/// 1, 2, 3, 1, ... in ascending cell number.
pub fn openings(w: &World, lg: &LGraph) -> Vec<u8> {
    let g = &w.grid;
    let mut op = vec![0u8; lg.layers * lg.n];
    let mut j = 0u32;
    for c in 0..g.cells() {
        let (col, row) = g.col_row(c);
        if (col % 64 == 32 || row % 64 == 32) && w.blocked[c] == 0 {
            let x = lg.surface(c);
            if lg.z[x] != NO {
                op[x] = (1 + j % 3) as u8;
                j += 1;
            }
        }
    }
    op
}

impl Sim {
    /// The tick loop of task HX-29 (route rules); `cfg.fast` must be set.
    pub fn new_rules(cfg: Config, rc: RulesCfg, threads: usize) -> Sim {
        assert!(cfg.fast, "the route rules run with the water and upkeep of task HX-28");
        let mut s = Sim::new(cfg, threads);
        let op = openings(&s.w, &s.lg);
        let mut opn = [0u32; 4];
        for &h in &op {
            if h != 0 {
                opn[if (h as usize) < 4 { h as usize } else { 0 }] += 1;
            }
        }
        // Size classes: class 0 is the class of a single (free of every opening).
        let class_of = |range10: u16| -> Class {
            let size = (range10 as u32 - 46) / 4;
            Class::of_size(size, rc.height_base, rc.per_level, rc.size_max)
        };
        let mut classes = vec![Class::of_size(1, rc.height_base, rc.per_level, rc.size_max)];
        let mut cls = Vec::with_capacity(s.pop.units.len());
        for u in &s.pop.units {
            let c = class_of(u.range10);
            let i = match classes.iter().position(|x| *x == c) {
                Some(i) => i,
                None => {
                    classes.push(c);
                    classes.len() - 1
                }
            };
            cls.push(i as u8);
        }
        let ru = Rules::new(&s.alt, &s.lg, op, classes);
        let m = s.lg.layers * s.lg.n;
        let mut hold = vec![0u16; m * PLAYERS];
        let mut hmask = vec![0u8; m];
        for u in &s.pop.units {
            let x = s.lg.surface(u.cell as usize);
            hold[x * PLAYERS + u.player as usize] += 1;
            hmask[x] |= 1 << u.player;
        }
        let n = s.pop.units.len();
        let work = Slots::new((0..threads).map(|_| RWork::new(&s.alt)).collect());
        s.rules = Some(Box::new(RulesState {
            cfg: rc,
            ru,
            cls,
            wait: vec![0; n],
            hold,
            hmask,
            work,
            jout: Slots::new(Vec::new()),
            tab_out: Slots::new(Vec::new()),
            dw: DWork::new(),
            log: Vec::new(),
            sub: SubTimes::default(),
            rc: RuleCounts::default(),
            openings: opn,
        }));
        s
    }

    /// One tick with the route rules. Returns the time of each part; the times inside the
    /// routes and the walking are in `rules.sub`.
    pub(super) fn step_rules(&mut self, host: &dyn Host) -> Times {
        let mut t = Times::default();
        {
            let rs = self.rules.as_mut().unwrap();
            rs.sub = SubTimes::default();
            rs.log.clear();
        }
        let t0 = host.now();
        self.keep.as_mut().unwrap().new_log();
        self.upkeep_rules(host);
        let t1 = host.now();
        self.routes_rules(host);
        let t2 = host.now();
        self.walk_rules(host);
        let t3 = host.now();
        if self.tick % self.cfg.slow_interval as usize == 0 {
            let k = self.keep.as_mut().unwrap();
            let (m, b, p, d) = (k.moves, k.taken, k.reformed_prisms, k.distance_searches);
            k.update(&mut self.w, &mut self.springs);
            self.counts.water_moves += k.moves - m;
            self.counts.water_taken += k.taken - b;
            self.counts.water_reformed += k.reformed_prisms - p;
            self.counts.water_distance += k.distance_searches - d;
        }
        let t4 = host.now();
        if self.sight_keep.is_some() {
            self.sight_keep(host);
        } else {
            self.sight(host);
        }
        let t5 = host.now();
        self.targets(host);
        let t6 = host.now();
        t.upkeep = t1 - t0;
        t.routes = t2 - t1;
        t.walking = t3 - t2;
        t.water = t4 - t3;
        t.sight = t5 - t4;
        t.targets = t6 - t5;
        t.total = t6 - t0;
        for &x in &self.target {
            fnv(&mut self.run_hash, &x.to_le_bytes());
            if x != NONE {
                self.counts.targeted += 1;
            }
        }
        self.tick += 1;
        t
    }

    /// Part 1: the upkeep of `upkeep_fast` (task HX-28), then the class tables of the rebuilt
    /// blocks.
    fn upkeep_rules(&mut self, host: &dyn Host) {
        self.ground_changes.clear();
        self.col_changes.clear();
        self.bcells.clear();
        for _ in 0..CHANGES_PER_TICK {
            let (c, dz) = self.draw_change();
            let old = Column::of(&self.w, c);
            let gr = self.w.ground(c);
            if dz > 0 {
                self.w.solid[c] |= 1 << gr;
            } else {
                self.w.solid[c] &= !(1 << (gr - 1));
            }
            self.keep.as_mut().unwrap().touch(c);
            self.ground_changes.push((c as u32, (gr + dz) as i8));
            self.col_changes.push((c as u32, old));
            let p = self.lg.change_surface(c, dz as i8);
            self.bcells.push(p);
        }
        let Sim { alt, lg, work, block_out, bcells, counts, area_keep, rules, .. } = self;
        let plan = alt.plan_update_keep(lg, bcells);
        let blocks = &plan.blocks;
        while block_out.len() < blocks.len() {
            block_out.push(BlockData::default());
        }
        {
            let (alt_r, lg_r, work_r, out_r, blocks_r): (&Alt, &LGraph, &Slots<ThreadWork>, &Slots<BlockData>, &[u32]) = (alt, lg, work, block_out, blocks);
            each(host, blocks_r.len(), 1, &|tid, j| {
                let tw = unsafe { work_r.get(tid) };
                alt_r.block_data(lg_r, blocks_r[j] as usize, &mut tw.local, unsafe { out_r.get(j) });
            });
        }
        let mut outs: Vec<BlockData> = (0..blocks.len()).map(|j| core::mem::take(block_out.at(j))).collect();
        let comps = alt.install_blocks(blocks, &mut outs);
        let ak = area_keep.as_mut().unwrap();
        let full0 = ak.full;
        alt.update_areas_keep(ak, blocks, &plan.slots, &comps, &outs);
        counts.areas_full += ak.full - full0;
        let seeds = alt.seeds_keep(&plan, &outs);
        for (j, d) in outs.into_iter().enumerate() {
            *block_out.at(j) = d;
        }
        counts.seeds += seeds.len() as u64;
        if !seeds.is_empty() {
            let mut lm = alt.take_lm();
            {
                let view = alt_par::Alt::lm_view(&mut lm);
                let (alt_r, work_r, seeds_r): (&Alt, &Slots<ThreadWork>, &[u32]) = (alt, work, &seeds);
                each(host, alt_r.k, 1, &|tid, i| {
                    let tw = unsafe { work_r.get(tid) };
                    alt_r.repair_one(&view, i, seeds_r, &mut tw.repair);
                });
            }
            alt.put_lm(lm);
        }
        counts.blocks_rebuilt += blocks.len() as u64;
        // Class tables of the rebuilt blocks.
        let ta = host.now();
        let rs = rules.as_mut().unwrap();
        let pairs = rs.ru.tables_of(blocks);
        if !pairs.is_empty() {
            let pp = alt.pl * alt.pl;
            while rs.tab_out.len() < pairs.len() {
                rs.tab_out.push(vec![0; pp]);
            }
            {
                let (alt_r, lg_r, ru_r, work_r, out_r, pairs_r): (&Alt, &LGraph, &Rules, &Slots<RWork>, &Slots<Vec<u32>>, &[(u32, u16)]) = (alt, lg, &rs.ru, &rs.work, &rs.tab_out, &pairs);
                each(host, pairs_r.len(), 1, &|tid, j| {
                    let rw = unsafe { work_r.get(tid) };
                    let (b, ci) = pairs_r[j];
                    alt_r.class_table(lg_r, ru_r, ci as usize, b as usize, &mut rw.lw, unsafe { out_r.get(j) });
                });
            }
            for (j, &(b, ci)) in pairs.iter().enumerate() {
                let t = core::mem::take(rs.tab_out.at(j));
                rs.ru.install(ci as usize, b as usize, &t);
                *rs.tab_out.at(j) = t;
            }
            rs.rc.tables += pairs.len() as u64;
        }
        rs.sub.tables = host.now() - ta;
    }

    /// The target of a search from `start` toward goal place `goal` (U-MOVE.027, U-MOVE.028):
    /// the goal place, or the substitute place if the goal lies in another area. Returns the
    /// target and whether the goal lay in another area.
    fn target_of(&self, start: u32, goal: u32) -> (u32, bool) {
        if self.alt.area(&self.lg, start as usize) == self.alt.area(&self.lg, goal as usize) {
            (goal, false)
        } else {
            let gc = goal as usize % self.lg.n;
            (self.alt.substitute(&self.lg, start as usize, gc).expect("the start area holds the start") as u32, true)
        }
    }

    /// Part 2: orders, substitute places and the route searches of U-MOVE.018 and U-MOVE.019.
    fn routes_rules(&mut self, host: &dyn Host) {
        let ng = self.groups.len();
        let t = self.tick;
        let mut orders: Vec<Order> = Vec::new();
        let mut pending: Vec<usize> = Vec::new();
        if t < WARMUP {
            for grp in 0..ng {
                if grp * WARMUP / ng == t {
                    pending.push(grp);
                }
            }
        }
        let k = (t + 1) * ng / ORDER_TICKS - t * ng / ORDER_TICKS;
        for _ in 0..k {
            pending.push(self.order_rng.below(ng as u64) as usize);
        }
        for &grp in &pending {
            let lead = self.groups[grp][0] as usize;
            let goal = self.draw_goal(self.pop.units[lead].cell as usize);
            let group = grp as u32;
            orders.retain(|o| o.group != group);
            orders.push(Order { group, goal });
        }
        self.counts.orders += orders.len() as u64;
        // (i) Targets and groups.
        let ta = host.now();
        let n = self.pop.units.len();
        let mut ordered = vec![false; n];
        let mut reqs: Vec<Req> = Vec::new();
        let mut other = 0u64;
        for o in &orders {
            let goal = self.lg.surface(o.goal as usize) as u32;
            for &u in &self.groups[o.group as usize] {
                ordered[u as usize] = true;
                let start = self.lg.surface(self.pop.units[u as usize].cell as usize) as u32;
                let (target, oa) = self.target_of(start, goal);
                other += oa as u64;
                let class = self.rules.as_ref().unwrap().cls[u as usize];
                reqs.push(Req { unit: u, class, start, goal, target, phase: 0, job: u32::MAX, at: 0 });
            }
        }
        for u in 0..n {
            if !ordered[u] && self.goal[u] != NONE && self.next[u] as usize >= self.route[u].len() {
                let start = self.lg.surface(self.pop.units[u].cell as usize) as u32;
                let goal = self.lg.surface(self.goal[u] as usize) as u32;
                let (target, oa) = self.target_of(start, goal);
                other += oa as u64;
                let class = self.rules.as_ref().unwrap().cls[u];
                reqs.push(Req { unit: u as u32, class, start, goal, target, phase: 1, job: u32::MAX, at: 0 });
            }
        }
        // Jobs: one per (phase, class, target), the starts in ascending identifier.
        let mut idx: Vec<usize> = (0..reqs.len()).filter(|&i| reqs[i].target != reqs[i].start).collect();
        idx.sort_unstable_by_key(|&i| (reqs[i].phase, reqs[i].class, reqs[i].target, reqs[i].unit));
        let mut jobs: Vec<(u8, u8, u32, Vec<u32>)> = Vec::new();
        for &i in &idx {
            let r = reqs[i];
            let new = match jobs.last() {
                Some(j) => (j.0, j.1, j.2) != (r.phase, r.class, r.target),
                None => true,
            };
            if new {
                jobs.push((r.phase, r.class, r.target, Vec::new()));
            }
            let j = jobs.len() - 1;
            reqs[i].job = j as u32;
            reqs[i].at = jobs[j].3.len() as u32;
            jobs[j].3.push(r.start);
        }
        let n_order_jobs = jobs.iter().filter(|j| j.0 == 0).count();
        let rs = self.rules.as_mut().unwrap();
        while rs.jout.len() < jobs.len() {
            rs.jout.push((Vec::new(), Vec::new()));
        }
        for (j, job) in jobs.iter().enumerate() {
            let o = rs.jout.at(j);
            o.0.resize(job.3.len(), Vec::new());
            o.1.resize(job.3.len(), false);
        }
        let tb = host.now();
        rs.sub.plan = tb - ta;
        // (ii) and (iii): the groups of the orders, then those of U-MOVE.019, as jobs.
        {
            let (alt, lg, ru, work, jout) = (&self.alt, &self.lg, &rs.ru, &rs.work, &rs.jout);
            let run = |lo: usize, hi: usize| {
                let jobs_r = &jobs;
                each(host, hi - lo, 1, &|tid, j| {
                    let j = lo + j;
                    let rw = unsafe { work.get(tid) };
                    let o = unsafe { jout.get(j) };
                    let (_, ci, tg, starts) = &jobs_r[j];
                    let k = starts.len();
                    alt.group_routes(lg, ru, *ci as usize, *tg as usize, starts, rw, &mut o.0[..k], &mut o.1[..k]);
                });
            };
            run(0, n_order_jobs);
            let tc = host.now();
            rs.sub.orders = tc - tb;
            run(n_order_jobs, jobs.len());
            rs.sub.again = host.now() - tc;
        }
        // Results, in the order of the requests (ascending identifier within each order).
        let check = rs.cfg.check;
        for r in &reqs {
            let u = r.unit as usize;
            let mut route = core::mem::take(&mut self.route[u]);
            route.clear();
            if r.job != u32::MAX {
                let o = rs.jout.at(r.job as usize);
                route.extend_from_slice(&o.0[r.at as usize]);
                if !o.1[r.at as usize] {
                    rs.rc.unreached += 1;
                }
            } else {
                rs.rc.start_is_target += 1;
            }
            self.next[u] = 0;
            if r.phase == 0 {
                rs.wait[u] = 0;
                rs.rc.order_searches += 1;
            } else {
                rs.rc.again_searches += 1;
            }
            if route.is_empty() {
                self.goal[u] = NONE;
            } else {
                rs.rc.routes_found += 1;
                if r.phase == 0 {
                    self.goal[u] = orders.iter().find(|o| self.pop.units[u].group as u32 == o.group).unwrap().goal;
                }
            }
            fnv(&mut self.run_hash, &r.unit.to_le_bytes());
            fnv(&mut self.run_hash, &(route.len() as u32).to_le_bytes());
            for &x in &route {
                fnv(&mut self.run_hash, &x.to_le_bytes());
            }
            self.counts.searches += 1;
            if check {
                rs.log.push(Logged { kind: r.phase, unit: r.unit, class: r.class, start: r.start, goal: r.goal, rest: Vec::new(), held: Vec::new(), route: Some(route.clone()) });
            }
            self.route[u] = route;
        }
        rs.rc.other_area += other;
        rs.rc.groups += jobs.len() as u64;
    }

    /// Part 3: walking with held places (U-MOVE.024) and detour searches (U-MOVE.032).
    fn walk_rules(&mut self, host: &dyn Host) {
        self.moved.clear();
        let tps = crate::units::TICKS_PER_STEP as usize;
        let width = self.g.width;
        let rs = self.rules.as_mut().unwrap();
        let check = rs.cfg.check;
        for i in 0..self.pop.units.len() {
            if (self.tick + i) % tps != 0 || self.next[i] as usize >= self.route[i].len() {
                continue;
            }
            let b = self.route[i][self.next[i] as usize] as usize;
            let player = self.pop.units[i].player as usize;
            let cur = self.lg.surface(self.pop.units[i].cell as usize);
            let c = rs.ru.classes[rs.cls[i] as usize];
            if !rs.ru.possible(&self.lg, &c, cur, b) {
                // U-MOVE.024 (a): the route becomes empty; the order stays.
                self.route[i].clear();
                self.next[i] = 0;
                rs.wait[i] = 0;
                self.counts.broken_steps += 1;
                continue;
            }
            if rs.hmask[b] & !(1u8 << player) != 0 {
                // U-MOVE.024 (b): an enemy unit holds b.
                rs.rc.waits += 1;
                if rs.wait[i] < rs.cfg.wait_ticks {
                    rs.wait[i] += tps as u32;
                } else {
                    rs.wait[i] = 0;
                    let rest: Vec<u32> = self.route[i][self.next[i] as usize..].to_vec();
                    let ta = host.now();
                    let res = {
                        let hm = &rs.hmask;
                        let held = |x: usize| hm[x] & !(1u8 << player) != 0;
                        detour(&self.lg, &rs.ru, &c, cur, &rest, rs.cfg.detour_max, &held, &mut rs.dw)
                    };
                    rs.sub.detours += host.now() - ta;
                    rs.rc.detours += 1;
                    fnv(&mut self.run_hash, &(i as u32).to_le_bytes());
                    if let Some(new) = &res {
                        rs.rc.detours_found += 1;
                        fnv(&mut self.run_hash, &(new.len() as u32).to_le_bytes());
                        for &x in new {
                            fnv(&mut self.run_hash, &x.to_le_bytes());
                        }
                    } else {
                        fnv(&mut self.run_hash, &u32::MAX.to_le_bytes());
                    }
                    if check {
                        let mut held: Vec<u32> = Vec::new();
                        for u in &self.pop.units {
                            if u.player as usize != player {
                                held.push(self.lg.surface(u.cell as usize) as u32);
                            }
                        }
                        held.sort_unstable();
                        held.dedup();
                        rs.log.push(Logged { kind: DETOUR, unit: i as u32, class: rs.cls[i], start: cur as u32, goal: 0, rest: rest.clone(), held, route: res.clone() });
                    }
                    if let Some(new) = res {
                        self.route[i] = new;
                        self.next[i] = 0;
                    }
                }
                continue;
            }
            // U-MOVE.024 (d): the step.
            rs.wait[i] = 0;
            rs.hold[cur * PLAYERS + player] -= 1;
            if rs.hold[cur * PLAYERS + player] == 0 {
                rs.hmask[cur] &= !(1u8 << player);
            }
            rs.hold[b * PLAYERS + player] += 1;
            rs.hmask[b] |= 1u8 << player;
            let u = &mut self.pop.units[i];
            let old = u.cell;
            let cnew = map_cell(&self.lg, b as u32);
            u.cell = cnew;
            u.col = (cnew as usize % width) as i16;
            u.row = (cnew as usize / width) as i16;
            self.moved.push((i as u32, old));
            self.next[i] += 1;
            self.counts.steps += 1;
            if self.next[i] as usize == self.route[i].len() {
                self.goal[i] = NONE;
                self.route[i].clear();
                self.next[i] = 0;
            }
        }
    }

    /// The counters of the searches of all threads, added into `rules.rc`.
    pub fn rules_counts(&mut self) -> RuleCounts {
        let rs = self.rules.as_mut().unwrap();
        let mut c = rs.rc;
        for t in 0..rs.work.len() {
            let w = rs.work.at(t);
            c.closed += w.closed;
            c.block_times += w.block_times;
            c.places += w.places;
            c.exhausted += w.exhausted;
            c.local_searches += w.lw.searches;
        }
        c
    }

    /// The part of the state hash that the route rules add: the wait count of every entity.
    pub(super) fn rules_hash(&self, h: &mut u64) {
        if let Some(rs) = &self.rules {
            for &x in &rs.wait {
                fnv(h, &x.to_le_bytes());
            }
        }
    }

    /// The area number of place `x` (for the tests).
    pub fn area_of(&self, x: usize) -> u32 {
        self.alt.area(&self.lg, x)
    }
}
