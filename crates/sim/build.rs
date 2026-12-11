//! The build script of the library `crates/sim`.
//!
//! Before the compiler reads the library, the script makes the three readings of A-CI.022,
//! A-CI.023 and A-CI.024 on the source text of the simulation (A-CI.004). If one reading fails,
//! the script ends with a failure, so that the build fails and produces no library, and no part
//! that depends on `crates/sim` is built.
//!
//! A test build names its probe files in the environment variable `SIM_TEST_PROBES`: the names
//! of files of the directory `crates/sim/probes` without the ending `.rs`, separated by commas
//! (A-CI.006, part (b)). The script adds them to the library and reads them with the source text
//! (A-CI.008). Every other build reads no file of that directory.
//!
//! The script also reads the parameter file of the build and writes the base values of the
//! program (F-PARAM.001, `build/parameters.rs`): `spec/params.toml` of the repository, or, in a
//! test build, the test parameter file that the environment variable `SIM_PARAMETER_FILE` names
//! (A-CI.006, part (a)). The build fails if the file is absent, is not TOML, or holds an entry
//! that is not in the form of an entry (F-PARAM.010).
//!
//! The script reads the table of the section "State" of every rule file in the directory `spec`
//! and writes the name and the mark of each row into `rows.rs` (F-STATE.002, `build/rows.rs`); a
//! test build adds the rows that the environment variable `SIM_TEST_ROWS` names (A-CI.006, part
//! (c)). The library compares its state registry with these rows while the compiler evaluates its
//! constants, and the build fails if they differ.

#[path = "build/parameters.rs"]
mod parameters;
#[path = "build/readings.rs"]
mod readings;
#[path = "build/rows.rs"]
mod rows;
#[path = "build/sources.rs"]
mod sources;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The environment variable that names the probe files of a test build.
const PROBES_VARIABLE: &str = "SIM_TEST_PROBES";

/// The file that the script generates in `OUT_DIR` and that `src/lib.rs` includes.
const PROBE_MODULE_FILE: &str = "probes.rs";

fn environment_path(name: &str) -> Result<PathBuf, String> {
    env::var_os(name)
        .map(PathBuf::from)
        .ok_or_else(|| format!("the environment variable {name} is not set"))
}

/// The names of the probe files that the test build names; none for every other build.
/// Rule: A-CI.006
fn probe_names() -> Vec<String> {
    env::var(PROBES_VARIABLE)
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect()
}

/// Reads the parameter file of the build and the rows of the tables "State", makes the three
/// readings on the source text of the simulation, the probe files of a test build and the
/// generated files included, and writes the generated files only if the parameter file has the
/// form of F-PARAM.010, every row has a mark, and no reading fails.
/// Rule: A-CI.004, A-CI.008, A-CI.022, A-CI.023, A-CI.024, F-PARAM.001, F-PARAM.010, F-STATE.002
fn run() -> Result<(), String> {
    let crate_directory = environment_path("CARGO_MANIFEST_DIR")?;
    let out_directory = environment_path("OUT_DIR")?;
    let cargo = environment_path("CARGO")?;
    let repository = crate_directory
        .parent()
        .and_then(Path::parent)
        .ok_or("the library does not stand in the directory crates/sim of a repository")?
        .to_path_buf();

    println!("cargo::rerun-if-env-changed={PROBES_VARIABLE}");
    println!(
        "cargo::rerun-if-env-changed={}",
        parameters::PARAMETER_FILE_VARIABLE
    );
    println!("cargo::rerun-if-changed={}", crate_directory.display());

    // The parameter file of the build (F-PARAM.001, A-CI.006 part (a)).
    let parameter_file = match env::var_os(parameters::PARAMETER_FILE_VARIABLE) {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => parameters::REPOSITORY_PARAMETER_FILE
            .iter()
            .fold(repository.clone(), |path, part| path.join(part)),
    };
    println!("cargo::rerun-if-changed={}", parameter_file.display());
    let entries = parameters::entries_of_file(&parameter_file)?;
    let generated_parameters = sources::SourceFile {
        path: out_directory.join(parameters::GENERATED_FILE),
        text: parameters::generated_text(&entries, &parameter_file),
    };

    // The rows of the tables "State" (F-STATE.002), with the rows of a test build (A-CI.006,
    // part (c)).
    println!("cargo::rerun-if-env-changed={}", rows::ROWS_VARIABLE);
    let specification = repository.join(rows::SPECIFICATION_DIRECTORY);
    println!("cargo::rerun-if-changed={}", specification.display());
    let test_rows = rows::rows_of_variable(&env::var(rows::ROWS_VARIABLE).unwrap_or_default())?;
    let state_rows = rows::rows(&specification, &test_rows)?;
    let generated_rows = sources::SourceFile {
        path: out_directory.join(rows::GENERATED_FILE),
        text: rows::generated_text(&state_rows),
    };

    let probes = sources::probe_files(&crate_directory, &probe_names())?;
    let generated = sources::SourceFile {
        path: out_directory.join(PROBE_MODULE_FILE),
        text: sources::probe_module_text(&probes),
    };
    let (dependency_files, dependency_directories) =
        sources::dependency_files(&crate_directory, &repository, &cargo)?;
    for directory in &dependency_directories {
        println!("cargo::rerun-if-changed={}", directory.display());
    }

    let mut files = sources::library_files(&crate_directory)?;
    files.extend(probes);
    files.push(generated.clone());
    files.push(generated_parameters.clone());
    files.push(generated_rows.clone());
    files.extend(dependency_files);

    let mut report = String::new();
    for file in &files {
        for finding in readings::all_findings(&file.text) {
            report.push_str(&format!(
                "{}: {}:{}: {}\n",
                finding.rule,
                file.path.display(),
                finding.line,
                finding.what
            ));
        }
    }
    if !report.is_empty() {
        return Err(format!(
            "the build of crates/sim fails: the source text of the simulation holds what \
             A-CI.022, A-CI.023 or A-CI.024 rejects (A-CI.004):\n{report}"
        ));
    }

    for file in [&generated, &generated_parameters, &generated_rows] {
        let unchanged = fs::read_to_string(&file.path).is_ok_and(|text| text == file.text);
        if !unchanged {
            fs::write(&file.path, &file.text).map_err(|error| {
                format!("cannot write the file {}: {error}", file.path.display())
            })?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
