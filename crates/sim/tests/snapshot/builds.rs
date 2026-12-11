//! The cases of the build of the snapshots: cases 24 to 29 of `F2-state-snapshots.md`
//! (F-SNAP.008). Each case reads its numbers from the reading of the three texts that the program
//! makes, and makes a test build of the library `crates/sim` (A-CI.006) with its test parameter
//! file: a copy of `spec/params.toml` in which the case changes the values of the entries of the
//! snapshots. All test builds of this test program share one target directory, in which Cargo
//! builds one at a time. A test build that fails produces no program.

use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use sim::snapshot::{
    SnapshotParameterTexts, ticks_of_allowance, ticks_of_interval, ticks_of_window,
};
use sim::tick::TickParameters;

use crate::game::SMALL;
use crate::support::{expected, repository_directory};

/// The environment variable that names the parameter file of a build (`build/parameters.rs`).
const PARAMETER_FILE_VARIABLE: &str = "SIM_PARAMETER_FILE";

/// The environment variables of the probe files and of the rows of a test build, which a build
/// of these cases does not use.
const TEST_BUILD_VARIABLES: [&str; 2] = ["SIM_TEST_PROBES", "SIM_TEST_ROWS"];

/// The identifiers of the three entries of the snapshots.
const INTERVAL: &str = "snapshot.save.interval";
const WINDOW: &str = "snapshot.keep.window_time";
const ALLOWANCE: &str = "rewind.player.allowance_time";

/// The reason with which the build stops for the parameters of the snapshots.
const REASON: &str = "F-SNAP.008";

fn cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"))
}

fn scratch_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("snapshot-builds")
}

/// The text of `spec/params.toml` with the value of each entry of `texts` changed to its text.
fn parameter_text(texts: &SnapshotParameterTexts<'_>) -> String {
    let source = fs::read_to_string(repository_directory().join("spec/params.toml")).unwrap();
    let values = [
        (INTERVAL, texts.interval),
        (WINDOW, texts.window),
        (ALLOWANCE, texts.allowance),
    ];
    let mut entry = String::new();
    let mut lines = Vec::new();
    for line in source.lines() {
        if line.starts_with('[') {
            entry = line.trim_matches(['[', ']']).to_owned();
        }
        let changed = values
            .iter()
            .find(|(identifier, _)| *identifier == entry)
            .filter(|_| line.starts_with("value = "));
        match changed {
            Some((_, text)) => {
                lines.push(format!("value = \"{}\"", String::from_utf8_lossy(text)));
            }
            None => lines.push(line.to_owned()),
        }
    }
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

/// The result of one test build.
struct TestBuild {
    succeeded: bool,
    errors: String,
}

impl TestBuild {
    /// 1 if the build failed and produced no program, 0 if it produced one.
    fn build_failures(&self) -> i128 {
        i128::from(!self.succeeded)
    }

    /// Asserts that the build failed by the checks of F-SNAP.008.
    fn assert_failed_by_check(&self) {
        assert!(
            !self.succeeded && self.errors.contains(REASON),
            "the build does not fail by {REASON}:\n{}",
            self.errors
        );
    }

    /// Asserts that the build produced the program.
    fn assert_built(&self) {
        assert!(self.succeeded, "the build fails:\n{}", self.errors);
    }
}

/// Builds the library `crates/sim` with a parameter file named `name` whose entries of the
/// snapshots have the texts `texts`, or with `spec/params.toml` itself if `texts` is `None`.
fn test_build(name: &str, texts: Option<&SnapshotParameterTexts<'_>>) -> TestBuild {
    let scratch = scratch_directory();
    let files = scratch.join("files");
    fs::create_dir_all(&files).unwrap();
    let parameter_file = match texts {
        Some(texts) => {
            let path = files.join(format!("{name}.toml"));
            fs::write(&path, parameter_text(texts)).unwrap();
            path
        }
        None => repository_directory().join("spec/params.toml"),
    };
    let mut command = Command::new(cargo());
    command
        .args(["build", "--quiet", "--package", "sim", "--manifest-path"])
        .arg(repository_directory().join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", scratch.join("target"))
        .env(PARAMETER_FILE_VARIABLE, &parameter_file);
    for variable in TEST_BUILD_VARIABLES {
        command.env_remove(variable);
    }
    let output = command.output().expect("Cargo starts");
    TestBuild {
        succeeded: output.status.success(),
        errors: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// The three counts of ticks of `texts`, as the program reads them (F-TICK.003).
fn ticks(texts: &SnapshotParameterTexts<'_>) -> [i128; 3] {
    let tick = TickParameters::BASE;
    [
        ticks_of_interval(texts, &tick),
        ticks_of_window(texts, &tick),
        ticks_of_allowance(texts, &tick),
    ]
    .map(|result| i128::from(result.unwrap().get()))
}

/// The small test parameter file with the snapshot interval `interval`.
fn with_interval(interval: &'static [u8]) -> SnapshotParameterTexts<'static> {
    SnapshotParameterTexts { interval, ..SMALL }
}

/// The small test parameter file with the window `window`.
fn with_window(window: &'static [u8]) -> SnapshotParameterTexts<'static> {
    SnapshotParameterTexts { window, ..SMALL }
}

// Rule: F-SNAP.008
// Case 24 of F2-state-snapshots.md.
#[test]
fn a_snapshot_interval_one_step_below_1_tick() {
    let texts = with_interval(b"0");
    let [interval, _, _] = ticks(&texts);
    assert_eq!(interval, expected(24, "ticks_of_interval"));
    let build = test_build("case-24", Some(&texts));
    build.assert_failed_by_check();
    assert_eq!(build.build_failures(), expected(24, "build_failures"));
}

// Rule: F-SNAP.008
// Case 25 of F2-state-snapshots.md.
#[test]
fn a_snapshot_interval_of_1_tick() {
    let texts = with_interval(b"0.05");
    let [interval, _, _] = ticks(&texts);
    assert_eq!(interval, expected(25, "ticks_of_interval"));
    let build = test_build("case-25", Some(&texts));
    build.assert_built();
    assert_eq!(build.build_failures(), expected(25, "build_failures"));
}

// Rule: F-SNAP.008
// Case 26 of F2-state-snapshots.md.
#[test]
fn a_snapshot_interval_one_step_above_1_tick() {
    let texts = with_interval(b"0.1");
    let [interval, _, _] = ticks(&texts);
    assert_eq!(interval, expected(26, "ticks_of_interval"));
    let build = test_build("case-26", Some(&texts));
    build.assert_built();
    assert_eq!(build.build_failures(), expected(26, "build_failures"));
}

// Rule: F-SNAP.008
// Case 27 of F2-state-snapshots.md.
#[test]
fn a_window_one_tick_below_the_rewind_allowance() {
    let texts = with_window(b"0.0491");
    let [_, window, allowance] = ticks(&texts);
    assert_eq!(window, expected(27, "ticks_of_window"));
    assert_eq!(allowance, expected(27, "ticks_of_allowance"));
    let build = test_build("case-27", Some(&texts));
    build.assert_failed_by_check();
    assert_eq!(build.build_failures(), expected(27, "build_failures"));
}

// Rule: F-SNAP.008
// Case 28 of F2-state-snapshots.md.
#[test]
fn a_window_that_equals_the_rewind_allowance() {
    let [_, window, allowance] = ticks(&SMALL);
    assert_eq!(window, expected(28, "ticks_of_window"));
    assert_eq!(allowance, expected(28, "ticks_of_allowance"));
    let build = test_build("case-28", Some(&SMALL));
    build.assert_built();
    assert_eq!(build.build_failures(), expected(28, "build_failures"));
}

// Rule: F-SNAP.008
// Case 29 of F2-state-snapshots.md.
#[test]
fn a_window_one_tick_above_the_rewind_allowance() {
    let texts = with_window(b"0.0508");
    let [_, window, allowance] = ticks(&texts);
    assert_eq!(window, expected(29, "ticks_of_window"));
    assert_eq!(allowance, expected(29, "ticks_of_allowance"));
    let build = test_build("case-29", Some(&texts));
    build.assert_built();
    assert_eq!(build.build_failures(), expected(29, "build_failures"));

    // Second start: the three entries as `params.toml` holds them.
    let base = test_build("case-29-params-toml", None);
    base.assert_built();
    assert_eq!(
        base.build_failures(),
        expected(29, "build_failures_of_params_toml")
    );
}
