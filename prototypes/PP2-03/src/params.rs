//! Reads the rule values from `spec/params.toml` and the values of the
//! prototype from `prototypes/PP2-03/proto.toml`. No rule value is typed
//! into code (CLAUDE.md, rules of work 5).

use crate::fixed;
use std::collections::BTreeMap;

/// Values used by the prototype.
#[derive(Clone, Debug)]
pub struct Params {
    /// Count of levels: param:terrain.level.max - param:terrain.level.min + 1.
    pub level_count: usize,
    /// Cells on each side of the map: param:map.size.side_max (largest map, §3.2).
    pub side: usize,
    /// Players: param:match.player.count_max.
    pub players: usize,
    /// param:sim.tick.rate
    pub tick_rate: i64,
    /// param:sim.slow_update.interval
    pub interval: u64,
    /// param:sim.fixed.fraction_bit_count
    pub frac: u32,
    /// param:soil.pile.slope_max, param:soil.pile.diagonal_slope_max
    pub slope_max: i64,
    pub diagonal_slope_max: i64,
    /// param:soil.slide.tick_count_max
    pub slides_per_update: usize,
    /// Snapshot interval in ticks: param:snapshot.save.interval by F-TICK.003 (a).
    pub snap_ticks: u64,
    /// Window of one player in ticks: param:snapshot.keep.window_time by F-TICK.003 (a).
    pub window_ticks: u64,
    /// param:rewind.player.allowance_time in ticks.
    pub allowance_ticks: u64,
    /// Base sight radius of a worker, fixed-point: param:sight.worker.radius.
    pub sight_worker: i64,
    /// Sight radius of a soldier unit of n soldiers, fixed-point, is
    /// param:unit.range.base + n * param:unit.range.per_soldier + param:sight.soldier.range_offset (§10.6).
    pub range_base: i64,
    pub range_per_soldier: i64,
    pub sight_offset: i64,
    /// param:unit.move.speed per tick, fixed-point cells (F-TICK.028).
    pub move_per_tick: i64,
    /// param:unit.size.soldiers_max
    pub soldiers_max: usize,
    /// param:population.player.target
    pub population: usize,
    /// Prototype values (proto.toml).
    pub match_ticks: u64,
    pub seed: u64,
    pub workers: usize,
    pub diggers: usize,
    pub dig_ticks: u64,
    pub dig_order_ticks: u64,
    pub move_order_ticks: u64,
    /// Spring inflow per update, fixed-point cubes (F-TICK.028).
    pub spring_per_update: i64,
    pub probe_repeats: usize,
}

/// Reads `value = "..."` of every `[section]` of a file in the format of
/// `spec/params.toml`.
pub fn read_values(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut section = String::new();
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') && l.ends_with(']') {
            section = l[1..l.len() - 1].to_string();
        } else if let Some(rest) = l.strip_prefix("value") {
            let rest = rest.trim_start();
            if let Some(rest) = rest.strip_prefix('=') {
                let v = rest.trim().trim_matches('"').to_string();
                out.insert(section.clone(), v);
            }
        }
    }
    out
}

fn get<'a>(m: &'a BTreeMap<String, String>, k: &str) -> &'a str {
    m.get(k).unwrap_or_else(|| panic!("parameter {k} has no value")).as_str()
}

fn whole(m: &BTreeMap<String, String>, k: &str) -> i64 {
    get(m, k).parse::<i64>().unwrap_or_else(|_| panic!("parameter {k} is not a whole number"))
}

/// Exact value of a decimal text as numerator and denominator.
fn decimal(text: &str) -> (i128, i128) {
    let t = text.trim();
    let (ip, fp) = t.split_once('.').unwrap_or((t, ""));
    let digits = format!("{ip}{fp}");
    let num: i128 = digits.parse().unwrap_or_else(|_| panic!("not a decimal: {text}"));
    (num, 10i128.pow(fp.len() as u32))
}

/// F-TICK.003 (a): a duration formed from one parameter, in seconds times
/// `unit_s`, converted to ticks and rounded up (F-FIX.007).
fn ticks_of(text: &str, unit_s: i128, rate: i64) -> u64 {
    let (num, den) = decimal(text);
    let prod = num * unit_s * rate as i128;
    ((prod + den - 1) / den).max(0) as u64
}

impl Params {
    /// Loads both files from the repository that holds this crate.
    pub fn load() -> Params {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let spec = std::fs::read_to_string(format!("{root}/spec/params.toml"))
            .expect("read spec/params.toml");
        let proto = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/proto.toml"))
            .expect("read proto.toml");
        Params::from_texts(&spec, &proto)
    }

    pub fn from_texts(spec: &str, proto: &str) -> Params {
        let s = read_values(spec);
        let p = read_values(proto);
        let frac = whole(&s, "sim.fixed.fraction_bit_count") as u32;
        let level_count = (whole(&s, "terrain.level.max") - whole(&s, "terrain.level.min") + 1) as usize;
        assert!(level_count <= 16, "a column is held in 16 bits");
        let rate = whole(&s, "sim.tick.rate");
        let interval = whole(&s, "sim.slow_update.interval") as u64;
        let fx = |m: &BTreeMap<String, String>, k: &str| {
            fixed::parse_decimal(get(m, k), frac).unwrap_or_else(|e| panic!("{k}: {e}"))
        };
        // F-TICK.028: rate per second to amount per tick or per update.
        let per = |raw: i64, ticks: i64| fixed::limit(fixed::round_div(raw as i128 * ticks as i128, rate as i128));
        Params {
            level_count,
            side: whole(&s, "map.size.side_max") as usize,
            players: whole(&s, "match.player.count_max") as usize,
            tick_rate: rate,
            interval,
            frac,
            slope_max: whole(&s, "soil.pile.slope_max"),
            diagonal_slope_max: whole(&s, "soil.pile.diagonal_slope_max"),
            slides_per_update: whole(&s, "soil.slide.tick_count_max") as usize,
            snap_ticks: ticks_of(get(&s, "snapshot.save.interval"), 1, rate),
            window_ticks: ticks_of(get(&s, "snapshot.keep.window_time"), 60, rate),
            allowance_ticks: ticks_of(get(&s, "rewind.player.allowance_time"), 60, rate),
            sight_worker: fx(&s, "sight.worker.radius"),
            range_base: fx(&s, "unit.range.base"),
            range_per_soldier: fx(&s, "unit.range.per_soldier"),
            sight_offset: fx(&s, "sight.soldier.range_offset"),
            move_per_tick: per(fx(&s, "unit.move.speed"), 1),
            soldiers_max: whole(&s, "unit.size.soldiers_max") as usize,
            population: whole(&s, "population.player.target") as usize,
            match_ticks: ticks_of(get(&p, "proto.match.time"), 60, rate),
            seed: whole(&p, "proto.map.seed") as u64,
            workers: whole(&p, "proto.player.workers") as usize,
            diggers: whole(&p, "proto.player.diggers") as usize,
            dig_ticks: ticks_of(get(&p, "proto.excavation.cube_time"), 1, rate),
            dig_order_ticks: ticks_of(get(&p, "proto.order.dig_interval"), 1, rate),
            move_order_ticks: ticks_of(get(&p, "proto.order.move_interval"), 1, rate),
            spring_per_update: per(fx(&p, "proto.spring.inflow"), interval as i64),
            probe_repeats: whole(&p, "proto.probe.repeats") as usize,
        }
    }

    /// The fixed-point number 1.
    pub fn one(&self) -> i64 {
        fixed::from_int(1, self.frac)
    }

    /// Soldier units of one player: the population target minus the workers,
    /// in units of param:unit.size.soldiers_max.
    pub fn units(&self) -> usize {
        self.population.saturating_sub(self.workers) / self.soldiers_max
    }

    /// Things of one player.
    pub fn things_per_player(&self) -> usize {
        self.workers + self.units()
    }

    /// Kept ticks of F-SNAP.007: the window times the count of players.
    pub fn kept_ticks(&self) -> u64 {
        self.window_ticks.saturating_mul(self.players as u64)
    }
}
