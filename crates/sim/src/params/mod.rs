//! The parameters of the game (`spec/F3-parameters-match-setup.md`, system `F-PARAM`, GDD §23).
//!
//! Every number of the game rules stands in the parameter file of the build, and the program
//! reads it from there (F-PARAM.004). The build script reads the parameter file and writes the
//! base values of the program into a generated file, which this module includes (F-PARAM.001):
//!
//! - [`ENTRIES`] and [`NUMBERS`]: one base value for each entry of the parameter file that has a
//!   value, with its identifier, decimal text, status, mark of the row of the parameter table,
//!   unit and number. An entry marked `value_missing` or `formula_only` has none (F-PARAM.002).
//! - [`FORMULAS`]: the entries marked `formula_only`, whose number the rule that cites them
//!   computes (F-PARAM.003).
//! - The macro `param!`, through which a rule cites an entry with a value, and the macro
//!   `formula!`, through which a rule cites an entry marked `formula_only`. A rule that cites an
//!   entry marked `value_missing` stops the build (F-FIX.022), as does a rule that cites an entry
//!   marked `formula_only` whose formula reaches such an entry (F-PARAM.009), and a rule that
//!   cites an identifier that the parameter file does not hold. A rule that needs a parameter as
//!   a whole number cites it as `param!(id, whole)` (F-FIX.021), as a duration as
//!   `param!(id, duration)` and as a rate as `param!(id, rate)` (F-PARAM.011).
//!
//! During a match a rule reads the parameter set of the match ([`ParameterSet`], F-PARAM.006),
//! which match setup forms from the base values and from the changed set of the setup
//! (F-PARAM.005). The value checks ([`checks`], F-PARAM.007) are evaluated by the build with the
//! base values and by match setup with the parameter set.
//!
//! Task PP1-12.

mod entry;
mod set;
mod units;

pub use entry::{Entry, FormulaEntry, GENERATOR_CONSTANTS, Number, Parameter, Status};
pub use set::{Change, ParameterSet, Rejection};
pub use units::{Duration, Rate, RateUnit, TimeUnit};

// The base values, the entries marked formula_only and the macros `param!` and `formula!`,
// written by the build script from the parameter file of the build (F-PARAM.001).
include!(concat!(env!("OUT_DIR"), "/parameters.rs"));

// The value checks of F-PARAM.007. The module stands after the generated file, so that it can
// cite parameters with `param!`.
pub mod checks;

/// The build evaluates every value check with the base values and fails and produces no program
/// if one fails (F-PARAM.007).
const _: () = checks::evaluate_at_build();
