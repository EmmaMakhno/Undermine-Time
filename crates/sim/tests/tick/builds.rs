//! Case 79 of `F1-numbers-time-jobs.md`: the build of a program that holds F-TICK.027 with a
//! parameter file in which `sim.slow_update.interval` holds no value. The test builds a test
//! repository that holds the library `crates/sim` of this repository and a changed copy of
//! `spec/params.toml`, with Cargo in a target directory of its own.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use sim::tick::parameters::SLOW_UPDATE_INTERVAL;

use crate::support::expected_number;

fn crate_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn repository_directory() -> PathBuf {
    crate_directory().join("..").join("..")
}

fn cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"))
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

/// A test repository with the library `crates/sim` and the parameter file `parameters`.
fn test_repository(name: &str, parameters: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("tick-builds")
        .join(name);
    let repository = base.join("repository");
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

/// Builds the library of the test repository; returns whether the build produced the library,
/// and the messages of the compiler.
fn build(repository: &Path) -> (bool, String) {
    let target = repository.join("..").join("target");
    let library = target.join("debug").join("libsim.rlib");
    let _ = fs::remove_file(&library);
    let output = Command::new(cargo())
        .args(["build", "--package", "sim", "--manifest-path"])
        .arg(repository.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", &target)
        .env_remove("SIM_TEST_PROBES")
        .output()
        .expect("Cargo starts");
    (
        output.status.success() && library.is_file(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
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

// Rule: F-FIX.022
// Case 79 of F1-numbers-time-jobs.md.
#[test]
fn a_rule_cites_a_parameter_without_a_value() {
    let parameters =
        fs::read_to_string(repository_directory().join("spec").join("params.toml")).unwrap();
    // A copy of params.toml in which the interval holds no value and is marked value_missing;
    // the library holds F-TICK.027, which cites it.
    let missing = with_entry(&parameters, SLOW_UPDATE_INTERVAL, "value_missing = true");
    let (built, errors) = build(&test_repository("value-missing", &missing));
    assert!(
        !built && errors.contains("F-FIX.022"),
        "the build does not fail by F-FIX.022:\n{errors}"
    );
    assert_eq!(i128::from(!built), expected_number(79, "build_failures"));

    // The test parameter file of case 55, with the interval 4 ticks.
    let with_value = with_entry(&parameters, SLOW_UPDATE_INTERVAL, "value = \"4\"");
    let (built, errors) = build(&test_repository("with-value", &with_value));
    assert!(built, "{errors}");
    assert_eq!(
        i128::from(!built),
        expected_number(79, "build_failures_with_value")
    );
}
