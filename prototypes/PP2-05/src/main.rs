//! Command line of the prototype PP2-05.
//!
//! `pp2-05-view-size [--batch K] [--motion] [--unit-sizes A,B,...]
//! [--side N] [--players P] [--measure-s S]` runs the scripted fight once
//! and prints the report lines. Without options it runs the fight of the
//! report: the largest map and the most players of spec/params.toml, the
//! times and sizes of proto.toml, every view sent after every tick.

use pp2_05_view_size::params::Params;
use pp2_05_view_size::run::{report, run, Options};

fn main() {
    let mut p = Params::load();
    let mut o = Options { batch: 1, motion: false };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let next = |i: usize| args.get(i + 1).cloned().expect("value after option");
        let num = |i: usize| next(i).parse::<u64>().expect("number after option");
        match args[i].as_str() {
            "--motion" => o.motion = true,
            "--batch" => {
                o.batch = num(i);
                i += 1;
            }
            "--unit-sizes" => {
                p.unit_sizes = next(i).split(',').map(|v| v.parse().expect("unit size")).collect();
                i += 1;
            }
            "--side" => {
                p.side = num(i) as usize;
                i += 1;
            }
            "--players" => {
                p.players = num(i) as usize;
                i += 1;
            }
            "--measure-s" => {
                p.measure_ticks = num(i) * p.tick_rate as u64;
                i += 1;
            }
            other => panic!("unknown option {other}"),
        }
        i += 1;
    }
    let (st, sz) = run(&p, &o);
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    report(&p, &o, &st, &sz, &mut out);
}
