//! The form of the text of a direct request `message` (N-PROTO.007).

use crate::parameters::TEXT_CHARACTER_COUNT_MAX;
use crate::value::Value;

/// The count of characters of `text`: one character for each code point. A letter followed by a
/// combining mark is two characters, and a code point that needs two units of sixteen bits in
/// another format is one character.
/// Rule: N-PROTO.007
pub fn character_count(text: &str) -> usize {
    text.chars().count()
}

/// True if `value` has the form of the `text` of a direct request `message` that F-SETUP.037
/// names: its tagged value has the value type `text`, and the count of its characters is not
/// below 1 and not above `message.text.character_count_max`. With a value of that parameter below
/// 1, no text has the form.
/// Rule: N-PROTO.007
pub fn has_message_text_form(value: &Value) -> bool {
    match value {
        Value::Text(text) => {
            let count = i128::try_from(character_count(text)).unwrap_or(i128::MAX);
            count >= 1 && count <= i128::from(TEXT_CHARACTER_COUNT_MAX.get())
        }
        _ => false,
    }
}
