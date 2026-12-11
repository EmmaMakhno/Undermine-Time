//! The tick loop of the simulation (`spec/F1-numbers-time-jobs.md`, system `F-TICK`, GDD §19.3
//! and §19.4).
//!
//! The simulation advances in ticks. A tick is computed by [`TickLoop::compute_tick`]: it
//! evaluates the twelve steps of [`Step`] in their fixed order (F-TICK.009), the rules of one
//! step in the order of their identifiers and followers (F-TICK.023), and in `step_commands` the
//! commands of the players in the order of F-TICK.008 and F-TICK.010. The rules that a tick
//! evaluates form a [`Schedule`]; a rule receives a [`Pass`], through which it reads the tick
//! and draws random numbers from the one generator of the match (F-TICK.024 to F-TICK.026,
//! F-TICK.036). A program declares its rules with [`rules_of_program!`](crate::rules_of_program),
//! whose check runs while the program is built: a rule that is a follower of itself stops the
//! build (F-TICK.023, F-TICK.010).
//!
//! The server stores every command with its stamp, its player number and its arrival number
//! (F-TICK.005 to F-TICK.007, F-TICK.033). The tick loop receives a command only through
//! [`TickLoop::receive`], which cannot run while [`TickLoop::compute_tick`] holds the tick loop;
//! a command that reaches the server while a tick is computed waits in the server program,
//! outside this library (F-TICK.034, N-SERVER.012).
//!
//! [`time`] converts durations to counts of ticks and rates to amounts per tick or per update
//! (F-TICK.003, F-TICK.004, F-TICK.028), and holds the timers (F-TICK.032), the update ticks
//! (F-TICK.027) and the limit of soil slides (F-TICK.029). [`parameters`] reads the parameters
//! of these rules and stops the build for a value outside its range (F-TICK.024, F-TICK.035).
//!
//! Task PP1-08.

pub mod exact;
pub mod parameters;
pub mod time;

mod command;
mod random;
mod rule;
mod tick_loop;
mod wide;

pub use command::{Arrival, Rejection, StoredCommand};
pub use exact::{Exact, ExactFailure};
pub use parameters::{ParameterFailure, RandomParameters, TickParameterTexts, TickParameters};
pub use random::RandomState;
pub use rule::{
    Evaluation, Rule, RuleId, Schedule, ScheduleFailure, Step, Ticks, check_rules, stop_build,
};
pub use tick_loop::{Pass, TickLoop, TickValues};
