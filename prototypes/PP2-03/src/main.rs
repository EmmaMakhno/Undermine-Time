//! Command line of the prototype PP2-03.
//!
//! `pp2-03-rewind [--no-old] [--no-rewinds] [--no-probes] [--minutes M]
//! [--side N] [--players P]` runs the scripted match and prints the report
//! lines. Without options it runs the match of the report: the largest map
//! and the most players of spec/params.toml, the match time of proto.toml.

use pp2_03_rewind::params::Params;
use pp2_03_rewind::run::{run_match, Options};

fn main() {
    let mut p = Params::load();
    let mut o = Options { keep_old: true, rewinds: true, probes: true };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let next = |i: usize| args.get(i + 1).and_then(|v| v.parse::<u64>().ok()).expect("number after option");
        match args[i].as_str() {
            "--no-old" => o.keep_old = false,
            "--no-rewinds" => o.rewinds = false,
            "--no-probes" => o.probes = false,
            "--minutes" => {
                p.match_ticks = next(i) * 60 * p.tick_rate as u64;
                i += 1;
            }
            "--side" => {
                p.side = next(i) as usize;
                i += 1;
            }
            "--players" => {
                p.players = next(i) as usize;
                i += 1;
            }
            other => panic!("unknown option {other}"),
        }
        i += 1;
    }
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    run_match(p, &o, &mut out);
}
