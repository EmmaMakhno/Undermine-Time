//! The changed set of a setup and the parameter set of a match (F-PARAM.005 to F-PARAM.008):
//! cases 7, 8, 9, 11 and 12 of `F3-parameters-match-setup.md`. Every case is a test build with
//! the setup test parameter file; match setup is represented by its acts (b), (c) and (d) for the
//! parameters (`ParameterSet::for_match`), because the other acts of F-SETUP.002 are built by a
//! later task.

use super::builds::{File, test_build};
use super::support::{F3, ParameterFile, expected, f3};

/// The count of human players of the computer setup.
const COMPUTER_SETUP_HUMANS: usize = 0;

/// One setup of a case: the name of its expected number, its changed set, and its count of human
/// players.
struct Setup<'a> {
    name: &'a str,
    pairs: &'a [(&'a str, &'a str)],
    human_players: usize,
}

const fn computer<'a>(name: &'a str, pairs: &'a [(&'a str, &'a str)]) -> Setup<'a> {
    Setup {
        name,
        pairs,
        human_players: COMPUTER_SETUP_HUMANS,
    }
}

/// The lines of a reader that evaluate match setup for each setup and print 1 if it starts a
/// match and 0 if it rejects the setup.
fn starting_reader(setups: &[Setup]) -> String {
    let mut body = String::new();
    for setup in setups {
        let pairs: Vec<String> = setup
            .pairs
            .iter()
            .map(|(identifier, text)| format!("({identifier:?}, {text:?})"))
            .collect();
        body.push_str(&format!(
            "    show({:?}, i32::from(start(&[{}], {}).is_ok()));\n",
            setup.name,
            pairs.join(", "),
            setup.human_players
        ));
    }
    body
}

// Rule: F-PARAM.003, F-PARAM.006
// Case 4 of F3-parameters-match-setup.md. The sentence of F-PARAM.003 about an entry of
// `derived_from` that is itself marked `formula_only` needs the formula of `tower.build.cost`
// (`S2-towers.md`), which does not exist yet.
#[test]
fn case_4_a_rule_computes_the_number_of_a_formula_entry() {
    let build = test_build(
        "case-04",
        File::Text(&ParameterFile::setup().text()),
        &["gate_open_time_ticks"],
        r#"
        let first = start(&[], 0).unwrap();
        show("open_ticks", sim::probe_gate_open_time_ticks::open_ticks(&first).get());
        drop(first);
        let second = start(&[("gate.close.time", "6.5")], 0).unwrap();
        show("open_ticks_with_changed_set", sim::probe_gate_open_time_ticks::open_ticks(&second).get());
        "#,
    );
    assert!(build.succeeded, "{}", build.errors);
    for name in ["open_ticks", "open_ticks_with_changed_set"] {
        assert_eq!(build.number(name), f3(4, name), "{name}");
    }
}

// Rule: F-PARAM.005, F-PARAM.006
// Case 7 of F3-parameters-match-setup.md.
#[test]
fn case_7_a_changed_set_holds_for_one_match() {
    let build = test_build(
        "case-07",
        File::Text(&ParameterFile::setup().text()),
        &["gate_close_time_duration"],
        r#"
        let first = start(&[("gate.close.time", "4.5")], 0);
        show("started_with_first_setup", i32::from(first.is_ok()));
        let first = first.unwrap();
        show("close_ticks_of_first_match", sim::probe_gate_close_time_duration::close_ticks(&first).get());
        drop(first);
        let second = start(&[], 0).unwrap();
        show("close_ticks_of_second_match", sim::probe_gate_close_time_duration::close_ticks(&second).get());
        let base = ParameterSet::of_base_values();
        show("base_ticks_after_first_match", sim::probe_gate_close_time_duration::close_ticks(&base).get());
        "#,
    );
    assert!(build.succeeded, "{}", build.errors);
    for name in [
        "started_with_first_setup",
        "close_ticks_of_first_match",
        "close_ticks_of_second_match",
        "base_ticks_after_first_match",
    ] {
        assert_eq!(build.number(name), f3(7, name), "{name}");
    }
}

/// The setups of case 8 in the build with the setup test parameter file.
const CASE_8_SETUPS: &[Setup] = &[
    computer(
        "started_with_unknown_identifier",
        &[("gate.close.speed", "4")],
    ),
    computer(
        "started_with_entry_without_value",
        &[("glider.build.time", "30")],
    ),
    computer("started_with_formula_entry", &[("gate.open.time", "2")]),
    computer("started_with_decided_entry", &[("tower.range.base", "7")]),
    computer(
        "started_with_origin_entry",
        &[("sim.job.region_size", "16")],
    ),
    computer(
        "started_with_provisional_entry",
        &[("gate.close.time", "4")],
    ),
    computer("started_with_exponent_text", &[("gate.close.time", "1e3")]),
    computer("started_with_empty_text", &[("gate.close.time", "")]),
    computer("started_with_plus_sign", &[("gate.close.time", "+2")]),
    computer(
        "started_with_no_digit_before_point",
        &[("gate.close.time", ".5")],
    ),
    computer(
        "started_with_no_digit_after_point",
        &[("gate.close.time", "5.")],
    ),
    computer(
        "started_with_negative_text",
        &[("mine.research.faster_mining_percent", "-12.5")],
    ),
    computer(
        "started_with_entry_twice",
        &[
            ("gate.close.time", "4"),
            ("glider.move.speed", "5"),
            ("gate.close.time", "4"),
        ],
    ),
    computer(
        "started_with_two_entries",
        &[("gate.close.time", "4"), ("glider.move.speed", "5")],
    ),
    // U+0663, the Arabic-Indic digit three, which is no ASCII digit.
    computer(
        "started_with_digit_outside_ascii",
        &[("gate.close.time", "\u{663}")],
    ),
];

// Rule: F-PARAM.005
// Case 8 of F3-parameters-match-setup.md.
#[test]
fn case_8_the_changed_sets_that_match_setup_rejects() {
    let build = test_build(
        "case-08",
        File::Text(&ParameterFile::setup().text()),
        &[],
        &starting_reader(CASE_8_SETUPS),
    );
    assert!(build.succeeded, "{}", build.errors);
    for setup in CASE_8_SETUPS {
        assert_eq!(
            build.number(setup.name),
            f3(8, setup.name),
            "{}",
            setup.name
        );
    }

    // The same pair in a build whose parameter file states the status `set` for the entry.
    let set_file = ParameterFile::setup().key("gate.close.time", "status", "\"set\"");
    let name = "started_with_set_entry";
    let set_build = test_build(
        "case-08-set",
        File::Text(&set_file.text()),
        &[],
        &starting_reader(&[computer(name, &[("gate.close.time", "4")])]),
    );
    assert!(set_build.succeeded, "{}", set_build.errors);
    assert_eq!(set_build.number(name), f3(8, name));
}

// Rule: F-PARAM.006
// Case 9 of F3-parameters-match-setup.md.
#[test]
fn case_9_the_numbers_of_a_changed_set() {
    let build = test_build(
        "case-09",
        File::Text(&ParameterFile::setup().text()),
        &[],
        r#"
        let third = parameter("match.speed.third_factor");
        let set = start(&[("match.speed.third_factor", "3")], 0).unwrap();
        show("number_of_third_factor_as_whole_number", set.number(third).whole().unwrap().get());
        let set = start(&[("match.speed.third_factor", "2.25")], 0).unwrap();
        show("raw_of_third_factor", set.number(third).fixed().unwrap().raw());
        let ladder = parameter("ladder.climb.up_percent");
        let set = start(&[("ladder.climb.up_percent", "95")], 0).unwrap();
        show("raw_of_ladder_climb_up_percent", set.number(ladder).fixed().unwrap().raw());
        let close = parameter("gate.close.time");
        let set = start(&[("gate.close.time", "0.1")], 0).unwrap();
        show("raw_of_gate_close_time", set.number(close).fixed().unwrap().raw());
        show("text_kept_for_gate_close_time", set.text(close));
        let mining = parameter("mine.research.faster_mining_percent");
        let set = start(&[("mine.research.faster_mining_percent", "-12.5")], 0).unwrap();
        show("raw_of_faster_mining_percent", set.number(mining).fixed().unwrap().raw());
        "#,
    );
    assert!(build.succeeded, "{}", build.errors);
    for name in [
        "number_of_third_factor_as_whole_number",
        "raw_of_third_factor",
        "raw_of_ladder_climb_up_percent",
        "raw_of_gate_close_time",
        "raw_of_faster_mining_percent",
    ] {
        assert_eq!(build.number(name), f3(9, name), "{name}");
    }
    let name = "text_kept_for_gate_close_time";
    assert_eq!(build.read(name), expected(F3, 9, name));
}

/// The setups of case 11 whose value checks the program holds. The five setups of F-SNAP.008
/// (`snapshot.save.interval`, `snapshot.keep.window_time`, `rewind.player.allowance_time`) are
/// built with the snapshots (task PP1-10).
const CASE_11_SETUPS: &[Setup] = &[
    computer("started_with_tick_rate_0", &[("sim.tick.rate", "0")]),
    computer("started_with_tick_rate_1", &[("sim.tick.rate", "1")]),
    computer(
        "started_with_update_interval_with_point",
        &[("sim.slow_update.interval", "2.5")],
    ),
    computer(
        "started_with_update_interval_2",
        &[("sim.slow_update.interval", "2")],
    ),
    computer(
        "started_with_update_interval_0",
        &[("sim.slow_update.interval", "0")],
    ),
    computer(
        "started_with_slides_above_largest",
        &[("soil.slide.tick_count_max", "9223372036854775808")],
    ),
    computer(
        "started_with_slides_at_largest",
        &[("soil.slide.tick_count_max", "9223372036854775807")],
    ),
    computer(
        "started_with_close_time_above_largest",
        &[("gate.close.time", "2147483648.5")],
    ),
    computer(
        "started_with_close_time_below_largest",
        &[("gate.close.time", "2147483647.5")],
    ),
    computer(
        "started_with_speed_factor_0",
        &[("match.speed.second_factor", "0")],
    ),
    computer(
        "started_with_speed_factor_of_raw_0",
        &[("match.speed.second_factor", "0.0000000001")],
    ),
    computer(
        "started_with_speed_factor_of_raw_1",
        &[("match.speed.second_factor", "0.0000000002")],
    ),
    computer(
        "started_with_speed_factor_below_0",
        &[("match.speed.fourth_factor", "-1")],
    ),
    computer(
        "started_with_smallest_side_with_point",
        &[("map.size.side_min", "100.5")],
    ),
    computer(
        "started_with_pause_limit_with_point",
        &[("match.pause.player_count_max", "2.5")],
    ),
    computer(
        "started_with_smallest_side_0",
        &[("map.size.side_min", "0")],
    ),
    computer(
        "started_with_smallest_side_1",
        &[("map.size.side_min", "1")],
    ),
];

// Rule: F-PARAM.007, F-FIX.009, F-FIX.021, F-TICK.035, F-SETUP.015, F-SETUP.041
// Case 11 of F3-parameters-match-setup.md.
#[test]
fn case_11_the_value_checks_at_match_setup() {
    // Every entry of the pairs has a value, the status `provisional` and the key `gdd_rows`.
    let mut file = ParameterFile::setup();
    for setup in CASE_11_SETUPS {
        for (identifier, _) in setup.pairs {
            file = file.changeable(identifier);
        }
    }
    let build = test_build(
        "case-11",
        File::Text(&file.text()),
        &[],
        &starting_reader(CASE_11_SETUPS),
    );
    assert!(build.succeeded, "{}", build.errors);
    for setup in CASE_11_SETUPS {
        assert_eq!(
            build.number(setup.name),
            f3(11, setup.name),
            "{}",
            setup.name
        );
    }
}

/// The setups of case 12: the base setup with the `player_kinds` computer, human; the computer
/// setup; the base setup, with two human players.
const CASE_12_SETUPS: &[Setup] = &[
    Setup {
        name: "started_with_one_human",
        pairs: &[("gate.close.time", "4")],
        human_players: 1,
    },
    computer("started_with_no_human", &[("gate.close.time", "4")]),
    Setup {
        name: "started_with_humans_and_empty_set",
        pairs: &[],
        human_players: 2,
    },
];

// Rule: F-PARAM.008
// Case 12 of F3-parameters-match-setup.md.
#[test]
fn case_12_a_changed_set_and_a_human_player() {
    let build = test_build(
        "case-12",
        File::Text(&ParameterFile::setup().text()),
        &[],
        &starting_reader(CASE_12_SETUPS),
    );
    assert!(build.succeeded, "{}", build.errors);
    for setup in CASE_12_SETUPS {
        assert_eq!(
            build.number(setup.name),
            f3(12, setup.name),
            "{}",
            setup.name
        );
    }
}

// Rule: F-PARAM.005, F-PARAM.006, F-PARAM.007, F-PARAM.008
#[test]
fn the_reasons_of_a_rejection() {
    use sim::params::{Change, ParameterSet, Rejection};
    let pairs = |pairs: &[(&str, &str)]| -> Vec<Change> {
        pairs
            .iter()
            .map(|(identifier, text)| Change::new(identifier, text))
            .collect()
    };
    let start = |list: &[(&str, &str)], humans| ParameterSet::for_match(&pairs(list), humans);
    assert_eq!(
        start(&[("gate.close.speed", "4")], 0).unwrap_err(),
        Rejection::NoBaseValue { pair: 0 }
    );
    assert_eq!(
        start(&[("gate.close.time", "4"), ("tower.range.base", "7")], 0).unwrap_err(),
        Rejection::Decided { pair: 1 }
    );
    assert_eq!(
        start(&[("sim.job.region_size", "16")], 0).unwrap_err(),
        Rejection::NoTableRow { pair: 0 }
    );
    assert_eq!(
        start(&[("gate.close.time", "1e3")], 0).unwrap_err(),
        Rejection::TextForm { pair: 0 }
    );
    assert_eq!(
        start(&[("gate.close.time", "4"), ("gate.close.time", "4")], 0).unwrap_err(),
        Rejection::Repeated { pair: 1 }
    );
    assert_eq!(
        start(&[("gate.close.time", "4")], 1).unwrap_err(),
        Rejection::HumanPlayer
    );
    assert_eq!(
        start(&[("gate.close.time", "2147483648.5")], 0).unwrap_err(),
        Rejection::Limit { pair: 0 }
    );
    let rejection = start(&[("sim.tick.rate", "0")], 0).unwrap_err();
    assert_eq!(rejection.rule(), "F-TICK.035");
    // The parameter set keeps the decimal text of the pair and the number of its conversion; a
    // changed set changes no base value (F-PARAM.006).
    let set = start(&[("gate.close.time", "4.5")], 0).unwrap();
    let close = sim::param!("gate.close.time");
    assert_eq!(set.text(close), "4.5");
    assert!(set.is_changed(close));
    assert_eq!(
        close.entry().text,
        ParameterSet::of_base_values().text(close)
    );
    assert_ne!(set.number(close), close.base_number());
}
