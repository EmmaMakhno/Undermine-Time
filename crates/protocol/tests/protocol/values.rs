//! Cases 2 and 3: the kinds of protocol message and the bytes of values.

use protocol::{Kind, Value, ValueType, encode_row, encode_tagged, encode_text, encode_whole};
use sim::num::{Fixed, Whole};

use crate::support::{count, expected, named, t, w, whole};

/// Rule: N-PROTO.002
/// Case 2: the kinds of protocol message.
#[test]
fn case_2_kinds_of_protocol_message() {
    let names = [
        ("kind_number_of_hello", Kind::Hello),
        ("kind_number_of_setup", Kind::Setup),
        ("kind_number_of_command", Kind::Command),
        ("kind_number_of_request", Kind::Request),
        ("kind_number_of_welcome", Kind::Welcome),
        ("kind_number_of_refused", Kind::Refused),
        ("kind_number_of_view", Kind::View),
        ("kind_number_of_event", Kind::Event),
        ("kind_number_of_match_removed", Kind::MatchRemoved),
    ];
    for (name, kind) in names {
        assert_eq!(i128::from(kind.number()), expected(2, name), "{name}");
        assert_eq!(Kind::of_number(kind.number()), Some(kind));
    }
    assert_eq!(count(Kind::ALL.len()), expected(2, "kinds"));
    let highest = u8::try_from(Kind::ALL.len()).unwrap();
    assert_eq!(Kind::of_number(highest), None);
    // A client sends the first four kinds and a server the other five.
    let client: Vec<Kind> = Kind::ALL
        .iter()
        .copied()
        .filter(|kind| kind.sent_by_client())
        .collect();
    assert_eq!(
        client,
        vec![Kind::Hello, Kind::Setup, Kind::Command, Kind::Request]
    );
}

/// The bytes of the whole number `value`.
fn whole_bytes(value: Whole) -> Vec<u8> {
    let mut out = Vec::new();
    encode_whole(&mut out, value);
    out
}

/// The bytes of the tagged value `value`.
fn tagged_bytes(value: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    encode_tagged(&mut out, value);
    out
}

/// Rule: N-PROTO.003
/// Case 3: the bytes of values, first start. The second start, a build with
/// `sim.number.bit_count` 60, is not built as a test of its own: `WHOLE_BYTE_COUNT` evaluates the
/// check of the rule in a constant item, so a build with such a parameter file stops.
#[test]
fn case_3_bytes_of_values() {
    let e = |name: &str| expected(3, name);
    let b258 = whole_bytes(whole(258));
    assert_eq!(count(b258.len()), e("bytes_of_whole_number"));
    assert_eq!(i128::from(b258[0]), e("first_byte_of_258"));
    assert_eq!(i128::from(b258[1]), e("second_byte_of_258"));
    assert_eq!(i128::from(b258[2]), e("third_byte_of_258"));
    let minus_2 = whole_bytes(whole(-2));
    assert_eq!(i128::from(minus_2[0]), e("first_byte_of_minus_2"));
    assert_eq!(
        i128::from(*minus_2.last().unwrap()),
        e("last_byte_of_minus_2")
    );
    let largest = whole_bytes(Whole::LARGEST);
    assert_eq!(
        i128::from(*largest.last().unwrap()),
        e("last_byte_of_largest")
    );
    let smallest = whole_bytes(Whole::SMALLEST);
    assert_eq!(i128::from(smallest[0]), e("first_byte_of_smallest"));
    assert_eq!(
        i128::from(*smallest.last().unwrap()),
        e("last_byte_of_smallest")
    );

    let one_and_a_half = Fixed::quotient_of_wholes(whole(3), whole(2));
    let fixed = tagged_bytes(&Value::Fixed(one_and_a_half));
    assert_eq!(count(fixed.len()), e("bytes_of_tagged_fixed"));
    assert_eq!(i128::from(fixed[0]), e("type_byte_of_fixed"));
    // The value bytes follow the type byte; the fourth and the fifth value byte.
    assert_eq!(i128::from(fixed[1 + 3]), e("fourth_value_byte_of_fixed"));
    assert_eq!(i128::from(fixed[1 + 4]), e("fifth_value_byte_of_fixed"));

    let truth = tagged_bytes(&Value::Truth(true));
    assert_eq!(count(truth.len()), e("bytes_of_tagged_truth"));
    assert_eq!(i128::from(truth[1]), e("value_byte_of_true"));
    assert_eq!(
        i128::from(tagged_bytes(&Value::Truth(false))[1]),
        e("value_byte_of_false")
    );

    let mut text = Vec::new();
    encode_text(&mut text, "añ");
    assert_eq!(count(text.len()), e("bytes_of_text"));
    let count_field = i64::from_le_bytes(text[..protocol::WHOLE_BYTE_COUNT].try_into().unwrap());
    assert_eq!(i128::from(count_field), e("count_field_of_text"));

    let list = tagged_bytes(&Value::List(vec![w(1), Value::Truth(false), t("b")]));
    assert_eq!(count(list.len()), e("bytes_of_tagged_list"));
    assert_eq!(i128::from(list[0]), e("type_byte_of_list"));
    // The list: type byte, count, then each entry as a tagged value.
    let first = 1 + protocol::WHOLE_BYTE_COUNT;
    let second = first + 1 + protocol::WHOLE_BYTE_COUNT;
    let third = second + 2;
    assert_eq!(i128::from(list[first]), e("type_byte_of_first_entry"));
    assert_eq!(i128::from(list[second]), e("type_byte_of_second_entry"));
    assert_eq!(i128::from(list[third]), e("type_byte_of_third_entry"));

    let mut row = Vec::new();
    encode_row(
        &mut row,
        &[named("content", w(5)), named("on", Value::Truth(true))],
    );
    assert_eq!(count(row.len()), e("bytes_of_named_values"));

    // The type numbers are the positions of the value types.
    for (position, value_type) in ValueType::ALL.iter().enumerate() {
        assert_eq!(usize::from(value_type.number()), position);
    }
}
