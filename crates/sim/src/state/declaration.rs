//! The declaration of a rule: the state values that it reads and those that it changes
//! (F-STATE.015), and the checks of the build for the declaration of a rule of a step
//! (F-STATE.006, F-TICK.021).
//!
//! A declaration is a type made by the macro [`declaration!`](crate::declaration). It implements
//! [`Reads`] for each value that it names for reading and [`Changes`] for each value that it names
//! for changing. Each function of [`super::Access`] that reads a value requires [`Reads`] of that
//! value, and each function that changes one requires [`Changes`]; so a rule whose body reads or
//! changes a value that its declaration does not name is not accepted by the compiler, and the
//! build fails and produces no program.

use super::value::{Declared, Part, StateValue, same_name};
use super::values::CommandStored;
use crate::tick::Step;

/// The declaration of a rule: the names and the parts of the state values that it reads and of
/// those that it changes.
pub trait Declaration: 'static {
    const READS: &'static [Declared];
    const CHANGES: &'static [Declared];
}

/// The declaration names the state value `V` for reading.
pub trait Reads<V: StateValue>: Declaration {}

/// The declaration names the state value `V` for changing.
pub trait Changes<V: StateValue>: Declaration {}

/// Makes a declaration (F-STATE.015): a type with the given name that names the state values in
/// `reads` for reading and those in `changes` for changing.
///
/// ```ignore
/// sim::declaration! {
///     pub struct CountDeclaration {
///         reads: [ProbeValue],
///         changes: [ProbeValue],
///     }
/// }
/// ```
#[macro_export]
macro_rules! declaration {
    (
        $(#[$attribute:meta])*
        $visibility:vis struct $name:ident {
            reads: [$($read:ty),* $(,)?],
            changes: [$($change:ty),* $(,)?] $(,)?
        }
    ) => {
        $(#[$attribute])*
        $visibility struct $name;

        impl $crate::state::Declaration for $name {
            const READS: &'static [$crate::state::Declared] =
                &[$($crate::state::Declared::of::<$read>()),*];
            const CHANGES: &'static [$crate::state::Declared] =
                &[$($crate::state::Declared::of::<$change>()),*];
        }

        $(impl $crate::state::Reads<$read> for $name {})*
        $(impl $crate::state::Changes<$change> for $name {})*
    };
}

/// Why the build fails for the declaration of a rule.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeclarationFailure {
    /// A rule of a step names a value of the reversible state for changing and a value of the
    /// ledger for reading (F-STATE.006).
    ChangesReversibleAndReadsLedger,
    /// A rule of `step_snapshot` names a value of the reversible state for changing
    /// (F-TICK.021).
    ChangesReversibleInStepSnapshot,
    /// A rule of a command does not name `command.stored` for reading, so the program cannot give
    /// it its command (F-STATE.015, F-TICK.010).
    CommandRuleWithoutCommands,
}

impl DeclarationFailure {
    /// The message with which the build stops.
    pub const fn message(self) -> &'static str {
        match self {
            DeclarationFailure::ChangesReversibleAndReadsLedger => {
                "F-STATE.006: the declaration of a rule of a step names a value of the reversible \
                 state for changing and a value of the ledger for reading"
            }
            DeclarationFailure::ChangesReversibleInStepSnapshot => {
                "F-TICK.021: the declaration of a rule of step_snapshot names a value of the \
                 reversible state for changing"
            }
            DeclarationFailure::CommandRuleWithoutCommands => {
                "F-STATE.015: the declaration of a rule of a command does not name command.stored \
                 for reading"
            }
        }
    }
}

/// True if `values` holds a value of the part `part`, other than `excepted`.
const fn holds_part(values: &[Declared], part: Part, excepted: Option<&str>) -> bool {
    let mut index = 0;
    while index < values.len() {
        let value = &values[index];
        let is_excepted = match excepted {
            Some(name) => same_name(value.name, name),
            None => false,
        };
        if value.part.same(part) && !is_excepted {
            return true;
        }
        index += 1;
    }
    false
}

/// True if `values` holds the value named `name`.
const fn holds_name(values: &[Declared], name: &str) -> bool {
    let mut index = 0;
    while index < values.len() {
        if same_name(values[index].name, name) {
            return true;
        }
        index += 1;
    }
    false
}

/// The checks of the build for the declaration of a rule that is evaluated in the step `step`.
/// The build fails if the declaration names a value of the reversible state for changing and a
/// value of the ledger for reading; `command.stored` in the declaration of a rule of a command is
/// the one value of the ledger for which it does not fail (F-STATE.006). It fails if a rule of
/// `step_snapshot` names a value of the reversible state for changing (F-TICK.021), and if a rule
/// of a command does not name `command.stored` for reading (F-STATE.015). A rule that is evaluated
/// outside a step, such as match setup and the rules of a rewind, has no such check. The function
/// can be evaluated by the compiler.
/// Rule: F-STATE.006, F-STATE.015, F-TICK.021
pub const fn check_declaration(
    step: Step,
    of_command: bool,
    reads: &[Declared],
    changes: &[Declared],
) -> Result<(), DeclarationFailure> {
    let commands = CommandStored::NAME;
    if of_command && !holds_name(reads, commands) {
        return Err(DeclarationFailure::CommandRuleWithoutCommands);
    }
    let changes_reversible = holds_part(changes, Part::Reversible, None);
    let excepted = if of_command { Some(commands) } else { None };
    if changes_reversible && holds_part(reads, Part::Ledger, excepted) {
        return Err(DeclarationFailure::ChangesReversibleAndReadsLedger);
    }
    if changes_reversible && matches!(step, Step::Snapshot) {
        return Err(DeclarationFailure::ChangesReversibleInStepSnapshot);
    }
    Ok(())
}

/// [`check_declaration`] for the declaration `D`; it stops the build where a constant evaluates it.
/// Rule: F-STATE.006, F-STATE.015, F-TICK.021
pub const fn require_declaration<D: Declaration>(step: Step, of_command: bool) {
    if let Err(failure) = check_declaration(step, of_command, D::READS, D::CHANGES) {
        panic!("{}", failure.message());
    }
}
