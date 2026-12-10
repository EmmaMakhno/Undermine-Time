//! The measured scenario: units of several players receive move orders in
//! groups, move one tick at a time, and find new routes when the terrain changes
//! under their route or an enemy blocks them.

use std::time::Instant;

use crate::fixed::Fx;
use crate::graph::{for_each_step, step_between, UnitSpec};
use crate::map::{generate, Map, F_PROTECTED, F_SOLID, F_WATER, LEVEL_MAX, LEVEL_MIN, NONE};
use crate::path::Searcher;
use crate::rng::Rng;
use crate::rules::CostTable;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
    /// One A* search per unit.
    PerUnit,
    /// One shared route field per order group (mitigation of `RT-04`).
    Field,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub side: u32,
    pub players: u32,
    pub units: u32,
    pub seed: u64,
    pub strategy: Strategy,
    /// Terrain changes per second (`RT-04`: 100).
    pub changes_per_s: u32,
    /// Mean seconds between two orders of one unit.
    pub reorder_s: u32,
    /// Ticks with orders (measured) and ticks without new orders at the end.
    pub warm_ticks: u32,
    pub active_ticks: u32,
    pub drain_ticks: u32,
    /// Ticks an enemy may block a unit before it searches a route around it.
    pub block_ticks: u16,
    /// A* heuristic that never overestimates (water speed) instead of flat speed.
    pub admissible: bool,
}

impl Config {
    pub fn standard(units: u32, seed: u64, strategy: Strategy) -> Config {
        Config {
            side: 512,
            players: 8,
            units,
            seed,
            strategy,
            changes_per_s: 100,
            reorder_s: 15,
            warm_ticks: 100,
            active_ticks: 1200,
            drain_ticks: 1200,
            block_ticks: 20,
            admissible: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Unit {
    pub spec: UnitSpec,
    pub node: u32,
    pub path: Vec<u32>,
    /// Index of `node` in `path`.
    pub pi: usize,
    /// Ticks left on the current step; 0 when the unit is not stepping.
    pub t_left: Fx,
    pub stepping: bool,
    pub ladder: Option<u16>,
    pub ducking: bool,
    pub blocked: u16,
    pub retry: u16,
    pub order: bool,
    pub standing: bool,
    /// The current order is counted: given in a measured tick with a complete route.
    pub counted: bool,
    /// A later search found no complete route to the goal.
    pub short: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    /// Orders given in measured ticks whose route reached the goal.
    pub ordered: u64,
    pub arrived: u64,
    /// Counted orders whose unit stopped because no route reached the goal any more.
    pub stopped_short: u64,
    pub superseded: u64,
    pub partial_routes: u64,
    pub repath_terrain: u64,
    pub repath_blocked: u64,
    pub retarget: u64,
    pub terrain_changes: u64,
    pub gate_toggles: u64,
    /// Nanoseconds per measured tick (movement and route search).
    pub tick_ns: Vec<u64>,
    /// Nanoseconds spent in route search during the measured ticks.
    pub search_ns: u64,
    pub drain_tick_ns: Vec<u64>,
    pub expanded: u64,
    pub searches: u64,
}

pub struct World {
    pub map: Map,
    pub ct: CostTable,
    pub cfg: Config,
    pub units: Vec<Unit>,
    occ_player: Vec<u8>,
    occ_count: Vec<u16>,
    stand: Vec<u32>,
    duck_lock: Vec<u32>,
    ladder_user: Vec<u32>,
    by_player: Vec<Vec<u32>>,
    rr: Vec<usize>,
    order_every: u32,
    rng: Rng,
    search: Searcher,
    pub tick: u32,
    pub stats: Stats,
    measuring: bool,
    orders_on: bool,
    search_ns_acc: u64,
}

const SIZE_MIX: [u8; 20] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 3, 3, 3, 4, 5, 6];

impl World {
    pub fn new(cfg: Config) -> World {
        let map = generate(cfg.side, cfg.players, cfg.seed);
        World::with_map(map, cfg)
    }

    pub fn with_map(map: Map, cfg: Config) -> World {
        let n = map.node_count() as usize;
        let mut w = World {
            ct: if cfg.admissible { CostTable::admissible() } else { CostTable::new() },
            units: Vec::new(),
            occ_player: vec![255; n],
            occ_count: vec![0; n],
            stand: vec![NONE; n],
            duck_lock: vec![NONE; n],
            ladder_user: vec![NONE; map.ladders.len()],
            by_player: vec![Vec::new(); cfg.players as usize],
            rr: vec![0; cfg.players as usize],
            order_every: 1,
            rng: Rng::new(cfg.seed),
            search: Searcher::new(n as u32),
            tick: 0,
            stats: Stats::default(),
            measuring: false,
            orders_on: true,
            search_ns_acc: 0,
            map,
            cfg,
        };
        w.place_units();
        w
    }

    /// Places the units of each player on free ground cells within 60 cells of its base.
    fn place_units(&mut self) {
        let per = self.cfg.units / self.cfg.players;
        let extra = self.cfg.units % self.cfg.players;
        for p in 0..self.cfg.players {
            let count = per + if p < extra { 1 } else { 0 };
            let (bx, by) = self.map.bases[p as usize];
            let mut placed = 0;
            let mut tries = 0;
            while placed < count {
                tries += 1;
                let r = 30 + (tries / 2000).min(200) as i32;
                let x = bx + self.rng.below(2 * r as u32 + 1) as i32 - r;
                let y = by + self.rng.below(2 * r as u32 + 1) as i32 - r;
                let Some(c) = self.map.cell(x, y) else { continue };
                if self.map.flags[c as usize] & F_SOLID != 0 || self.occ_count[c as usize] != 0 {
                    continue;
                }
                let soldiers = SIZE_MIX[self.rng.below(SIZE_MIX.len() as u32) as usize];
                let id = self.units.len() as u32;
                self.units.push(Unit {
                    spec: UnitSpec { player: p as u8, soldiers },
                    node: c,
                    path: Vec::new(),
                    pi: 0,
                    t_left: Fx::ZERO,
                    stepping: false,
                    ladder: None,
                    ducking: false,
                    blocked: 0,
                    retry: 0,
                    order: false,
                    standing: true,
                    counted: false,
                    short: false,
                });
                self.occupy(c, p as u8);
                self.stand[c as usize] = id;
                self.by_player[p as usize].push(id);
                placed += 1;
            }
        }
        // One order per player every `order_every` ticks, with a mean group of 14 units,
        // gives each unit one order every `reorder_s` seconds on average.
        let per_player = (self.cfg.units / self.cfg.players).max(1);
        let t = self.cfg.reorder_s * 20 * 14 / per_player;
        self.order_every = t.max(1);
    }

    #[inline]
    fn occupy(&mut self, n: u32, p: u8) {
        self.occ_player[n as usize] = p;
        self.occ_count[n as usize] += 1;
    }
    #[inline]
    fn leave(&mut self, n: u32) {
        let c = &mut self.occ_count[n as usize];
        *c -= 1;
        if *c == 0 {
            self.occ_player[n as usize] = 255;
        }
    }
    #[inline]
    fn enemy_at(&self, n: u32, p: u8) -> bool {
        self.occ_count[n as usize] > 0 && self.occ_player[n as usize] != p
    }

    /// Runs the whole scenario: warm-up, measured ticks with orders, drain ticks.
    pub fn run(&mut self) {
        for _ in 0..self.cfg.warm_ticks {
            self.step();
        }
        self.stats = Stats::default();
        self.search.expanded = 0;
        self.search.searches = 0;
        self.measuring = true;
        for _ in 0..self.cfg.active_ticks {
            self.step();
        }
        self.orders_on = false;
        for _ in 0..self.cfg.drain_ticks {
            self.step();
        }
        // Orders still open at the end did not arrive.
        self.stats.expanded = self.search.expanded;
        self.stats.searches = self.search.searches;
    }

    /// Orders given during the warm-up are not counted; units ordered then
    /// still move, so their arrival is not counted either.
    pub fn not_arrived(&self) -> u64 {
        self.stats.ordered - self.stats.arrived - self.stats.superseded
    }

    /// Counted orders still open at the end of the run.
    pub fn open_orders(&self) -> u64 {
        self.units.iter().filter(|u| u.order && u.counted).count() as u64
    }

    /// One tick: commands and route search, movement (both timed), terrain changes.
    pub fn step(&mut self) {
        self.search_ns_acc = 0;
        let t0 = Instant::now();
        if self.orders_on {
            self.give_orders();
        }
        self.movement();
        let dt = t0.elapsed().as_nanos() as u64;
        if self.measuring {
            if self.orders_on {
                self.stats.tick_ns.push(dt);
                self.stats.search_ns += self.search_ns_acc;
            } else {
                self.stats.drain_tick_ns.push(dt);
            }
        }
        self.terrain();
        self.tick += 1;
    }

    fn give_orders(&mut self) {
        let players = self.cfg.players;
        // §19.4: in tick n the first player is n mod players.
        for k in 0..players {
            let p = (self.tick + k) % players;
            if (self.tick + p * 7) % self.order_every != 0 {
                continue;
            }
            self.order_group(p as u8);
        }
    }

    fn order_group(&mut self, p: u8) {
        let list = &self.by_player[p as usize];
        if list.is_empty() {
            return;
        }
        let gsize = (4 + self.rng.below(21) as usize).min(list.len());
        let start = self.rr[p as usize];
        let group: Vec<u32> = (0..gsize).map(|i| list[(start + i) % list.len()]).collect();
        self.rr[p as usize] = (start + gsize) % list.len();
        // Target: 70% near the first unit, 30% anywhere on the map.
        let lead = self.map.cell_of(self.units[group[0] as usize].node);
        let (lx, ly) = self.map.xy(lead);
        let s = self.map.side as i32;
        let mut target = NONE;
        for _ in 0..64 {
            let (x, y) = if self.rng.below(10) < 7 {
                (lx + self.rng.below(81) as i32 - 40, ly + self.rng.below(81) as i32 - 40)
            } else {
                (self.rng.below(s as u32) as i32, self.rng.below(s as u32) as i32)
            };
            if let Some(c) = self.map.cell(x.clamp(0, s - 1), y.clamp(0, s - 1)) {
                if self.map.exists(c) && self.map.ground_clear[c as usize] != 0 {
                    target = c;
                    break;
                }
            }
        }
        if target == NONE {
            return;
        }
        let ts = Instant::now();
        let dests = self.free_nodes_near(target, group.len(), UnitSpec { player: p, soldiers: 1 });
        // Each unit's search starts where its current step ends.
        let starts: Vec<u32> = group
            .iter()
            .map(|&id| {
                let u = &self.units[id as usize];
                if u.stepping {
                    u.path[u.pi + 1]
                } else {
                    u.node
                }
            })
            .collect();
        let mut routes: Vec<(Vec<u32>, bool)> = Vec::with_capacity(group.len());
        match self.cfg.strategy {
            Strategy::PerUnit => {
                for (i, &id) in group.iter().enumerate() {
                    let d = dests[i % dests.len().max(1)];
                    let spec = self.units[id as usize].spec;
                    let r = self.search.astar(&self.map, &self.ct, starts[i], d, spec, &|_| false);
                    routes.push((r.nodes, r.complete));
                }
            }
            Strategy::Field => {
                let big = group.iter().map(|&id| self.units[id as usize].spec.soldiers).max().unwrap();
                let spec = UnitSpec { player: p, soldiers: big };
                let res = self.search.field(&self.map, &self.ct, &dests, &starts, spec);
                for (i, r) in res.into_iter().enumerate() {
                    match r {
                        Some(nodes) => routes.push((nodes, true)),
                        None => {
                            let d = dests[i % dests.len().max(1)];
                            let spec = self.units[group[i] as usize].spec;
                            let r = self.search.astar(&self.map, &self.ct, starts[i], d, spec, &|_| false);
                            routes.push((r.nodes, r.complete));
                        }
                    }
                }
            }
        }
        self.search_ns_acc += ts.elapsed().as_nanos() as u64;
        for (i, &id) in group.iter().enumerate() {
            let (nodes, complete) = std::mem::take(&mut routes[i]);
            let count = self.measuring && self.orders_on && complete;
            if self.measuring && self.orders_on && !complete {
                self.stats.partial_routes += 1;
            }
            if count {
                self.stats.ordered += 1;
            }
            self.assign(id, nodes, count);
        }
    }

    /// Gives unit `id` a new route that starts at the end of its current step.
    fn assign(&mut self, id: u32, nodes: Vec<u32>, count: bool) {
        let u = &mut self.units[id as usize];
        if u.order && u.counted {
            self.stats.superseded += 1;
        }
        u.counted = count;
        u.short = false;
        if u.standing {
            u.standing = false;
            let n = u.node;
            self.stand[n as usize] = NONE;
        }
        let u = &mut self.units[id as usize];
        if u.stepping {
            let mut p = vec![u.node];
            p.extend(nodes);
            u.path = p;
        } else {
            u.path = nodes;
        }
        u.pi = 0;
        u.order = true;
        u.blocked = 0;
        u.retry = 0;
    }

    /// Breadth-first search from `from` for `count` nodes where no unit stands
    /// and no enemy is, in the order the search reaches them.
    fn free_nodes_near(&self, from: u32, count: usize, spec: UnitSpec) -> Vec<u32> {
        let mut out = Vec::with_capacity(count);
        let mut seen: Vec<u32> = vec![from];
        let mut q = std::collections::VecDeque::from([from]);
        let limit = 8 * count + 256;
        while let Some(a) = q.pop_front() {
            if self.stand[a as usize] == NONE && !self.enemy_at(a, spec.player) {
                out.push(a);
                if out.len() == count {
                    break;
                }
            }
            if seen.len() > limit {
                continue;
            }
            for_each_step(&self.map, &self.ct, a, spec, |s| {
                if !seen.contains(&s.to) {
                    seen.push(s.to);
                    q.push_back(s.to);
                }
            });
        }
        if out.is_empty() {
            out.push(from);
        }
        out
    }

    fn movement(&mut self) {
        for id in 0..self.units.len() as u32 {
            self.move_unit(id);
        }
    }

    fn move_unit(&mut self, id: u32) {
        let mut budget = Fx::ONE;
        for _ in 0..4 {
            let u = &self.units[id as usize];
            if !u.order {
                return;
            }
            if !u.stepping {
                if u.retry > 0 {
                    self.units[id as usize].retry -= 1;
                    if self.units[id as usize].retry == 0 {
                        self.repath(id, false);
                    }
                    return;
                }
                if !self.start_step(id) {
                    return;
                }
            }
            let u = &mut self.units[id as usize];
            if u.t_left > budget {
                u.t_left = u.t_left.sub(budget);
                return;
            }
            budget = budget.sub(u.t_left);
            self.finish_step(id);
        }
    }

    /// Tries to start the next step of the unit's route. False if it waits.
    fn start_step(&mut self, id: u32) -> bool {
        let u = &self.units[id as usize];
        let spec = u.spec;
        if u.pi + 1 >= u.path.len() {
            // At the end of the route.
            self.arrive(id);
            return false;
        }
        let (a, b) = (u.node, u.path[u.pi + 1]);
        let Some(step) = step_between(&self.map, &self.ct, a, b, spec) else {
            // The terrain or a gate changed: search a new route (§10.5: movement
            // accounts for terrain state).
            if self.measuring && self.orders_on {
                self.stats.repath_terrain += 1;
            }
            self.repath(id, false);
            return false;
        };
        let is_final = self.units[id as usize].pi + 2 == self.units[id as usize].path.len();
        if self.enemy_at(b, spec.player) {
            let u = &mut self.units[id as usize];
            u.blocked += 1;
            if u.blocked >= self.cfg.block_ticks {
                if self.measuring && self.orders_on {
                    self.stats.repath_blocked += 1;
                }
                self.repath(id, true);
            }
            return false;
        }
        if is_final && self.stand[b as usize] != NONE {
            // A unit of the same player stands on the goal: take the nearest free node.
            if self.measuring && self.orders_on {
                self.stats.retarget += 1;
            }
            let free = self.free_nodes_near(a, 1, spec);
            let r = self.timed_astar(a, free[0], spec, false);
            let u = &mut self.units[id as usize];
            u.path = r.nodes;
            u.pi = 0;
            return false;
        }
        if let Some(l) = step.ladder {
            // One unit on a ladder at a time (§5.6).
            let user = self.ladder_user[l as usize];
            if user != NONE && user != id {
                return false;
            }
            self.ladder_user[l as usize] = id;
        }
        if step.duck {
            // A ducking unit holds the opening; units behind it wait (§5.5).
            let lk = self.duck_lock[b as usize];
            if lk != NONE && lk != id {
                return false;
            }
            self.duck_lock[b as usize] = id;
        }
        self.occupy(b, spec.player);
        let u = &mut self.units[id as usize];
        u.blocked = 0;
        u.stepping = true;
        u.t_left = step.cost;
        u.ladder = step.ladder;
        u.ducking = step.duck;
        true
    }

    fn finish_step(&mut self, id: u32) {
        let u = &mut self.units[id as usize];
        let a = u.node;
        let b = u.path[u.pi + 1];
        u.node = b;
        u.pi += 1;
        u.stepping = false;
        u.t_left = Fx::ZERO;
        let ladder = u.ladder.take();
        let ducked = std::mem::replace(&mut u.ducking, false);
        if let Some(l) = ladder {
            if self.ladder_user[l as usize] == id {
                self.ladder_user[l as usize] = NONE;
            }
        }
        if ducked && self.duck_lock[b as usize] == id {
            self.duck_lock[b as usize] = NONE;
        }
        self.leave(a);
        let u = &self.units[id as usize];
        if u.pi + 1 >= u.path.len() {
            self.arrive(id);
        }
    }

    fn arrive(&mut self, id: u32) {
        let u = &self.units[id as usize];
        let n = u.node;
        if self.stand[n as usize] == NONE {
            self.stand[n as usize] = id;
            let u = &mut self.units[id as usize];
            u.standing = true;
            let was = u.order && u.counted;
            let short = u.short;
            u.order = false;
            u.counted = false;
            u.path.clear();
            u.pi = 0;
            if was {
                if short {
                    self.stats.stopped_short += 1;
                } else {
                    self.stats.arrived += 1;
                }
            }
        } else if self.stand[n as usize] != id {
            let spec = u.spec;
            let free = self.free_nodes_near(n, 1, spec);
            let r = self.timed_astar(n, free[0], spec, false);
            let u = &mut self.units[id as usize];
            u.path = r.nodes;
            u.pi = 0;
            if self.measuring && self.orders_on {
                self.stats.retarget += 1;
            }
        }
    }

    fn timed_astar(&mut self, a: u32, goal: u32, spec: UnitSpec, avoid_enemies: bool) -> crate::path::Route {
        let t = Instant::now();
        let occ_p = &self.occ_player;
        let occ_c = &self.occ_count;
        let avoid = |n: u32| avoid_enemies && occ_c[n as usize] > 0 && occ_p[n as usize] != spec.player;
        let r = self.search.astar(&self.map, &self.ct, a, goal, spec, &avoid);
        self.search_ns_acc += t.elapsed().as_nanos() as u64;
        r
    }

    /// Searches a new route to the end of the current route.
    fn repath(&mut self, id: u32, avoid_enemies: bool) {
        let u = &self.units[id as usize];
        let goal = *u.path.last().unwrap_or(&u.node);
        let (a, spec) = (u.node, u.spec);
        let route = self.timed_astar(a, goal, spec, avoid_enemies);
        let u = &mut self.units[id as usize];
        u.blocked = 0;
        // A search around enemies may fail while they stand; only a search on
        // the terrain alone decides that the goal cannot be reached.
        let r = route.nodes;
        if !route.complete && !avoid_enemies && r.len() > 1 {
            u.short = true;
        }
        if r.len() <= 1 && a != goal {
            // No step possible now: try again in 2 s.
            u.retry = 40;
            u.path = vec![a, goal];
            u.pi = 0;
            return;
        }
        u.path = r;
        u.pi = 0;
    }

    /// Terrain changes (`RT-04`: 100 per second) and gate toggles.
    fn terrain(&mut self) {
        let per_tick = self.cfg.changes_per_s / 20;
        let mut made = 0;
        let s = self.map.side;
        let mut tries = 0;
        while made < per_tick && tries < 1000 {
            tries += 1;
            // Half near a unit, where workers dig, half anywhere.
            let c = if self.rng.below(2) == 0 && !self.units.is_empty() {
                let u = &self.units[self.rng.below(self.units.len() as u32) as usize];
                let (x, y) = self.map.xy(self.map.cell_of(u.node));
                let x = (x + self.rng.below(17) as i32 - 8).clamp(0, s as i32 - 1);
                let y = (y + self.rng.below(17) as i32 - 8).clamp(0, s as i32 - 1);
                self.map.cell(x, y).unwrap()
            } else {
                self.rng.below(s * s)
            };
            let f = self.map.flags[c as usize];
            if f & (F_PROTECTED | F_SOLID | F_WATER) != 0 {
                continue;
            }
            let z = &mut self.map.ground_z[c as usize];
            let up = self.rng.below(2) == 0;
            if up && *z < LEVEL_MAX {
                *z += 1;
            } else if !up && *z > LEVEL_MIN {
                *z -= 1;
            } else {
                continue;
            }
            made += 1;
            if self.measuring {
                self.stats.terrain_changes += 1;
            }
        }
        // Every 2 s one gate opens or closes. A gate never closes on a unit (§5.5).
        if self.tick % 40 == 0 && !self.map.gates.is_empty() {
            let gi = (self.tick / 40) as usize % self.map.gates.len();
            let gate = self.map.gates[gi];
            let c = gate.cell;
            if gate.open {
                if self.occ_count[c as usize] == 0 {
                    self.map.gates[gi].open = false;
                    self.map.ground_clear[c as usize] = 0;
                    self.stats.gate_toggles += 1;
                }
            } else {
                self.map.gates[gi].open = true;
                self.map.ground_clear[c as usize] = gate.height;
                self.stats.gate_toggles += 1;
            }
        }
    }

    /// Checks of the movement rules over the whole state; panics on a violation.
    pub fn check_invariants(&self) {
        let mut standing = vec![0u32; self.stand.len()];
        let mut occ = vec![0u16; self.stand.len()];
        for (id, u) in self.units.iter().enumerate() {
            occ[u.node as usize] += 1;
            if u.stepping {
                occ[u.path[u.pi + 1] as usize] += 1;
            }
            if u.standing {
                standing[u.node as usize] += 1;
                assert_eq!(self.stand[u.node as usize], id as u32);
            }
        }
        // §10.5: a node holds at most one standing unit.
        assert!(standing.iter().all(|&s| s <= 1));
        assert_eq!(occ, self.occ_count);
        // Enemy units never share a node.
        let mut owner = vec![255u8; self.stand.len()];
        for u in &self.units {
            let mut nodes = vec![u.node];
            if u.stepping {
                nodes.push(u.path[u.pi + 1]);
            }
            for n in nodes {
                let o = &mut owner[n as usize];
                assert!(*o == 255 || *o == u.spec.player, "enemies share node {n}");
                *o = u.spec.player;
            }
        }
    }

    /// A hash of the state, to show that two runs give the same result (§19.4).
    pub fn state_hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut mix = |v: u64| {
            h ^= v;
            h = h.wrapping_mul(0x100_0000_01b3);
        };
        for u in &self.units {
            mix(u.node as u64);
            mix(u.t_left.0 as u64);
            mix(u.pi as u64);
            mix(u.path.len() as u64);
        }
        for z in &self.map.ground_z {
            mix(*z as u8 as u64);
        }
        mix(self.stats.arrived);
        h
    }
}
