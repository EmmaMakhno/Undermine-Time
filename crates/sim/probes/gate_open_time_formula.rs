//! Probe file of case 5 of `F3-parameters-match-setup.md`: a probe that stands in the place of
//! a rule that cites `gate.open.time`, which the parameter file marks `formula_only` with the
//! `derived_from` entries `gate.close.time` and `gate.open.time_divisor` (F-PARAM.003). The build
//! fails if the formula reaches an entry marked `value_missing` (F-PARAM.009). Only a test build
//! that names this file reads it (A-CI.006).

use crate::params::FormulaEntry;

/// The entry that the probe cites.
pub const OPEN_TIME: FormulaEntry = formula!("gate.open.time");
