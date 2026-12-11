//! Cases 18 and 19: the receiving of a command, and a command of a client that has not seen the
//! rewind.

use protocol::{Message, Value};

use crate::support::{Harness, client_setup, command, count, expected, named, probe_command, t, w};

/// The count of commands that client `client` adds to `command.stored` with `message`.
fn stored(harness: &mut Harness, client: usize, message: &Message) -> i128 {
    let before = harness.stored().len();
    harness.send(client, message);
    count(harness.stored().len() - before)
}

/// Rule: N-SERVER.009
/// Case 18: the receiving of a command.
#[test]
fn case_18_receiving_of_a_command() {
    let e = |name: &str| expected(18, name);
    let mut harness = crate::support::Harness::new();
    harness.welcome(&[0, 1, 2]);
    harness.send(0, &client_setup(&[0, 1]));
    harness.ticks_until(3);

    assert_eq!(
        stored(&mut harness, 0, &probe_command("add", 5)),
        e("commands_stored")
    );
    assert_eq!(
        i128::from(harness.stored()[0].stamp.get()),
        e("stamp_of_stored_command")
    );
    let items = |entry: Value| named("items", Value::List(vec![entry]));
    let cases = [
        ("stored_with_unknown_name", probe_command("grow", 5)),
        ("stored_without_argument", command(0, "add", Vec::new())),
        (
            "stored_with_further_argument",
            command(0, "add", vec![named("content", w(5)), named("more", w(1))]),
        ),
        (
            "stored_with_other_argument_name",
            command(0, "add", vec![named("amount", w(5))]),
        ),
        (
            "stored_with_truth_as_content",
            command(0, "add", vec![named("content", Value::Truth(true))]),
        ),
        (
            "stored_with_text_as_content",
            command(0, "add", vec![named("content", t("5"))]),
        ),
        (
            "stored_with_three_arguments",
            command(
                0,
                "pair",
                vec![named("first", w(1)), named("second", w(2)), items(w(3))],
            ),
        ),
        (
            "stored_with_arguments_in_other_order",
            command(
                0,
                "pair",
                vec![named("second", w(2)), named("first", w(1)), items(w(3))],
            ),
        ),
        (
            "stored_with_list_of_other_value_type",
            command(
                0,
                "pair",
                vec![named("first", w(1)), named("second", w(2)), items(t("3"))],
            ),
        ),
        (
            "stored_with_whole_number_as_list",
            command(
                0,
                "pair",
                vec![
                    named("first", w(1)),
                    named("second", w(2)),
                    named("items", w(3)),
                ],
            ),
        ),
    ];
    for (name, message) in &cases {
        assert_eq!(stored(&mut harness, 0, message), e(name), "{name}");
    }
    assert_eq!(
        stored(&mut harness, 2, &probe_command("add", 5)),
        e("stored_from_client_without_seat")
    );
    assert_eq!(harness.arrival_count(0), e("arrival_count_of_player_0"));
}

/// Rule: N-SERVER.010
/// Case 19: a command of a client that has not seen the rewind.
#[test]
fn case_19_command_of_a_client_that_has_not_seen_the_rewind() {
    let e = |name: &str| expected(19, name);
    let mut harness = Harness::two_client_match();
    harness.ticks_until(5);
    harness.send(0, &probe_command("order", 2));
    // The tick 6, after which the rewind to the tick 2 is carried out.
    harness.tick();
    assert_eq!(count(harness.rewinds()), e("rewinds_carried_out"));
    let add = |rewind_count: i64| command(rewind_count, "add", vec![named("content", w(5))]);
    assert_eq!(
        stored(&mut harness, 0, &add(1)),
        e("stored_with_rewind_count_at_server_count")
    );
    assert_eq!(
        stored(&mut harness, 0, &add(0)),
        e("stored_with_rewind_count_below")
    );
    assert_eq!(
        stored(&mut harness, 0, &add(2)),
        e("stored_with_rewind_count_above")
    );
    assert_eq!(harness.arrival_count(0), e("arrival_count_of_player_0"));
}
