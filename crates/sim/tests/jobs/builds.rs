//! The build of case 70 of `F1-numbers-time-jobs.md`: a parallel probe whose job makes a draw of
//! F-TICK.025 is given to a test build of the library (A-CI.006), and the build produces no
//! program. The test builds a test repository that holds the library `crates/sim` of this
//! repository, its parameter file, and the probe files of the directory `probes` next to this
//! file, with Cargo in a target directory of its own.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::support::expected_number;

/// The environment variable that names the probe files of a test build (`crates/sim/build.rs`).
const PROBES_VARIABLE: &str = "SIM_TEST_PROBES";

/// The probe file of the job that draws.
const DRAWING_PROBE: &str = "draw_in_job";

/// The probe file of the rule that draws before its jobs start.
const COMPARED_PROBE: &str = "draw_before_jobs";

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

/// A test repository with the library `crates/sim`, the parameter file `spec/params.toml` and
/// the probe files of `crates/sim/tests/jobs/probes` in the directory of the probe files of the
/// library.
fn test_repository() -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("jobs-builds");
    let repository = base.join("repository");
    let _ = fs::remove_dir_all(&repository);
    let simulation = repository.join("crates").join("sim");
    for directory in ["src", "build"] {
        copy_directory(
            &crate_directory().join(directory),
            &simulation.join(directory),
        );
    }
    copy_directory(
        &crate_directory().join("tests").join("jobs").join("probes"),
        &simulation.join("probes"),
    );
    for file in ["build.rs", "Cargo.toml"] {
        fs::copy(crate_directory().join(file), simulation.join(file)).unwrap();
    }
    // The build script reads the parameter file and the tables "State" of the rule files
    // (F-STATE.002, task PP1-09): the test repository holds the files of `spec` of this
    // repository, without its subdirectories.
    fs::create_dir_all(repository.join("spec")).unwrap();
    for entry in fs::read_dir(repository_directory().join("spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            fs::copy(
                &path,
                repository.join("spec").join(path.file_name().unwrap()),
            )
            .unwrap();
        }
    }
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
    // The build script of the library reads the parameter file with the library `toml`; the lock
    // file of this repository fixes its version.
    fs::copy(
        repository_directory().join("Cargo.lock"),
        repository.join("Cargo.lock"),
    )
    .unwrap();
    repository
}

/// Builds the library of the test repository with the probe file `probe`; returns whether the
/// build produced the library, and the messages of the compiler.
fn build(repository: &Path, probe: &str) -> (bool, String) {
    let target = repository.join("..").join("target");
    let library = target.join("debug").join("libsim.rlib");
    let _ = fs::remove_file(&library);
    let output = Command::new(cargo())
        .args(["build", "--package", "sim", "--manifest-path"])
        .arg(repository.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", &target)
        .env(PROBES_VARIABLE, probe)
        .output()
        .expect("Cargo starts");
    (
        output.status.success() && library.is_file(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

// Rule: F-JOBS.006, F-TICK.026
// Case 70 of F1-numbers-time-jobs.md.
#[test]
fn a_job_that_draws_is_not_built() {
    let repository = test_repository();

    // The second probe: its job draws through the pass of its rule and through the work of its
    // cell. The interface of a job gives a job no way to draw, so the build fails.
    let (built, errors) = build(&repository, DRAWING_PROBE);
    let probe_file = format!("{DRAWING_PROBE}.rs");
    assert!(
        !built && errors.contains(&probe_file) && errors.contains("draw_below"),
        "the build of the probe {DRAWING_PROBE} does not fail at its draws:\n{errors}"
    );
    // Both ways to draw are rejected: the work of a cell is a function that captures nothing,
    // and the work of a cell offers no draw.
    assert!(
        errors.contains("E0308") && errors.contains("E0599"),
        "{errors}"
    );
    let programs_built = i128::from(built);
    assert_eq!(programs_built, expected_number(70, "programs_built"));

    // The same rule, which draws through its pass before its jobs start, is built: the failure
    // above comes from the draws of the job.
    let (built, errors) = build(&repository, COMPARED_PROBE);
    assert!(
        built,
        "the build of the probe {COMPARED_PROBE} fails:\n{errors}"
    );
}
