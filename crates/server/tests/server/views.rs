//! Cases 25 to 28: a client never receives the full world, the delivery of events, the seed
//! stays with the server, and the removal of a match.

use protocol::{Kind, Message, Value, View};
use server::Incoming;
use sim::tick::Step;

use crate::support::{
    Harness, TestRandom, client_setup, count, draw_every_tick, expected, message_request,
    plan_arrival, plan_report, probe_command, report_every_tick, t,
};

/// The view of the tick `tick` that client `client` received last.
fn view_of_tick(harness: &Harness, client: usize, tick: i64) -> View {
    harness
        .views(client)
        .into_iter()
        .rev()
        .find(|view| view.tick.get() == tick)
        .unwrap_or_else(|| panic!("no view of the tick {tick}"))
}

/// The bytes of the last byte sequence that client `client` received.
fn last_bytes(harness: &Harness, client: usize) -> usize {
    harness
        .log
        .iter()
        .rev()
        .find(|(connection, _)| *connection == client)
        .map(|(_, bytes)| bytes.len())
        .unwrap()
}

/// The `amount` of a probe event.
fn amount(event: &protocol::Event) -> i128 {
    match protocol::single(&event.content, "amount") {
        Some(Value::Whole(amount)) => i128::from(amount.get()),
        other => panic!("{other:?}"),
    }
}

/// Rule: N-SERVER.015, N-SERVER.016
/// Case 25: a client never receives the full world.
#[test]
fn case_25_client_never_receives_the_full_world() {
    let e = |name: &str| expected(25, name);
    plan_report(4, Step::Work, Some(1), 7);
    let mut harness = Harness::two_client_match();
    let after_tick_0 = harness.log.len();
    harness.ticks_until(1);
    harness.send(0, &probe_command("add", 150));
    harness.ticks_until(4);
    assert_eq!(harness.probe_value(), 150);
    assert_eq!(
        count(last_bytes(&harness, 0)),
        e("bytes_of_view_of_client_0")
    );
    assert_eq!(
        count(last_bytes(&harness, 1)),
        e("bytes_of_view_of_client_1")
    );
    let (_, _, snapshots) = harness.server.world().unwrap();
    assert_eq!(count(snapshots.stored().len()), e("snapshots"));
    assert_eq!(count(harness.stored().len()), e("commands_stored"));
    let others = harness.log[after_tick_0..]
        .iter()
        .filter(|(_, bytes)| bytes[0] != Kind::View.number())
        .count();
    assert_eq!(count(others), e("protocol_messages_of_other_kinds"));
}

/// Rule: N-SERVER.016, N-SERVER.014
/// Case 26: the delivery of events. The part of the first start during a pause is not built,
/// because the pauses (F-SETUP.028) are not; the bytes of the `event` protocol message of a
/// direct request `message` are tested on a request handled at once, with the stand-in of the
/// test program for F-SETUP.034.
#[test]
fn case_26_delivery_of_events() {
    let e = |name: &str| expected(26, name);
    plan_report(2, Step::Work, None, 4);
    plan_report(3, Step::Work, Some(1), 7);
    plan_report(3, Step::Combat, Some(1), 9);
    let mut harness = Harness::two_client_match();
    harness.ticks_until(5);
    let events =
        |client: usize, tick: i64| count(view_of_tick(&harness, client, tick).events.len());
    assert_eq!(events(0, 2), e("events_in_view_of_tick_2_of_client_0"));
    assert_eq!(events(1, 2), e("events_in_view_of_tick_2_of_client_1"));
    assert_eq!(events(1, 3), e("events_in_view_of_tick_3_of_client_1"));
    assert_eq!(events(0, 3), e("events_in_view_of_tick_3_of_client_0"));
    assert_eq!(events(1, 4), e("events_in_view_of_tick_4_of_client_1"));
    let third = view_of_tick(&harness, 1, 3);
    assert_eq!(
        amount(&third.events[0]),
        e("first_amount_in_view_of_client_1")
    );
    assert_eq!(
        amount(&third.events[1]),
        e("second_amount_in_view_of_client_1")
    );
    harness.send(0, &message_request(t("all"), "hi"));
    assert_eq!(count(last_bytes(&harness, 0)), e("bytes_of_event_message"));
    assert_eq!(count(last_bytes(&harness, 1)), e("bytes_of_event_message"));
}

/// Rule: N-SERVER.016, N-SERVER.014
/// Case 26, second start: the match of case 24 with a probe that reports one probe event to the
/// view of the player 0 in `step_work` of every tick.
#[test]
fn case_26_events_of_replayed_ticks() {
    let e = |name: &str| expected(26, name);
    report_every_tick(0);
    let harness = crate::ticks::case_24_match();
    let views = harness.views(0);
    let before = &views[27];
    assert_eq!(before.tick.get(), 27);
    assert_eq!(count(before.events.len()), e("events_in_view_of_tick_27"));
    let replayed = &views[28..];
    for view in replayed {
        assert_eq!(
            count(view.events.len()),
            e("events_in_each_view_of_replayed_tick")
        );
    }
    let sum: usize = replayed.iter().map(|view| view.events.len()).sum();
    assert_eq!(count(sum), e("events_of_replayed_ticks"));
}

/// Rule: N-SERVER.019, N-SERVER.007
/// Case 27: the seed stays with the server.
#[test]
fn case_27_seed_stays_with_the_server() {
    let e = |name: &str| expected(27, name);
    draw_every_tick();
    let run = |bytes: &[u8]| {
        let random = TestRandom::default();
        random.give(bytes);
        let mut harness = Harness::with_random(random);
        harness.welcome(&[0, 1]);
        harness.send(0, &client_setup(&[0, 1]));
        harness.ticks_until(10);
        harness
    };
    let first = run(&[21, 124, 74, 127, 185, 121, 55, 30]);
    let second = run(&[0; 8]);
    let seed =
        |harness: &Harness| protocol::single(harness.server.setup().unwrap(), "seed").cloned();
    assert_eq!(i128::from(seed(&first) != seed(&second)), e("seeds_differ"));
    let random = |harness: &Harness| harness.server.world().unwrap().1.random_state();
    assert_eq!(
        i128::from(random(&first) != random(&second)),
        e("random_states_differ")
    );
    assert_eq!(count(first.log.len()), e("protocol_messages_compared"));
    let differences: usize = first
        .log
        .iter()
        .zip(&second.log)
        .map(|((_, a), (_, b))| {
            a.iter().zip(b).filter(|(x, y)| x != y).count() + a.len().abs_diff(b.len())
        })
        .sum();
    assert_eq!(count(differences), e("protocol_message_byte_differences"));
}

/// Rule: N-SERVER.017
/// Case 28: the removal of a match.
#[test]
fn case_28_removal_of_a_match() {
    let e = |name: &str| expected(28, name);
    let mut harness = Harness::two_client_match();
    harness.ticks_until(1);
    harness.send(0, &probe_command("add", 5));
    harness.ticks_until(3);
    let at_order = harness.log.len();
    harness.inbox.push(Incoming::RemovalOrder);
    harness.run();
    let removed = |client: usize| {
        harness
            .received(client)
            .iter()
            .filter(|message| **message == Message::MatchRemoved)
            .count()
    };
    assert_eq!(count(removed(0)), e("match_removed_messages_of_client_0"));
    assert_eq!(count(removed(1)), e("match_removed_messages_of_client_1"));
    let stored = harness
        .server
        .world()
        .map(|(_, tick_loop, _)| tick_loop.stored().len())
        .unwrap_or(0);
    assert_eq!(count(stored), e("commands_stored_after_removal"));
    harness.clock.set(150_000_000);
    harness.run();
    let before_second_order = harness.log.len();
    harness.inbox.push(Incoming::RemovalOrder);
    harness.run();
    assert_eq!(
        count(harness.log.len() - before_second_order),
        e("protocol_messages_sent_for_order_without_match")
    );
    harness.welcome(&[2]);
    let before_setup = harness.log.len();
    let views_after_removal = harness.log[at_order..before_setup]
        .iter()
        .filter(|(_, bytes)| bytes[0] == Kind::View.number())
        .count();
    assert_eq!(count(views_after_removal), e("views_after_removal"));
    let number = harness.server.connection_number(2).unwrap();
    assert_eq!(
        i128::from(number.get()),
        e("connection_number_after_removal")
    );
    harness.send(0, &client_setup(&[0, 1]));
    assert_eq!(
        i128::from(harness.server.match_exists()),
        e("matches_started_after_removal")
    );
    let first_view = harness.views(0).last().unwrap().clone();
    assert_eq!(
        i128::from(first_view.tick.get()),
        e("tick_number_of_first_view_of_second_match")
    );
}

/// Rule: N-SERVER.017
/// Case 28, second start: a probe in `step_work` of the tick 5 has the server program order the
/// removal.
#[test]
fn case_28_removal_ordered_during_a_tick() {
    let e = |name: &str| expected(28, name);
    plan_arrival(5, Incoming::RemovalOrder);
    let mut harness = Harness::two_client_match();
    harness.ticks_until(4);
    let before = harness.log.len();
    harness.tick();
    let sent = &harness.log[before..];
    assert_eq!(
        count(sent.len()),
        e("protocol_messages_sent_in_tick_of_order")
    );
    let position = |client: usize, kind: Kind| {
        count(
            sent.iter()
                .position(|(c, bytes)| *c == client && bytes[0] == kind.number())
                .unwrap()
                + 1,
        )
    };
    assert_eq!(
        position(0, Kind::View),
        e("position_of_view_of_client_0_before_removal")
    );
    assert_eq!(
        position(1, Kind::View),
        e("position_of_view_of_client_1_before_removal")
    );
    assert_eq!(
        position(0, Kind::MatchRemoved),
        e("position_of_match_removed_of_client_0")
    );
    assert_eq!(
        position(1, Kind::MatchRemoved),
        e("position_of_match_removed_of_client_1")
    );
    let view = match protocol::decode(&sent[0].1, protocol::Sender::Server) {
        Ok(Message::View(view)) => view,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        i128::from(view.tick.get()),
        e("tick_number_of_view_before_removal")
    );
    assert!(!harness.server.match_exists());
}
