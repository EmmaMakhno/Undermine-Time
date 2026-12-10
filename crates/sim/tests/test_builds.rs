//! Real builds of `crates/sim`: test builds with probe files (A-CI.006, A-CI.008), the build for
//! a processor without an operating system (A-CI.021), and a build in a test repository whose
//! simulation depends on a library outside the repository (A-CI.022, A-CI.023). Each build runs
//! Cargo with the release settings (A-CI.040) in a target directory of its own.

#[allow(dead_code)]
#[path = "../build/readings.rs"]
mod readings;
#[allow(dead_code)]
#[path = "../build/sources.rs"]
mod sources;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The target of the build without the standard library (A-CI.021).
const TARGET_WITHOUT_OPERATING_SYSTEM: &str = "aarch64-unknown-none";

/// The environment variable that names the probe files of a test build (`build.rs`).
const PROBES_VARIABLE: &str = "SIM_TEST_PROBES";

fn crate_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn repository_directory() -> PathBuf {
    crate_directory().join("..").join("..")
}

fn cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"))
}

fn scratch_directory(group: &str, name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(group)
        .join(name)
}

/// The result of one build.
struct Build {
    succeeded: bool,
    /// Whether the build left the library file of each package that it names.
    libraries_built: bool,
    errors: String,
}

/// Builds the packages of the workspace `manifest` with the release settings, the probe files
/// `probes` and, where given, for `target`, in the target directory `target_directory`.
fn build(
    manifest: &Path,
    target_directory: &Path,
    packages: &[&str],
    probes: &[&str],
    target: Option<&str>,
) -> Build {
    let output_directory = match target {
        Some(target) => target_directory.join(target).join("release"),
        None => target_directory.join("release"),
    };
    let libraries: Vec<PathBuf> = packages
        .iter()
        .map(|package| output_directory.join(format!("lib{}.rlib", package.replace('-', "_"))))
        .collect();
    for library in &libraries {
        let _ = fs::remove_file(library);
    }
    let mut command = Command::new(cargo());
    command
        .args(["build", "--release", "--manifest-path"])
        .arg(manifest)
        .env("CARGO_TARGET_DIR", target_directory)
        .env(PROBES_VARIABLE, probes.join(","));
    for package in packages {
        command.args(["--package", package]);
    }
    if let Some(target) = target {
        command.args(["--target", target]);
    }
    let output = command.output().expect("Cargo starts");
    Build {
        succeeded: output.status.success(),
        libraries_built: libraries.iter().all(|library| library.is_file()),
        errors: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// A test build of the library `crates/sim` of this repository (A-CI.006).
fn test_build(name: &str, packages: &[&str], probes: &[&str], target: Option<&str>) -> Build {
    build(
        &repository_directory().join("Cargo.toml"),
        &scratch_directory("test-builds", name),
        packages,
        probes,
        target,
    )
}

// Rule: A-CI.008
// Case 16 of A1-automated-build.md.
#[test]
fn probe_files_are_read_in_their_test_build_and_not_in_the_run() {
    // Three tests, each of a case with one probe file of the directory `crates/sim/probes`: the
    // first names the type HashMap, the second the type f64, the third holds the line
    // `static mut COUNT: i64 = 0;`. Each test build fails by the reading of its probe file.
    let mut programs_built = 0;
    for (probe, rule) in [
        ("hash_map", "A-CI.023"),
        ("float_type", "A-CI.022"),
        ("static_mut", "A-CI.024"),
    ] {
        let test = test_build(&format!("probe-{probe}"), &["sim"], &[probe], None);
        assert!(
            test.errors.contains(rule) && test.errors.contains(&format!("{probe}.rs")),
            "the test build with the probe {probe} does not fail by {rule}:\n{}",
            test.errors
        );
        if test.succeeded || test.libraries_built {
            programs_built += 1;
        }
    }
    assert_eq!(programs_built, 0);

    // The checks of A-CI.022, A-CI.023 and A-CI.024 of the run read the source text of the
    // simulation without the directory `crates/sim/probes`.
    let directory = crate_directory();
    let mut files = sources::library_files(&directory).unwrap();
    files.push(sources::SourceFile {
        path: PathBuf::from("probes.rs"),
        text: sources::probe_module_text(&[]),
    });
    let cargo = PathBuf::from(cargo());
    let (dependency_files, _) =
        sources::dependency_files(&directory, &repository_directory(), &cargo).unwrap();
    files.extend(dependency_files);
    let failures_of = |rule: &str| {
        let found = files.iter().any(|file| {
            readings::all_findings(&file.text)
                .iter()
                .any(|finding| finding.rule == rule)
        });
        usize::from(found)
    };
    assert_eq!(failures_of("A-CI.022"), 0, "float_check_failures");
    assert_eq!(failures_of("A-CI.023"), 0, "collection_check_failures");
    assert_eq!(failures_of("A-CI.024"), 0, "static_check_failures");

    // The build of the run holds no probe. Of the five parts it builds `crates/sim`, the one part
    // that reads probe files; the automated build builds the other four.
    let run = test_build("run", &["sim"], &[], None);
    let build_check_failures = usize::from(!(run.succeeded && run.libraries_built));
    assert_eq!(build_check_failures, 0, "{}", run.errors);
}

// Rule: A-CI.021
#[test]
fn the_build_without_an_operating_system_rejects_the_standard_library() {
    // The libraries `crates/sim` and `crates/protocol` build for the target.
    let run = test_build(
        "no-std",
        &["sim", "protocol"],
        &[],
        Some(TARGET_WITHOUT_OPERATING_SYSTEM),
    );
    assert!(run.succeeded && run.libraries_built, "{}", run.errors);

    // The simulation holds `use std::time::Instant;` after `extern crate std;`: the target has no
    // standard library, so the build fails and produces no library.
    let test = test_build(
        "no-std-probe",
        &["sim"],
        &["standard_library"],
        Some(TARGET_WITHOUT_OPERATING_SYSTEM),
    );
    assert!(!test.succeeded && !test.libraries_built);
    assert!(
        test.errors.contains("E0463") && test.errors.contains("`std`"),
        "{}",
        test.errors
    );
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

/// Copies the files of the directory `spec` of this repository, without its subdirectories, into
/// the directory `spec` of the test repository `repository`.
fn copy_specification_files(repository: &Path) {
    let specification = repository.join("spec");
    fs::create_dir_all(&specification).unwrap();
    for entry in fs::read_dir(repository_directory().join("spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            fs::copy(&path, specification.join(path.file_name().unwrap())).unwrap();
        }
    }
}

// Rule: A-CI.004, A-CI.022, A-CI.023
#[test]
fn a_library_outside_the_repository_that_the_simulation_depends_on_is_read() {
    // A test repository that holds the library `crates/sim` of this repository, whose manifest
    // names one more library, `outside`, which stands outside the repository.
    let base = scratch_directory("test-repositories", "dependency");
    let _ = fs::remove_dir_all(&base);
    let repository = base.join("repository");
    let simulation = repository.join("crates").join("sim");
    for directory in ["src", "build"] {
        copy_directory(
            &crate_directory().join(directory),
            &simulation.join(directory),
        );
    }
    fs::copy(
        crate_directory().join("build.rs"),
        simulation.join("build.rs"),
    )
    .unwrap();
    // The build script reads the parameter file of its repository (F-PARAM.001, task PP1-12) and
    // the tables "State" of its rule files (F-STATE.002, task PP1-09).
    copy_specification_files(&repository);
    // The dependency stands in the table `dependencies` of the library; the manifest names a
    // dependency of the build script after that table (task PP1-12).
    let manifest = fs::read_to_string(crate_directory().join("Cargo.toml")).unwrap();
    let dependencies = "\n[dependencies]\n";
    assert!(manifest.contains(dependencies));
    fs::write(
        simulation.join("Cargo.toml"),
        manifest.replacen(
            dependencies,
            &format!("{dependencies}outside = {{ path = \"../../../outside\" }}\n"),
            1,
        ),
    )
    .unwrap();
    // The versions of the libraries outside the repository on which the build script depends are
    // those of the repository.
    fs::copy(
        repository_directory().join("Cargo.lock"),
        repository.join("Cargo.lock"),
    )
    .unwrap();
    let root_manifest = fs::read_to_string(repository_directory().join("Cargo.toml")).unwrap();
    let package_table = root_manifest
        .split("[workspace.package]")
        .nth(1)
        .and_then(|rest| rest.split("\n[").next())
        .unwrap();
    fs::write(
        repository.join("Cargo.toml"),
        format!("[workspace]\nresolver = \"3\"\nmembers = [\"crates/sim\"]\n\n[workspace.package]{package_table}\n"),
    )
    .unwrap();

    let outside = base.join("outside");
    fs::create_dir_all(outside.join("src")).unwrap();
    fs::write(
        outside.join("Cargo.toml"),
        "[package]\nname = \"outside\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .unwrap();
    // The library compiles without the standard library; its source text names a floating-point
    // type and a rejected collection type.
    fs::write(
        outside.join("src").join("lib.rs"),
        "#![no_std]\nextern crate alloc;\npub mod inner;\npub fn half() -> f64 { 0.5 }\n",
    )
    .unwrap();
    fs::write(
        outside.join("src").join("inner.rs"),
        "pub type HashMap = alloc::collections::BTreeMap<i64, i64>;\n",
    )
    .unwrap();

    let manifest = repository.join("Cargo.toml");
    let target_directory = base.join("target");
    let rejected = build(&manifest, &target_directory, &["sim"], &[], None);
    assert!(!rejected.succeeded && !rejected.libraries_built);
    let lib_line = format!(
        "{}:4:",
        Path::new("outside").join("src").join("lib.rs").display()
    );
    let inner_line = format!(
        "{}:1:",
        Path::new("outside").join("src").join("inner.rs").display()
    );
    assert!(
        rejected.errors.contains("A-CI.022") && rejected.errors.contains(&lib_line),
        "{}",
        rejected.errors
    );
    assert!(
        rejected.errors.contains("A-CI.023") && rejected.errors.contains(&inner_line),
        "{}",
        rejected.errors
    );

    // The same library without these names passes the readings.
    fs::remove_file(outside.join("src").join("inner.rs")).unwrap();
    fs::write(
        outside.join("src").join("lib.rs"),
        "#![no_std]\npub fn one() -> i64 { 1 }\n",
    )
    .unwrap();
    let accepted = build(&manifest, &target_directory, &["sim"], &[], None);
    assert!(
        accepted.succeeded && accepted.libraries_built,
        "{}",
        accepted.errors
    );
}
