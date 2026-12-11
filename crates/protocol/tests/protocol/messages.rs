//! Cases 4 and 5: the protocol messages of a client and of the server, and the protocol messages
//! that the decoding tests share.

use protocol::{Event, Message, PROTOCOL_VERSION, REFUSED_MATCH_EXISTS, REFUSED_VERSION, View};

use crate::support::{client_setup_values, count, expected, named, t, w, whole};

/// The `hello` with the protocol version of the build.
pub fn hello() -> Message {
    Message::Hello {
        version: PROTOCOL_VERSION,
    }
}

/// The client setup with the seats `seats`.
pub fn client_setup(seats: &[i64]) -> Message {
    Message::Setup {
        values: client_setup_values(),
        seats: seats.iter().map(|seat| whole(*seat)).collect(),
    }
}

/// The `command` of case 4: the rewind count 0, the name `add` and the argument `content`, the
/// whole number 5.
pub fn command_add() -> Message {
    Message::Command {
        rewind_count: whole(0),
        name: "add".to_owned(),
        arguments: vec![named("content", w(5))],
    }
}

/// A `request` with the name `name` and the arguments `arguments`.
pub fn request(name: &str, arguments: Vec<protocol::NamedValue>) -> Message {
    Message::Request {
        name: name.to_owned(),
        arguments,
    }
}

/// The `request` `message` of case 4.
pub fn request_message() -> Message {
    request(
        "message",
        vec![named("recipients", t("team")), named("text", t("hi"))],
    )
}

/// A probe event with the `amount` `amount`.
pub fn probe_event(amount: i64) -> Event {
    Event::new("probe_event", vec![named("amount", w(amount))])
}

/// A `view` with the tick number 3, the rewind count 0, the player number 1 and the events
/// `events`.
pub fn view(events: Vec<Event>) -> Message {
    Message::View(View {
        tick: whole(3),
        rewind_count: whole(0),
        player: whole(1),
        events,
    })
}

/// The `event` of case 5: `message_received` with the `sender` 0, the `recipients` all and the
/// `text` hi.
pub fn event_message_received() -> Message {
    Message::Event(Event::new(
        "message_received",
        vec![
            named("sender", w(0)),
            named("recipients", t("all")),
            named("text", t("hi")),
        ],
    ))
}

/// Rule: N-PROTO.004
/// Case 4: the protocol messages of a client.
#[test]
fn case_4_protocol_messages_of_a_client() {
    let e = |name: &str| expected(4, name);
    let hello = hello().encode();
    assert_eq!(count(hello.len()), e("bytes_of_hello"));
    assert_eq!(i128::from(hello[0]), e("first_byte_of_hello"));
    assert_eq!(i128::from(hello[1]), e("second_byte_of_hello"));
    assert_eq!(
        count(client_setup(&[0, 1]).encode().len()),
        e("bytes_of_setup")
    );
    let command = command_add().encode();
    assert_eq!(count(command.len()), e("bytes_of_command"));
    assert_eq!(i128::from(command[0]), e("first_byte_of_command"));
    assert_eq!(i128::from(command[1]), e("second_byte_of_command"));
    assert_eq!(i128::from(command[9]), e("tenth_byte_of_command"));
    assert_eq!(
        count(request("resume", Vec::new()).encode().len()),
        e("bytes_of_request_resume")
    );
    assert_eq!(
        count(request_message().encode().len()),
        e("bytes_of_request_message")
    );
}

/// Rule: N-PROTO.008
/// Case 5: the protocol messages of the server.
#[test]
fn case_5_protocol_messages_of_the_server() {
    let e = |name: &str| expected(5, name);
    let welcome = Message::Welcome {
        connection: whole(1),
    }
    .encode();
    assert_eq!(count(welcome.len()), e("bytes_of_welcome"));
    assert_eq!(i128::from(welcome[1]), e("second_byte_of_welcome"));
    let refused = |reason: &str| {
        Message::Refused {
            reason: reason.to_owned(),
        }
        .encode()
        .len()
    };
    assert_eq!(
        count(refused(REFUSED_VERSION)),
        e("bytes_of_refused_version")
    );
    assert_eq!(
        count(refused(REFUSED_MATCH_EXISTS)),
        e("bytes_of_refused_match_exists")
    );
    assert_eq!(
        count(view(Vec::new()).encode().len()),
        e("bytes_of_view_without_events")
    );
    assert_eq!(
        count(view(vec![probe_event(7)]).encode().len()),
        e("bytes_of_view_with_one_event")
    );
    assert_eq!(
        count(event_message_received().encode().len()),
        e("bytes_of_event")
    );
    assert_eq!(
        count(Message::MatchRemoved.encode().len()),
        e("bytes_of_match_removed")
    );
}
