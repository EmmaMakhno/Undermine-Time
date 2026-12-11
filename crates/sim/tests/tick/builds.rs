//! Builds of programs that hold rules of `F-TICK`. A build is a test build (A-CI.006) of a test
//! repository that holds the library `crates/sim` of this repository, a parameter file, and the
//! probe files of a case, which the build adds to the library (A-CI.008). The builds of this test
//! program run one after another in one target directory of their own.
//!
//! The file holds case 79 of `F1-numbers-time-jobs.md`, the build of a program that holds
//! F-TICK.027 with a parameter file in which `sim.slow_update.interval` holds no value. The tests
//! of cases 86 and 97 build their programs with [`build_program`].

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, PoisonError};

use sim::tick::parameters::{SLIDE_TICK_COUNT_MAX, SLOW_UPDATE_INTERVAL};

use crate::common::test_texts;
use crate::support::expected_number;

/// The environment variable that names the probe files of a test build (`build.rs`).
const PROBES_VARIABLE: &str = "SIM_TEST_PROBES";

/// The environment variable that names the parameter file of a test build (`build.rs`); the
/// builds of this file give the test repository its own `spec/params.toml` instead.
const PARAMETER_FILE_VARIABLE: &str = "SIM_PARAMETER_FILE";

/// The builds of this test program share one target directory, so that the libraries on which
/// the build script depends are built once; one build at a time uses it.
static BUILDS: Mutex<()> = Mutex::new(());

fn crate_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn repository_directory() -> PathBuf {
    crate_directory().join("..").join("..")
}

fn cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"))
}

fn builds_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("tick-builds")
}

fn copy_directory(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let destination = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_directory(&path, &destination);
        } else {
            fs::copy(&path, &destination).unwrap();
        }
    }
}

/// A test repository with the library `crates/sim`, the parameter file `parameters`, and the
/// probe files `probes`, each given by its name and its text.
fn test_repository(name: &str, parameters: &str, probes: &[(&str, String)]) -> PathBuf {
    let repository = builds_directory().join(name).join("repository");
    let _ = fs::remove_dir_all(&repository);
    let simulation = repository.join("crates").join("sim");
    for directory in ["src", "build"] {
        copy_directory(
            &crate_directory().join(directory),
            &simulation.join(directory),
        );
    }
    for file in ["build.rs", "Cargo.toml"] {
        fs::copy(crate_directory().join(file), simulation.join(file)).unwrap();
    }
    let probe_directory = simulation.join("probes");
    fs::create_dir_all(&probe_directory).unwrap();
    for (probe, text) in probes {
        fs::write(probe_directory.join(format!("{probe}.rs")), text).unwrap();
    }
    // The build script reads the tables "State" of the rule files (F-STATE.002, task PP1-09):
    // the test repository holds the rule files of this repository.
    fs::create_dir_all(repository.join("spec")).unwrap();
    for entry in fs::read_dir(repository_directory().join("spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() && path.extension().is_some_and(|extension| extension == "md") {
            fs::copy(
                &path,
                repository.join("spec").join(path.file_name().unwrap()),
            )
            .unwrap();
        }
    }
    fs::write(repository.join("spec").join("params.toml"), parameters).unwrap();
    let root_manifest = fs::read_to_string(repository_directory().join("Cargo.toml")).unwrap();
    let package_table = root_manifest
        .split("[workspace.package]")
        .nth(1)
        .and_then(|rest| rest.split("\n[").next())
        .unwrap();
    fs::write(
        repository.join("Cargo.toml"),
        format!(
            "[workspace]\nresolver = \"3\"\nmembers = [\"crates/sim\"]\n\n[workspace.package]{package_table}\n"
        ),
    )
    .unwrap();
    // The build script of the library reads the parameter file with the library `toml` (task
    // PP1-12); the lock file of this repository fixes its version.
    fs::copy(
        repository_directory().join("Cargo.lock"),
        repository.join("Cargo.lock"),
    )
    .unwrap();
    repository
}

/// Builds the library of the test repository with its probe files `probes`; returns whether the
/// build produced the library, and the messages of the compiler.
fn build(repository: &Path, probes: &[&str]) -> (bool, String) {
    let _one_build = BUILDS.lock().unwrap_or_else(PoisonError::into_inner);
    let target = builds_directory().join("target");
    let library = target.join("debug").join("libsim.rlib");
    let _ = fs::remove_file(&library);
    let output = Command::new(cargo())
        .args(["build", "--package", "sim", "--manifest-path"])
        .arg(repository.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", &target)
        .env(PROBES_VARIABLE, probes.join(","))
        .env_remove(PARAMETER_FILE_VARIABLE)
        .output()
        .expect("Cargo starts");
    (
        output.status.success() && library.is_file(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// The parameter file `params.toml` of this repository.
fn parameter_file() -> String {
    fs::read_to_string(repository_directory().join("spec").join("params.toml")).unwrap()
}

/// The parameter file with the entry `identifier` changed: its line `value` is replaced by
/// `replacement`.
fn with_entry(parameters: &str, identifier: &str, replacement: &str) -> String {
    let header = format!("[{identifier}]");
    let mut inside = false;
    let mut replaced = false;
    let lines: Vec<String> = parameters
        .lines()
        .map(|line| {
            if line.starts_with('[') {
                inside = line == header;
            } else if inside && line.starts_with("value = ") {
                replaced = true;
                return replacement.to_string();
            }
            line.to_string()
        })
        .collect();
    assert!(
        replaced,
        "spec/params.toml has no value line for {identifier}"
    );
    lines.join("\n") + "\n"
}

/// The line `value` of an entry with the decimal text `text`.
fn value_line(text: &[u8]) -> String {
    format!("value = \"{}\"", String::from_utf8_lossy(text))
}

/// The test parameter file in which a case names no entry (`F1-numbers-time-jobs.md`, section
/// 9): `params.toml` with the interval and the limit of soil slides of every test parameter file.
fn test_parameter_file() -> String {
    let texts = test_texts();
    let parameters = with_entry(
        &parameter_file(),
        SLOW_UPDATE_INTERVAL,
        &value_line(texts.slow_update_interval),
    );
    with_entry(
        &parameters,
        SLIDE_TICK_COUNT_MAX,
        &value_line(texts.slide_tick_count_max),
    )
}

/// The text of a probe file that holds the program files `programs` (`crates/sim/tests/tick/
/// programs`) one after another: the probe file is a module of the library, and its first lines
/// bring into scope what the test program brings into scope where it includes the same files.
fn probe_text(programs: &[&str]) -> String {
    let mut text = String::from(
        "// A probe file of a test build of crates/sim, written by the test program tick.\n\
         #[allow(unused_imports)]\n\
         use alloc::vec::Vec;\n\
         #[allow(unused_imports)]\n\
         use crate::{num, rules_of_program, tick};\n",
    );
    for program in programs {
        text.push('\n');
        text.push_str(program);
    }
    text
}

/// Builds the program that holds the program files `programs` with the test parameter file in
/// which the case names no entry: the library `crates/sim` with one probe file that holds them.
/// Returns build_failures as section 9 of `F1-numbers-time-jobs.md` counts it, 1 if the build
/// fails and produces no program and 0 if it produces one, and the messages of the compiler.
pub fn build_program(name: &str, programs: &[&str]) -> (i128, String) {
    let probe = name.replace('-', "_");
    let repository = test_repository(
        name,
        &test_parameter_file(),
        &[(probe.as_str(), probe_text(programs))],
    );
    let (built, errors) = build(&repository, &[probe.as_str()]);
    (i128::from(!built), errors)
}

// Rule: F-FIX.022
// Case 79 of F1-numbers-time-jobs.md.
#[test]
fn a_rule_cites_a_parameter_without_a_value() {
    let parameters = parameter_file();
    // A copy of params.toml in which the interval holds no value and is marked value_missing;
    // the library holds F-TICK.027, which cites it.
    let missing = with_entry(&parameters, SLOW_UPDATE_INTERVAL, "value_missing = true");
    let (built, errors) = build(&test_repository("value-missing", &missing, &[]), &[]);
    assert!(
        !built && errors.contains("F-FIX.022"),
        "the build does not fail by F-FIX.022:\n{errors}"
    );
    assert_eq!(i128::from(!built), expected_number(79, "build_failures"));

    // The test parameter file of case 55, with the interval 4 ticks.
    let with_value = test_parameter_file();
    let (built, errors) = build(&test_repository("with-value", &with_value, &[]), &[]);
    assert!(built, "{errors}");
    assert_eq!(
        i128::from(!built),
        expected_number(79, "build_failures_with_value")
    );
}
