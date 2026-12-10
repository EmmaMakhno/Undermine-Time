//! Measurement program. Floating point appears only in the reporting code.
use pp2_02_path::fixed::Fx;
use pp2_02_path::graph::{step_between, UnitSpec};
use pp2_02_path::map::generate;
use pp2_02_path::path::Searcher;
use pp2_02_path::rng::Rng;
use pp2_02_path::rules::CostTable;
use pp2_02_path::sim::{Config, Strategy, World};

/// Compares routes of the weighted heuristic with the fastest routes (heuristic
/// that never overestimates) on random pairs of ground cells of the map.
fn quality(pairs: u32, weights: &[i64], seed: u64) {
    let m = generate(512, 8, seed);
    let exact = CostTable::admissible();
    let mut s = Searcher::new(m.node_count());
    let mut rng = Rng::new(seed ^ 77);
    let u = UnitSpec { player: 0, soldiers: 1 };
    let time = |nodes: &[u32]| -> Fx {
        let ct = CostTable::new();
        let mut t = Fx::ZERO;
        for w in nodes.windows(2) {
            t = t.add(step_between(&m, &ct, w[0], w[1], u).unwrap().cost);
        }
        t
    };
    println!("weight,pairs,mean_ratio,max_ratio,mean_expanded,mean_expanded_exact");
    for &w in weights {
        let ct = CostTable::new().weighted(w);
        let (mut sum, mut max, mut n, mut ex_w, mut ex_e) = (0.0f64, 0.0f64, 0u32, 0u64, 0u64);
        let mut tries = 0;
        while n < pairs && tries < pairs * 20 {
            tries += 1;
            let a = rng.below(m.cells);
            let b = rng.below(m.cells);
            if !m.exists(a) || !m.exists(b) {
                continue;
            }
            let e0 = s.expanded;
            let r0 = s.astar(&m, &exact, a, b, u, &|_| false, 10_000_000);
            let e1 = s.expanded;
            if !r0.complete {
                continue;
            }
            let r1 = s.astar(&m, &ct, a, b, u, &|_| false, 10_000_000);
            let e2 = s.expanded;
            let t0 = time(&r0.nodes).to_f64();
            let t1 = time(&r1.nodes).to_f64();
            if t0 <= 0.0 {
                continue;
            }
            let ratio = t1 / t0;
            sum += ratio;
            max = max.max(ratio);
            n += 1;
            ex_e += e1 - e0;
            ex_w += e2 - e1;
        }
        println!("{w},{n},{:.4},{:.4},{},{}", sum / n as f64, max, ex_w / n as u64, ex_e / n as u64);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|a| a.as_str()) == Some("quality") {
        let pairs = args.get(2).map(|v| v.parse().unwrap()).unwrap_or(200);
        quality(pairs, &[100, 110, 125, 150], 1);
        return;
    }
    let mut units: Vec<u32> = vec![2400];
    let mut seeds: Vec<u64> = vec![1, 2, 3];
    let mut strategy = Strategy::PerUnit;
    let mut side = 512;
    let mut active = 1200;
    let mut drain = 8000;
    let mut changes = 100;
    let mut admissible = false;
    let mut reorder = 15;
    let mut max_expand = 20_000;
    let mut h_weight = 100;
    let mut i = 1;
    while i < args.len() {
        let v = args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--units" => units = v.split(',').map(|s| s.parse().unwrap()).collect(),
            "--seeds" => seeds = v.split(',').map(|s| s.parse().unwrap()).collect(),
            "--strategy" => {
                strategy = match v.as_str() {
                    "astar" => Strategy::PerUnit,
                    "field" => Strategy::Field,
                    "shared" => Strategy::Shared,
                    _ => panic!("strategy: astar, field or shared"),
                }
            }
            "--side" => side = v.parse().unwrap(),
            "--active-ticks" => active = v.parse().unwrap(),
            "--drain-ticks" => drain = v.parse().unwrap(),
            "--changes" => changes = v.parse().unwrap(),
            "--reorder-s" => reorder = v.parse().unwrap(),
            "--max-expand" => max_expand = v.parse().unwrap(),
            "--h-weight" => h_weight = v.parse().unwrap(),
            "--heuristic" => {
                admissible = match v.as_str() {
                    "flat" => false,
                    "admissible" => true,
                    _ => panic!("heuristic: flat or admissible"),
                }
            }
            _ => panic!("unknown argument {}", args[i]),
        }
        i += 2;
    }
    println!(
        "units,seed,strategy,mean_tick_ms,p99_tick_ms,max_tick_ms,search_share_pct,drain_mean_ms,ordered,arrived,superseded,stopped_short,trapped,open_at_end,not_arrived,not_arrived_pct,partial_routes,repath_terrain,repath_blocked,retarget,continuations,terrain_changes,searches,expanded"
    );
    for &n in &units {
        let mut means = Vec::new();
        for &seed in &seeds {
            let mut cfg = Config::standard(n, seed, strategy);
            cfg.side = side;
            cfg.active_ticks = active;
            cfg.drain_ticks = drain;
            cfg.changes_per_s = changes;
            cfg.admissible = admissible;
            cfg.reorder_s = reorder;
            cfg.max_expand = max_expand;
            cfg.h_weight = h_weight;
            let mut w = World::new(cfg);
            w.run();
            let s = &w.stats;
            let mut t = s.tick_ns.clone();
            t.sort_unstable();
            let mean = t.iter().sum::<u64>() as f64 / t.len() as f64 / 1e6;
            let p99 = t[(t.len() * 99 / 100).min(t.len() - 1)] as f64 / 1e6;
            let max = *t.last().unwrap() as f64 / 1e6;
            let share = s.search_ns as f64 / t.iter().sum::<u64>() as f64 * 100.0;
            let drain_mean = if s.drain_tick_ns.is_empty() {
                0.0
            } else {
                s.drain_tick_ns.iter().sum::<u64>() as f64 / s.drain_tick_ns.len() as f64 / 1e6
            };
            let na = w.not_arrived();
            let counted = s.ordered - s.superseded;
            let na_pct = if counted == 0 { 0.0 } else { na as f64 * 100.0 / counted as f64 };
            println!(
                "{n},{seed},{:?},{mean:.4},{p99:.4},{max:.4},{share:.1},{drain_mean:.4},{},{},{},{},{},{},{na},{na_pct:.2},{},{},{},{},{},{},{},{}",
                strategy, s.ordered, s.arrived, s.superseded, s.stopped_short, s.trapped, w.open_orders(), s.partial_routes, s.repath_terrain, s.repath_blocked, s.retarget, s.continuations, s.terrain_changes, s.searches, s.expanded
            );
            means.push(mean);
            if std::env::var("PP2_02_DEBUG").is_ok() {
                for l in w.open_report() {
                    eprintln!("{l}");
                }
            }
        }
        let avg = means.iter().sum::<f64>() / means.len() as f64;
        let lo = means.iter().cloned().fold(f64::MAX, f64::min);
        let hi = means.iter().cloned().fold(0.0, f64::max);
        println!("# units={n} strategy={strategy:?} mean_of_runs_ms={avg:.4} min_ms={lo:.4} max_ms={hi:.4} limit_ms=0.75 {}", if avg > 0.75 { "FAIL" } else { "pass" });
    }
}
