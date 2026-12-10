//! The server of one scripted match: map setup, the scripted players, the
//! command log, snapshots, rewinds (F-SNAP.009 to F-SNAP.019) and the
//! measurements of a restore and a replay.

use crate::params::Params;
use crate::snap::{Full, Store};
use crate::state::{mix, Command, CommandKind, State, Thing, KIND_UNIT, KIND_WORKER, PH_IDLE};
use crate::water::Spring;
use crate::world::World;
use std::time::Instant;

/// Fractions of the map side (in eighths... of 10) at which the players
/// start: the 8 points of a 3 by 3 grid without its centre.
const BASES: [(usize, usize); 8] = [(2, 2), (8, 8), (8, 2), (2, 8), (5, 2), (5, 8), (2, 5), (8, 5)];

/// Times of a carried-out rewind.
#[derive(Clone, Debug, Default)]
pub struct RewindTimes {
    pub player: usize,
    pub from: u64,
    pub to: u64,
    pub snapshot: u64,
    pub restore_ns: u128,
    pub replay_ns: u128,
    pub replayed: u64,
}

/// Running statistics of the ticks that are not replayed.
#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub ticks: u64,
    pub tick_ns: u128,
    pub tick_ns_max: u128,
    pub saves: u64,
    pub save_ns: u128,
    pub save_ns_max: u128,
    pub prune_ns: u128,
    pub prune_ns_max: u128,
    pub replayed: u64,
}

pub struct Server {
    pub p: Params,
    pub st: State,
    pub store: Store,
    /// `command.stored`: every command of the match, ascending stamp.
    pub log: Vec<Command>,
    /// `snapshot.discarded_commands` with the rewind number.
    pub discarded: Vec<(Command, u32)>,
    /// `snapshot.rewinds`
    pub rewinds: Vec<(u64, u64)>,
    /// Rewind ticks used by each player (§15.4; ledger).
    pub used: Vec<u64>,
    /// `command.arrival_count`
    pub arrival: u32,
    /// Changes with each rewind, so that the script gives new commands after it.
    pub timeline: u64,
    pub bases: Vec<(usize, usize)>,
    pub first_id: Vec<u32>,
    pub stats: Stats,
    pub rewind_log: Vec<RewindTimes>,
}

/// Value noise on a grid of spacing `g`: whole numbers 0..=amp, bilinear,
/// integer arithmetic only.
fn noise(seed: u64, x: usize, y: usize, g: usize, amp: u64) -> i64 {
    let gx = x / g;
    let gy = y / g;
    let fx = (x % g) as i64;
    let fy = (y % g) as i64;
    let v = |a: usize, b: usize| (mix(seed, ((a as u64) << 32) | b as u64) % (amp + 1)) as i64;
    let g = g as i64;
    let top = v(gx, gy) * (g - fx) + v(gx + 1, gy) * fx;
    let bot = v(gx, gy + 1) * (g - fx) + v(gx + 1, gy + 1) * fx;
    let s = top * (g - fy) + bot * fy;
    // Round to nearest (F-FIX.004).
    crate::fixed::round_div(s as i128, (g * g) as i128) as i64
}

/// Generates the map of the match (§3.2): ground from value noise, three
/// levels of soil over stone with ore and crystal, lakes up to one level
/// below the middle level, buildings at each start, one spring per player.
pub fn generate(p: &Params) -> (World, Vec<(usize, usize)>, Vec<Spring>) {
    let n = p.side;
    let l = p.level_count;
    let mut w = World::new(n, l);
    let mid = l / 2;
    let water_top = mid - 1;
    for y in 0..n {
        for x in 0..n {
            let c = w.col(x, y);
            let top = (mid as i64 - 3 + noise(p.seed, x, y, 32, 6) + noise(p.seed ^ 0x55, x, y, 8, 2) - 1).clamp(2, l as i64 - 3) as usize;
            let mut solid = 0u16;
            let mut soil = 0u16;
            let mut ore = 0u16;
            let mut crystal = 0u16;
            for k in 0..=top {
                let b = 1u16 << k;
                solid |= b;
                if k + 3 > top {
                    soil |= b;
                } else {
                    let r = mix(p.seed ^ 0xA5A5, (c * l + k) as u64);
                    if r % 400 == 0 {
                        crystal |= b;
                    } else if r % 50 == 0 {
                        ore |= b;
                    }
                }
            }
            w.solid[c] = solid;
            w.soil[c] = soil;
            w.ore[c] = ore;
            w.crystal[c] = crystal;
            let mut water = 0u16;
            for k in (top + 1)..=water_top {
                water |= 1 << k;
            }
            w.water[c] = water;
            let r = mix(p.seed ^ 0x77, c as u64);
            w.fertility[c] = (r % 10) as u16;
            w.timber[c] = ((r >> 8) % 101) as u16;
            w.condition[c] = 0;
        }
    }
    let mut bases = Vec::new();
    let mut springs = Vec::new();
    for pl in 0..p.players {
        let (fx, fy) = BASES[pl % BASES.len()];
        let bx = n * fx / 10;
        let by = n * fy / 10;
        bases.push((bx, by));
        // 12 buildings of 3 by 3 cells, 2 levels high, on the ground.
        for b in 0..12usize {
            let x0 = (bx + (b % 4) * 6).saturating_sub(10).min(n - 3);
            let y0 = (by + (b / 4) * 6).saturating_sub(14).min(n - 3);
            for yy in y0..y0 + 3 {
                for xx in x0..x0 + 3 {
                    let c = w.col(xx, yy);
                    w.water[c] = 0;
                    let h = w.height(c);
                    for k in h..(h + 2).min(l) {
                        w.structure[c] |= 1 << k;
                    }
                }
            }
        }
        let sx = (bx + 12).min(n - 1);
        let sy = (by + 12).min(n - 1);
        let c = w.col(sx, sy);
        let k = w.height(c).min(l - 1);
        springs.push(Spring { col: c, k, per_update: p.spring_per_update, acc: 0, emitted: 0 });
    }
    (w, bases, springs)
}

impl Server {
    /// Match setup (F3) and F-SNAP.005.
    pub fn new(p: Params, keep_old: bool) -> Server {
        let (w, bases, springs) = generate(&p);
        let n = w.n;
        let mut st = State::new(&p, w);
        st.springs = springs;
        for s in st.springs.clone() {
            st.water.touch(&st.w, s.col);
        }
        let one = p.one();
        let half = one / 2;
        let mut first_id = Vec::new();
        for (pl, &(bx, by)) in bases.iter().enumerate() {
            first_id.push(st.sc.next_id);
            for i in 0..p.workers {
                let x = (bx + i % 15).saturating_sub(7).min(n - 1) as i64;
                let y = (by + i / 15).saturating_sub(5).min(n - 1) as i64;
                st.create(Thing {
                    id: 0, owner: pl as u8, kind: KIND_WORKER, soldiers: 0, phase: PH_IDLE, carry: 0, left: 0, depth: 0,
                    hp: 100, x: x * one + half, y: y * one + half, tx: x * one + half, ty: y * one + half,
                    rx: 0, ry: 0, rw: 1, rh: 1, rcur: 0, timer: 0, dump: 0,
                });
            }
            for i in 0..p.units() {
                let x = (bx + (i % 5) * 3).saturating_sub(6).min(n - 1) as i64;
                let y = (by + 12 + (i / 5) * 3).min(n - 1) as i64;
                st.create(Thing {
                    id: 0, owner: pl as u8, kind: KIND_UNIT, soldiers: p.soldiers_max as u8, phase: PH_IDLE, carry: 0, left: 0, depth: 0,
                    hp: 100 * p.soldiers_max as i32, x: x * one + half, y: y * one + half, tx: x * one + half, ty: y * one + half,
                    rx: 0, ry: 0, rw: 1, rh: 1, rcur: 0, timer: 0, dump: 0,
                });
            }
        }
        // The map starts black except what the starting things see (§10.6):
        // one sight step at tick 0, without advancing the tick.
        st.step_sight_only();
        let store = Store::new(&st, keep_old);
        let players = p.players;
        Server {
            p,
            st,
            store,
            log: Vec::new(),
            discarded: Vec::new(),
            rewinds: Vec::new(),
            used: vec![0; players],
            arrival: 0,
            timeline: 0,
            bases,
            first_id,
            stats: Stats::default(),
            rewind_log: Vec::new(),
        }
    }

    /// The scripted players' commands for tick n, in the order of
    /// F-TICK.008: player n mod P first, the others in ascending number.
    pub fn script(&mut self, n: u64) -> Vec<Command> {
        let p = &self.p;
        let players = p.players;
        let first = (n % players as u64) as usize;
        let mut order = vec![first];
        order.extend((0..players).filter(|&q| q != first));
        let side = p.side;
        let seed = mix(p.seed, 0xC0DE ^ self.timeline);
        let mut out = Vec::new();
        for pl in order {
            let (bx, by) = self.bases[pl];
            let fid = self.first_id[pl];
            if (n + pl as u64 * 7) % p.dig_order_ticks == 0 && p.diggers > 0 {
                let k = n / p.dig_order_ticks;
                let worker = fid + (k % p.diggers as u64) as u32;
                let r = mix(seed, n * 16 + pl as u64);
                let spread = 30i64;
                let x = (bx as i64 + (r % 61) as i64 - spread).clamp(1, side as i64 - 8) as u16;
                let y = (by as i64 + ((r >> 8) % 61) as i64 - spread).clamp(1, side as i64 - 8) as u16;
                let w = 2 + ((r >> 16) % 3) as u8;
                let h = 2 + ((r >> 20) % 3) as u8;
                let depth = 1 + ((r >> 24) % 3) as u8;
                let dump = (y as usize * side + (x as usize + w as usize + 1).min(side - 1)) as u32;
                out.push(Command { stamp: n, player: pl as u8, arrival: self.arrival, kind: CommandKind::Dig { worker, x, y, w, h, depth, dump } });
                self.arrival += 1;
            }
            let units = p.units() as u64;
            if (n + pl as u64 * 3) % p.move_order_ticks == 0 && units > 0 {
                let k = n / p.move_order_ticks;
                let unit = fid + p.workers as u32 + (k % units) as u32;
                let r = mix(seed, n * 16 + pl as u64 + 8);
                let (cx, cy, s) = if r % 4 == 0 { (side / 2, side / 2, 40i64) } else { (bx, by, 50i64) };
                let x = (cx as i64 + ((r >> 8) % (2 * s as u64 + 1)) as i64 - s).clamp(0, side as i64 - 1) as u16;
                let y = (cy as i64 + ((r >> 24) % (2 * s as u64 + 1)) as i64 - s).clamp(0, side as i64 - 1) as u16;
                out.push(Command { stamp: n, player: pl as u8, arrival: self.arrival, kind: CommandKind::Move { unit, x, y } });
                self.arrival += 1;
            }
        }
        out
    }

    /// One tick that is not a replayed tick: the commands of the script are
    /// stored (F-TICK.005) and applied; in a snapshot tick a snapshot is
    /// saved (F-SNAP.006) and old ones removed (F-SNAP.007).
    pub fn tick(&mut self) {
        let n = self.st.sc.tick + 1;
        let t0 = Instant::now();
        let cmds = self.script(n);
        self.st.step(&cmds);
        self.log.extend(cmds);
        let mut ns = t0.elapsed().as_nanos();
        if n % self.p.snap_ticks == 0 {
            let s0 = Instant::now();
            self.store.save(&self.st);
            let save = s0.elapsed().as_nanos();
            let s1 = Instant::now();
            self.store.prune(n, self.p.kept_ticks());
            let prune = s1.elapsed().as_nanos();
            self.stats.saves += 1;
            self.stats.save_ns += save;
            self.stats.save_ns_max = self.stats.save_ns_max.max(save);
            self.stats.prune_ns += prune;
            self.stats.prune_ns_max = self.stats.prune_ns_max.max(prune);
            ns += save + prune;
        }
        self.stats.ticks += 1;
        self.stats.tick_ns += ns;
        self.stats.tick_ns_max = self.stats.tick_ns_max.max(ns);
    }

    /// Index of the first stored command with a stamp of at least n.
    fn log_from(&self, n: u64) -> usize {
        self.log.partition_point(|c| c.stamp < n)
    }

    /// Replays ticks up to tick t with the stored commands (F-SNAP.014). No
    /// snapshot is saved and the ledger does not change (F-SNAP.015).
    pub fn replay_to(&mut self, t: u64) -> u64 {
        let mut count = 0;
        let mut i = self.log_from(self.st.sc.tick + 1);
        while self.st.sc.tick < t {
            let n = self.st.sc.tick + 1;
            let j = i + self.log[i..].partition_point(|c| c.stamp <= n);
            let cmds = self.log[i..j].to_vec();
            self.st.step(&cmds);
            i = j;
            count += 1;
        }
        self.stats.replayed += count;
        count
    }

    /// A rewind request of `ticks` by `player` (§15.4), carried out at once
    /// (F-SNAP.009 to F-SNAP.014). Returns None if it is not carried out.
    pub fn rewind(&mut self, player: usize, ticks: u64) -> Option<RewindTimes> {
        let now = self.st.sc.tick;
        if self.used[player] + ticks > self.p.allowance_ticks {
            return None;
        }
        // F-SNAP.010
        let t = now.checked_sub(ticks)?;
        if now - t > self.p.window_ticks {
            return None;
        }
        let j = self.store.find(t)?;
        self.used[player] += ticks;
        // F-SNAP.018
        self.rewinds.push((now, t));
        let number = self.rewinds.len() as u32;
        let t0 = Instant::now();
        // F-SNAP.011, F-SNAP.012
        self.store.rewind_to(j, &mut self.st);
        let restore_ns = t0.elapsed().as_nanos();
        let snapshot = self.st.sc.tick;
        // F-SNAP.013, F-SNAP.019
        let k = self.log_from(t + 1);
        for c in self.log.drain(k..) {
            self.discarded.push((c, number));
        }
        // F-SNAP.014
        let t1 = Instant::now();
        let replayed = self.replay_to(t);
        let replay_ns = t1.elapsed().as_nanos();
        self.timeline += 1;
        let r = RewindTimes { player, from: now, to: t, snapshot, restore_ns, replay_ns, replayed };
        self.rewind_log.push(r.clone());
        Some(r)
    }

    /// Measures a restore and a replay without changing the match: the
    /// reversible state becomes the state of the last snapshot at or before
    /// now - depth (forward or backward), then `replay` ticks are replayed,
    /// then the state of now is installed again. Call only directly after a
    /// snapshot tick, when the last snapshot holds the state of now.
    /// Returns (restore ns, replay ns, snapshot tick, replayed ticks).
    pub fn probe(&mut self, depth: u64, backward: bool, replay: u64) -> (u128, u128, u64, u64) {
        let now = self.st.sc.tick;
        assert_eq!(self.store.shadow.tick, now, "probe only directly after a snapshot tick");
        let t = now.saturating_sub(depth);
        let j = self.store.find(t).expect("snapshot kept");
        let t0 = Instant::now();
        if backward {
            self.store.restore_backward(j, &mut self.st);
        } else {
            self.store.restore_forward(j, &mut self.st);
        }
        let restore_ns = t0.elapsed().as_nanos();
        let snap = self.st.sc.tick;
        let target = (snap + replay).min(now);
        let saved = self.stats.replayed;
        let t1 = Instant::now();
        let replayed = self.replay_to(target);
        let replay_ns = t1.elapsed().as_nanos();
        self.stats.replayed = saved;
        self.store.shadow.install(&mut self.st);
        (restore_ns, replay_ns, snap, replayed)
    }

    /// Bytes of the command log and of the discarded commands.
    pub fn log_bytes(&self) -> (u64, u64) {
        (
            (self.log.capacity() * std::mem::size_of::<Command>()) as u64,
            (self.discarded.capacity() * std::mem::size_of::<(Command, u32)>()) as u64,
        )
    }

    /// The state of the last snapshot (for tests).
    pub fn last_snapshot(&self) -> &Full {
        &self.store.shadow
    }
}

/// Resident and peak memory of this process in bytes (VmRSS, VmHWM of
/// /proc/self/status).
pub fn process_memory() -> (u64, u64) {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let get = |k: &str| {
        s.lines()
            .find(|l| l.starts_with(k))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0)
            * 1024
    };
    (get("VmRSS:"), get("VmHWM:"))
}
