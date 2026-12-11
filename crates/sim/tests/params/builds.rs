//! Test builds of the library `crates/sim` (A-CI.006): each with a test parameter file of its
//! case in place of the parameter file of the run (part (a)) and with the probe files of its
//! case (part (b)). The test build makes a small program, the reader, that depends on the
//! library of the test build; the reader runs the lines of Rust that the test gives and prints
//! the numbers of the case as lines `name=value`. A test build that fails and produces no program
//! returns its errors (A-CI.007).
//!
//! All test builds of this test program share one target directory, so that the libraries
//! outside the repository on which the build script depends are built once; Cargo builds one at
//! a time in it.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use super::support::repository_directory;

/// The environment variable that names the parameter file of a build (`build/parameters.rs`).
const PARAMETER_FILE_VARIABLE: &str = "SIM_PARAMETER_FILE";

/// The environment variable that names the probe files of a test build (`build.rs`).
const PROBES_VARIABLE: &str = "SIM_TEST_PROBES";

/// The functions that the lines of a reader use: `parameter` finds a base value, `number` writes
/// a number as the whole number, the raw value of a fixed-point number or the number of the
/// random generator, `show` prints one line `name=value`, `start` evaluates the checks of the
/// parameters of match setup for a changed set and a count of human players, and `changes`
/// makes a changed set from pairs of texts.
const READER_PRELUDE: &str = r#"#![allow(dead_code, unused_imports)]
use sim::params::{Change, FormulaEntry, Number, Parameter, ParameterSet, Rejection, Status};

fn parameter(identifier: &str) -> Parameter {
    Parameter::find(identifier).unwrap_or_else(|| panic!("no base value {identifier}"))
}

fn number(value: Number) -> i128 {
    match value {
        Number::Whole(whole) => i128::from(whole.get()),
        Number::Fixed(fixed) => i128::from(fixed.raw()),
        Number::Generator(value) => i128::from(value),
    }
}

fn show(name: &str, value: impl std::fmt::Display) {
    println!("{name}={value}");
}

fn changes(pairs: &[(&str, &str)]) -> Vec<Change> {
    pairs.iter().map(|(identifier, text)| Change::new(identifier, text)).collect()
}

fn start(pairs: &[(&str, &str)], human_players: usize) -> Result<ParameterSet, Rejection> {
    ParameterSet::for_match(&changes(pairs), human_players)
}
"#;

/// The result of one test build.
#[derive(Debug)]
pub struct TestBuild {
    /// True if the build produced the program.
    pub succeeded: bool,
    /// What the compiler and the build script reported.
    pub errors: String,
    /// The lines `name=value` that the reader printed.
    pub output: BTreeMap<String, String>,
}

impl TestBuild {
    /// 1 if the build failed and produced no program, 0 if it produced one.
    pub fn build_failures(&self) -> i128 {
        i128::from(!self.succeeded)
    }

    /// The value that the reader printed under `name`.
    pub fn read(&self, name: &str) -> String {
        self.output
            .get(name)
            .cloned()
            .unwrap_or_else(|| panic!("the reader printed no value {name}: {self:?}"))
    }

    /// The whole number that the reader printed under `name`.
    pub fn number(&self, name: &str) -> i128 {
        let text = self.read(name);
        text.parse()
            .unwrap_or_else(|_| panic!("the value {name} of the reader is {text}"))
    }
}

fn cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"))
}

fn scratch_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("params")
}

/// The parameter file of a test build.
pub enum File<'a> {
    /// No file exists at the place of the parameter file of the build.
    Absent,
    /// A file with this text.
    Text(&'a str),
}

/// Makes a test build named `name` with the parameter file `file` and the probe files `probes`,
/// and, if it produces the program, runs the reader with the lines `body` as its function
/// `main`.
pub fn test_build(name: &str, file: File, probes: &[&str], body: &str) -> TestBuild {
    let scratch = scratch_directory();
    let package_name = format!("reader-{name}");
    let package = scratch.join("readers").join(&package_name);
    let target = scratch.join("target");
    let files = scratch.join("files");
    fs::create_dir_all(package.join("src")).unwrap();
    fs::create_dir_all(&files).unwrap();

    let parameter_file = files.join(format!("{name}.toml"));
    let _ = fs::remove_file(&parameter_file);
    if let File::Text(text) = file {
        fs::write(&parameter_file, text).unwrap();
    }

    let library = repository_directory().join("crates").join("sim");
    let library = fs::canonicalize(&library).unwrap_or(library);
    fs::write(
        package.join("Cargo.toml"),
        format!(
            "[package]\nname = \"{package_name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
             [dependencies]\nsim = {{ path = {:?} }}\n\n[workspace]\n",
            library.display().to_string()
        ),
    )
    .unwrap();
    fs::write(
        package.join("src").join("main.rs"),
        format!("{READER_PRELUDE}\nfn main() {{\n{body}\n}}\n"),
    )
    .unwrap();
    // The versions of the libraries outside the repository are those of the repository.
    let lock = package.join("Cargo.lock");
    if !lock.is_file() {
        fs::copy(repository_directory().join("Cargo.lock"), &lock).unwrap();
    }

    let output = Command::new(cargo())
        .args(["build", "--quiet", "--manifest-path"])
        .arg(package.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", &target)
        .env(PARAMETER_FILE_VARIABLE, &parameter_file)
        .env(PROBES_VARIABLE, probes.join(","))
        .output()
        .expect("Cargo starts");
    let errors = String::from_utf8_lossy(&output.stderr).into_owned();
    if !output.status.success() {
        return TestBuild {
            succeeded: false,
            errors,
            output: BTreeMap::new(),
        };
    }
    let program = target.join("debug").join(&package_name);
    let run = Command::new(&program).output().expect("the reader starts");
    assert!(
        run.status.success(),
        "the reader of {name} failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    let output = String::from_utf8_lossy(&run.stdout)
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();
    TestBuild {
        succeeded: true,
        errors,
        output,
    }
}

/// A test build that only builds the program; the reader does nothing.
pub fn build_only(name: &str, file: File, probes: &[&str]) -> TestBuild {
    test_build(name, file, probes, "")
}
