//! Probe file of the check of task PP1-12: a probe that stands in the place of a rule that cites
//! `glider.build.time`, which `params.toml` marks `value_missing`. The build fails and produces
//! no program (F-FIX.022). Only a test build that names this file reads it (A-CI.006).

use crate::params::Parameter;

/// The entry that the probe cites.
pub const BUILD_TIME: Parameter = param!("glider.build.time");
