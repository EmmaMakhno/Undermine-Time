//! Probe file of case 7 of `F2-state-snapshots.md`, second probe: a probe in `step_work` whose
//! source text names `HashMap` for a value that lives during one evaluation of the probe only.
//! The name stands here for an ordered map, so that the compiler would accept the file; the
//! reading of A-CI.023, which is the check that F-STATE.008 names, rejects every value of the
//! simulation of such a type, so that the build fails. Only a test build that names this file
//! reads it (A-CI.006).

use crate::state::{Access, StepRule, WorldInTick, step_rule};
use crate::tick::{Rule, Step};

crate::declaration! {
    /// The probe reads and changes no state value.
    pub struct LocalMapDeclaration {
        reads: [],
        changes: [],
    }
}

/// The probe.
pub struct LocalMapProbe;

impl StepRule<()> for LocalMapProbe {
    const IDENTIFIER: &'static str = "PROBE-MAP.001";
    const STEP: Step = Step::Work;
    type Declaration = LocalMapDeclaration;

    fn evaluate(_access: &mut Access<'_, '_, LocalMapDeclaration, ()>) {
        let mut local: alloc::collections::BTreeMap<i64, i64> = HashMap::new();
        local.insert(1, 1);
    }
}

/// A type with a name of the list of rejected collection types.
type HashMap = alloc::collections::BTreeMap<i64, i64>;

/// The rule of the probe.
pub const RULE: Rule<WorldInTick, ()> = step_rule::<LocalMapProbe, ()>();
