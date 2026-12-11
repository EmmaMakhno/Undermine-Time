//! Reads the rule values from `spec/params.toml` and the values of the
//! prototype from `prototypes/PP2-05/proto.toml`. No rule value is typed
//! into code (CLAUDE.md, rules of work 5). The reader is the one of
//! `prototypes/PP2-03/src/params.rs`.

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
    /// param:sim.number.bit_count: bits of a whole number on the wire (N-PROTO.003 (a)).
    pub number_bits: u32,
    /// param:protocol.list.depth_max (N-PROTO.005 (i)).
    pub list_depth_max: i64,
    /// param:soil.pile.slope_max, param:soil.pile.diagonal_slope_max
    pub slope_max: i64,
    pub diagonal_slope_max: i64,
    /// param:soil.slide.tick_count_max
    pub slides_per_update: usize,
    /// Base sight radius of a worker, fixed-point: param:sight.worker.radius.
    pub sight_worker: i64,
    /// Range of a soldier unit of n soldiers, fixed-point:
    /// param:unit.range.base + n * param:unit.range.per_soldier (§10.2);
    /// its sight adds param:sight.soldier.range_offset (§10.6).
    pub range_base: i64,
    pub range_per_soldier: i64,
    pub sight_offset: i64,
    /// param:unit.move.speed per tick, fixed-point cells (F-TICK.028).
    pub move_per_tick: i64,
    /// param:unit.size.soldiers_max
    pub soldiers_max: usize,
    /// param:population.player.target (§9.2)
    pub population: usize,
    /// param:soldier.base.hit_points, param:worker.unit.hit_points
    pub soldier_hp: i64,
    pub worker_hp: i64,
    /// Damage of one soldier in one hit: param:soldier.base.damage_rate times
    /// param:soldier.hit.interval, rounded by F-FIX.004.
    pub damage_per_hit: i64,
    /// param:soldier.hit.interval in ticks (F-TICK.003 (a)).
    pub hit_ticks: u64,
    // Values of the prototype (proto.toml).
    pub seed: u64,
    pub workers: usize,
    pub unit_sizes: Vec<usize>,
    pub warmup_ticks: u64,
    pub measure_ticks: u64,
    pub dig_ticks: u64,
    pub river_width: usize,
    /// Spring inflow and drain outflow per update, fixed-point cubes (F-TICK.028).
    pub river_per_update: i64,
    pub reservoir_side: usize,
    pub reservoir_break_tick: u64,
    pub army_radius: usize,
    pub retarget_ticks: u64,
    pub search_radius: usize,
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

/// F-TICK.003 (a): a duration in seconds converted to ticks, rounded up
/// (F-FIX.007).
fn ticks_of(text: &str, rate: i64) -> u64 {
    let (num, den) = decimal(text);
    let prod = num * rate as i128;
    ((prod + den - 1) / den).max(0) as u64
}

impl Params {
    /// Loads both files from the repository that holds this crate.
    pub fn load() -> Params {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let spec = std::fs::read_to_string(format!("{root}/spec/params.toml")).expect("read spec/params.toml");
        let proto = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/proto.toml")).expect("read proto.toml");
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
        let fx = |m: &BTreeMap<String, String>, k: &str| fixed::parse_decimal(get(m, k), frac).unwrap_or_else(|e| panic!("{k}: {e}"));
        // F-TICK.028: rate per second to amount per tick or per update.
        let per = |raw: i64, ticks: i64| fixed::limit(fixed::round_div(raw as i128 * ticks as i128, rate as i128));
        let hit_ticks = ticks_of(get(&s, "soldier.hit.interval"), rate);
        let damage_per_hit = fixed::round_div(whole(&s, "soldier.base.damage_rate") as i128 * hit_ticks as i128, rate as i128) as i64;
        let unit_sizes = get(&p, "proto.army.unit_sizes")
            .split(',')
            .map(|v| v.trim().parse::<usize>().expect("unit size"))
            .collect();
        Params {
            level_count,
            side: whole(&s, "map.size.side_max") as usize,
            players: whole(&s, "match.player.count_max") as usize,
            tick_rate: rate,
            interval,
            frac,
            number_bits: whole(&s, "sim.number.bit_count") as u32,
            list_depth_max: whole(&s, "protocol.list.depth_max"),
            slope_max: whole(&s, "soil.pile.slope_max"),
            diagonal_slope_max: whole(&s, "soil.pile.diagonal_slope_max"),
            slides_per_update: whole(&s, "soil.slide.tick_count_max") as usize,
            sight_worker: fx(&s, "sight.worker.radius"),
            range_base: fx(&s, "unit.range.base"),
            range_per_soldier: fx(&s, "unit.range.per_soldier"),
            sight_offset: fx(&s, "sight.soldier.range_offset"),
            move_per_tick: per(fx(&s, "unit.move.speed"), 1),
            soldiers_max: whole(&s, "unit.size.soldiers_max") as usize,
            population: whole(&s, "population.player.target") as usize,
            soldier_hp: whole(&s, "soldier.base.hit_points"),
            worker_hp: whole(&s, "worker.unit.hit_points"),
            damage_per_hit,
            hit_ticks,
            seed: whole(&p, "proto.map.seed") as u64,
            workers: whole(&p, "proto.player.workers") as usize,
            unit_sizes,
            warmup_ticks: ticks_of(get(&p, "proto.run.warmup_time"), rate),
            measure_ticks: ticks_of(get(&p, "proto.run.measure_time"), rate),
            dig_ticks: ticks_of(get(&p, "proto.excavation.cube_time"), rate),
            river_width: whole(&p, "proto.river.width") as usize,
            river_per_update: per(fx(&p, "proto.river.flow"), interval as i64),
            reservoir_side: whole(&p, "proto.reservoir.side") as usize,
            reservoir_break_tick: ticks_of(get(&p, "proto.reservoir.break_time"), rate),
            army_radius: whole(&p, "proto.army.start_radius") as usize,
            retarget_ticks: ticks_of(get(&p, "proto.army.retarget_interval"), rate),
            search_radius: whole(&p, "proto.army.search_radius") as usize,
        }
    }

    /// The fixed-point number 1.
    pub fn one(&self) -> i64 {
        fixed::from_int(1, self.frac)
    }

    /// Sizes of the soldier units of one player: the population target minus
    /// the workers, split into units by the repeated pattern of
    /// `proto.army.unit_sizes`; the last unit takes the rest.
    pub fn army(&self) -> Vec<usize> {
        let mut left = self.population.saturating_sub(self.workers);
        let mut v = Vec::new();
        let mut i = 0;
        while left > 0 {
            let s = self.unit_sizes[i % self.unit_sizes.len()].clamp(1, self.soldiers_max).min(left);
            v.push(s);
            left -= s;
            i += 1;
        }
        v
    }

    /// Range of a unit of n soldiers, fixed-point (§10.2).
    pub fn range(&self, n: usize) -> i64 {
        self.range_base + self.range_per_soldier * n as i64
    }
}
