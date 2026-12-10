//! The changed set of a setup (F-PARAM.005) and the parameter set of a match (F-PARAM.006).
//!
//! Match setup (F-SETUP.002) calls [`ParameterSet::for_match`], which makes the acts (b), (c)
//! and (d) of that rule for the parameters: the checks of F-PARAM.005 and F-PARAM.008, the
//! forming of the parameter set, and the value checks of F-PARAM.007. The parameter set does not
//! change after that: it offers no function that changes it.

use alloc::string::String;
use alloc::vec::Vec;

use crate::num::text::TextFailure;

use super::checks::{VALUE_CHECKS, first_failure};
use super::entry::{Number, Parameter, Status};
use super::{ENTRIES, NUMBERS};

/// One pair of a changed set: the identifier of an entry of the parameter file and a decimal
/// text (F-PARAM.005).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Change {
    pub identifier: String,
    pub text: String,
}

impl Change {
    pub fn new(identifier: &str, text: &str) -> Change {
        Change {
            identifier: String::from(identifier),
            text: String::from(text),
        }
    }
}

/// Why match setup rejects a setup for its parameters (F-SETUP.003). `pair` is the place of the
/// pair in the changed set, counted from 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rejection {
    /// F-PARAM.005, part (a): the program holds no base value with the identifier of the pair.
    NoBaseValue { pair: usize },
    /// F-PARAM.005, part (b): the status of the base value is `decided`.
    Decided { pair: usize },
    /// F-PARAM.005, part (c): the entry has the key `origin` and no row of the parameter table.
    NoTableRow { pair: usize },
    /// F-PARAM.005, part (d): the text of the pair is not in the form of a decimal text.
    TextForm { pair: usize },
    /// F-PARAM.005, part (e): an earlier pair of the list has the same identifier.
    Repeated { pair: usize },
    /// F-PARAM.008: the changed set holds a pair, and the setup holds a human player.
    HumanPlayer,
    /// F-PARAM.007: the number of the text of a pair lies above the largest whole number or below
    /// the smallest whole number (F-FIX.009, F-FIX.010, F-FIX.021), or outside the numbers of
    /// the random generator (F-TICK.024).
    Limit { pair: usize },
    /// F-PARAM.007: the value check at this place of `VALUE_CHECKS` fails with the numbers of
    /// the parameter set.
    ValueCheck { check: usize },
}

impl Rejection {
    /// The identifier of the rule that rejects the setup.
    pub fn rule(self) -> &'static str {
        match self {
            Rejection::NoBaseValue { .. }
            | Rejection::Decided { .. }
            | Rejection::NoTableRow { .. }
            | Rejection::TextForm { .. }
            | Rejection::Repeated { .. } => "F-PARAM.005",
            Rejection::HumanPlayer => "F-PARAM.008",
            Rejection::Limit { .. } => "F-PARAM.007",
            Rejection::ValueCheck { check } => VALUE_CHECKS[check].rule,
        }
    }
}

/// True if `text` has the form of part (d) of F-PARAM.005: the sign `-` or no sign, at least one
/// digit, and either nothing or a decimal point followed by at least one digit. A digit is one of
/// the ten ASCII digits, and the text holds no other character.
/// Rule: F-PARAM.005
pub fn is_decimal_text(text: &str) -> bool {
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    let (integer, fraction) = match unsigned.split_once('.') {
        Some((integer, fraction)) => (integer, Some(fraction)),
        None => (unsigned, None),
    };
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    digits(integer) && fraction.is_none_or(digits)
}

/// One value of the parameter set: the decimal text of a pair of the changed set, if the changed
/// set names the entry, and the number.
#[derive(Clone, PartialEq, Eq, Debug)]
struct SetValue {
    changed_text: Option<String>,
    number: Number,
}

/// The parameter set of a match (F-PARAM.006): for each base value of the program, one decimal
/// text and one number. It is formed once by match setup and does not change afterwards.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ParameterSet {
    values: Vec<SetValue>,
}

impl ParameterSet {
    /// The parameter set of an empty changed set: the decimal texts and the numbers of the base
    /// values.
    /// Rule: F-PARAM.006
    pub fn of_base_values() -> ParameterSet {
        ParameterSet {
            values: NUMBERS
                .iter()
                .map(|number| SetValue {
                    changed_text: None,
                    number: *number,
                })
                .collect(),
        }
    }

    /// The checks of F-PARAM.005 on a changed set, pair by pair in the order of the list, and
    /// for each pair part by part.
    /// Rule: F-PARAM.005
    pub fn check_changed_set(changes: &[Change]) -> Result<(), Rejection> {
        for (pair, change) in changes.iter().enumerate() {
            let Some(parameter) = Parameter::find(&change.identifier) else {
                return Err(Rejection::NoBaseValue { pair });
            };
            let entry = parameter.entry();
            if entry.status == Status::Decided {
                return Err(Rejection::Decided { pair });
            }
            if !entry.in_parameter_table {
                return Err(Rejection::NoTableRow { pair });
            }
            if !is_decimal_text(&change.text) {
                return Err(Rejection::TextForm { pair });
            }
            if changes[..pair]
                .iter()
                .any(|earlier| earlier.identifier == change.identifier)
            {
                return Err(Rejection::Repeated { pair });
            }
        }
        Ok(())
    }

    /// The check of F-PARAM.008: a changed set with at least one pair is rejected if the setup
    /// holds at least one human player.
    /// Rule: F-PARAM.008
    pub fn check_human_players(
        changes: &[Change],
        human_player_count: usize,
    ) -> Result<(), Rejection> {
        if !changes.is_empty() && human_player_count > 0 {
            return Err(Rejection::HumanPlayer);
        }
        Ok(())
    }

    /// Forms the parameter set from the base values and from a changed set that has passed the
    /// checks of F-PARAM.005: for an entry that the changed set names, the text of the pair and
    /// the number that F-FIX.009, F-FIX.010 or F-FIX.021 states for it; for every other entry,
    /// the text and the number of the base value. A text whose number lies outside the limits of
    /// these rules fails the value check of those limits (F-PARAM.007).
    /// Rule: F-PARAM.006, F-PARAM.007
    pub fn form(changes: &[Change]) -> Result<ParameterSet, Rejection> {
        let mut set = ParameterSet::of_base_values();
        for (pair, change) in changes.iter().enumerate() {
            let Some(parameter) = Parameter::find(&change.identifier) else {
                return Err(Rejection::NoBaseValue { pair });
            };
            let number = match Number::of_text(parameter.identifier(), &change.text) {
                Ok(number) => number,
                Err(TextFailure::Form) => return Err(Rejection::TextForm { pair }),
                Err(TextFailure::OutOfRange | TextFailure::NotWhole) => {
                    return Err(Rejection::Limit { pair });
                }
            };
            set.values[parameter.index()] = SetValue {
                changed_text: Some(change.text.clone()),
                number,
            };
        }
        Ok(set)
    }

    /// Evaluates every value check of `VALUE_CHECKS` with the numbers of the parameter set.
    /// Rule: F-PARAM.007
    pub fn check_values(&self) -> Result<(), Rejection> {
        let numbers: Vec<Number> = self.values.iter().map(|value| value.number).collect();
        match first_failure(&numbers) {
            Some(check) => Err(Rejection::ValueCheck { check }),
            None => Ok(()),
        }
    }

    /// The acts (b), (c) and (d) of F-SETUP.002 for the parameters of a setup: the checks of
    /// F-PARAM.005 and of F-PARAM.008, the forming of the parameter set (F-PARAM.006), and the
    /// value checks (F-PARAM.007). `human_player_count` is the count of entries `human` of the
    /// setup value `player_kinds`.
    /// Rule: F-PARAM.005, F-PARAM.006, F-PARAM.007, F-PARAM.008
    pub fn for_match(
        changes: &[Change],
        human_player_count: usize,
    ) -> Result<ParameterSet, Rejection> {
        ParameterSet::check_changed_set(changes)?;
        ParameterSet::check_human_players(changes, human_player_count)?;
        let set = ParameterSet::form(changes)?;
        set.check_values()?;
        Ok(set)
    }

    /// The decimal text that the parameter set holds for `parameter`.
    /// Rule: F-PARAM.004, F-PARAM.006
    pub fn text(&self, parameter: Parameter) -> &str {
        match &self.values[parameter.index()].changed_text {
            Some(text) => text,
            None => ENTRIES[parameter.index()].text,
        }
    }

    /// The number that the parameter set holds for `parameter`.
    /// Rule: F-PARAM.004, F-PARAM.006
    pub fn number(&self, parameter: Parameter) -> Number {
        self.values[parameter.index()].number
    }

    /// True if the changed set from which the parameter set was formed names `parameter`.
    pub fn is_changed(&self, parameter: Parameter) -> bool {
        self.values[parameter.index()].changed_text.is_some()
    }
}
