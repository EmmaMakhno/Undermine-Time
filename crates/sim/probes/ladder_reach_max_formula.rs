//! Probe file of case 5 of `F3-parameters-match-setup.md`: a probe that stands in the place of
//! a rule that cites `ladder.reach.max`, marked `formula_only`, whose `derived_from` reaches no
//! entry marked `value_missing` (F-PARAM.009). Only a test build that names this file reads it
//! (A-CI.006).

use crate::params::FormulaEntry;

/// The entry that the probe cites.
pub const REACH: FormulaEntry = formula!("ladder.reach.max");
