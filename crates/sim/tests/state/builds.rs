//! The cases of the build of `F2-state-snapshots.md`, and the builds of the differences 1 and 2 of
//! `docs/tasks/PP1-09-review.md`: test builds of the library `crates/sim` (A-CI.006), each with
//! the probe files of its case (part (b)) and with the rows of its case (part (c), section 9 "A
//! test build"). Each test build runs Cargo on the library of this
//! repository; all test builds of this test program share one target directory, in which Cargo
//! builds one at a time. A test build that fails produces no program.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

use crate::support::{expected, repository_directory};

/// The environment variable that names the probe files of a test build (`build.rs`).
const PROBES_VARIABLE: &str = "SIM_TEST_PROBES";

/// The environment variable that names the rows of a test build (`build/rows.rs`).
const ROWS_VARIABLE: &str = "SIM_TEST_ROWS";

/// The environment variable that names the parameter file of a build (`build/parameters.rs`).
const PARAMETER_FILE_VARIABLE: &str = "SIM_PARAMETER_FILE";

/// The probe file of the probe values of section 9.
const PROBE_VALUES: &str = "state_probe_values";

/// The rows of the probe values that a case uses: `probe.value` with the mark "reversible" and
/// `probe.ledger_value` with the mark "ledger".
const PROBE_ROWS: &[(&str, &str)] = &[
    ("probe.value", "reversible"),
    ("probe.ledger_value", "ledger"),
];

/// The result of one test build.
struct TestBuild {
    /// True if the build produced the program.
    succeeded: bool,
    /// What the build script and the compiler reported.
    errors: String,
}

impl TestBuild {
    /// 1 if the build failed and produced no program, 0 if it produced one.
    fn build_failures(&self) -> i128 {
        i128::from(!self.succeeded)
    }

    /// 1 if the build produced the program, 0 if it failed.
    fn programs_built(&self) -> i128 {
        i128::from(self.succeeded)
    }

    /// Asserts that the build failed and that its errors name `reason`.
    fn assert_failed_by(&self, reason: &str) {
        assert!(
            !self.succeeded && self.errors.contains(reason),
            "the build does not fail by {reason}:\n{}",
            self.errors
        );
    }

    /// Asserts that the build produced the program.
    fn assert_built(&self) {
        assert!(self.succeeded, "the build fails:\n{}", self.errors);
    }
}

fn cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"))
}

/// Builds the library `crates/sim` with the probe files `probes` and the rows `rows`, with the
/// parameter file of the repository.
fn test_build(probes: &[&str], rows: &[(&str, &str)]) -> TestBuild {
    let target = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("state-builds")
        .join("target");
    let rows: Vec<String> = rows
        .iter()
        .map(|(name, mark)| format!("{name}={mark}"))
        .collect();
    let output = Command::new(cargo())
        .args(["build", "--quiet", "--package", "sim", "--manifest-path"])
        .arg(repository_directory().join("Cargo.toml"))
        // The automated build sets CARGO_TERM_COLOR=always; colour codes inside a type name
        // would hide the text that assert_failed_by looks for.
        .args(["--color", "never"])
        .env("CARGO_TARGET_DIR", &target)
        .env(PROBES_VARIABLE, probes.join(","))
        .env(ROWS_VARIABLE, rows.join(","))
        .env_remove(PARAMETER_FILE_VARIABLE)
        .output()
        .expect("Cargo starts");
    TestBuild {
        succeeded: output.status.success(),
        errors: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

// Rule: F-STATE.001, F-STATE.002
// Case 1 of F2-state-snapshots.md.
#[test]
fn the_build_compares_the_state_registry_with_the_rows() {
    // First registry: both probe values with the parts of their rows.
    let both = test_build(&[PROBE_VALUES, "state_registry_both"], PROBE_ROWS);
    both.assert_built();
    assert_eq!(both.build_failures(), expected(1, "build_failures"));

    // Second registry: `probe.other_value`, a name that no row holds.
    let unlisted = test_build(&[PROBE_VALUES, "state_registry_unlisted_name"], PROBE_ROWS);
    unlisted.assert_failed_by("F-STATE.002");
    assert_eq!(
        unlisted.build_failures(),
        expected(1, "build_failures_of_unlisted_name")
    );

    // Third registry: `probe.value` in the ledger, which its row marks "reversible".
    let other_part = test_build(&[PROBE_VALUES, "state_registry_other_part"], PROBE_ROWS);
    other_part.assert_failed_by("F-STATE.002");
    assert_eq!(
        other_part.build_failures(),
        expected(1, "build_failures_of_other_part")
    );

    // Fourth registry: no entry for `probe.ledger_value`, which a row holds.
    let without = test_build(
        &[PROBE_VALUES, "state_registry_without_ledger_value"],
        PROBE_ROWS,
    );
    without.assert_built();
    assert_eq!(
        without.build_failures(),
        expected(1, "build_failures_of_row_without_entry")
    );
}

// Rule: F-STATE.003
// Case 2 of F2-state-snapshots.md.
#[test]
fn a_value_kept_outside_the_state_registry_stops_the_build() {
    // The probe counts its evaluations in a changeable variable outside every function; the
    // reading of A-CI.024 rejects it.
    let build = test_build(&["state_counter_outside"], &[]);
    build.assert_failed_by("A-CI.024");
    assert_eq!(build.programs_built(), expected(2, "programs_built"));
}

// Rule: F-STATE.004, F-STATE.001
// Case 3 of F2-state-snapshots.md.
#[test]
fn a_value_of_the_reversible_state_by_name_in_the_ledger_stops_the_build() {
    // Second start: for each value, the row of the case marks it "ledger" and the registry places
    // it in the ledger, so that only the check of F-STATE.004 fails.
    for (name, probe, expected_name) in [
        (
            "sim.tick",
            "state_registry_sim_tick_in_ledger",
            "build_failures_with_sim_tick_in_ledger",
        ),
        (
            "random.state",
            "state_registry_random_state_in_ledger",
            "build_failures_with_random_state_in_ledger",
        ),
        (
            "state.next_identifier",
            "state_registry_next_identifier_in_ledger",
            "build_failures_with_next_identifier_in_ledger",
        ),
    ] {
        let build = test_build(&[probe], &[(name, "ledger")]);
        build.assert_failed_by("F-STATE.004");
        assert!(!build.errors.contains("F-STATE.002"), "{}", build.errors);
        assert_eq!(build.build_failures(), expected(3, expected_name), "{name}");
    }
}

// Rule: F-STATE.005, F-STATE.001
// Case 4 of F2-state-snapshots.md.
#[test]
fn a_value_of_the_ledger_by_name_in_the_reversible_state_stops_the_build() {
    // Second start: for each value, the row of the case marks it "reversible" and the registry
    // places it in the reversible state, so that only the check of F-STATE.005 fails.
    for (name, probe, expected_name) in [
        (
            "command.stored",
            "state_registry_stored_commands_in_reversible_state",
            "build_failures_with_stored_commands_in_reversible_state",
        ),
        (
            "command.arrival_count",
            "state_registry_arrival_count_in_reversible_state",
            "build_failures_with_arrival_count_in_reversible_state",
        ),
        (
            "snapshot.stored",
            "state_registry_snapshot_stored_in_reversible_state",
            "build_failures_with_snapshot_stored_in_reversible_state",
        ),
        (
            "snapshot.rewind_pending",
            "state_registry_rewind_pending_in_reversible_state",
            "build_failures_with_rewind_pending_in_reversible_state",
        ),
        (
            "snapshot.rewind_target",
            "state_registry_rewind_target_in_reversible_state",
            "build_failures_with_rewind_target_in_reversible_state",
        ),
        (
            "snapshot.replaying",
            "state_registry_replaying_in_reversible_state",
            "build_failures_with_replaying_in_reversible_state",
        ),
    ] {
        let build = test_build(&[probe], &[(name, "reversible")]);
        build.assert_failed_by("F-STATE.005");
        assert!(!build.errors.contains("F-STATE.002"), "{}", build.errors);
        assert_eq!(build.build_failures(), expected(4, expected_name), "{name}");
    }
}

// Rule: F-STATE.006
// Case 5 of F2-state-snapshots.md.
#[test]
fn a_rule_that_reads_the_ledger_and_changes_the_reversible_state_stops_the_build() {
    let probes = |probe: &'static str| [PROBE_VALUES, "state_registry_both", probe];

    // The first probe reads `probe.ledger_value` and sets `probe.value`.
    let first = test_build(
        &probes("state_rule_reads_ledger_changes_reversible"),
        PROBE_ROWS,
    );
    first.assert_failed_by("F-STATE.006");
    assert_eq!(first.programs_built(), expected(5, "programs_built"));

    // The second changes `probe.ledger_value` only.
    let second = test_build(&probes("state_rule_changes_ledger_only"), PROBE_ROWS);
    second.assert_built();
    assert_eq!(
        second.build_failures(),
        expected(5, "build_failures_of_ledger_rule")
    );

    // The third reads `probe.value` only and changes both values.
    let third = test_build(&probes("state_rule_changes_both_parts"), PROBE_ROWS);
    third.assert_built();
    assert_eq!(
        third.build_failures(),
        expected(5, "build_failures_of_writing_rule")
    );
}

// Rule: F-STATE.008
// Case 7 of F2-state-snapshots.md.
#[test]
fn a_hash_map_in_the_simulation_stops_the_build() {
    // A1-automated-build.md exists: its list of rejected collection types holds HashMap, and the
    // reading of A-CI.023 rejects the name.
    let in_world_state = test_build(&["state_hash_map_in_world_state"], &[]);
    in_world_state.assert_failed_by("A-CI.023");
    assert_eq!(
        in_world_state.programs_built(),
        expected(7, "programs_built")
    );

    let in_evaluation = test_build(&["state_hash_map_in_evaluation"], &[]);
    in_evaluation.assert_failed_by("A-CI.023");
    assert_eq!(
        in_evaluation.programs_built(),
        expected(7, "programs_built_with_hash_map_outside_world_state")
    );
}

// Rule: F-STATE.015
// Case 46 of F2-state-snapshots.md.
#[test]
fn a_rule_reaches_only_the_values_that_its_declaration_names() {
    let probes = |probe: &'static str| [PROBE_VALUES, "state_registry_both", probe];

    let declared = test_build(&probes("state_rule_declared"), PROBE_ROWS);
    declared.assert_built();
    assert_eq!(
        declared.build_failures(),
        expected(46, "build_failures_of_declared_rule")
    );

    // The compiler does not accept the change: the declaration does not implement `Changes`.
    let undeclared_change = test_build(&probes("state_rule_undeclared_change"), PROBE_ROWS);
    undeclared_change.assert_failed_by("Changes<");
    assert_eq!(
        undeclared_change.build_failures(),
        expected(46, "build_failures_of_undeclared_change")
    );

    // The compiler does not accept the reading: the declaration does not implement `Reads`.
    let undeclared_reading = test_build(&probes("state_rule_undeclared_reading"), PROBE_ROWS);
    undeclared_reading.assert_failed_by("Reads<");
    assert_eq!(
        undeclared_reading.build_failures(),
        expected(46, "build_failures_of_undeclared_reading")
    );
}

// Rule: F-STATE.017, F-STATE.013
// Case 48 of F2-state-snapshots.md.
#[test]
fn a_value_of_the_ledger_has_no_thing_as_its_owner() {
    // First registry: `probe.value` and `probe.thing_value` in the reversible state and
    // `probe.ledger_value` in the ledger.
    let mut rows = PROBE_ROWS.to_vec();
    rows.push(("probe.thing_value", "reversible"));
    let things = test_build(&[PROBE_VALUES, "state_registry_things"], &rows);
    things.assert_built();
    assert_eq!(things.build_failures(), expected(48, "build_failures"));

    // Second registry: `probe.thing_ledger_value` in the ledger with a thing as its owner.
    let ledger_of_thing = test_build(
        &["state_registry_ledger_value_of_a_thing"],
        &[("probe.thing_ledger_value", "ledger")],
    );
    ledger_of_thing.assert_failed_by("F-STATE.017");
    assert_eq!(
        ledger_of_thing.build_failures(),
        expected(48, "build_failures_of_ledger_value_of_a_thing")
    );
}

// Rule: F-STATE.015
// Difference 1 (a) of docs/tasks/PP1-09-review.md: a rule that the program makes with
// `Rule::in_step` and no declaration reads a state value through its pass.
#[test]
fn a_rule_without_a_declaration_reaches_no_state_value() {
    let build = test_build(
        &[
            PROBE_VALUES,
            "state_registry_both",
            "state_rule_without_declaration",
        ],
        PROBE_ROWS,
    );
    // The compiler does not accept the reading: the world state of a pass offers no state value
    // outside the state store.
    build.assert_failed_by("WorldInTick");
}

// Rule: F-STATE.006, F-STATE.015
// Difference 1 (b) of docs/tasks/PP1-09-review.md: the declaration of the first probe of case 5,
// with the rule made in a function and not in a constant.
#[test]
fn a_rule_made_in_a_function_stops_the_build_by_its_declaration() {
    let build = test_build(
        &[
            PROBE_VALUES,
            "state_registry_both",
            "state_rule_made_in_function",
        ],
        PROBE_ROWS,
    );
    build.assert_failed_by("F-STATE.006");
}

// Rule: F-STATE.012, F-STATE.015, F-TICK.001
// Difference 2 of docs/tasks/PP1-09-review.md: a rule removes a thing of a kind whose second state
// value its declaration does not name for changing, and a rule reads the tick number without
// naming `sim.tick` for reading.
#[test]
fn a_rule_reaches_through_removal_and_tick_number_only_declared_values() {
    let mut rows = PROBE_ROWS.to_vec();
    rows.push(("probe.thing_value", "reversible"));
    let removal = test_build(
        &[
            PROBE_VALUES,
            "state_registry_things",
            "state_rule_removes_undeclared_value",
        ],
        &rows,
    );
    // The compiler does not accept the removal: the declaration does not implement `Changes` of
    // `probe.other_thing_value`.
    removal.assert_failed_by("Changes<ProbeOtherThingValue>");

    let tick = test_build(
        &[
            PROBE_VALUES,
            "state_registry_both",
            "state_rule_reads_tick_undeclared",
        ],
        PROBE_ROWS,
    );
    // The compiler does not accept the reading: the declaration does not implement `Reads` of
    // `sim.tick`.
    tick.assert_failed_by("Reads<SimTick>");
}
