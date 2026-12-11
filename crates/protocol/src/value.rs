//! Values and their bytes (N-PROTO.003).

use alloc::string::String;
use alloc::vec::Vec;

use sim::num::{Fixed, Whole};

use crate::parameters::WHOLE_BYTE_COUNT;

/// The value types. The type number of a value type is its position in this list, counted from
/// 0, which is the discriminant of the variant (part (f) of N-PROTO.003).
/// Rule: N-PROTO.003
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ValueType {
    /// A whole number (F-FIX.001), part (a).
    Whole,
    /// A fixed-point number, encoded as its raw value (F-FIX.002), part (b).
    Fixed,
    /// A value that is true or false, part (c).
    Truth,
    /// A text, part (d). A name is a text.
    Text,
    /// A list of tagged values, part (e).
    List,
}

impl ValueType {
    /// The value types in the order of their type numbers.
    pub const ALL: [ValueType; 5] = [
        ValueType::Whole,
        ValueType::Fixed,
        ValueType::Truth,
        ValueType::Text,
        ValueType::List,
    ];

    /// The type number: the position in the list of value types, counted from 0.
    /// Rule: N-PROTO.003
    pub const fn number(self) -> u8 {
        self as u8
    }

    /// The value type whose type number is `number`, or `None` if no value type has it (part (g)
    /// of N-PROTO.005).
    /// Rule: N-PROTO.003, N-PROTO.005
    pub fn of_number(number: u8) -> Option<ValueType> {
        ValueType::ALL.get(usize::from(number)).copied()
    }
}

/// A value of one of the five value types (N-PROTO.003).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Value {
    Whole(Whole),
    Fixed(Fixed),
    Truth(bool),
    Text(String),
    /// The entries of a list in their order.
    List(Vec<Value>),
}

impl Value {
    /// The value type of the value.
    pub fn value_type(&self) -> ValueType {
        match self {
            Value::Whole(_) => ValueType::Whole,
            Value::Fixed(_) => ValueType::Fixed,
            Value::Truth(_) => ValueType::Truth,
            Value::Text(_) => ValueType::Text,
            Value::List(_) => ValueType::List,
        }
    }

    /// A text value of `text`.
    pub fn text(text: &str) -> Value {
        Value::Text(String::from(text))
    }
}

/// A named value of a row: a name, which is a text, and a value (part (g) of N-PROTO.003).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NamedValue {
    pub name: String,
    pub value: Value,
}

impl NamedValue {
    /// The named value `value` under the name `name`.
    pub fn new(name: &str, value: Value) -> NamedValue {
        NamedValue {
            name: String::from(name),
            value,
        }
    }
}

/// A row of named values, in their order (part (g) of N-PROTO.003). A name may stand more than
/// once; the row keeps every named value.
pub type Row = Vec<NamedValue>;

/// Appends the bytes of the whole number `whole`: `sim.number.bit_count` bits in bytes of eight
/// bits each, the number in two's complement, the byte with the lowest bits first.
/// Rule: N-PROTO.003
pub fn encode_whole(out: &mut Vec<u8>, whole: Whole) {
    let value = i128::from(whole.get());
    let mut shift: u32 = 0;
    for _ in 0..WHOLE_BYTE_COUNT {
        // A shift beyond the width of the number gives the bits of its sign.
        let shifted = value >> shift.min(i128::BITS - 1);
        out.push(shifted.to_le_bytes()[0]);
        shift = shift.saturating_add(u8::BITS);
    }
}

/// Appends the bytes of a count, encoded as a whole number (parts (d), (e) and (g) of
/// N-PROTO.003). A count above the largest whole number is limited to it; no protocol message
/// holds such a count.
/// Rule: N-PROTO.003
fn encode_count(out: &mut Vec<u8>, count: usize) {
    let count = i128::try_from(count).unwrap_or(i128::MAX);
    encode_whole(out, Whole::limited(count));
}

/// Appends the bytes of the text `text`: the count of its bytes, followed by its bytes in the
/// Unicode transformation format with units of eight bits.
/// Rule: N-PROTO.003
pub fn encode_text(out: &mut Vec<u8>, text: &str) {
    encode_count(out, text.len());
    out.extend_from_slice(text.as_bytes());
}

/// Appends the bytes of the value `value` without its type byte: parts (a) to (e) of
/// N-PROTO.003.
/// Rule: N-PROTO.003
fn encode_untagged(out: &mut Vec<u8>, value: &Value) {
    match value {
        Value::Whole(whole) => encode_whole(out, *whole),
        Value::Fixed(fixed) => encode_whole(out, Whole::new(fixed.raw())),
        Value::Truth(truth) => out.push(u8::from(*truth)),
        Value::Text(text) => encode_text(out, text),
        Value::List(entries) => {
            encode_count(out, entries.len());
            for entry in entries {
                encode_tagged(out, entry);
            }
        }
    }
}

/// Appends the bytes of the tagged value `value`: one byte that holds the type number of the
/// value, followed by the value.
/// Rule: N-PROTO.003
pub fn encode_tagged(out: &mut Vec<u8>, value: &Value) {
    out.push(value.value_type().number());
    encode_untagged(out, value);
}

/// Appends the bytes of the row of named values `row`: the count of the named values, followed by
/// the named values in their order, each a name followed by a tagged value.
/// Rule: N-PROTO.003
pub fn encode_row(out: &mut Vec<u8>, row: &[NamedValue]) {
    encode_count(out, row.len());
    for named in row {
        encode_text(out, &named.name);
        encode_tagged(out, &named.value);
    }
}
