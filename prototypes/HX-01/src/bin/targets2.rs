//! Timing binary of task HX-24 (`docs/measurements/hex-targets.md`). Usage, from
//! `prototypes/HX-01`: `targets2 <runs>`. Each run prints one line per method:
//! `run <r> <method> tick_ms=<ms> mismatched_ticks=<n> searches=<n> hash=<hex>` and, for the
//! rule and method K, a line of counts. The scenario is scenario 1 of task HX-19 without the
//! blast query: 512 x 512 hex cells, hills seed 7, population seed 21, 200 ticks.
//!
//! The direct method of the rule (GDD §10.2) runs first, untimed, and its targets of every tick
//! are kept; every method is then run on the same walk again and compared with them in every
//! tick. Each method keeps its own structures, so that its upkeep is timed with it.
use hx_01_hex_vs_square::grid::{Grid, Shape};
use hx_01_hex_vs_square::rng::fnv;
use hx_01_hex_vs_square::targets::{self, Blocks, NONE};
use hx_01_hex_vs_square::targets2::{self as t2, Blocks8, Reach8, StepSets, B8};
use hx_01_hex_vs_square::targets_keep;
use hx_01_hex_vs_square::terrain::{self, World};
use hx_01_hex_vs_square::units::{Population, Unit};
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::Instant;

const SIDE: usize = 512;
const TICKS: u32 = 200;
const FNV0: u64 = 0xcbf2_9ce4_8422_2325;

/// Reads `value = "N"` of entry `[id]` from `spec/params.toml`.
fn param(text: &str, id: &str) -> i64 {
    let at = text.find(&format!("[{}]", id)).unwrap_or_else(|| panic!("no entry {}", id));
    let rest = &text[at..];
    let v = rest.find("value = \"").unwrap() + 9;
    let end = rest[v..].find('"').unwrap();
    rest[v..v + end].parse().unwrap()
}

/// The level count: terrain.level.max - terrain.level.min + 1.
fn levels() -> usize {
    let text = std::fs::read_to_string("../../spec/params.toml").expect("spec/params.toml");
    (param(&text, "terrain.level.max") - param(&text, "terrain.level.min") + 1) as usize
}

/// Time, comparison and hash of one method over one run.
struct Tally {
    secs: f64,
    mismatched: u32,
    searches: u64,
    hash: u64,
}

impl Tally {
    fn new() -> Tally {
        Tally { secs: 0.0, mismatched: 0, searches: 0, hash: FNV0 }
    }
    fn check(&mut self, out: &[u32], reference: &[u32]) {
        if out != reference {
            self.mismatched += 1;
        }
        for &x in out {
            fnv(&mut self.hash, &x.to_le_bytes());
        }
    }
    fn print(&self, r: usize, name: &str) {
        println!(
            "run {} {} tick_ms={:.4} mismatched_ticks={} searches={} hash={:016x}",
            r,
            name,
            self.secs * 1000.0 / TICKS as f64,
            self.mismatched,
            self.searches,
            self.hash
        );
    }
}

/// Unit-ticks with a target, and switches: unit-ticks in which the target changes from one
/// unit to another unit.
fn counts(prev: &[u32], now: &[u32], with: &mut u64, switches: &mut u64) {
    for (&a, &b) in prev.iter().zip(now) {
        if b != NONE {
            *with += 1;
            if a != NONE && a != b {
                *switches += 1;
            }
        }
    }
}

fn mark_stepped(stepped: &mut [bool], moved: &[(u32, u32)]) {
    stepped.iter_mut().for_each(|s| *s = false);
    for &(i, _) in moved {
        stepped[i as usize] = true;
    }
}

/// The direct method of the rule over the whole walk: the targets of every tick.
fn reference(w: &World) -> Vec<Vec<u32>> {
    let mut pop = Population::new(w, 21);
    let mut moved = Vec::new();
    let mut refs = Vec::new();
    let mut r = Vec::new();
    for tick in 0..TICKS {
        pop.walk(w, tick, &mut moved);
        targets::direct(&pop.units, &mut r);
        refs.push(r.clone());
    }
    refs
}

/// The methods that run on one thread: B16, A, B, AB, C, K, KA.
fn single(w: &World, g: Grid, refs: &[Vec<u32>], r: usize) {
    let (wd, ht) = (g.width as i32, g.height as i32);
    let mut pop = Population::new(w, 21);
    let n = pop.units.len();
    let mut moved = Vec::new();
    // Structures, one set per method.
    let mut b16_b = Blocks::new(g.width, g.height, &pop.units);
    let mut a_b = Blocks::new(g.width, g.height, &pop.units);
    let mut a_s = StepSets::new(g.width, g.height, targets::B);
    let mut a_st = vec![false; n];
    let mut b_b = Blocks8::new(g.width, g.height, &pop.units);
    let mut ab_b = Blocks8::new(g.width, g.height, &pop.units);
    let mut ab_s = StepSets::new(g.width, g.height, B8);
    let mut ab_st = vec![false; n];
    let mut c_r = Reach8::new(g.width, g.height, &pop.units);
    let mut k_b = Blocks8::new(g.width, g.height, &pop.units);
    let mut ka_b = Blocks8::new(g.width, g.height, &pop.units);
    let mut ka_s = StepSets::new(g.width, g.height, B8);
    let mut ka_st = vec![false; n];
    let (mut o_b16, mut o_a, mut o_b, mut o_ab, mut o_c, mut o_k, mut o_ka) =
        (vec![NONE; n], Vec::new(), vec![NONE; n], Vec::new(), vec![NONE; n], Vec::new(), Vec::new());
    let mut tl: Vec<Tally> = (0..7).map(|_| Tally::new()).collect();
    let (mut r_with, mut r_sw, mut k_with, mut k_sw, mut k_diff) = (0u64, 0u64, 0u64, 0u64, 0u64);
    let mut prev_r = vec![NONE; n];
    let mut prev_k = vec![NONE; n];
    for tick in 0..TICKS {
        pop.walk(w, tick, &mut moved);
        let units: &[Unit] = &pop.units;
        let first = tick == 0;
        let rf = &refs[tick as usize];

        let t = Instant::now();
        for &(i, _) in &moved {
            b16_b.update(i, &units[i as usize]);
        }
        t2::search16_range(units, &b16_b, wd, ht, 0, n, &mut o_b16);
        tl[0].secs += t.elapsed().as_secs_f64();
        tl[0].searches += n as u64;

        let t = Instant::now();
        for &(i, _) in &moved {
            a_b.update(i, &units[i as usize]);
        }
        a_s.record(units, &moved, g.width);
        mark_stepped(&mut a_st, &moved);
        tl[1].searches += t2::changed16(units, &a_b, &a_s, &a_st, first, wd, ht, &mut o_a) as u64;
        tl[1].secs += t.elapsed().as_secs_f64();

        let t = Instant::now();
        for &(i, old) in &moved {
            b_b.update(i, old, &units[i as usize]);
        }
        t2::search8_range(units, &b_b, wd, ht, 0, n, &mut o_b);
        tl[2].secs += t.elapsed().as_secs_f64();
        tl[2].searches += n as u64;

        let t = Instant::now();
        for &(i, old) in &moved {
            ab_b.update(i, old, &units[i as usize]);
        }
        ab_s.record(units, &moved, g.width);
        mark_stepped(&mut ab_st, &moved);
        tl[3].searches += t2::changed8(units, &ab_b, &ab_s, &ab_st, first, wd, ht, &mut o_ab) as u64;
        tl[3].secs += t.elapsed().as_secs_f64();

        let t = Instant::now();
        for &(i, old) in &moved {
            c_r.update(i, old, &units[i as usize], g.width);
        }
        for (i, o) in o_c.iter_mut().enumerate() {
            *o = c_r.search(units, i);
        }
        tl[4].secs += t.elapsed().as_secs_f64();
        tl[4].searches += n as u64;

        let t = Instant::now();
        for &(i, old) in &moved {
            k_b.update(i, old, &units[i as usize]);
        }
        tl[5].searches += targets_keep::keep(units, &k_b, first, wd, ht, &mut o_k) as u64;
        tl[5].secs += t.elapsed().as_secs_f64();

        let t = Instant::now();
        for &(i, old) in &moved {
            ka_b.update(i, old, &units[i as usize]);
        }
        ka_s.record(units, &moved, g.width);
        mark_stepped(&mut ka_st, &moved);
        tl[6].searches += targets_keep::keep_changed(units, &ka_b, &ka_s, &ka_st, first, wd, ht, &mut o_ka) as u64;
        tl[6].secs += t.elapsed().as_secs_f64();

        // Untimed: comparisons, hashes and counts.
        tl[0].check(&o_b16, rf);
        tl[1].check(&o_a, rf);
        tl[2].check(&o_b, rf);
        tl[3].check(&o_ab, rf);
        tl[4].check(&o_c, rf);
        tl[5].check(&o_k, rf);
        tl[6].check(&o_ka, &o_k);
        counts(&prev_r, rf, &mut r_with, &mut r_sw);
        counts(&prev_k, &o_k, &mut k_with, &mut k_sw);
        k_diff += o_k.iter().zip(rf).filter(|(a, b)| a != b).count() as u64;
        prev_r.copy_from_slice(rf);
        prev_k.copy_from_slice(&o_k);
    }
    for (name, t) in ["B16", "A", "B", "AB", "C", "K", "KA"].iter().zip(&tl) {
        t.print(r, name);
    }
    println!(
        "run {} counts rule_unit_ticks_with_target={} rule_switches={} k_unit_ticks_with_target={} k_switches={} k_differs_from_rule={}",
        r, r_with, r_sw, k_with, k_sw, k_diff
    );
}

// ---------------------------------------------------------------------------------------------
// Method D: parallel jobs over unit ranges, on threads started once per run.

/// What the threads read in one tick. Written by the main thread only while every worker
/// waits for the next tick.
#[derive(Clone, Copy)]
struct Job {
    units: *const Unit,
    n: usize,
    b16: *const Blocks,
    b8: *const Blocks8,
    out: *mut u32,
    wd: i32,
    ht: i32,
}

struct Ctl {
    tick: AtomicU64,
    done: AtomicUsize,
    quit: AtomicBool,
    job: UnsafeCell<Job>,
}
// The job is written only between ticks, when no worker reads it (see `parallel`).
unsafe impl Sync for Ctl {}

/// Waits until `ready` holds: first by spinning, then by giving the processor to other threads.
fn wait<F: Fn() -> bool>(ready: F) {
    let mut s = 0u32;
    while !ready() {
        if s < 1 << 14 {
            std::hint::spin_loop();
            s += 1;
        } else {
            std::thread::yield_now();
        }
    }
}

/// Searches range `idx` of `k` equal ranges of identifiers with the base method (16 for B16,
/// 8 for B).
fn do_range(job: &Job, base: u32, k: usize, idx: usize) {
    let len = job.n.div_ceil(k);
    let lo = (idx * len).min(job.n);
    let hi = (lo + len).min(job.n);
    // Safety: the slices stay valid and unchanged while the threads search, and the ranges of
    // `out` written by the threads do not overlap.
    unsafe {
        let units = std::slice::from_raw_parts(job.units, job.n);
        let out = std::slice::from_raw_parts_mut(job.out.add(lo), hi - lo);
        if base == 16 {
            t2::search16_range(units, &*job.b16, job.wd, job.ht, lo, hi, out);
        } else {
            t2::search8_range(units, &*job.b8, job.wd, job.ht, lo, hi, out);
        }
    }
}

fn parallel(w: &World, g: Grid, refs: &[Vec<u32>], r: usize, base: u32, k: usize) {
    let mut pop = Population::new(w, 21);
    let n = pop.units.len();
    let mut moved = Vec::new();
    let mut b16 = Blocks::new(g.width, g.height, &pop.units);
    let mut b8 = Blocks8::new(g.width, g.height, &pop.units);
    let mut out = vec![NONE; n];
    let mut tally = Tally::new();
    let ctl = Ctl {
        tick: AtomicU64::new(0),
        done: AtomicUsize::new(0),
        quit: AtomicBool::new(false),
        job: UnsafeCell::new(Job { units: std::ptr::null(), n, b16: &b16, b8: &b8, out: out.as_mut_ptr(), wd: g.width as i32, ht: g.height as i32 }),
    };
    std::thread::scope(|s| {
        for idx in 1..k {
            let ctl = &ctl;
            s.spawn(move || {
                let mut seen = 0u64;
                loop {
                    wait(|| ctl.tick.load(Ordering::Acquire) > seen || ctl.quit.load(Ordering::Acquire));
                    if ctl.quit.load(Ordering::Acquire) {
                        break;
                    }
                    seen += 1;
                    let job = unsafe { *ctl.job.get() };
                    do_range(&job, base, k, idx);
                    ctl.done.fetch_add(1, Ordering::Release);
                }
            });
        }
        for tick in 0..TICKS {
            pop.walk(w, tick, &mut moved);
            let t = Instant::now();
            for &(i, old) in &moved {
                let u = &pop.units[i as usize];
                if base == 16 {
                    b16.update(i, u);
                } else {
                    b8.update(i, old, u);
                }
            }
            let job = Job { units: pop.units.as_ptr(), n, b16: &b16, b8: &b8, out: out.as_mut_ptr(), wd: g.width as i32, ht: g.height as i32 };
            unsafe { *ctl.job.get() = job };
            ctl.tick.fetch_add(1, Ordering::Release);
            do_range(&job, base, k, 0);
            wait(|| ctl.done.load(Ordering::Acquire) == k - 1);
            ctl.done.store(0, Ordering::Relaxed);
            tally.secs += t.elapsed().as_secs_f64();
            tally.searches += n as u64;
            tally.check(&out, &refs[tick as usize]);
        }
        ctl.quit.store(true, Ordering::Release);
    });
    tally.print(r, &format!("D-{}x{}", if base == 16 { "B16" } else { "B" }, k));
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let runs: usize = a.get(1).map(|s| s.parse().unwrap()).unwrap_or(5);
    let g = Grid::new(Shape::Hex, SIDE, SIDE);
    let w = terrain::hills(g, levels(), 7);
    for r in 0..runs {
        let refs = reference(&w);
        let mut h = FNV0;
        for t in &refs {
            for &x in t {
                fnv(&mut h, &x.to_le_bytes());
            }
        }
        println!("run {} R hash={:016x}", r, h);
        single(&w, g, &refs, r);
        for base in [16, 8] {
            for k in [1, 2, 4] {
                parallel(&w, g, &refs, r, base, k);
            }
        }
    }
}
