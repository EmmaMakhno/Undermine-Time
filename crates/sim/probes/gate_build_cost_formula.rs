//! Probe file of case 5 of `F3-parameters-match-setup.md`: a probe that stands in the place of
//! a rule that cites `gate.build.cost`, marked `formula_only`, whose `derived_from` names the
//! entry `tower.build.cost`, itself marked `formula_only` (F-PARAM.003). The build fails if the
//! formula reaches an entry marked `value_missing`, directly or through further entries marked
//! `formula_only` (F-PARAM.009). Only a test build that names this file reads it (A-CI.006).

use crate::params::FormulaEntry;

/// The entry that the probe cites.
pub const BUILD_COST: FormulaEntry = formula!("gate.build.cost");
