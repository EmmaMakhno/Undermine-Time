//! The scripted match of the measurement and its report. Floating point is
//! used here only to print times and sizes.

use crate::params::Params;
use crate::server::{process_memory, Server};
use crate::state::{table_name, FOG_TABLES};
use std::io::Write;
use std::time::Instant;

/// Options of one match run.
#[derive(Clone, Debug)]
pub struct Options {
    /// Difference snapshots also hold old values (backward restore).
    pub keep_old: bool,
    /// Carry out the scripted rewinds.
    pub rewinds: bool,
    /// Measure restores and replays at the end.
    pub probes: bool,
}

fn mib(b: u64) -> String {
    format!("{:.1}", b as f64 / (1024.0 * 1024.0))
}

fn ms(ns: u128) -> String {
    format!("{:.3}", ns as f64 / 1e6)
}

/// Prints the memory of the match: each part in MiB, then the process.
pub fn memory_lines(s: &Server, label: &str, out: &mut dyn Write) {
    let state = s.st.bytes();
    let (base, new, old, shadow) = s.store.bytes();
    let (log, disc) = s.log_bytes();
    let (rss, hwm) = process_memory();
    let fog_tables = s.p.players * FOG_TABLES.len();
    let cells = (s.p.side * s.p.side) as u64;
    let fog_bytes = fog_tables as u64 * cells * 2;
    let _ = writeln!(
        out,
        "memory {label} sim_tick={} computed_ticks={} snapshots={} state_MiB={} of_which_map_states_MiB={} full_snapshot_MiB={} diffs_new_MiB={} diffs_old_MiB={} shadow_MiB={} command_log_MiB={} commands={} discarded_MiB={} sum_MiB={} rss_MiB={} peak_rss_MiB={}",
        s.st.sc.tick,
        s.stats.ticks + s.stats.replayed,
        s.store.len(),
        mib(state),
        mib(fog_bytes),
        mib(base),
        mib(new),
        mib(old),
        mib(shadow),
        mib(log),
        s.log.len(),
        mib(disc),
        mib(state + base + new + old + shadow + log + disc),
        mib(rss),
        mib(hwm)
    );
}

/// Bytes of the new values of the difference snapshots, by kind of value.
pub fn diff_breakdown(s: &Server, out: &mut dyn Write) {
    let players = s.p.players;
    let mut groups: std::collections::BTreeMap<String, (u64, u64)> = Default::default();
    let mut things = 0u64;
    let mut other = 0u64;
    for d in &s.store.diffs {
        for td in &d.tables {
            let name = table_name(players, td.table as usize);
            let key = match name.split_once('.') {
                Some(("fog", rest)) => format!("fog.{}", rest.split_once('.').map(|x| x.1).unwrap_or(rest)),
                _ => name,
            };
            let e = groups.entry(key).or_default();
            e.0 += td.cells.len() as u64;
            e.1 += (td.cells.capacity() * 4 + td.new.capacity() * 2) as u64;
        }
        things += (d.things.capacity() * std::mem::size_of::<crate::state::Thing>()) as u64;
        other += d.water_pending.as_ref().map_or(0, |v| v.capacity() as u64 * 4) + d.soil_queue.as_ref().map_or(0, |v| v.capacity() as u64 * 4);
    }
    let n = s.store.diffs.len().max(1) as u64;
    for (k, (entries, bytes)) in groups {
        let _ = writeln!(out, "diff_part {k} entries_per_snapshot={} MiB_all={}", entries / n, mib(bytes));
    }
    let _ = writeln!(out, "diff_part things MiB_all={}", mib(things));
    let _ = writeln!(out, "diff_part lists MiB_all={}", mib(other));
    // Variant: the newest 60 snapshots only (PLAN.md risk RT-03 counts 60).
    let k = 60.min(s.store.diffs.len());
    let last: u64 = s.store.diffs.iter().rev().take(k).map(|d| d.bytes_new()).sum();
    let all: u64 = s.store.diffs.iter().map(|d| d.bytes_new()).sum();
    let _ = writeln!(out, "diffs_newest_{k}_new_MiB={} diffs_all_{}_new_MiB={}", mib(last), s.store.diffs.len(), mib(all));
}

/// Runs the scripted match and prints the report lines.
pub fn run_match(p: Params, o: &Options, out: &mut dyn Write) -> Server {
    let wall = Instant::now();
    let t_setup = Instant::now();
    let mut s = Server::new(p, o.keep_old);
    let setup_ns = t_setup.elapsed().as_nanos();
    let p = s.p.clone();
    let _ = writeln!(
        out,
        "setup side={} levels={} players={} things={} snapshot_interval_ticks={} kept_ticks={} window_ticks={} allowance_ticks={} match_ticks={} keep_old={} setup_ms={}",
        p.side,
        p.level_count,
        p.players,
        s.st.things.len(),
        p.snap_ticks,
        p.kept_ticks(),
        p.window_ticks,
        p.allowance_ticks,
        p.match_ticks,
        o.keep_old,
        ms(setup_ns)
    );
    let start_soil = s.st.soil_now();
    let start_water = s.st.w.water_total();
    let r1_at = p.match_ticks / 3 + 137;
    let chain_at = p.match_ticks * 25 / 36 + 77;
    let mut r1_done = false;
    let mut chain_done = false;
    let mark = (p.match_ticks / 3).max(1);
    while s.st.sc.tick < p.match_ticks {
        s.tick();
        let n = s.st.sc.tick;
        if n % mark == 0 {
            memory_lines(&s, &format!("at_tick_{n}"), out);
            let _ = out.flush();
        }
        if o.rewinds && !r1_done && n == r1_at {
            r1_done = true;
            if let Some(r) = s.rewind(0, p.allowance_ticks) {
                let _ = writeln!(out, "rewind player={} from={} to={} snapshot={} restore_ms={} replayed_ticks={} replay_ms={}", r.player, r.from, r.to, r.snapshot, ms(r.restore_ns), r.replayed, ms(r.replay_ns));
            }
        }
        if o.rewinds && r1_done && !chain_done && n == chain_at {
            chain_done = true;
            for pl in 1..p.players {
                if let Some(r) = s.rewind(pl, p.allowance_ticks) {
                    let _ = writeln!(out, "rewind player={} from={} to={} snapshot={} restore_ms={} replayed_ticks={} replay_ms={}", r.player, r.from, r.to, r.snapshot, ms(r.restore_ns), r.replayed, ms(r.replay_ns));
                }
            }
        }
    }
    let st = &s.stats;
    let _ = writeln!(
        out,
        "ticks computed={} replayed={} mean_tick_ms={} max_tick_ms={} snapshots_saved={} mean_save_ms={} max_save_ms={} mean_prune_ms={} max_prune_ms={}",
        st.ticks,
        st.replayed,
        ms(st.tick_ns / st.ticks.max(1) as u128),
        ms(st.tick_ns_max),
        st.saves,
        ms(st.save_ns / st.saves.max(1) as u128),
        ms(st.save_ns_max),
        ms(st.prune_ns / st.saves.max(1) as u128),
        ms(st.prune_ns_max)
    );
    let all = (st.ticks + st.replayed).max(1) as u128;
    let _ = writeln!(
        out,
        "steps mean_ms_per_tick commands_and_things={} water_and_soil={} sight={}",
        ms(s.st.step_ns[0] / all),
        ms(s.st.step_ns[1] / all),
        ms(s.st.step_ns[2] / all)
    );
    let _ = writeln!(
        out,
        "volumes soil_start={} soil_now={} soil_dug={} soil_put={} rock_mined={} water_start={} water_now={} spring_water={} things_digging={}",
        start_soil,
        s.st.soil_now(),
        s.st.sc.soil_dug,
        s.st.sc.soil_put,
        s.st.sc.rock_mined,
        start_water,
        s.st.w.water_total(),
        s.st.water_emitted(),
        s.st.things.iter().filter(|t| t.phase != crate::state::PH_IDLE).count()
    );
    memory_lines(&s, "end", out);
    diff_breakdown(&s, out);
    let _ = writeln!(out, "wall_match_s={:.1}", wall.elapsed().as_secs_f64());
    let _ = out.flush();
    if o.probes {
        let rate = p.tick_rate as u64;
        let replay = p.snap_ticks - 1;
        let h0 = s.st.hash();
        for &secs in &[10u64, 60, 300, 600, 1200, 2400, 3600, 4800] {
            let depth = secs * rate;
            if depth > s.st.sc.tick || depth > p.kept_ticks() {
                continue;
            }
            for backward in [false, true] {
                if backward && !o.keep_old {
                    continue;
                }
                for rep in 0..p.probe_repeats {
                    let (r, q, snap, n) = s.probe(depth, backward, replay);
                    let _ = writeln!(
                        out,
                        "probe depth_s={secs} method={} rep={rep} snapshot={snap} restore_ms={} replayed_ticks={n} replay_ms={} total_ms={}",
                        if backward { "backward" } else { "forward" },
                        ms(r),
                        ms(q),
                        ms(r + q)
                    );
                    let _ = out.flush();
                }
            }
        }
        let h1 = s.st.hash();
        let _ = writeln!(out, "probe_state_unchanged={}", h0 == h1);
        memory_lines(&s, "after_probes", out);
    }
    let _ = writeln!(out, "wall_total_s={:.1}", wall.elapsed().as_secs_f64());
    s
}
