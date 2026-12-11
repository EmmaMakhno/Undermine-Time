//! Whole numbers, fixed-point numbers and the routines of the exponential, the natural
//! logarithm and the square root (`spec/F1-numbers-time-jobs.md`, system `F-FIX`, GDD §19.4).
//!
//! The simulation holds every quantity as a whole number ([`Whole`]) or as a fixed-point number
//! ([`Fixed`]) and uses no floating-point number (F-FIX.001). A sum, a difference and a product
//! is formed exactly and then limited to the range of a whole number (F-FIX.018). The operators
//! `+`, `-`, `*` and `/` of the two types follow these rules; the roundings that a rule names are
//! the values of [`Rounding`] (F-FIX.004, F-FIX.007).
//!
//! The widths come from five entries of `spec/params.toml` ([`parameters`]); no width is typed
//! into the source text (PLAN.md Part 5.4).
//!
//! Task PP1-07.

pub mod parameters;
pub mod text;

mod fixed;
mod functions;
mod rounding;
mod whole;

pub use fixed::Fixed;
pub use functions::LN2_WORK;
pub use rounding::Rounding;
pub use whole::Whole;
