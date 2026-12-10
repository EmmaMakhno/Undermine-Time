//! What the tests of the tick loop share: the test parameter file, rule identifiers, and a tick
//! loop that starts at a given tick.

use sim::num::Whole;
use sim::tick::{
    RandomState, RuleId, Schedule, TickLoop, TickParameterTexts, TickParameters, TickValues,
};

/// The texts of a test parameter file (`F1-numbers-time-jobs.md`, section 9): `params.toml` with
/// `sim.slow_update.interval` 4 ticks and `soil.slide.tick_count_max` 500 soil slides per tick.
pub fn test_texts() -> TickParameterTexts {
    TickParameterTexts {
        slow_update_interval: b"4",
        slide_tick_count_max: b"500",
        ..TickParameterTexts::BASE
    }
}

/// The parameters of the test parameter file.
pub fn test_parameters() -> TickParameters {
    TickParameters::read(&test_texts()).unwrap()
}

pub fn whole(value: i64) -> Whole {
    Whole::new(value)
}

pub fn id(text: &'static str) -> RuleId {
    RuleId::of_text(text)
}

pub fn random_state(value: u64) -> RandomState {
    RandomState::of_value(value).unwrap()
}

/// A tick loop of `players` players with the test parameter file, whose `sim.tick` is `tick` and
/// whose `random.state` is `random`.
pub fn tick_loop_at<C>(players: i64, tick: i64, random: u64) -> TickLoop<C> {
    tick_loop_with(test_parameters(), players, tick, random)
}

/// A tick loop as [`tick_loop_at`], with the parameters `parameters`.
pub fn tick_loop_with<C>(
    parameters: TickParameters,
    players: i64,
    tick: i64,
    random: u64,
) -> TickLoop<C> {
    let mut tick_loop = TickLoop::new(parameters, whole(players), random_state(random));
    tick_loop.restore(TickValues {
        tick: whole(tick),
        random: random_state(random),
    });
    tick_loop
}

/// Computes `count` ticks.
pub fn compute<W, C>(
    tick_loop: &mut TickLoop<C>,
    schedule: &Schedule<W, C>,
    world: &mut W,
    count: i64,
) {
    for _ in 0..count {
        tick_loop.compute_tick(schedule, world);
        tick_loop.receive_waiting();
    }
}

/// The position, counted from 1, of `entry` in `list`.
pub fn position<T: PartialEq + std::fmt::Debug>(list: &[T], entry: &T) -> i128 {
    let index = list
        .iter()
        .position(|found| found == entry)
        .unwrap_or_else(|| panic!("{entry:?} is not in {list:?}"));
    index as i128 + 1
}
