//! Task HX-29 (`docs/measurements/hex-tick-exact.md`, section "Third run: route rules"): every
//! route of the tick loop with the route rules equals the reference place for place (order
//! searches, U-MOVE.019 searches, searches with a substitute place, detour searches); the area
//! numbers equal a labelling of the whole map; the state hash is the same on 1, 2 and 4
//! threads. Run with `cargo test --release`.
use hx_01_hex_vs_square::alt_par::rules::RWork;
use hx_01_hex_vs_square::lgraph::{label_all, NO};
use hx_01_hex_vs_square::rng::Rng;
use hx_01_hex_vs_square::route_ref;
use hx_01_hex_vs_square::tick_exact::rules::{RulesCfg, AGAIN, DETOUR, ORDER};
use hx_01_hex_vs_square::tick_exact::{Config, Host, Sim};

const LEVELS: usize = 15;
const DETOUR_MAX: i32 = 5;

/// A host whose `run` starts N - 1 scoped threads for each call.
struct Threads(usize);
impl Host for Threads {
    fn threads(&self) -> usize {
        self.0
    }
    fn run(&self, f: &(dyn Fn(usize) + Sync)) {
        std::thread::scope(|s| {
            for id in 1..self.0 {
                s.spawn(move || f(id));
            }
            f(0);
        });
    }
    fn now(&self) -> u64 {
        0
    }
}

fn config(side: usize, entities: usize) -> Config {
    Config { side, entities, levels: LEVELS, slow_interval: 4, join_step: 8, every_body: false, fast: true }
}

/// Values of `spec/params.toml`: `unit.height.base` 1, `unit.height.soldiers_per_level` 3,
/// `unit.size.soldiers_max` 6, `unit.detour.wait_time` 1 s at 20 ticks per second,
/// `unit.detour.distance_max` 5.
fn rules_cfg(check: bool) -> RulesCfg {
    RulesCfg { height_base: 1, per_level: 3, size_max: 6, wait_ticks: 20, detour_max: DETOUR_MAX, check }
}

/// Counts of the routes checked: order searches, U-MOVE.019 searches, detour searches, detours
/// found, searches whose goal lay in another area, empty routes of order and U-MOVE.019
/// searches, routes of a class other than 0.
#[derive(Default, Debug)]
struct Checked {
    orders: u64,
    again: u64,
    detours: u64,
    detours_found: u64,
    other_area: u64,
    empty: u64,
    other_class: u64,
}

/// U-MOVE.027, U-MOVE.028, U-MOVE.032: every route of the last tick equals the reference.
fn check_log(sim: &Sim, ck: &mut Checked) {
    let rs = sim.rules.as_ref().unwrap();
    let labels = label_all(&sim.lg);
    for e in &rs.log {
        let c = &rs.ru.classes[e.class as usize];
        if e.class != 0 {
            ck.other_class += 1;
        }
        if e.kind == DETOUR {
            let r = route_ref::detour_route(&sim.lg, &rs.ru.op, c, e.start as usize, &e.rest, DETOUR_MAX, &e.held);
            assert_eq!(r, e.route, "detour of unit {} in tick {}", e.unit, sim.tick);
            ck.detours += 1;
            ck.detours_found += r.is_some() as u64;
        } else {
            let (r, other) = route_ref::order_route(&sim.lg, &rs.ru.op, c, &labels, e.start as usize, e.goal as usize);
            assert_eq!(Some(&r), e.route.as_ref(), "search of kind {} of unit {} in tick {}", e.kind, e.unit, sim.tick);
            match e.kind {
                ORDER => ck.orders += 1,
                AGAIN => ck.again += 1,
                _ => unreachable!(),
            }
            ck.other_area += other as u64;
            ck.empty += r.is_empty() as u64;
        }
    }
}

/// U-MOVE.031: two places have the same area number if and only if they have the same label
/// in a labelling of the whole map.
fn areas_equal_labelling(sim: &Sim) -> bool {
    let labels = label_all(&sim.lg);
    let m = sim.lg.layers * sim.lg.n;
    let mut a_of_l: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
    let mut l_of_a: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
    for x in 0..m {
        if sim.lg.z[x] == NO {
            continue;
        }
        let (l, a) = (labels[x], sim.area_of(x));
        if a == 0 || *a_of_l.entry(l).or_insert(a) != a || *l_of_a.entry(a).or_insert(l) != l {
            return false;
        }
    }
    true
}

/// Every route of every tick of 150 ticks on 256 x 256 cells with 1,000 entities (three size
/// classes) equals the reference, and the area numbers equal a labelling after every tick.
#[test]
fn every_route_equals_reference_256() {
    let mut sim = Sim::new_rules(config(256, 1000), rules_cfg(true), 1);
    assert_eq!(sim.rules.as_ref().unwrap().ru.classes.len(), 3);
    let host = Threads(1);
    let mut ck = Checked::default();
    for _ in 0..150 {
        sim.step(&host);
        check_log(&sim, &mut ck);
        assert!(areas_equal_labelling(&sim), "area numbers in tick {}", sim.tick);
    }
    eprintln!("checked on 256 x 256: {:?}", ck);
    assert!(ck.orders > 0 && ck.again > 0 && ck.detours > 0 && ck.detours_found > 0 && ck.other_class > 0);
}

/// The state hash after 150 ticks on 256 x 256 cells is the same on 1, 2 and 4 threads, with
/// and without the log of the tests.
#[test]
fn same_hash_for_every_thread_count() {
    let mut hashes = Vec::new();
    for (threads, check) in [(1, true), (1, false), (2, false), (4, false)] {
        let mut sim = Sim::new_rules(config(256, 1000), rules_cfg(check), threads);
        let host = Threads(threads);
        for _ in 0..150 {
            sim.step(&host);
        }
        hashes.push(sim.state_hash());
    }
    assert!(hashes.iter().all(|&h| h == hashes[0]), "hashes {:x?}", hashes);
}

/// On the workload map of 512 x 512 cells, 700 ticks with 1,000 and with 2,400 entities: every
/// route of every 20th tick equals the reference.
#[test]
fn routes_of_every_20th_tick_equal_reference_512() {
    for entities in [1000, 2400] {
        let mut sim = Sim::new_rules(config(512, entities), rules_cfg(false), 4);
        let host = Threads(4);
        let mut ck = Checked::default();
        for t in 0..700 {
            sim.rules.as_mut().unwrap().cfg.check = t % 20 == 0;
            sim.step(&host);
            if t % 20 == 0 {
                check_log(&sim, &mut ck);
            }
        }
        eprintln!("checked on 512 x 512 with {} entities: {:?}, state hash {:016x}", entities, ck, sim.state_hash());
        assert!(ck.orders > 0 && ck.detours > 0);
    }
}

/// Searches of groups with random starts, classes and goals (goals in lakes, which lie in
/// other areas, and near openings included) give the routes of the reference.
#[test]
fn random_group_searches_equal_reference() {
    let sim = Sim::new_rules(config(256, 1000), rules_cfg(false), 1);
    let rs = sim.rules.as_ref().unwrap();
    let (lg, alt, ru) = (&sim.lg, &sim.alt, &rs.ru);
    let labels = label_all(lg);
    let opens: Vec<usize> = (0..ru.op.len()).filter(|&x| ru.op[x] != 0).collect();
    let cells = lg.width * lg.height;
    let mut rng = Rng::new(17);
    let mut w = RWork::new(alt);
    let (mut n, mut other, mut empty, mut differ) = (0, 0, 0, 0);
    let near = |rng: &mut Rng, centre: usize, r: i64| -> usize {
        loop {
            let c = centre % lg.n;
            let (col, row) = ((c % lg.pw) as i64 - 1, (c / lg.pw) as i64 - 1);
            let (c2, r2) = (col + rng.below(2 * r as u64 + 1) as i64 - r, row + rng.below(2 * r as u64 + 1) as i64 - r);
            if c2 < 0 || r2 < 0 || c2 >= lg.width as i64 || r2 >= lg.height as i64 {
                continue;
            }
            let x = lg.surface(r2 as usize * lg.width + c2 as usize);
            if lg.z[x] != NO {
                return x;
            }
        }
    };
    for trial in 0..120 {
        let ci = trial % ru.classes.len();
        let c = &ru.classes[ci];
        let centre = if trial % 2 == 0 { opens[rng.below(opens.len() as u64) as usize] } else { lg.surface(rng.below(cells as u64) as usize) };
        let goal = if trial % 5 == 0 {
            loop {
                let x = lg.surface(rng.below(cells as u64) as usize);
                if lg.z[x] != NO && sim.is_lake(x % lg.n % lg.pw - 1 + (x % lg.n / lg.pw - 1) * lg.width) {
                    break x;
                }
            }
        } else if trial % 3 == 0 {
            let x = lg.surface(rng.below(cells as u64) as usize);
            near(&mut rng, x, 0)
        } else {
            near(&mut rng, centre, 30)
        };
        let starts: Vec<usize> = (0..6).map(|_| near(&mut rng, centre, 8)).collect();
        // Targets of the searches (U-MOVE.028), then one group per target.
        let mut by: std::collections::BTreeMap<usize, Vec<usize>> = std::collections::BTreeMap::new();
        for &s in &starts {
            let t = if alt.area(lg, s) == alt.area(lg, goal) { goal } else { alt.substitute(lg, s, goal % lg.n).unwrap() };
            by.entry(t).or_default().push(s);
        }
        for (&t, ss) in &by {
            let st: Vec<u32> = ss.iter().map(|&x| x as u32).collect();
            let mut out = vec![Vec::new(); st.len()];
            let mut reached = vec![false; st.len()];
            alt.group_routes(lg, ru, ci, t, &st, &mut w, &mut out, &mut reached);
            for (k, &s) in ss.iter().enumerate() {
                let fast = if s == t { Vec::new() } else { out[k].clone() };
                let (r, oa) = route_ref::order_route(lg, &ru.op, c, &labels, s, goal);
                assert_eq!(fast, r, "trial {} class {} start {} goal {}", trial, ci, s, goal);
                n += 1;
                other += oa as u32;
                empty += r.is_empty() as u32;
                if ci != 0 {
                    let (r0, _) = route_ref::order_route(lg, &ru.op, &ru.classes[0], &labels, s, goal);
                    differ += (r0 != r) as u32;
                }
            }
        }
    }
    eprintln!("random searches: {} routes, {} with the goal in another area, {} empty, {} of other classes differ from class 0", n, other, empty, differ);
    assert!(other > 0 && differ > 0);
}
