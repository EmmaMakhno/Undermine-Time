//! Cases 21 to 24, 29 and 53: the order of the acts between two ticks, the pace of a server with
//! clients, the views of a match and of a rewind, the threads of the jobs, and the values that the
//! server program keeps.

use protocol::{Kind, Message};
use server::{Act, Incoming, thread_count};

use crate::support::{
    Harness, count, expected, message_request, plan_arrival, plan_during_request, probe_command, t,
};

/// Rule: N-SERVER.012, N-SERVER.014
/// Case 21: the order of the acts between two ticks. The direct request `message` is handled by
/// the stand-in of the test program, because F-SETUP.034 is not built.
#[test]
fn case_21_order_of_the_acts_between_two_ticks() {
    let e = |name: &str| expected(21, name);
    let mut harness = Harness::two_client_match();
    harness.ticks_until(5);
    harness.send(0, &probe_command("order", 2));
    let hello = Message::Hello {
        version: protocol::PROTOCOL_VERSION,
    };
    plan_arrival(6, Incoming::Bytes(2, hello.encode()));
    plan_arrival(
        6,
        Incoming::Bytes(1, message_request(t("all"), "hi").encode()),
    );
    plan_arrival(6, Incoming::Bytes(1, probe_command("add", 5).encode()));
    plan_during_request(Incoming::Bytes(0, message_request(t("all"), "ho").encode()));
    harness.server.follow_acts();
    let before = harness.log.len();
    harness.tick();
    let acts = harness.server.take_acts();

    // The six things that the case follows, in the order in which they happened.
    let view = acts
        .iter()
        .position(|act| *act == Act::Sent(1, Kind::View))
        .unwrap();
    let refused = acts
        .iter()
        .position(|act| *act == Act::Sent(2, Kind::Refused))
        .unwrap();
    let events: Vec<usize> = acts
        .iter()
        .enumerate()
        .filter(|(_, act)| **act == Act::Sent(1, Kind::Event))
        .map(|(position, _)| position)
        .collect();
    let rewind = acts
        .iter()
        .position(|act| *act == Act::RewindEnded)
        .unwrap();
    let taken = acts
        .iter()
        .position(|act| matches!(act, Act::CommandTaken(_)))
        .unwrap();
    let mut order = [
        ("position_of_view", view),
        ("position_of_hello", refused),
        ("position_of_request", events[0]),
        ("position_of_request_that_arrived_in_act_c", events[1]),
        ("position_of_rewind", rewind),
        ("position_of_command", taken),
    ];
    order.sort_by_key(|(_, at)| *at);
    for (position, (name, _)) in order.iter().enumerate() {
        assert_eq!(count(position + 1), e(name), "{name}");
    }
    assert!(acts.contains(&Act::CommandTaken(false)));
    assert_eq!(
        count(harness.stored().len()),
        e("commands_stored_after_rewind")
    );

    let views: Vec<_> = harness.log[before..]
        .iter()
        .filter(|(client, bytes)| *client == 1 && bytes[0] == Kind::View.number())
        .map(
            |(_, bytes)| match protocol::decode(bytes, protocol::Sender::Server) {
                Ok(Message::View(view)) => view,
                other => panic!("{other:?}"),
            },
        )
        .collect();
    assert_eq!(i128::from(views[0].tick.get()), e("tick_number_of_view"));
    assert_eq!(
        i128::from(views[0].rewind_count.get()),
        e("rewind_count_of_view")
    );
    assert_eq!(
        count(views.len() - 1),
        e("views_of_replayed_ticks_of_client_1")
    );
    let last = views.last().unwrap();
    assert_eq!(
        i128::from(last.tick.get()),
        e("tick_number_of_last_view_of_rewind")
    );
    assert_eq!(
        i128::from(last.rewind_count.get()),
        e("rewind_count_of_last_view_of_rewind")
    );
}

/// Rule: N-SERVER.013
/// Case 22: the pace of a server with clients, the first and the second start. The third start,
/// a server without clients, is not built.
#[test]
fn case_22_pace_of_a_server_with_clients() {
    let e = |name: &str| expected(22, name);
    let mut harness = Harness::two_client_match();
    assert_eq!(harness.server.tick_duration().unwrap(), e("tick_duration"));
    let readings = [
        (49_999_999, "ticks_one_nanosecond_before_first_due_time"),
        (50_000_000, "ticks_at_first_due_time"),
        (50_000_001, "ticks_one_nanosecond_after_first_due_time"),
        (100_000_000, "ticks_at_second_due_time"),
        (
            200_000_001,
            "ticks_when_late_by_more_than_one_tick_duration",
        ),
        (250_000_000, "ticks_one_nanosecond_before_new_due_time"),
        (250_000_001, "ticks_at_new_due_time"),
    ];
    for (reading, name) in readings {
        harness.clock.set(reading);
        harness.run();
        assert_eq!(i128::from(harness.sim_tick()), e(name), "{name}");
    }

    let mut second = Harness::two_client_match();
    for reading in [100_000_000, 200_000_000] {
        second.clock.set(reading);
        second.run();
    }
    assert_eq!(
        i128::from(second.sim_tick()),
        e("ticks_when_late_by_one_tick_duration")
    );
}

/// Rule: N-SERVER.014
/// Case 23: the views of a match.
#[test]
fn case_23_views_of_a_match() {
    let e = |name: &str| expected(23, name);
    let mut harness = Harness::two_client_match();
    harness.ticks_until(4);
    let before = harness.log.len();
    harness.ticks_until(5);
    assert_eq!(count(harness.views(0).len()), e("views_of_client_0"));
    assert_eq!(count(harness.views(1).len()), e("views_of_client_1"));
    assert_eq!(
        i128::from(harness.views(0).last().unwrap().tick.get()),
        e("tick_number_of_last_view")
    );
    for (_, bytes) in harness
        .log
        .iter()
        .filter(|(_, bytes)| bytes[0] == Kind::View.number())
    {
        assert_eq!(count(bytes.len()), e("bytes_of_each_view"));
    }
    let after: Vec<usize> = harness.log[before..]
        .iter()
        .map(|(client, _)| *client)
        .collect();
    assert_eq!(
        count(after.iter().position(|c| *c == 0).unwrap() + 1),
        e("position_of_view_of_player_0")
    );
    assert_eq!(
        count(after.iter().position(|c| *c == 1).unwrap() + 1),
        e("position_of_view_of_player_1")
    );
}

/// The match of case 24: after the tick 26 client 0 sends the probe command `order` with the
/// `content` 17; the server computes the tick 27 and the rewind with its replayed ticks.
pub fn case_24_match() -> Harness {
    let mut harness = Harness::two_client_match();
    harness.ticks_until(26);
    harness.send(0, &probe_command("order", 17));
    harness.tick();
    harness
}

/// Rule: N-SERVER.014, N-SERVER.012, N-SERVER.013
/// Case 24: the views of a rewind, the first start. The second start, a server without clients,
/// is not built.
#[test]
fn case_24_views_of_a_rewind() {
    let e = |name: &str| expected(24, name);
    let harness = case_24_match();
    let views = harness.views(0);
    assert_eq!(count(views.len()), e("views_of_client_0"));
    // One view after the seat table is set and one after each of the 27 ticks; the rest belong to
    // the replayed ticks.
    let replayed = &views[1 + 27..];
    assert_eq!(count(replayed.len()), e("views_of_replayed_ticks"));
    assert_eq!(
        i128::from(replayed[0].tick.get()),
        e("tick_number_of_first_view_of_rewind")
    );
    let after = replayed.last().unwrap();
    assert_eq!(
        i128::from(after.tick.get()),
        e("tick_number_of_view_after_rewind")
    );
    assert_eq!(
        i128::from(after.rewind_count.get()),
        e("rewind_count_of_view_after_rewind")
    );
    let before = &views[27];
    assert_eq!(
        i128::from(before.rewind_count.get()),
        e("rewind_count_of_view_before_rewind")
    );
    assert_eq!(
        i128::from(before.tick.get()),
        e("tick_number_of_view_before_rewind")
    );
    let (_, tick_loop, _) = harness.server.world().unwrap();
    assert_eq!(
        i128::from(tick_loop.tick().get()) - i128::from(replayed[0].tick.get()) + 1,
        e("replayed_ticks")
    );
    assert_eq!(
        count(harness.clock.waits()),
        e("waits_for_due_time_in_rewind")
    );
}

/// Rule: N-SERVER.018
/// Case 29: the threads of the jobs, the thread counts. The comparison of the state of five runs
/// needs the runner of the server in the tick loop, which `crates/sim` does not hold yet (line
/// `PP1-11` of the defects table of `STATUS.md`).
#[test]
fn case_29_threads_of_the_jobs() {
    let e = |name: &str| expected(29, name);
    assert_eq!(count(thread_count(Some(4))), e("threads_with_4_processors"));
    assert_eq!(count(thread_count(Some(2))), e("threads_with_2_processors"));
    assert_eq!(count(thread_count(Some(1))), e("threads_with_1_processor"));
    assert_eq!(count(thread_count(Some(0))), e("threads_with_0_processors"));
    assert_eq!(count(thread_count(None)), e("threads_with_no_count"));
}

/// Rule: N-SERVER.022
/// Case 53: the values that the server program keeps, in part: the welcomed connections and the
/// seat table outlast the rewind of case 24. No connection is welcomed between the start of the
/// tick 27 and the reading of F-SNAP.009, so the count read before the tick is the count read
/// before that reading. The due time inside the acts and the comparison with the state registry
/// are not tested here: the values of N-SERVER.022 are fields of the server program and no state
/// entry by construction.
#[test]
fn case_53_values_that_the_server_program_keeps() {
    let e = |name: &str| expected(53, name);
    let mut harness = Harness::two_client_match();
    harness.ticks_until(26);
    harness.send(0, &probe_command("order", 17));
    assert_eq!(
        count(harness.server.welcomed_count()),
        e("connections_welcomed_before_rewind")
    );
    harness.tick();
    assert_eq!(
        count(harness.rewinds()),
        expected(24, "rewind_count_of_view_after_rewind")
    );
    assert_eq!(
        count(harness.server.welcomed_count()),
        e("connections_welcomed_after_rewind")
    );
    let after = harness.views(1).last().unwrap().clone();
    assert_eq!(
        i128::from(after.player.get()),
        e("player_number_in_view_of_client_1_after_rewind")
    );
}

/// Rule: N-SERVER.013
/// Case 59: the tick duration of a match, in part: the tick duration for the tick rates of the
/// two starts, and the pace at the due time with the tick duration of the match. The match setup
/// of the test program does not apply `parameter_changes` (F-SETUP.002 is task PP5-02), and the
/// bridge is task PP1-14.
#[test]
fn case_59_tick_duration() {
    let e = |name: &str| expected(59, name);
    assert_eq!(
        server::tick_duration(sim::num::Whole::limited(40)),
        e("tick_duration_of_match_with_changed_rate")
    );
    assert_eq!(
        server::tick_duration(sim::num::Whole::limited(2_000_000_000)),
        e("tick_duration_with_rate_above_one_thousand_million")
    );
    let mut harness = Harness::two_client_match();
    let due = harness.server.due_time().unwrap();
    harness.clock.set(due - 1);
    harness.run();
    assert_eq!(
        i128::from(harness.sim_tick()),
        e("ticks_one_nanosecond_before_due_time")
    );
    harness.clock.set(due);
    harness.run();
    assert_eq!(i128::from(harness.sim_tick()), e("ticks_at_due_time"));
}
