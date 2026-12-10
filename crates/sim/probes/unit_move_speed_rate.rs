//! Probe file of case 46 of `F3-parameters-match-setup.md`: a probe that stands in the place of
//! a rule that cites `unit.move.speed` and takes it as a rate (F-PARAM.011), as part (a) of
//! F-TICK.004 converts it. The build of the program reads the unit of the base value and fails if
//! it ends with neither `per second` nor `per minute`. Only a test build that names this file
//! reads it (A-CI.006).

use crate::params::Rate;

/// The parameter that the probe cites, taken as a rate with the unit of its base value.
pub const MOVE_SPEED: Rate = param!("unit.move.speed", rate);
