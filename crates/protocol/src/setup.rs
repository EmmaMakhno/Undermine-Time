//! The value types of the setup values in a row of named values (N-PROTO.010).

use crate::value::{NamedValue, Value, ValueType};

/// The value type under which a setup value of F-SETUP.001 stands in a row that carries a setup.
enum SetupForm {
    /// A `whole` value.
    Whole,
    /// A `text` value.
    Text,
    /// A `list` value whose entries all have this value type.
    ListOf(ValueType),
    /// A `list` value in which each entry is a pair: a `list` value of exactly two `text` values.
    Pairs,
}

/// The value type of the setup value `name`, or `None` for a name that N-PROTO.010 does not list.
/// Rule: N-PROTO.010
fn form_of(name: &str) -> Option<SetupForm> {
    match name {
        "player_count" | "map_width" | "map_height" | "map_number" | "seed" => {
            Some(SetupForm::Whole)
        }
        "player_kinds" => Some(SetupForm::ListOf(ValueType::Text)),
        "teams" => Some(SetupForm::ListOf(ValueType::Whole)),
        "map_kind" | "match_speed" | "pause_orders" | "recorded_messages"
        | "surrendered_player" => Some(SetupForm::Text),
        "parameter_changes" => Some(SetupForm::Pairs),
        _ => None,
    }
}

/// True if `value` has the value type `form`.
/// Rule: N-PROTO.010
fn holds(form: &SetupForm, value: &Value) -> bool {
    match (form, value) {
        (SetupForm::Whole, Value::Whole(_)) | (SetupForm::Text, Value::Text(_)) => true,
        (SetupForm::ListOf(entry_type), Value::List(entries)) => entries
            .iter()
            .all(|entry| entry.value_type() == *entry_type),
        (SetupForm::Pairs, Value::List(pairs)) => pairs.iter().all(|pair| match pair {
            Value::List(texts) => {
                texts.len() == PAIR_ENTRY_COUNT
                    && texts
                        .iter()
                        .all(|text| text.value_type() == ValueType::Text)
            }
            _ => false,
        }),
        _ => false,
    }
}

/// The count of entries of one pair of `parameter_changes`: the identifier of the entry of the
/// parameter file and the decimal text (N-PROTO.010, F-PARAM.005). The rule states the two
/// entries by their meaning; the count is the count of those meanings, not a parameter.
const PAIR_ENTRY_COUNT: usize = [PairEntry::Identifier, PairEntry::DecimalText].len();

/// The two entries of one pair of `parameter_changes`, in their order (N-PROTO.010).
enum PairEntry {
    /// The identifier of the entry of the parameter file.
    Identifier,
    /// The decimal text (F-PARAM.005).
    DecimalText,
}

/// True if every setup value of F-SETUP.001 in `values` stands under its name with the value type
/// that N-PROTO.010 states. A value of another value type under one of these names, a `fixed`
/// value in the place of a `whole` value included, a list with an entry of another value type,
/// and a pair with another count of entries make it false; match setup then rejects the setup in
/// act (a) of F-SETUP.002 (F-SETUP.003). Names that N-PROTO.010 does not list are left to
/// F-SETUP.001. Two names are equal if their bytes are equal.
/// Rule: N-PROTO.010
pub fn setup_value_types_agree(values: &[NamedValue]) -> bool {
    values.iter().all(|named| match form_of(&named.name) {
        Some(form) => holds(&form, &named.value),
        None => true,
    })
}
