//! Probe file of the check of task PP1-12: a probe that stands in the place of a rule that cites
//! `gate.close.speed`, an identifier that the parameter file does not hold. The base values are
//! the one place at which a value of the parameter file enters the program (F-PARAM.004), so the
//! build fails and produces no program. Only a test build that names this file reads it
//! (A-CI.006).

use crate::params::Parameter;

/// The entry that the probe cites.
pub const CLOSE_SPEED: Parameter = param!("gate.close.speed");
