//! Case 9, the part that N-PROTO.007 states: the form of the text of a direct request `message`.

use protocol::{Value, character_count, has_message_text_form};

use crate::support::{count, expected, w};

/// Rule: N-PROTO.007, N-SERVER.011
/// Case 9: the length of a text message, the form of each of the ten values of `text`. The case
/// counts the `event` protocol messages `message_received` that client 1 receives; the handling of
/// a direct request `message` (F-SETUP.034, F-SETUP.037) is not built yet, so the test compares
/// the form of N-PROTO.007, which decides each of the ten counts, with each expected count: 1 for
/// a text with the form and 0 for one without. `message.text.character_count_max` is 200 in the
/// base values, as the case states.
#[test]
fn case_9_length_of_a_text_message() {
    let e = |name: &str| expected(9, name);
    let at_limit = "ñ".repeat(200);
    assert_eq!(count(character_count(&at_limit)), e("characters_at_limit"));
    assert_eq!(count(at_limit.len()), e("bytes_of_text_at_limit"));
    let form = |value: Value| i128::from(has_message_text_form(&value));
    let text = |text: String| form(Value::Text(text));
    let clef = '\u{1D11E}';
    let with_mark = "a\u{301}";
    assert_eq!(text(at_limit.clone()), e("view_events_at_limit"));
    assert_eq!(text("ñ".repeat(199)), e("view_events_below_limit"));
    assert_eq!(text("ñ".repeat(201)), e("view_events_above_limit"));
    assert_eq!(text(String::new()), e("view_events_of_empty_text"));
    assert_eq!(text("a".to_owned()), e("view_events_of_one_character"));
    assert_eq!(form(w(5)), e("view_events_of_whole_number"));
    assert_eq!(
        text(clef.to_string().repeat(200)),
        e("view_events_of_200_code_points_of_two_units")
    );
    assert_eq!(
        text(clef.to_string().repeat(201)),
        e("view_events_of_201_code_points_of_two_units")
    );
    assert_eq!(
        text(with_mark.repeat(100)),
        e("view_events_of_100_letters_with_mark")
    );
    assert_eq!(
        text(with_mark.repeat(101)),
        e("view_events_of_101_letters_with_mark")
    );
}
