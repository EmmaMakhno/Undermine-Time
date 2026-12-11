//! Probe file of case 16 of `A1-automated-build.md` that names the type `HashMap`. The name
//! stands here for an ordered map, so that the compiler accepts the file without the standard
//! library; the reading of A-CI.023 rejects the name, so that its test build fails (A-CI.008).
//! Only a test build that names this file reads it (A-CI.006).

/// A type with a name of the list of rejected collection types.
pub type HashMap = alloc::collections::BTreeMap<i64, i64>;
