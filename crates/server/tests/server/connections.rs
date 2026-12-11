//! Cases 10, 12 to 17, 48 and 52: the world changes only in the server, the answer to a `hello`,
//! the byte sequences that the server rejects, the setup connection, the seats, the seed, the
//! seat table, the value types of a setup and a connection that ends.

use protocol::{
    Kind, Message, PROTOCOL_VERSION, REFUSED_MATCH_EXISTS, REFUSED_VERSION, Value, View,
};
use server::Incoming;
use sim::num::Whole;
use sim::snapshot::State;

use sim::tick::Step;

use crate::support::{
    Harness, TestRandom, client_setup, client_setup_with, count, expected, message_request, named,
    plan_report, probe_command, set, t, w, whole,
};

/// The reversible state of the match and the two values of the ledger of the tick loop, for a
/// comparison before and after an action.
fn state_of(harness: &Harness) -> (State, usize, Vec<i128>) {
    let (world, tick_loop, _) = harness.server.world().unwrap();
    let arrivals = (0..2).map(|player| harness.arrival_count(player)).collect();
    (
        State::of_match(world, tick_loop),
        tick_loop.stored().len(),
        arrivals,
    )
}

/// state_differences: the count of state entries of the reversible state and of the ledger whose
/// value differs between `before` and `after`.
fn differences(before: &(State, usize, Vec<i128>), after: &(State, usize, Vec<i128>)) -> usize {
    before.0.differences(&after.0)
        + usize::from(before.1 != after.1)
        + before
            .2
            .iter()
            .zip(&after.2)
            .filter(|(first, second)| first != second)
            .count()
}

/// Rule: N-SERVER.001, N-SERVER.004
/// Case 10: only the server changes the world, first start. The second start compares the server
/// on the test transport with the in-process server of a bridge, which task PP1-14 builds.
#[test]
fn case_10_only_the_server_changes_the_world() {
    let mut harness = Harness::two_client_match();
    harness.ticks_until(3);
    let before = state_of(&harness);
    let sent = harness.sent_count();
    let view = Message::View(View {
        tick: whole(9),
        rewind_count: whole(0),
        player: whole(0),
        events: Vec::new(),
    });
    harness.send(1, &view);
    harness.send(
        1,
        &Message::Welcome {
            connection: whole(0),
        },
    );
    let after = state_of(&harness);
    assert_eq!(
        count(differences(&before, &after)),
        expected(10, "state_differences")
    );
    assert_eq!(
        count(harness.stored().len()),
        expected(10, "commands_stored")
    );
    assert_eq!(harness.sent_count(), sent);
}

/// The answers that client `client` received, as kind numbers.
fn answer_kinds(harness: &Harness, client: usize) -> Vec<i128> {
    harness
        .received(client)
        .iter()
        .map(|message| i128::from(message.kind().number()))
        .collect()
}

/// The connection number of the `welcome` that client `client` received.
fn welcome_number(harness: &Harness, client: usize) -> i128 {
    harness
        .received(client)
        .iter()
        .find_map(|message| match message {
            Message::Welcome { connection } => Some(i128::from(connection.get())),
            _ => None,
        })
        .expect("a welcome")
}

/// Rule: N-SERVER.003
/// Case 12: the answer to a hello.
#[test]
fn case_12_answer_to_a_hello() {
    let e = |name: &str| expected(12, name);
    let mut harness = Harness::new();
    let hello = |version: Whole| Message::Hello { version };
    harness.welcome(&[0, 1, 2]);
    harness.send(3, &hello(PROTOCOL_VERSION - Whole::ONE));
    harness.send(3, &hello(PROTOCOL_VERSION + Whole::ONE));
    harness.send(3, &hello(PROTOCOL_VERSION));
    harness.send(0, &client_setup(&[0, 1]));
    harness.send(4, &hello(PROTOCOL_VERSION));
    harness.send(4, &hello(PROTOCOL_VERSION + Whole::ONE));

    assert_eq!(answer_kinds(&harness, 0)[0], e("answer_kind_at_version"));
    let third = answer_kinds(&harness, 3);
    assert_eq!(third[0], e("answer_kind_below_version"));
    assert_eq!(third[1], e("answer_kind_above_version"));
    assert_eq!(welcome_number(&harness, 0), e("connection_number_of_first"));
    assert_eq!(
        welcome_number(&harness, 1),
        e("connection_number_of_second")
    );
    assert_eq!(welcome_number(&harness, 2), e("connection_number_of_third"));
    assert_eq!(
        welcome_number(&harness, 3),
        e("connection_number_of_refused_client_after_right_hello")
    );
    let bytes_of = |client: usize, position: usize| {
        harness
            .log
            .iter()
            .filter(|(connection, _)| *connection == client)
            .nth(position)
            .map(|(_, bytes)| count(bytes.len()))
            .unwrap()
    };
    assert_eq!(bytes_of(3, 0), e("bytes_of_refusal_of_version"));
    let fourth = harness.received(4);
    let refused_with = |message: &Message, reason: &str| {
        i128::from(matches!(message, Message::Refused { reason: found } if found == reason))
    };
    assert_eq!(
        refused_with(&fourth[0], REFUSED_MATCH_EXISTS),
        e("refused_while_match_exists")
    );
    assert_eq!(bytes_of(4, 0), e("bytes_of_refusal_while_match_exists"));
    assert_eq!(
        refused_with(&fourth[1], REFUSED_VERSION),
        e("refused_for_version_while_match_exists")
    );
}

/// Rule: N-SERVER.004
/// Case 13: byte sequences that the server rejects.
#[test]
fn case_13_byte_sequences_that_the_server_rejects() {
    let mut harness = Harness::two_client_match();
    harness.ticks_until(2);
    let before = state_of(&harness);
    let sent = harness.sent_count();
    harness.send(2, &probe_command("add", 5));
    harness.welcome(&[0]);
    harness.send_bytes(1, Vec::new());
    harness.send(1, &Message::MatchRemoved);
    let after = state_of(&harness);
    assert_eq!(
        count(harness.sent_count() - sent),
        expected(13, "protocol_messages_sent")
    );
    assert_eq!(
        count(differences(&before, &after)),
        expected(13, "state_differences")
    );
    assert_eq!(
        count(harness.stored().len()),
        expected(13, "commands_stored")
    );
    assert_eq!(
        count(harness.server.welcomed_count()),
        expected(13, "connections_welcomed")
    );
}

/// Rule: N-SERVER.005, N-SERVER.016
/// Case 14: only the first client sends the setup.
#[test]
fn case_14_only_the_first_client_sends_the_setup() {
    let e = |name: &str| expected(14, name);
    let mut harness = Harness::new();
    harness.welcome(&[0, 1]);
    harness.send(1, &client_setup(&[0, 1]));
    assert_eq!(
        i128::from(harness.server.match_exists()),
        e("matches_started_by_client_1")
    );
    harness.send(0, &client_setup(&[0, 1]));
    assert_eq!(
        count(harness.events(1, "setup_rejected")),
        e("setup_rejected_events_of_client_1")
    );
    assert_eq!(
        count(harness.events(0, "setup_rejected")),
        e("setup_rejected_events_of_client_0")
    );
    assert_eq!(
        i128::from(harness.server.match_exists()),
        e("matches_started_by_client_0")
    );
}

/// Client 0 sends `setup`; returns 1 if a match started, and has the server program remove it.
fn started(harness: &mut Harness, setup: &Message) -> i128 {
    harness.send(0, setup);
    let started = harness.server.match_exists();
    if started {
        harness.inbox.push(Incoming::RemovalOrder);
        harness.run();
    }
    i128::from(started)
}

/// Rule: N-SERVER.006
/// Case 15: the seats of a setup.
#[test]
fn case_15_seats_of_a_setup() {
    let e = |name: &str| expected(15, name);
    let mut harness = Harness::new();
    harness.welcome(&[0, 1, 2]);
    let computers = client_setup_with(&[], |values| {
        set(
            values,
            "player_kinds",
            Value::List(vec![t("computer"), t("computer")]),
        )
    });
    let kinds_five = client_setup_with(&[0], |values| set(values, "player_kinds", w(5)));
    let starts = [
        ("started_with_seats_0_1", client_setup(&[0, 1])),
        ("started_with_seats_2_0", client_setup(&[2, 0])),
        ("started_with_one_seat", client_setup(&[0])),
        ("started_with_three_seats", client_setup(&[0, 1, 2])),
        ("started_with_seat_twice", client_setup(&[1, 1])),
        ("started_with_unknown_connection", client_setup(&[0, 3])),
        ("started_with_negative_connection", client_setup(&[0, -1])),
        ("started_with_computers_and_no_seat", computers),
        (
            "started_with_kinds_that_are_no_list_and_one_seat",
            kinds_five,
        ),
    ];
    let mut rejected = 0;
    for (position, (name, setup)) in starts.iter().enumerate() {
        let before = harness.events(0, "setup_rejected");
        assert_eq!(started(&mut harness, setup), e(name), "{name}");
        // The eighth setup is not counted (section 9, case 15).
        if position != 7 {
            rejected += harness.events(0, "setup_rejected") - before;
        }
    }
    assert_eq!(count(rejected), e("setup_rejected_events"));
}

/// `setup.seed` of the match that exists: the value `seed` of the setup that the server handed to
/// match setup.
fn seed_of(harness: &Harness) -> i128 {
    match protocol::single(harness.server.setup().unwrap(), "seed") {
        Some(Value::Whole(seed)) => i128::from(seed.get()),
        other => panic!("the setup holds no seed: {other:?}"),
    }
}

/// Rule: N-SERVER.007, N-SERVER.006
/// Case 16: the seed of a match.
#[test]
fn case_16_seed_of_a_match() {
    let e = |name: &str| expected(16, name);
    let random = TestRandom::default();
    let mut harness = Harness::with_random(random.clone());
    harness.welcome(&[0, 1]);
    let seeds = [
        ("seed_of_first_match", [1, 0, 0, 0, 0, 0, 0, 0]),
        ("seed_of_second_match", [255; 8]),
        ("seed_of_third_match", [0, 0, 0, 0, 0, 0, 0, 128]),
        ("seed_of_fourth_match", [2, 1, 0, 0, 0, 0, 0, 0]),
    ];
    for (name, bytes) in seeds {
        random.give(&bytes);
        let taken = random.taken();
        harness.send(0, &client_setup(&[0, 1]));
        assert_eq!(seed_of(&harness), e(name), "{name}");
        assert_eq!(
            count(random.taken() - taken),
            e("bytes_taken_for_one_match")
        );
        harness.inbox.push(Incoming::RemovalOrder);
        harness.run();
    }
    let with_seed = client_setup_with(&[0, 1], |values| {
        let position = values
            .iter()
            .position(|named| named.name == "map_number")
            .unwrap();
        values.insert(position + 1, named("seed", w(5)));
    });
    let taken = random.taken();
    assert_eq!(
        started(&mut harness, &with_seed),
        e("started_with_seed_in_setup")
    );
    assert_eq!(
        count(random.taken() - taken),
        e("bytes_taken_for_rejected_setup")
    );
    let taken = random.taken();
    started(&mut harness, &client_setup(&[1, 1]));
    assert_eq!(
        count(random.taken() - taken),
        e("bytes_taken_for_setup_with_seat_twice")
    );
    random.fail();
    let before = harness.events(0, "setup_rejected");
    assert_eq!(
        started(&mut harness, &client_setup(&[0, 1])),
        e("started_with_failing_random_source")
    );
    assert_eq!(
        count(harness.events(0, "setup_rejected") - before),
        e("setup_rejected_events_with_failing_random_source")
    );
}

/// Rule: N-SERVER.008, N-SERVER.014
/// Case 17: the seat table.
#[test]
fn case_17_seat_table() {
    let e = |name: &str| expected(17, name);
    let mut harness = Harness::new();
    harness.welcome(&[0, 1, 2]);
    let setup = client_setup_with(&[1, 0], |values| {
        set(values, "player_count", w(4));
        set(
            values,
            "player_kinds",
            Value::List(vec![t("computer"), t("human"), t("human"), t("computer")]),
        );
        set(values, "teams", Value::List(vec![w(2), w(0), w(2), w(1)]));
    });
    harness.send(0, &setup);
    harness.ticks_until(1);
    harness.send(0, &probe_command("add", 5));
    let before = harness.sent_count();
    harness.ticks_until(2);
    let views_0 = harness.views(0);
    let views_1 = harness.views(1);
    assert!(views_0.iter().all(|view| view.player == views_0[0].player));
    assert_eq!(
        i128::from(views_0[0].player.get()),
        e("player_number_in_views_of_client_0")
    );
    assert_eq!(
        i128::from(views_1[0].player.get()),
        e("player_number_in_views_of_client_1")
    );
    assert_eq!(count(harness.views(2).len()), e("views_of_client_2"));
    assert_eq!(
        i128::from(views_0[0].tick.get()),
        e("tick_number_of_first_view")
    );
    assert_eq!(
        i128::from(harness.stored()[0].player.get()),
        e("player_number_of_command_of_client_0")
    );
    let after: Vec<usize> = harness.log[before..]
        .iter()
        .filter(|(_, bytes)| bytes[0] == Kind::View.number())
        .map(|(connection, _)| *connection)
        .collect();
    let position = |client: usize| count(after.iter().position(|c| *c == client).unwrap() + 1);
    assert_eq!(position(1), e("position_of_view_of_client_1"));
    assert_eq!(position(0), e("position_of_view_of_client_0"));
}

/// Rule: N-PROTO.010
/// Case 48: the value types of a setup. Each setup differs from the setup with the
/// `player_kinds` computer, computer and no seat in one value; the server program removes each
/// match that started.
#[test]
fn case_48_value_types_of_a_setup() {
    let e = |name: &str| expected(48, name);
    let mut harness = Harness::new();
    harness.welcome(&[0]);
    let computers = || Value::List(vec![t("computer"), t("computer")]);
    let pair = || Value::List(vec![t("sim.tick.rate"), t("20")]);
    let with = |name: &'static str, value: Value| {
        client_setup_with(&[], move |values| {
            set(values, "player_kinds", computers());
            set(values, name, value);
        })
    };
    let starts = [
        (
            "started_with_value_types_of_rule",
            with("player_kinds", computers()),
        ),
        (
            "started_with_pair_as_list_of_two_texts",
            with("parameter_changes", Value::List(vec![pair()])),
        ),
        (
            "started_with_pair_as_two_entries",
            with(
                "parameter_changes",
                Value::List(vec![t("sim.tick.rate"), t("20")]),
            ),
        ),
        (
            "started_with_pair_of_three_texts",
            with(
                "parameter_changes",
                Value::List(vec![Value::List(vec![
                    t("sim.tick.rate"),
                    t("20"),
                    t("20"),
                ])]),
            ),
        ),
        (
            "started_with_fixed_player_count",
            with(
                "player_count",
                Value::Fixed(sim::num::Fixed::from_whole(whole(2))),
            ),
        ),
        (
            "started_with_truth_as_player_count",
            with("player_count", Value::Truth(true)),
        ),
        (
            "started_with_texts_as_teams",
            with("teams", Value::List(vec![t("0"), t("1")])),
        ),
        (
            "started_with_whole_number_as_map_kind",
            with("map_kind", w(0)),
        ),
    ];
    let before = harness.events(0, "setup_rejected");
    for (name, setup) in &starts {
        assert_eq!(started(&mut harness, setup), e(name), "{name}");
    }
    assert_eq!(
        count(harness.events(0, "setup_rejected") - before),
        e("setup_rejected_events")
    );
}

/// Rule: N-PROTO.010
/// Each value type that N-PROTO.010 states for a setup value is accepted, and a value of another
/// value type under the same name is not; a name that the rule does not list is left to match
/// setup (F-SETUP.001).
#[test]
fn value_types_of_every_setup_value() {
    let agree = |name: &str, value: Value| protocol::setup_value_types_agree(&[named(name, value)]);
    for name in [
        "player_count",
        "map_width",
        "map_height",
        "map_number",
        "seed",
    ] {
        assert!(agree(name, w(1)), "{name}");
        assert!(!agree(name, t("1")), "{name}");
    }
    for name in [
        "map_kind",
        "match_speed",
        "pause_orders",
        "recorded_messages",
        "surrendered_player",
    ] {
        assert!(agree(name, t("a")), "{name}");
        assert!(!agree(name, w(1)), "{name}");
    }
    assert!(agree("player_kinds", Value::List(vec![t("human")])));
    assert!(!agree("player_kinds", Value::List(vec![w(1)])));
    assert!(agree("teams", Value::List(vec![w(0)])));
    assert!(!agree("teams", t("0")));
    assert!(agree("parameter_changes", Value::List(Vec::new())));
    assert!(!agree(
        "parameter_changes",
        Value::List(vec![Value::List(vec![t("a")])])
    ));
    assert!(agree("unlisted", Value::Truth(true)));
}

/// Rule: N-SERVER.021, N-SERVER.005, N-SERVER.003
/// Case 52: a connection that ends, first start. The second to the fifth start need pauses and
/// the command `surrender` (F-SETUP.028, F-SETUP.033, F-SETUP.045), which this build lacks.
#[test]
fn case_52_connection_that_ends() {
    let e = |name: &str| expected(52, name);
    let mut harness = Harness::new();
    harness.welcome(&[0, 1, 2]);
    harness.send(0, &client_setup(&[0, 1]));
    harness.ticks_until(2);
    plan_report(3, Step::Work, Some(1), 7);
    let before = state_of(&harness);
    let from = harness.sent_count();
    harness.inbox.push(Incoming::Ended(1));
    harness.run();
    assert_eq!(
        count(differences(&before, &state_of(&harness))),
        e("state_differences")
    );
    harness.ticks_until(3);
    assert_eq!(
        count(harness.server.held_events(whole(1)).unwrap()),
        e("events_held_for_player_1")
    );
    harness.send(0, &message_request(t("all"), "hi"));
    harness.ticks_until(5);
    harness.inbox.push(Incoming::RemovalOrder);
    harness.run();
    harness.inbox.push(Incoming::Ended(0));
    harness.run();
    let after_end = |client: usize, kind: Kind| {
        let messages = harness.log[from..]
            .iter()
            .filter(|(connection, bytes)| *connection == client && bytes[0] == kind.number())
            .count();
        count(messages)
    };
    assert_eq!(after_end(1, Kind::View), e("views_of_client_1"));
    assert_eq!(after_end(0, Kind::View), e("views_of_client_0"));
    assert_eq!(after_end(0, Kind::Event), e("event_messages_of_client_0"));
    assert_eq!(after_end(1, Kind::Event), e("event_messages_of_client_1"));
    assert_eq!(
        after_end(1, Kind::MatchRemoved),
        e("match_removed_messages_of_client_1")
    );
    assert_eq!(
        after_end(0, Kind::MatchRemoved),
        e("match_removed_messages_of_client_0")
    );
    harness.welcome(&[3]);
    let setup = client_setup_with(&[2], |values| {
        set(
            values,
            "player_kinds",
            Value::List(vec![t("human"), t("computer")]),
        )
    });
    harness.send(2, &setup);
    assert_eq!(
        i128::from(harness.server.match_exists()),
        e("started_by_client_2_after_end_of_client_0")
    );
    assert_eq!(
        i128::from(harness.server.connection_number(3).unwrap().get()),
        e("connection_number_of_client_3")
    );
}
