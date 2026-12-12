//! Timing binary of task HX-27 (`docs/measurements/hex-tick-exact.md`): one run of the tick loop
//! of `src/tick_exact.rs` with every exact method. Usage, from `prototypes/HX-01`:
//! `tick <entities> <threads> [ticks] [fast]`: 100 warm-up ticks, then `ticks` measured ticks (600
//! by default), on the map of 512 x 512 cells; with `fast`, the water and the upkeep of task HX-28
//! (`Config::fast`); prints one line with the mean, 99th-percentile and
//! slowest tick, the mean of each part, the counts of the work done and the state hash.
//! With `rules` (task HX-29, implies `fast`): the route rules of `spec/U2-movement.md` version 4
//! (`Sim::new_rules`); the line then also holds the times inside the routes and the walking and
//! the counts of the route rules.
//! With `sight` (task HX-30, implies `rules`): the sight of `src/tick_exact/sight.rs`
//! (`Sim::new_sight`); a third line `sight ...` holds the steps of the sight, and a fourth line
//! `slow ...` the parts of the 1 % slowest measured ticks.
//! Values of the rules are read from `spec/params.toml`.
use hx_01_hex_vs_square::tick_exact::rules::{RuleCounts, RulesCfg, SubTimes};
use hx_01_hex_vs_square::tick_exact::sight::{SightCounts, SightTimes};
use hx_01_hex_vs_square::tick_exact::{Config, Host, Sim, Times, WARMUP};
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

const SIDE: usize = 512;

/// Reads `value = "N"` of entry `[id]` from `spec/params.toml`.
fn param(text: &str, id: &str) -> i64 {
    let head = format!("[{}]", id);
    let at = text.find(&head).unwrap_or_else(|| panic!("no entry {}", id));
    let rest = &text[at..];
    let v = rest.find("value = \"").unwrap() + 9;
    let end = rest[v..].find('"').unwrap();
    rest[v..v + end].parse().unwrap()
}

// ---------------------------------------------------------------------------------------------
// Threads that run the jobs (a copy of the pool of `src/tickfit.rs`, task HX-21).

type Job = *const (dyn Fn(usize) + Sync);

struct Shared {
    job: UnsafeCell<Option<Job>>,
    generation: AtomicUsize,
    finished: AtomicUsize,
    stop: AtomicBool,
}
// The job pointer is written only by the main thread while no worker reads it, and read by the
// workers only after they have seen the new generation.
unsafe impl Sync for Shared {}
unsafe impl Send for Shared {}

/// N threads: the main thread and N - 1 workers, started once per run. A waiting worker spins,
/// then yields the processor.
struct Pool {
    n: usize,
    shared: Arc<Shared>,
    handles: Vec<std::thread::JoinHandle<()>>,
    start: Instant,
}

fn wait_until<F: Fn() -> bool>(f: F) {
    let mut spins = 0u32;
    while !f() {
        if spins < 4000 {
            std::hint::spin_loop();
            spins += 1;
        } else {
            std::thread::yield_now();
        }
    }
}

impl Pool {
    fn new(n: usize) -> Pool {
        let shared = Arc::new(Shared { job: UnsafeCell::new(None), generation: AtomicUsize::new(0), finished: AtomicUsize::new(0), stop: AtomicBool::new(false) });
        let mut handles = Vec::new();
        for id in 1..n {
            let s = shared.clone();
            handles.push(std::thread::spawn(move || {
                let mut seen = 0usize;
                loop {
                    wait_until(|| s.generation.load(Ordering::Acquire) != seen || s.stop.load(Ordering::Acquire));
                    if s.stop.load(Ordering::Acquire) {
                        return;
                    }
                    seen = s.generation.load(Ordering::Acquire);
                    let f = unsafe { (*s.job.get()).unwrap() };
                    unsafe { (*f)(id) };
                    s.finished.fetch_add(1, Ordering::AcqRel);
                }
            }));
        }
        Pool { n, shared, handles, start: Instant::now() }
    }
}

impl Host for Pool {
    fn threads(&self) -> usize {
        self.n
    }
    fn run(&self, f: &(dyn Fn(usize) + Sync)) {
        if self.n == 1 {
            f(0);
            return;
        }
        // The pointer outlives this call only in the workers, which have finished with it before
        // this function returns.
        let p: Job = unsafe { std::mem::transmute::<&(dyn Fn(usize) + Sync), &'static (dyn Fn(usize) + Sync)>(f) };
        unsafe { *self.shared.job.get() = Some(p) };
        self.shared.finished.store(0, Ordering::Release);
        self.shared.generation.fetch_add(1, Ordering::AcqRel);
        f(0);
        let want = self.n - 1;
        wait_until(|| self.shared.finished.load(Ordering::Acquire) == want);
    }
    fn now(&self) -> u64 {
        self.start.elapsed().as_nanos() as u64
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        for h in self.handles.drain(..) {
            h.join().unwrap();
        }
    }
}

// ---------------------------------------------------------------------------------------------

/// Task HX-30: the work of one measured tick, for the slowest ticks.
#[derive(Clone, Copy, Default)]
struct Work {
    water: bool,
    observers: u64,
    same_cell: u64,
    changed: u64,
    blocks: u64,
    areas_full: u64,
    seeds: u64,
    searches: u64,
    groups: u64,
    closed: u64,
    detours: u64,
}

fn ms(ns: u64) -> f64 {
    ns as f64 / 1e6
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: tick <entities> <threads> [ticks] [fast]");
        std::process::exit(2);
    }
    let entities: usize = args[1].parse().unwrap();
    let threads: usize = args[2].parse().unwrap();
    let sight = args[3..].iter().any(|a| a == "sight");
    let rules = sight || args[3..].iter().any(|a| a == "rules");
    let fast = rules || args[3..].iter().any(|a| a == "fast");
    let ticks: usize = args[3..].iter().find(|a| *a != "fast" && *a != "rules" && *a != "sight").map_or(600, |s| s.parse().unwrap());
    let text = std::fs::read_to_string("../../spec/params.toml").expect("spec/params.toml");
    let cfg = Config {
        side: SIDE,
        entities,
        levels: (param(&text, "terrain.level.max") - param(&text, "terrain.level.min") + 1) as usize,
        slow_interval: param(&text, "sim.slow_update.interval") as u32,
        join_step: param(&text, "unit.route.join_step_count") as usize,
        every_body: false,
        fast,
    };
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let load1 = load.split_whitespace().next().unwrap_or("?").to_string();
    let t = Instant::now();
    let mut sim = if rules {
        let rc = RulesCfg {
            height_base: param(&text, "unit.height.base") as u32,
            per_level: param(&text, "unit.height.soldiers_per_level") as u32,
            size_max: param(&text, "unit.size.soldiers_max") as u32,
            wait_ticks: (param(&text, "unit.detour.wait_time") * param(&text, "sim.tick.rate")) as u32,
            detour_max: param(&text, "unit.detour.distance_max") as i32,
            check: false,
        };
        if sight {
            Sim::new_sight(cfg, rc, threads)
        } else {
            Sim::new_rules(cfg, rc, threads)
        }
    } else {
        Sim::new(cfg, threads)
    };
    let build_s = t.elapsed().as_secs_f64();
    let pool = Pool::new(threads);
    for _ in 0..WARMUP {
        sim.step(&pool);
    }
    let c0 = sim.counts;
    let r0 = if rules { Some(sim.rules_counts()) } else { None };
    let mut all: Vec<Times> = Vec::with_capacity(ticks);
    let mut subs: Vec<SubTimes> = Vec::with_capacity(ticks);
    let mut sights: Vec<SightTimes> = Vec::with_capacity(ticks);
    // Task HX-30, not timed: the counts of each measured tick, for the slowest ticks.
    let mut per_tick: Vec<Work> = Vec::with_capacity(ticks);
    let s0 = sim.sight_keep.as_ref().map(|s| s.sc);
    for _ in 0..ticks {
        let (cb, rb, sb, tick) = if sight { (sim.counts, sim.rules_counts(), sim.sight_keep.as_ref().unwrap().sc, sim.tick) } else { (sim.counts, RuleCounts::default(), SightCounts::default(), sim.tick) };
        all.push(sim.step(&pool));
        if rules {
            subs.push(sim.rules.as_ref().unwrap().sub);
        }
        if sight {
            sights.push(sim.sight_keep.as_ref().unwrap().sub);
            let (ca, ra, sa) = (sim.counts, sim.rules_counts(), sim.sight_keep.as_ref().unwrap().sc);
            per_tick.push(Work {
                water: tick % cfg.slow_interval as usize == 0,
                observers: ca.observers - cb.observers,
                same_cell: sa.same_cell - sb.same_cell,
                changed: sa.changed - sb.changed,
                blocks: ca.blocks_rebuilt - cb.blocks_rebuilt,
                areas_full: ca.areas_full - cb.areas_full,
                seeds: ca.seeds - cb.seeds,
                searches: (ra.order_searches + ra.again_searches) - (rb.order_searches + rb.again_searches),
                groups: ra.groups - rb.groups,
                closed: ra.closed - rb.closed,
                detours: ra.detours - rb.detours,
            });
        }
    }
    drop(pool);
    let n = ticks as f64;
    let mean = |f: fn(&Times) -> u64| all.iter().map(|x| ms(f(x))).sum::<f64>() / n;
    let mut tot: Vec<u64> = all.iter().map(|x| x.total).collect();
    tot.sort_unstable();
    let p99 = tot[(ticks * 99).div_ceil(100) - 1];
    let max = tot[ticks - 1];
    let c = sim.counts;
    let d = |a: u64, b: u64| (a - b) as f64 / n;
    println!(
        "tick fast={} entities={} threads={} ticks={} load1_before={} build_s={:.2} mean_ms={:.4} p99_ms={:.4} max_ms={:.4} upkeep_ms={:.4} routes_ms={:.4} walking_ms={:.4} water_ms={:.4} sight_ms={:.4} targets_ms={:.4} orders_per_tick={:.3} searches_per_tick={:.3} join_per_tick={:.3} found_per_tick={:.3} blocks_per_tick={:.2} steps_per_tick={:.2} broken_per_tick={:.3} observers_per_tick={:.2} water_moves_per_tick={:.2} water_bodies_per_tick={:.3} water_prisms_per_tick={:.1} targeted_per_tick={:.1} water_taken_per_tick={:.3} water_reformed_per_tick={:.1} water_distance_per_tick={:.3} areas_full_per_tick={:.3} seeds_per_tick={:.2} fog_entries={} state_hash={:016x}",
        fast as u8,
        entities,
        threads,
        ticks,
        load1,
        build_s,
        mean(|x| x.total),
        ms(p99),
        ms(max),
        mean(|x| x.upkeep),
        mean(|x| x.routes),
        mean(|x| x.walking),
        mean(|x| x.water),
        mean(|x| x.sight),
        mean(|x| x.targets),
        d(c.orders, c0.orders),
        d(c.searches, c0.searches),
        d(c.join_searches, c0.join_searches),
        d(c.routes_found, c0.routes_found),
        d(c.blocks_rebuilt, c0.blocks_rebuilt),
        d(c.steps, c0.steps),
        d(c.broken_steps, c0.broken_steps),
        d(c.observers, c0.observers),
        d(c.water_moves, c0.water_moves),
        d(c.water_bodies, c0.water_bodies),
        d(c.water_prisms, c0.water_prisms),
        d(c.targeted, c0.targeted),
        d(c.water_taken, c0.water_taken),
        d(c.water_reformed, c0.water_reformed),
        d(c.water_distance, c0.water_distance),
        d(c.areas_full, c0.areas_full),
        d(c.seeds, c0.seeds),
        sim.fog_entries(),
        sim.state_hash()
    );
    if let Some(r0) = r0 {
        let r = sim.rules_counts();
        let sm = |f: fn(&SubTimes) -> u64| subs.iter().map(|x| ms(f(x))).sum::<f64>() / n;
        let op = sim.rules.as_ref().unwrap().openings;
        println!(
            "rules entities={} threads={} tables_ms={:.4} plan_ms={:.4} orders_ms={:.4} again_ms={:.4} detours_ms={:.4} order_searches={:.3} again_searches={:.3} groups={:.3} other_area={:.4} start_is_target={:.4} unreached={:.4} routes_found={:.3} waits={:.3} detours={:.4} detours_found={:.4} tables={:.3} closed={:.1} block_times={:.2} places={:.1} exhausted={:.4} local_searches={:.2} openings_g1={} openings_g2={} openings_g3={} classes={} table_bytes={} state_hash={:016x}",
            entities,
            threads,
            sm(|x| x.tables),
            sm(|x| x.plan),
            sm(|x| x.orders),
            sm(|x| x.again),
            sm(|x| x.detours),
            d(r.order_searches, r0.order_searches),
            d(r.again_searches, r0.again_searches),
            d(r.groups, r0.groups),
            d(r.other_area, r0.other_area),
            d(r.start_is_target, r0.start_is_target),
            d(r.unreached, r0.unreached),
            d(r.routes_found, r0.routes_found),
            d(r.waits, r0.waits),
            d(r.detours, r0.detours),
            d(r.detours_found, r0.detours_found),
            d(r.tables, r0.tables),
            d(r.closed, r0.closed),
            d(r.block_times, r0.block_times),
            d(r.places, r0.places),
            d(r.exhausted, r0.exhausted),
            d(r.local_searches, r0.local_searches),
            op[1],
            op[2],
            op[3],
            sim.rules.as_ref().unwrap().ru.classes.len(),
            sim.rules.as_ref().unwrap().ru.table_bytes(),
            sim.state_hash()
        );
    }
    if sight {
        let sc = sim.sight_keep.as_ref().unwrap().sc;
        let s0 = s0.unwrap();
        let o = (c.observers - c0.observers) as f64;
        let st = |f: fn(&SightTimes) -> u64| sights.iter().map(|x| ms(f(x))).sum::<f64>() / n;
        println!(
            "sight entities={} threads={} find_ms={:.4} compute_ms={:.4} diff_cpu_ms={:.4} count_ms={:.4} fog_ms={:.4} observers={:.2} same_cell={:.2} unchanged={:.2} batches={:.2} changed_per_observer={:.1} state_hash={:016x}",
            entities,
            threads,
            st(|x| x.find),
            st(|x| x.compute),
            st(|x| x.diff),
            st(|x| x.count),
            st(|x| x.fog),
            o / n,
            (sc.same_cell - s0.same_cell) as f64 / n,
            (sc.unchanged - s0.unchanged) as f64 / n,
            (sc.batches - s0.batches) as f64 / n,
            (sc.changed - s0.changed) as f64 / o,
            sim.state_hash()
        );
        // The 1 % slowest measured ticks (the ticks above the 99th percentile, 6 of 600).
        let k = ticks - (ticks * 99).div_ceil(100);
        let mut idx: Vec<usize> = (0..ticks).collect();
        idx.sort_by_key(|&i| core::cmp::Reverse(all[i].total));
        let slow = &idx[..k.max(1)];
        let m = slow.len() as f64;
        let pm = |f: &dyn Fn(usize) -> f64| slow.iter().map(|&i| f(i)).sum::<f64>() / m;
        println!(
            "slow entities={} threads={} ticks={} total_ms={:.4} upkeep_ms={:.4} routes_ms={:.4} walking_ms={:.4} water_ms={:.4} sight_ms={:.4} targets_ms={:.4} tables_ms={:.4} plan_ms={:.4} orders_ms={:.4} again_ms={:.4} detours_ms={:.4} find_ms={:.4} compute_ms={:.4} count_ms={:.4} fog_ms={:.4} water_ticks={} observers={:.1} same_cell={:.1} changed={:.1} blocks={:.2} areas_full={:.2} seeds={:.1} searches={:.2} groups={:.2} closed={:.1} detour_searches={:.2} all_water_ticks_ms={:.4} all_order_ticks_ms={:.4} all_areas_full_ticks_ms={:.4} areas_full_ticks={} which={}",
            entities,
            threads,
            slow.len(),
            pm(&|i| ms(all[i].total)),
            pm(&|i| ms(all[i].upkeep)),
            pm(&|i| ms(all[i].routes)),
            pm(&|i| ms(all[i].walking)),
            pm(&|i| ms(all[i].water)),
            pm(&|i| ms(all[i].sight)),
            pm(&|i| ms(all[i].targets)),
            pm(&|i| ms(subs[i].tables)),
            pm(&|i| ms(subs[i].plan)),
            pm(&|i| ms(subs[i].orders)),
            pm(&|i| ms(subs[i].again)),
            pm(&|i| ms(subs[i].detours)),
            pm(&|i| ms(sights[i].find)),
            pm(&|i| ms(sights[i].compute)),
            pm(&|i| ms(sights[i].count)),
            pm(&|i| ms(sights[i].fog)),
            slow.iter().filter(|&&i| per_tick[i].water).count(),
            pm(&|i| per_tick[i].observers as f64),
            pm(&|i| per_tick[i].same_cell as f64),
            pm(&|i| per_tick[i].changed as f64),
            pm(&|i| per_tick[i].blocks as f64),
            pm(&|i| per_tick[i].areas_full as f64),
            pm(&|i| per_tick[i].seeds as f64),
            pm(&|i| per_tick[i].searches as f64),
            pm(&|i| per_tick[i].groups as f64),
            pm(&|i| per_tick[i].closed as f64),
            pm(&|i| per_tick[i].detours as f64),
            mean_of(&all, &per_tick, |w| w.water),
            mean_of(&all, &per_tick, |w| w.groups > 0),
            mean_of(&all, &per_tick, |w| w.areas_full > 0),
            per_tick.iter().filter(|w| w.areas_full > 0).count(),
            slow.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(",")
        );
    }
}

/// Mean tick time of the measured ticks whose work meets `f`.
fn mean_of(all: &[Times], w: &[Work], f: fn(&Work) -> bool) -> f64 {
    let v: Vec<f64> = all.iter().zip(w.iter()).filter(|(_, w)| f(w)).map(|(t, _)| ms(t.total)).collect();
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}
