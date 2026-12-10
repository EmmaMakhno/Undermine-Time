//! Command line of the prototype PP2-01.
//!
//! scenarios [A|B|C]            run the four scenario tests and print them
//! bench <A|B|C> <side> [ticks] [runs]
//! slides <side> <limit> <updates> [runs]

use pp2_01_water_soil::{bench, params::Params, scenarios};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let p = Params::load();
    match args.get(1).map(|s| s.as_str()) {
        Some("scenarios") => {
            let rules: Vec<String> = match args.get(2) {
                Some(r) => vec![r.clone()],
                None => vec!["A".into(), "B".into(), "C".into()],
            };
            for r in rules {
                for o in scenarios::all(&p, &r) {
                    println!(
                        "rule {} | {} | {} | updates {} | conserved {} | at rest after update {} | {}",
                        o.rule,
                        o.name,
                        if o.pass { "PASS" } else { "FAIL" },
                        o.updates,
                        o.conserved,
                        o.rest_at.map(|u| u.to_string()).unwrap_or_else(|| "never".into()),
                        o.detail
                    );
                }
            }
        }
        Some("bench") => {
            let rule = args.get(2).expect("rule").clone();
            let n: usize = args.get(3).expect("side").parse().unwrap();
            let ticks: u64 = args.get(4).map(|s| s.parse().unwrap()).unwrap_or(p.bench_ticks);
            let runs: usize = args.get(5).map(|s| s.parse().unwrap()).unwrap_or(p.bench_runs);
            let mut means = Vec::new();
            for i in 0..runs {
                let (r, desc) = bench::bench_run(&p, &rule, n, ticks);
                if i == 0 {
                    println!("{desc}");
                }
                let mean = r.total_ns as f64 / r.ticks as f64 / 1e6;
                let first = r.first_10s_ns as f64 / (10 * p.tick_rate) as f64 / 1e6;
                println!(
                    "rule {rule} side {n} run {} | ticks {} | mean per tick {:.4} ms | mean per tick in the first 10 s {:.4} ms | largest update {:.3} ms | water moves {} | soil slides {} | volume conserved {}",
                    i + 1,
                    r.ticks,
                    mean,
                    first,
                    r.max_update_ns as f64 / 1e6,
                    r.water_moves,
                    r.slides,
                    r.conserved
                );
                means.push(mean);
            }
            let min = means.iter().cloned().fold(f64::MAX, f64::min);
            let max = means.iter().cloned().fold(0.0, f64::max);
            let avg = means.iter().sum::<f64>() / means.len() as f64;
            println!("rule {rule} side {n} summary | mean per tick: mean {avg:.4} ms, min {min:.4} ms, max {max:.4} ms over {runs} runs");
        }
        Some("slides") => {
            let n: usize = args.get(2).expect("side").parse().unwrap();
            let limit: usize = args.get(3).expect("limit").parse().unwrap();
            let updates: u64 = args.get(4).expect("updates").parse().unwrap();
            let runs: usize = args.get(5).map(|s| s.parse().unwrap()).unwrap_or(p.bench_runs);
            let mut per = Vec::new();
            for i in 0..runs {
                let (slides, checks, ns, u, max_u) = bench::slides_run(&p, n, limit, updates);
                let ns_per = ns as f64 / slides.max(1) as f64;
                println!(
                    "slides side {n} limit {limit} run {} | updates {u} | slides {slides} | columns checked {checks} | time {:.3} ms | {:.1} ns per slide | largest update {:.3} ms",
                    i + 1,
                    ns as f64 / 1e6,
                    ns_per,
                    max_u as f64 / 1e6
                );
                per.push(ns_per);
            }
            let min = per.iter().cloned().fold(f64::MAX, f64::min);
            let max = per.iter().cloned().fold(0.0, f64::max);
            let avg = per.iter().sum::<f64>() / per.len() as f64;
            println!("slides side {n} limit {limit} summary | ns per slide: mean {avg:.1}, min {min:.1}, max {max:.1} over {runs} runs");
        }
        _ => {
            eprintln!("usage: scenarios [A|B|C] | bench <A|B|C> <side> [ticks] [runs] | slides <side> <limit> <updates> [runs]");
            std::process::exit(2);
        }
    }
}
