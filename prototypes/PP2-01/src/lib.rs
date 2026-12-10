//! Prototype of task PP2-01: three candidate water rules and the soil pile
//! rule, with scenario tests and speed measurements (GDD §7.1, §7.8, §6.3,
//! §19.4, §21; PLAN.md risks RT-01 and RT-02).

pub mod bench;
pub mod fixed;
pub mod params;
pub mod scenarios;
pub mod sim;
pub mod soil;
pub mod water;
pub mod world;

use params::Params;
use sim::WaterRule;

/// Makes candidate rule "A", "B" or "C".
pub fn make_rule(kind: &str, p: &Params, n: usize) -> Box<dyn WaterRule> {
    let cells = n * n;
    match kind {
        "A" | "a" => Box::new(water::RuleA::new(cells)),
        "B" | "b" => Box::new(water::RuleB::new(cells, p.level_count, p.search_cube_max)),
        "C" | "c" => Box::new(water::RuleC::new(cells, p.level_count)),
        _ => panic!("unknown rule {kind}: use A, B or C"),
    }
}
