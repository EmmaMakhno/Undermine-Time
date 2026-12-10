//! The base values of a build (F-PARAM.001, F-PARAM.002, F-PARAM.004, F-PARAM.011): cases 1, 2,
//! 3 and 6 of `F3-parameters-match-setup.md`, and the base values of the build of this test
//! program, which reads `spec/params.toml`.

use sim::params::{ENTRIES, FORMULAS, Number, Parameter, ParameterSet, RateUnit, Status, TimeUnit};

use super::builds::{File, build_only, test_build};
use super::support::{ParameterFile, f3, repository_file};

/// The lines of a reader that print the base values that case 1 reads and the count of ticks of
/// the probe in a match of the base setup, which has two human players.
const CASE_1_READER: &str = r#"
    let decided = |identifier: &str| i32::from(parameter(identifier).entry().status == Status::Decided);
    let rows = |identifier: &str| i32::from(parameter(identifier).entry().in_parameter_table);
    show("value_of_tower_range_base", parameter("tower.range.base").base_number().whole().unwrap().get());
    show("raw_of_unit_range_per_soldier", number(parameter("unit.range.per_soldier").base_number()));
    show("raw_of_ladder_climb_up_percent", number(parameter("ladder.climb.up_percent").base_number()));
    show("decided_mark_of_tower_range_base", decided("tower.range.base"));
    show("decided_mark_of_gate_close_time", decided("gate.close.time"));
    show("rows_mark_of_tower_range_base", rows("tower.range.base"));
    show("rows_mark_of_sim_job_region_size", rows("sim.job.region_size"));
    let set = start(&[], 2).unwrap();
    show("close_ticks", sim::probe_gate_close_time_duration::close_ticks(&set).get());
"#;

/// The setup test parameter file with the start of case 1.
fn case_1_file() -> ParameterFile {
    ParameterFile::setup()
        .value("tower.range.base", "6")
        .key("tower.range.base", "status", "\"decided\"")
        .value("unit.range.per_soldier", "0.4")
        .value("ladder.climb.up_percent", "90")
        .key("gate.close.time", "status", "\"provisional\"")
        .value("gate.close.time", "3")
        .key("gate.close.time", "unit", "\"s\"")
}

// Rule: F-PARAM.001, F-PARAM.011
// Case 1 of F3-parameters-match-setup.md.
#[test]
fn case_1_the_base_values_of_a_build() {
    let probes = ["gate_close_time_duration"];
    let seconds = test_build(
        "case-01-seconds",
        File::Text(&case_1_file().text()),
        &probes,
        CASE_1_READER,
    );
    assert!(seconds.succeeded, "{}", seconds.errors);
    for name in [
        "value_of_tower_range_base",
        "raw_of_unit_range_per_soldier",
        "raw_of_ladder_climb_up_percent",
        "decided_mark_of_tower_range_base",
        "decided_mark_of_gate_close_time",
        "rows_mark_of_tower_range_base",
        "rows_mark_of_sim_job_region_size",
    ] {
        assert_eq!(seconds.number(name), f3(1, name), "{name}");
    }
    assert_eq!(
        seconds.number("close_ticks"),
        f3(1, "close_ticks_with_unit_s")
    );

    // The second build: the entry `gate.close.time` states the unit `minutes`.
    let minutes_file = case_1_file().key("gate.close.time", "unit", "\"minutes\"");
    let minutes = test_build(
        "case-01-minutes",
        File::Text(&minutes_file.text()),
        &probes,
        CASE_1_READER,
    );
    assert!(minutes.succeeded, "{}", minutes.errors);
    assert_eq!(
        minutes.number("close_ticks"),
        f3(1, "close_ticks_with_unit_minutes")
    );
}

// Rule: F-PARAM.001
// Case 2 of F3-parameters-match-setup.md.
#[test]
fn case_2_a_build_without_a_parameter_file() {
    let without_file = build_only("case-02-without-file", File::Absent, &[]);
    assert_eq!(
        without_file.build_failures(),
        f3(2, "build_failures_without_file")
    );
    assert!(
        without_file.errors.contains("F-PARAM.001"),
        "{}",
        without_file.errors
    );

    let not_toml = build_only("case-02-not-toml", File::Text("value = = 3\n"), &[]);
    assert_eq!(
        not_toml.build_failures(),
        f3(2, "build_failures_with_file_not_toml")
    );
    assert!(
        not_toml.errors.contains("F-PARAM.001"),
        "{}",
        not_toml.errors
    );

    let with_file = build_only(
        "case-02-with-file",
        File::Text(&ParameterFile::setup().text()),
        &[],
    );
    assert_eq!(
        with_file.build_failures(),
        f3(2, "build_failures_with_file"),
        "{}",
        with_file.errors
    );
}

// Rule: F-PARAM.002
// Case 3 of F3-parameters-match-setup.md.
#[test]
fn case_3_entries_without_a_base_value() {
    let file = ParameterFile::setup().value_missing("gate.close.time");
    let build = test_build(
        "case-03",
        File::Text(&file.text()),
        &[],
        r#"
        for identifier in ["gate.close.time", "gate.open.time", "gate.open.time_divisor"] {
            let name = format!("base_value_of_{}", identifier.replace('.', "_"));
            show(&name, i32::from(Parameter::find(identifier).is_some()));
        }
        "#,
    );
    assert_eq!(
        build.build_failures(),
        f3(3, "build_failures"),
        "{}",
        build.errors
    );
    for name in [
        "base_value_of_gate_close_time",
        "base_value_of_gate_open_time",
        "base_value_of_gate_open_time_divisor",
    ] {
        assert_eq!(build.number(name), f3(3, name), "{name}");
    }
}

/// The lines of a reader that print the count of ticks of the probe in a match of the base
/// setup.
const CLOSE_TICKS_READER: &str = r#"
    let set = start(&[], 2).unwrap();
    show("close_ticks", sim::probe_gate_close_time_duration::close_ticks(&set).get());
"#;

// Rule: F-PARAM.004
// Case 6 of F3-parameters-match-setup.md.
#[test]
fn case_6_a_rule_reads_the_parameter_set_and_no_number_of_the_source_text() {
    let probes = ["gate_close_time_duration"];
    let first_file = ParameterFile::setup().value("gate.close.time", "3");
    let first = test_build(
        "case-06-first",
        File::Text(&first_file.text()),
        &probes,
        CLOSE_TICKS_READER,
    );
    assert!(first.succeeded, "{}", first.errors);
    let second_file = ParameterFile::setup().value("gate.close.time", "5");
    let second = test_build(
        "case-06-second",
        File::Text(&second_file.text()),
        &probes,
        CLOSE_TICKS_READER,
    );
    assert!(second.succeeded, "{}", second.errors);
    assert_eq!(
        first.number("close_ticks"),
        f3(6, "close_ticks_of_first_build")
    );
    assert_eq!(
        second.number("close_ticks"),
        f3(6, "close_ticks_of_second_build")
    );
}

/// The entries of `spec/params.toml` as an independent reading of its lines: the identifier, the
/// decimal text of the key `value` if it has one, and whether it is marked `formula_only`.
fn repository_entries() -> Vec<(String, Option<String>, bool)> {
    let mut entries = Vec::new();
    let mut current: Option<(String, Option<String>, bool)> = None;
    for line in repository_file("spec/params.toml").lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            entries.extend(current.take());
            current = Some((line[1..line.len() - 1].to_string(), None, false));
        } else if let Some((key, value)) = line.split_once('=')
            && let Some(entry) = current.as_mut()
        {
            match key.trim() {
                "value" => entry.1 = Some(value.trim().trim_matches('"').to_string()),
                "formula_only" => entry.2 = value.trim() == "true",
                _ => {}
            }
        }
    }
    entries.extend(current);
    entries
}

// Rule: F-PARAM.001, F-PARAM.002, F-PARAM.003
#[test]
fn every_entry_with_a_value_has_one_base_value_and_no_other_entry_has_one() {
    // The build of this test program reads `spec/params.toml`.
    let entries = repository_entries();
    let with_value: Vec<_> = entries.iter().filter(|entry| entry.1.is_some()).collect();
    assert_eq!(ENTRIES.len(), with_value.len());
    for (identifier, text, _) in &with_value {
        let parameter = Parameter::find(identifier).expect(identifier);
        assert_eq!(
            Some(parameter.entry().text.to_string()),
            *text,
            "{identifier}"
        );
        assert_eq!(parameter.identifier(), identifier);
    }
    for (identifier, text, formula_only) in &entries {
        if text.is_none() {
            assert!(Parameter::find(identifier).is_none(), "{identifier}");
        }
        assert_eq!(
            sim::params::FormulaEntry::find(identifier).is_some(),
            *formula_only,
            "{identifier}"
        );
    }
    assert_eq!(
        FORMULAS.len(),
        entries.iter().filter(|entry| entry.2).count()
    );
    // The base values stand in ascending order of their identifiers, so that a search finds each.
    assert!(
        ENTRIES
            .windows(2)
            .all(|pair| pair[0].identifier.as_bytes() < pair[1].identifier.as_bytes())
    );
    // A parameter set of an empty changed set holds the texts and the numbers of the base values.
    let set = ParameterSet::of_base_values();
    for parameter in Parameter::all() {
        assert_eq!(set.text(parameter), parameter.entry().text);
        assert_eq!(set.number(parameter), parameter.base_number());
        assert!(!set.is_changed(parameter));
    }
}

// Rule: F-PARAM.001, F-PARAM.004
#[test]
fn a_rule_cites_a_parameter_through_the_macro_and_reads_its_base_value() {
    let tick_rate = sim::param!("sim.tick.rate");
    assert_eq!(tick_rate.identifier(), "sim.tick.rate");
    assert_eq!(Parameter::find("sim.tick.rate"), Some(tick_rate));
    let whole = sim::param!("sim.tick.rate", whole);
    assert_eq!(whole, tick_rate);
    assert!(matches!(tick_rate.base_number(), Number::Whole(_)));
    assert_eq!(tick_rate.entry().status, Status::Provisional);

    // F-PARAM.011: the unit of the base value states the kind of a duration and of a rate.
    let close = sim::param!("gate.close.time", duration);
    assert_eq!(close.unit, TimeUnit::Seconds);
    let speed = sim::param!("unit.move.speed", rate);
    assert_eq!(speed.unit, RateUnit::PerSecond);
    let formula = sim::formula!("gate.open.time");
    assert_eq!(
        formula.derived_from,
        &["gate.close.time", "gate.open.time_divisor"]
    );
}

// Rule: F-PARAM.011
#[test]
fn the_texts_of_a_unit_that_a_converting_rule_reads() {
    assert_eq!(TimeUnit::of_unit("s"), Some(TimeUnit::Seconds));
    assert_eq!(TimeUnit::of_unit("minutes"), Some(TimeUnit::Minutes));
    for unit in ["ticks", "hours", "min", "seconds", "S", " s", "minute"] {
        assert_eq!(TimeUnit::of_unit(unit), None, "{unit}");
    }
    assert_eq!(
        RateUnit::of_unit("cells per second"),
        Some(RateUnit::PerSecond)
    );
    assert_eq!(
        RateUnit::of_unit("percent per minute"),
        Some(RateUnit::PerMinute)
    );
    for unit in [
        "cells",
        "cells per second squared",
        "per hour",
        "cells per seconds",
    ] {
        assert_eq!(RateUnit::of_unit(unit), None, "{unit}");
    }
}

// Rule: F-TICK.024
#[test]
fn the_constants_of_the_random_generator_are_read_from_0_to_m_minus_1() {
    for identifier in sim::params::GENERATOR_CONSTANTS {
        let parameter = Parameter::find(identifier).expect(identifier);
        let text = parameter.entry().text;
        assert_eq!(
            parameter.base_number(),
            Number::Generator(text.parse().unwrap()),
            "{identifier}"
        );
    }
    // M is two to the power sim.number.bit_count.
    let bits: u32 = sim::param!("sim.number.bit_count")
        .entry()
        .text
        .parse()
        .unwrap();
    let largest = (1u128 << bits) - 1;
    let identifier = "sim.random.state_offset";
    assert_eq!(
        Number::of_text(identifier, &largest.to_string()),
        Ok(Number::Generator(largest as u64))
    );
    assert!(Number::of_text(identifier, &(largest + 1).to_string()).is_err());
    assert!(Number::of_text(identifier, "-1").is_err());
    // The exact value of the text: the base text followed by `.0` is the same number, and the
    // base text followed by `.5` is no number from 0 to M minus 1.
    let parameter = Parameter::find(identifier).expect(identifier);
    let text = parameter.entry().text;
    assert_eq!(
        Number::of_text(identifier, &format!("{text}.0")),
        Ok(parameter.base_number())
    );
    assert!(Number::of_text(identifier, &format!("{text}.5")).is_err());
}
