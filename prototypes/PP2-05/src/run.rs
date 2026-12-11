//! One run of the scripted fight: the views of every player in every tick,
//! their sizes and the time to build them. Floating point appears only here,
//! to print sizes and times; no rule uses it (§19.4).

use crate::params::Params;
use crate::state::State;
use crate::view::{encode_var, zrle, Builder, Header};
use std::io::Write;
use std::time::Instant;

#[derive(Clone, Debug)]
pub struct Options {
    /// Terrain, water and visibility entries every this many ticks.
    pub batch: u64,
    /// Things carry their movement target (question PP2-05-Q2).
    pub motion: bool,
}

/// Nearest-rank percentile q (in percent) of a list of whole numbers.
pub fn percentile(v: &[u64], q: u64) -> u64 {
    if v.is_empty() {
        return 0;
    }
    let mut s = v.to_vec();
    s.sort_unstable();
    let rank = (q as usize * s.len()).div_ceil(100).max(1);
    s[rank - 1]
}

/// Bytes per tick to the sums of each whole second (param:sim.tick.rate
/// consecutive ticks; an incomplete last second is left out).
pub fn per_second(v: &[u64], rate: usize) -> Vec<u64> {
    v.chunks_exact(rate).map(|c| c.iter().sum()).collect()
}

/// Per player and encoding: bytes of each measured tick.
pub struct Sizes {
    pub n1: Vec<Vec<u64>>,
    pub zrle: Vec<Vec<u64>>,
    pub var: Vec<Vec<u64>>,
    pub entries: Vec<[u64; 8]>,
    pub things_seen: Vec<u64>,
    pub things_seen_max: Vec<u64>,
    pub cols_seen: Vec<u64>,
    pub first_view: Vec<u64>,
    /// Time to build and encode the 8 views of each measured tick (ns).
    pub build_ns: Vec<u64>,
    pub zrle_ns: u128,
    pub var_ns: u128,
    /// `thing_motion` entries of the measured ticks, all players: all, with
    /// the target shortened to the player's sight, held at the position.
    pub motion_count: [u64; 3],
}

/// Runs the fight and returns the sizes of the views. The views of the
/// warm-up ticks are built (the copies of the clients need them) but not
/// counted.
pub fn run(p: &Params, o: &Options) -> (State, Sizes) {
    let mut st = State::new(p);
    let mut b = Builder::new(&st, o.batch, o.motion);
    let players = p.players;
    let mut sz = Sizes {
        n1: vec![Vec::new(); players],
        zrle: vec![Vec::new(); players],
        var: vec![Vec::new(); players],
        entries: vec![[0; 8]; players],
        things_seen: vec![0; players],
        things_seen_max: vec![0; players],
        cols_seen: vec![0; players],
        first_view: vec![0; players],
        build_ns: Vec::new(),
        zrle_ns: 0,
        var_ns: 0,
        motion_count: [0; 3],
    };
    // N-SERVER.014: one view directly after the seat table is set.
    for pl in 0..players {
        b.build(&st, pl, true);
        sz.first_view[pl] = b.bytes.len() as u64;
    }
    let total = p.warmup_ticks + p.measure_ticks;
    let mut zbuf = Vec::new();
    let mut vbuf = Vec::new();
    let mut all_bytes: Vec<Vec<u8>> = vec![Vec::new(); players];
    let mut all_entries: Vec<Vec<crate::view::Entry>> = vec![Vec::new(); players];
    for _ in 0..total {
        st.step();
        let measured = st.tick > p.warmup_ticks;
        // The timed part: the 8 views of the tick, built and encoded as N1
        // states. The copies are kept for the other encodings after it.
        let t0 = Instant::now();
        for pl in 0..players {
            b.build(&st, pl, false);
            std::mem::swap(&mut all_bytes[pl], &mut b.bytes);
            std::mem::swap(&mut all_entries[pl], &mut b.entries);
        }
        let dt = t0.elapsed().as_nanos() as u64;
        if !measured {
            b.motion_count = [0; 3];
            continue;
        }
        sz.build_ns.push(dt);
        for pl in 0..players {
            let h = Header { tick: st.tick as i64, rewinds: 0, player: pl as i64 };
            zbuf.clear();
            let t1 = Instant::now();
            zrle(&all_bytes[pl], &mut zbuf);
            let t2 = Instant::now();
            vbuf.clear();
            encode_var(&h, &all_entries[pl], &mut vbuf);
            let t3 = Instant::now();
            sz.zrle_ns += (t2 - t1).as_nanos();
            sz.var_ns += (t3 - t2).as_nanos();
            sz.n1[pl].push(all_bytes[pl].len() as u64);
            sz.zrle[pl].push(zbuf.len() as u64);
            sz.var[pl].push(vbuf.len() as u64);
            for e in &all_entries[pl] {
                sz.entries[pl][e.kind()] += 1;
            }
            let seen = st.things.iter().filter(|t| st.sees(pl, t)).count() as u64;
            sz.things_seen[pl] += seen;
            sz.things_seen_max[pl] = sz.things_seen_max[pl].max(seen);
            sz.cols_seen[pl] += st.vis_list[pl].len() as u64;
        }
    }
    sz.motion_count = b.motion_count;
    (st, sz)
}

fn kbit(bytes: u64) -> f64 {
    bytes as f64 * 8.0 / 1000.0
}

fn mean(v: &[u64]) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<u64>() as f64 / v.len() as f64
    }
}

/// Prints the report lines of one run.
pub fn report(p: &Params, o: &Options, st: &State, sz: &Sizes, out: &mut impl Write) {
    let rate = p.tick_rate as usize;
    let army = p.army();
    writeln!(
        out,
        "# run side={} players={} workers={} units={} things={} batch={} motion={} unit_sizes={:?} warmup_ticks={} measure_ticks={} whole_bytes={}",
        p.side,
        p.players,
        p.workers,
        army.len(),
        p.workers + army.len(),
        o.batch,
        o.motion as u8,
        p.unit_sizes,
        p.warmup_ticks,
        p.measure_ticks,
        p.number_bits / 8
    )
    .unwrap();
    writeln!(out, "player,encoding,tick_mean_B,tick_p95_B,tick_max_B,second_mean_kbit,second_p95_kbit,second_max_kbit").unwrap();
    for pl in 0..p.players {
        for (name, v) in [("n1", &sz.n1[pl]), ("n1-zrle", &sz.zrle[pl]), ("var-delta", &sz.var[pl])] {
            let s = per_second(v, rate);
            writeln!(
                out,
                "{},{},{:.1},{},{},{:.1},{:.1},{:.1}",
                pl,
                name,
                mean(v),
                percentile(v, 95),
                v.iter().max().copied().unwrap_or(0),
                kbit(1) * mean(&s),
                kbit(percentile(&s, 95)),
                kbit(s.iter().max().copied().unwrap_or(0))
            )
            .unwrap();
        }
    }
    let ticks = sz.build_ns.len().max(1) as f64;
    writeln!(out, "player,entries_per_tick:thing_new,thing_move,thing_hp,thing_gone,terrain,water,visible,thing_motion,things_seen_mean,things_seen_max,columns_seen_mean,first_view_B").unwrap();
    for pl in 0..p.players {
        let e = sz.entries[pl];
        write!(out, "{pl}").unwrap();
        for k in e {
            write!(out, ",{:.2}", k as f64 / ticks).unwrap();
        }
        writeln!(out, ",{:.1},{},{:.1},{}", sz.things_seen[pl] as f64 / ticks, sz.things_seen_max[pl], sz.cols_seen[pl] as f64 / ticks, sz.first_view[pl]).unwrap();
    }
    let b = &sz.build_ns;
    let ms = |ns: f64| ns / 1e6;
    writeln!(
        out,
        "build8_ms mean={:.4} p95={:.4} max={:.4}",
        ms(mean(b)),
        ms(percentile(b, 95) as f64),
        ms(b.iter().max().copied().unwrap_or(0) as f64)
    )
    .unwrap();
    let all_ticks = (p.warmup_ticks + p.measure_ticks) as f64;
    writeln!(
        out,
        "other_ms_per_tick zrle8={:.4} var8={:.4} things_fight={:.4} water_soil={:.4} sight={:.4}",
        ms(sz.zrle_ns as f64 / ticks),
        ms(sz.var_ns as f64 / ticks),
        ms(st.step_ns[0] as f64 / all_ticks),
        ms(st.step_ns[1] as f64 / all_ticks),
        ms(st.step_ns[2] as f64 / all_ticks)
    )
    .unwrap();
    writeln!(
        out,
        "counts things_destroyed={} cubes_dug={} water_cubes_moved={} drain_removed={} spring_emitted={} motion_entries={} motion_target_shortened={} motion_target_held={}",
        st.destroyed,
        st.cubes_dug,
        st.water_moved,
        st.drains.iter().map(|d| d.removed).sum::<u64>(),
        st.springs.iter().map(|s| s.emitted).sum::<u64>(),
        sz.motion_count[0],
        sz.motion_count[1],
        sz.motion_count[2]
    )
    .unwrap();
}
