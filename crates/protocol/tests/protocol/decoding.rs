//! Cases 6, 7 and 58: byte sequences that are no protocol message, the largest byte sequence of a
//! client, and the depth of a list.

use protocol::{
    CLIENT_BYTE_COUNT_MAX, DecodeFailure, Kind, Message, REFUSED_VERSION, Sender, Value, ValueType,
    decode, encode_text, encode_whole,
};
use sim::num::Whole;

use crate::messages::{
    client_setup, command_add, event_message_received, hello, probe_event, request,
    request_message, view,
};
use crate::support::{count, expected, named, t, whole};

/// 1 if decoding gives a protocol message, 0 if it fails.
fn decoded(bytes: &[u8], sender: Sender) -> i128 {
    i128::from(decode(bytes, sender).is_ok())
}

/// The bytes of a `hello` whose whole number has the bits `number`.
fn hello_with(number: i128) -> Vec<u8> {
    let mut bytes = vec![Kind::Hello.number()];
    let all = number.to_le_bytes();
    bytes.extend_from_slice(&all[..protocol::WHOLE_BYTE_COUNT]);
    bytes
}

/// The bytes of a `request` whose name has the bytes `name` and whose row of arguments has the
/// bytes `row`.
fn request_with(name: &[u8], row: &[u8]) -> Vec<u8> {
    let mut bytes = vec![Kind::Request.number()];
    encode_whole(&mut bytes, Whole::limited(count(name.len())));
    bytes.extend_from_slice(name);
    bytes.extend_from_slice(row);
    bytes
}

/// The bytes of a row with one argument `name` whose tagged value has the type byte `type_byte`
/// and the value bytes `value`.
fn row_of_one(name: &str, type_byte: u8, value: &[u8]) -> Vec<u8> {
    let mut row = Vec::new();
    encode_whole(&mut row, whole(1));
    encode_text(&mut row, name);
    row.push(type_byte);
    row.extend_from_slice(value);
    row
}

/// The bytes of a row whose count is `count` and which holds no named value.
fn row_with_count(count: i64) -> Vec<u8> {
    let mut row = Vec::new();
    encode_whole(&mut row, whole(count));
    row
}

/// Rule: N-PROTO.005
/// Case 6: byte sequences that are no protocol message.
#[test]
fn case_6_byte_sequences_that_are_no_protocol_message() {
    let e = |name: &str| expected(6, name);
    let client = Sender::Client;
    let resume = request("resume", Vec::new());

    let good = [
        hello().encode(),
        command_add().encode(),
        resume.encode(),
        client_setup(&[0, 1]).encode(),
    ];
    let good_count: i128 = good.iter().map(|bytes| decoded(bytes, client)).sum();
    assert_eq!(good_count, e("decoded"));

    let hello_bytes = hello().encode();
    let resume_name = b"resume";
    let truth = ValueType::Truth.number();
    let kinds = u8::try_from(Kind::ALL.len()).unwrap();
    let value_types = u8::try_from(ValueType::ALL.len()).unwrap();
    let mut count_of_kinds = vec![kinds];
    encode_whole(&mut count_of_kinds, whole(0));
    let mut hello_and_zero = hello_bytes.clone();
    hello_and_zero.push(0);
    let below_smallest = i128::from(Whole::SMALLEST.get()) - 1;
    let failing: Vec<(Vec<u8>, DecodeFailure)> = vec![
        (Vec::new(), DecodeFailure::NoKind),
        (count_of_kinds, DecodeFailure::NoKind),
        (
            hello_bytes[..hello_bytes.len() - 1].to_vec(),
            DecodeFailure::Length,
        ),
        (hello_and_zero, DecodeFailure::Length),
        (
            hello_with(below_smallest),
            DecodeFailure::BelowSmallestWhole,
        ),
        (
            request_with(resume_name, &row_with_count(-1)),
            DecodeFailure::Count,
        ),
        (
            request_with(resume_name, &row_with_count(1)),
            DecodeFailure::Count,
        ),
        (
            request_with(&[255, 254], &row_with_count(0)),
            DecodeFailure::Text,
        ),
        (
            request_with(resume_name, &row_of_one("a", value_types, &[])),
            DecodeFailure::NoValueType,
        ),
        (
            request_with(resume_name, &row_of_one("a", truth, &[2])),
            DecodeFailure::Truth,
        ),
    ];
    let mut failures = 0;
    for (bytes, failure) in &failing {
        let result = decode(bytes, client);
        assert_eq!(result, Err(*failure), "{bytes:?}");
        failures += 1;
    }
    assert_eq!(failures, e("decode_failures"));

    assert_eq!(
        decoded(&hello_with(i128::from(Whole::SMALLEST.get())), client),
        e("decoded_smallest_whole_number")
    );
    assert_eq!(
        decoded(&hello_with(i128::from(Whole::SMALLEST.get()) + 1), client),
        e("decoded_one_above_smallest_whole_number")
    );
    let truth_request = |byte: u8| request_with(b"a", &row_of_one("b", truth, &[byte]));
    assert_eq!(
        decoded(&truth_request(0), client),
        e("decoded_truth_byte_0")
    );
    assert_eq!(
        decoded(&truth_request(1), client),
        e("decoded_truth_byte_1")
    );
    assert_eq!(
        decoded(&truth_request(2), client),
        e("decoded_truth_byte_2")
    );
    let name_request = |name: &[u8]| request_with(name, &row_with_count(0));
    assert_eq!(
        decoded(&name_request(&[0xC0, 0x80]), client),
        e("decoded_code_point_with_more_bytes_than_needed")
    );
    assert_eq!(
        decoded(&name_request(&[0xED, 0xA0, 0x80]), client),
        e("decoded_half_of_pair")
    );
    assert_eq!(
        decoded(&name_request(&[0xF4, 0x90, 0x80, 0x80]), client),
        e("decoded_above_largest_code_point")
    );
    assert_eq!(
        decoded(&Message::MatchRemoved.encode(), Sender::Server),
        e("decoded_highest_kind_number")
    );
    assert_eq!(
        decoded(&[kinds], Sender::Server),
        e("decoded_kind_number_above_highest")
    );

    let nine = [
        hello(),
        client_setup(&[0, 1]),
        command_add(),
        request_message(),
        Message::Welcome {
            connection: whole(1),
        },
        Message::Refused {
            reason: REFUSED_VERSION.to_owned(),
        },
        view(vec![probe_event(7)]),
        event_message_received(),
        Message::MatchRemoved,
    ];
    let mut roundtrip_messages = 0;
    let mut differences = 0;
    for message in &nine {
        let first = message.encode();
        let sender = if message.kind().sent_by_client() {
            Sender::Client
        } else {
            Sender::Server
        };
        let Ok(returned) = decode(&first, sender) else {
            continue;
        };
        roundtrip_messages += 1;
        assert_eq!(&returned, message);
        let second = returned.encode();
        differences += first
            .iter()
            .zip(second.iter())
            .filter(|(a, b)| a != b)
            .count()
            + first.len().abs_diff(second.len());
    }
    assert_eq!(roundtrip_messages, e("roundtrip_messages"));
    assert_eq!(count(differences), e("roundtrip_byte_differences"));
}

/// A `request` `message` with the one argument `text`, a text of the letter a repeated so often
/// that the byte sequence has `total` bytes.
fn long_request(total: usize) -> Vec<u8> {
    let empty = request("message", vec![named("text", t(""))])
        .encode()
        .len();
    let text = "a".repeat(total - empty);
    let bytes = request("message", vec![named("text", Value::Text(text))]).encode();
    assert_eq!(bytes.len(), total);
    bytes
}

/// Rule: N-PROTO.005
/// Case 7: the largest byte sequence of a client.
#[test]
fn case_7_largest_byte_sequence_of_a_client() {
    let e = |name: &str| expected(7, name);
    let limit = usize::try_from(CLIENT_BYTE_COUNT_MAX.get()).unwrap();
    let at = long_request(limit);
    assert_eq!(count(at.len()), e("bytes_at_limit"));
    assert_eq!(decoded(&at, Sender::Client), e("decoded_at_limit"));
    assert_eq!(
        decoded(&long_request(limit - 1), Sender::Client),
        e("decoded_below_limit")
    );
    let above = long_request(limit + 1);
    assert_eq!(decode(&above, Sender::Client), Err(DecodeFailure::TooLong));
    assert_eq!(decoded(&above, Sender::Client), e("decoded_above_limit"));
    assert_eq!(
        decoded(&above, Sender::Server),
        e("decoded_above_limit_from_server")
    );
}

/// A list of the depth `depth` (part (e) of N-PROTO.003): a list that holds one list, and so on,
/// down to one empty list.
fn nested_list(depth: i128) -> Value {
    let mut value = Value::List(Vec::new());
    let mut reached = 1;
    while reached < depth {
        value = Value::List(vec![value]);
        reached += 1;
    }
    value
}

/// Rule: N-PROTO.005, N-PROTO.003
/// Case 58: the depth of a list. Part (i) of N-PROTO.005 holds for the byte sequences of a client
/// and of the server; part (e) of N-PROTO.003 gives a list of a named value the depth 1.
#[test]
fn case_58_depth_of_a_list() {
    let limit = i128::from(protocol::LIST_DEPTH_MAX.get());
    assert_eq!(limit, expected(58, "list_depth_limit"));
    let of_client = |depth: i128| {
        let message = request("a", vec![named("b", nested_list(depth))]);
        decoded(&message.encode(), Sender::Client)
    };
    assert_eq!(of_client(4), expected(58, "decoded_list_at_depth_limit"));
    assert_eq!(of_client(3), expected(58, "decoded_list_below_depth_limit"));
    assert_eq!(of_client(5), expected(58, "decoded_list_above_depth_limit"));
    let event = Message::Event(protocol::Event::new("a", vec![named("b", nested_list(5))]));
    assert_eq!(
        decoded(&event.encode(), Sender::Server),
        expected(58, "decoded_list_above_depth_limit_from_server")
    );
    assert_eq!(
        decode(&event.encode(), Sender::Server),
        Err(DecodeFailure::Depth)
    );
    let two = request(
        "a",
        vec![named("b", nested_list(4)), named("c", nested_list(4))],
    );
    assert_eq!(
        decoded(&two.encode(), Sender::Client),
        expected(58, "decoded_two_lists_at_depth_limit")
    );
}

/// Rule: N-PROTO.008
/// A view whose count of view entries is not 0 fails, because no rule of `N2-player-views.md`
/// states the form of a view entry (`Q-N1-005`, recommended option 1).
#[test]
fn view_with_a_view_entry() {
    let mut bytes = view(Vec::new()).encode();
    let entries_at = bytes.len() - protocol::WHOLE_BYTE_COUNT;
    bytes.truncate(entries_at);
    encode_whole(&mut bytes, whole(1));
    bytes.push(ValueType::Whole.number());
    encode_whole(&mut bytes, whole(0));
    assert_eq!(
        decode(&bytes, Sender::Server),
        Err(DecodeFailure::ViewEntry)
    );
}
