//! The parameters of the snapshots: the snapshot interval (F-SNAP.004), the window of a rewind and
//! the kept ticks (F-SNAP.007, F-SNAP.010), and the rewind allowance, with the two checks of the
//! build (F-SNAP.008).
//!
//! The three entries are durations, which part (a) of F-TICK.003 converts to whole counts of
//! ticks, rounded up. Each is cited as `param!(id, duration)`, so that its unit comes from its
//! base value (F-PARAM.011). [`SnapshotParameterTexts`] holds the decimal texts of the three
//! entries, and [`SnapshotParameters::read`] reads them as the build reads the parameter file.
//! The compiler evaluates [`SnapshotParameters::BASE`] for every build, so that a snapshot
//! interval below 1 tick or a window below the rewind allowance stops the build and produces no
//! program. A test gives [`SnapshotParameters::read`] the texts of its test parameter file.

use crate::num::Whole;
use crate::params::{Duration, TimeUnit};
use crate::tick::exact::Exact;
use crate::tick::time::{self, ticks_of_parameter_duration};
use crate::tick::{TickLoop, TickParameters};

/// `snapshot.save.interval`, the game time from one snapshot to the next.
pub const INTERVAL: Duration = param!("snapshot.save.interval", duration);

/// `snapshot.keep.window_time`, the game time that one rewind goes back at most.
pub const WINDOW: Duration = param!("snapshot.keep.window_time", duration);

/// `rewind.player.allowance_time`, the rewind time of one player in one match.
pub const ALLOWANCE: Duration = param!("rewind.player.allowance_time", duration);

/// Why the build fails for the parameters of the snapshots.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SnapshotParameterFailure {
    /// The text of the entry with this identifier is no decimal text (F-FIX.021).
    Text(&'static str),
    /// The snapshot interval in ticks is below 1 (part (a) of F-SNAP.008).
    IntervalBelowOneTick,
    /// `snapshot.keep.window_time` in ticks is below `rewind.player.allowance_time` in ticks
    /// (part (b) of F-SNAP.008).
    WindowBelowAllowance,
}

impl SnapshotParameterFailure {
    /// The message with which the build stops.
    pub const fn message(self) -> &'static str {
        match self {
            SnapshotParameterFailure::Text(_) => {
                "F-FIX.021: a parameter of the snapshots in the parameter file is no decimal text"
            }
            SnapshotParameterFailure::IntervalBelowOneTick => {
                "F-SNAP.008: the snapshot interval in ticks (snapshot.save.interval) is below 1"
            }
            SnapshotParameterFailure::WindowBelowAllowance => {
                "F-SNAP.008: snapshot.keep.window_time in ticks is below \
                 rewind.player.allowance_time in ticks"
            }
        }
    }
}

/// The decimal texts of the three entries, as a parameter file holds them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SnapshotParameterTexts<'a> {
    pub interval: &'a [u8],
    pub window: &'a [u8],
    pub allowance: &'a [u8],
}

impl SnapshotParameterTexts<'static> {
    /// The texts of the base values (F-PARAM.001).
    /// Rule: F-PARAM.001
    pub const BASE: SnapshotParameterTexts<'static> = SnapshotParameterTexts {
        interval: INTERVAL.parameter.entry().text.as_bytes(),
        window: WINDOW.parameter.entry().text.as_bytes(),
        allowance: ALLOWANCE.parameter.entry().text.as_bytes(),
    };
}

/// The unit of time of the conversion of F-TICK.003 for the unit of a duration.
const fn unit_of(duration: Duration) -> time::TimeUnit {
    match duration.unit {
        TimeUnit::Seconds => time::TimeUnit::Second,
        TimeUnit::Minutes => time::TimeUnit::Minute,
    }
}

/// The duration `duration` with the decimal text `text`, converted to a whole count of ticks by
/// part (a) of F-TICK.003: exactly, multiplied by `sim.tick.rate`, rounded up.
/// Rule: F-TICK.003
const fn ticks_of(
    duration: Duration,
    text: &[u8],
    tick: &TickParameters,
) -> Result<Whole, SnapshotParameterFailure> {
    match Exact::of_text(text) {
        Ok(exact) => Ok(ticks_of_parameter_duration(exact, unit_of(duration), tick)),
        Err(_) => Err(SnapshotParameterFailure::Text(
            duration.parameter.identifier(),
        )),
    }
}

/// The snapshot interval in ticks: `snapshot.save.interval`, converted to ticks by part (a) of
/// F-TICK.003. It is not checked here.
/// Rule: F-SNAP.004, F-TICK.003
pub const fn ticks_of_interval(
    texts: &SnapshotParameterTexts<'_>,
    tick: &TickParameters,
) -> Result<Whole, SnapshotParameterFailure> {
    ticks_of(INTERVAL, texts.interval, tick)
}

/// The window in ticks: `snapshot.keep.window_time`, converted to ticks by part (a) of
/// F-TICK.003. It is not checked here.
/// Rule: F-SNAP.007, F-SNAP.010, F-TICK.003
pub const fn ticks_of_window(
    texts: &SnapshotParameterTexts<'_>,
    tick: &TickParameters,
) -> Result<Whole, SnapshotParameterFailure> {
    ticks_of(WINDOW, texts.window, tick)
}

/// The rewind allowance in ticks: `rewind.player.allowance_time`, converted to ticks by part (a)
/// of F-TICK.003.
/// Rule: F-SNAP.008, F-TICK.003
pub const fn ticks_of_allowance(
    texts: &SnapshotParameterTexts<'_>,
    tick: &TickParameters,
) -> Result<Whole, SnapshotParameterFailure> {
    ticks_of(ALLOWANCE, texts.allowance, tick)
}

/// The parameters of the snapshots, read and checked. A value of this type exists only if both
/// checks of F-SNAP.008 have passed, so the snapshot interval is at least 1 tick wherever a rule
/// uses it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SnapshotParameters {
    interval: Whole,
    window: Whole,
    allowance: Whole,
}

impl SnapshotParameters {
    /// Reads the three texts as the build reads the parameter file, and returns the reason why
    /// the build fails if a check of F-SNAP.008 fails: (a) the snapshot interval in ticks is
    /// below 1; (b) the window in ticks is below the rewind allowance in ticks.
    /// Rule: F-SNAP.004, F-SNAP.008
    pub const fn read(
        texts: &SnapshotParameterTexts<'_>,
        tick: &TickParameters,
    ) -> Result<SnapshotParameters, SnapshotParameterFailure> {
        let interval = match ticks_of_interval(texts, tick) {
            Ok(value) => value,
            Err(failure) => return Err(failure),
        };
        let window = match ticks_of_window(texts, tick) {
            Ok(value) => value,
            Err(failure) => return Err(failure),
        };
        let allowance = match ticks_of_allowance(texts, tick) {
            Ok(value) => value,
            Err(failure) => return Err(failure),
        };
        if interval.get() < Whole::ONE.get() {
            return Err(SnapshotParameterFailure::IntervalBelowOneTick);
        }
        if window.get() < allowance.get() {
            return Err(SnapshotParameterFailure::WindowBelowAllowance);
        }
        Ok(SnapshotParameters {
            interval,
            window,
            allowance,
        })
    }

    /// The parameters of the base values. The compiler evaluates the reading for every build
    /// (the constant item after this block), so a failed check of F-SNAP.008 stops the build and
    /// produces no program.
    /// Rule: F-SNAP.008
    pub const BASE: SnapshotParameters = match SnapshotParameters::read(
        &SnapshotParameterTexts::BASE,
        &TickParameters::BASE,
    ) {
        Ok(parameters) => parameters,
        Err(failure) => panic!("{}", failure.message()),
    };

    /// The snapshot interval in ticks, at least 1.
    /// Rule: F-SNAP.004
    pub const fn interval(&self) -> Whole {
        self.interval
    }

    /// The window in ticks: the most that one rewind goes back (F-SNAP.010).
    /// Rule: F-SNAP.010
    pub const fn window(&self) -> Whole {
        self.window
    }

    /// The rewind allowance in ticks, not above the window (F-SNAP.008).
    /// Rule: F-SNAP.008
    pub const fn allowance(&self) -> Whole {
        self.allowance
    }

    /// True if the tick with the tick number `tick_number` is a snapshot tick: the remainder of
    /// the tick number divided by the snapshot interval in ticks is 0 (F-FIX.008).
    /// Rule: F-SNAP.004
    pub const fn is_snapshot_tick(&self, tick_number: Whole) -> bool {
        tick_number.remainder(self.interval).get() == Whole::ZERO.get()
    }

    /// The kept ticks of a match of `player_count` players: the window in ticks multiplied by the
    /// count of players, limited as F-FIX.018 states.
    /// Rule: F-SNAP.007
    pub const fn kept_ticks(&self, player_count: Whole) -> Whole {
        self.window.times(player_count)
    }

    /// The kept ticks of the match of `tick_loop`, whose count of players is the count that
    /// F-TICK.008 states.
    /// Rule: F-SNAP.007
    pub fn kept_ticks_of<C>(&self, tick_loop: &TickLoop<C>) -> Whole {
        self.kept_ticks(tick_loop.player_count())
    }
}

// The compiler evaluates the reading of the base values for every build, also for a build in
// which no rule uses `SnapshotParameters::BASE`: a failed check is a failure of the build.
// Rule: F-SNAP.008
const _: SnapshotParameters = SnapshotParameters::BASE;
