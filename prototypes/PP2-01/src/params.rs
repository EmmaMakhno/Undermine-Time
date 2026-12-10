//! Reads the rule values from `spec/params.toml` and the prototype values
//! from `prototypes/PP2-01/proto.toml`. No rule value is typed into code
//! (CLAUDE.md, rules of work 5).

use crate::fixed;
use std::collections::BTreeMap;

/// Values used by the prototype.
#[derive(Clone, Debug)]
pub struct Params {
    /// param:terrain.level.min
    pub level_min: i64,
    /// param:terrain.level.max
    pub level_max: i64,
    /// Count of levels, formula of terrain.level.count.
    pub level_count: usize,
    /// param:map.size.side_min
    pub map_side_min: usize,
    /// param:map.size.side_max
    pub map_side_max: usize,
    /// param:soil.pile.slope_max
    pub slope_max: i64,
    /// param:soil.pile.diagonal_slope_max
    pub diagonal_slope_max: i64,
    /// param:soil.slide.tick_count_max
    pub slides_per_update: usize,
    /// param:sim.tick.rate
    pub tick_rate: i64,
    /// param:sim.slow_update.interval
    pub interval: i64,
    /// param:sim.fixed.fraction_bit_count
    pub frac: u32,
    /// param:water.sluice.discharge_coefficient, fixed-point raw value
    pub cd: i64,
    /// param:water.gravity.acceleration, fixed-point raw value
    pub g: i64,
    /// proto.spring.inflow, fixed-point raw value, cubes per second
    pub spring_inflow: i64,
    /// proto.pressure.search_cube_max
    pub search_cube_max: usize,
    /// proto.bench.ticks
    pub bench_ticks: u64,
    /// proto.bench.runs
    pub bench_runs: usize,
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
        let level_min = whole(&s, "terrain.level.min");
        let level_max = whole(&s, "terrain.level.max");
        let level_count = (level_max - level_min + 1) as usize;
        assert!(level_count <= 16, "a column is held in 16 bits");
        let fx = |m: &BTreeMap<String, String>, k: &str| {
            fixed::parse_decimal(get(m, k), frac).unwrap_or_else(|e| panic!("{k}: {e}"))
        };
        Params {
            level_min,
            level_max,
            level_count,
            map_side_min: whole(&s, "map.size.side_min") as usize,
            map_side_max: whole(&s, "map.size.side_max") as usize,
            slope_max: whole(&s, "soil.pile.slope_max"),
            diagonal_slope_max: whole(&s, "soil.pile.diagonal_slope_max"),
            slides_per_update: whole(&s, "soil.slide.tick_count_max") as usize,
            tick_rate: whole(&s, "sim.tick.rate"),
            interval: whole(&s, "sim.slow_update.interval"),
            frac,
            cd: fx(&s, "water.sluice.discharge_coefficient"),
            g: fx(&s, "water.gravity.acceleration"),
            spring_inflow: fx(&p, "proto.spring.inflow"),
            search_cube_max: whole(&p, "proto.pressure.search_cube_max") as usize,
            bench_ticks: whole(&p, "proto.bench.ticks") as u64,
            bench_runs: whole(&p, "proto.bench.runs") as usize,
        }
    }

    /// The fixed-point number 1.
    pub fn one(&self) -> i64 {
        fixed::from_int(1, self.frac)
    }

    /// F-TICK.028: a rate per second to an amount per update.
    pub fn per_update(&self, rate_per_s: i64) -> i64 {
        fixed::limit(fixed::round_div(
            rate_per_s as i128 * self.interval as i128,
            self.tick_rate as i128,
        ))
    }

    /// Level index (0 = lowest level) of a level number of GDD §3.1.
    pub fn idx(&self, level: i64) -> usize {
        (level - self.level_min) as usize
    }
}
