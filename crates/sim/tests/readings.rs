//! Tests of the three readings that every build of `crates/sim` makes (A-CI.004, A-CI.022,
//! A-CI.023, A-CI.024), and of the files that they read. The tests call the code of the build
//! script directly; `tests/test_builds.rs` makes real builds.
//!
//! The lines and items that the tests read are those of cases 39, 40 and 41 of
//! `A1-automated-build.md`, whose tests are tests of the check program (A-CI.039); the counts
//! here are the counts of findings of the reading for each line.

#[allow(dead_code)]
#[path = "../build/readings.rs"]
mod readings;
#[allow(dead_code)]
#[path = "../build/sources.rs"]
mod sources;

use std::path::{Path, PathBuf};

use readings::{
    TokenKind, all_findings, changeable_static_findings, collection_findings,
    floating_point_findings, tokens,
};

fn floating_point_count(line: &str) -> usize {
    floating_point_findings(&tokens(line)).len()
}

fn collection_count(line: &str) -> usize {
    collection_findings(&tokens(line)).len()
}

fn static_count(line: &str) -> usize {
    changeable_static_findings(&tokens(line)).len()
}

fn crate_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

// Rule: A-CI.022
#[test]
fn the_floating_point_reading_finds_types_and_literals() {
    // The ten lines of the first ten runs of case 39.
    assert_eq!(floating_point_count("let a: f32 = x;"), 1);
    assert_eq!(floating_point_count("let a = 1.5;"), 1);
    assert_eq!(floating_point_count("let a = 2e3;"), 1);
    assert_eq!(floating_point_count("let a = 1f64;"), 1);
    assert_eq!(floating_point_count("// a value of the type f64"), 0);
    assert_eq!(floating_point_count("let a = \"1.5\";"), 0);
    assert_eq!(floating_point_count("let f32_bits = 15;"), 0);
    assert_eq!(floating_point_count("for i in 1..5 {}"), 0);
    assert_eq!(floating_point_count("let a = pair.0.1;"), 0);
    assert_eq!(floating_point_count("let a = 0x1f32 + 0x2e3;"), 0);
    // The other type names, and the forms of a decimal point and an exponent.
    assert_eq!(floating_point_count("fn f(a: f16, b: f128) {}"), 2);
    assert_eq!(floating_point_count("let a = 1.;"), 1);
    assert_eq!(floating_point_count("let a = 1_000.25e-3;"), 1);
    assert_eq!(floating_point_count("let a = 1E+3;"), 1);
    assert_eq!(floating_point_count("let a = 1_f32;"), 1);
    assert_eq!(floating_point_count("let a = 0..1.5;"), 1);
    assert_eq!(floating_point_count("let a = r#f64::MAX;"), 1);
    // A method or a field after a whole number, endings of whole numbers, and other bases.
    assert_eq!(
        floating_point_count("let a = 1.max(2); let b = x.0; let c = 7usize;"),
        0
    );
    assert_eq!(
        floating_point_count("let a = 0b1010 + 0o17 + 0xE + 1_000i64;"),
        0
    );
    // Text inside comments, strings and character literals is no token.
    assert_eq!(
        floating_point_count("/* 1.5 /* nested f32 */ 2.5 */ let a = 1;"),
        0
    );
    assert_eq!(
        floating_point_count("let a = r#\"1.5 \"f64\" \"#; let b = b\"2.5\"; let c = '.';"),
        0
    );
    assert_eq!(
        floating_point_count("let a = br##\"f32\"##; let b = c\"1.5\"; let c = b'1';"),
        0
    );
    assert_eq!(
        floating_point_count("let a = '\\''; let b = \"\\\" f64 \\\\\"; fn f<'a>(x: &'a i64) {}"),
        0
    );
    assert_eq!(
        floating_point_count("/// 1.5 in a documentation comment\n//! f64\nfn f() {}"),
        0
    );
}

// Rule: A-CI.022
#[test]
fn the_tokens_of_literals_lifetimes_and_punctuation() {
    let kinds = |line: &str| -> Vec<(TokenKind, String)> {
        tokens(line)
            .into_iter()
            .map(|token| (token.kind, token.text))
            .collect()
    };
    assert_eq!(
        kinds("pair.0.1..=x"),
        vec![
            (TokenKind::Identifier, "pair".to_string()),
            (TokenKind::Punctuation, ".".to_string()),
            (TokenKind::Number, "0.1".to_string()),
            (TokenKind::Punctuation, "..=".to_string()),
            (TokenKind::Identifier, "x".to_string()),
        ]
    );
    assert_eq!(
        kinds("'a: loop { 'x' } r#\"q\"# >>="),
        vec![
            (TokenKind::Lifetime, "'a".to_string()),
            (TokenKind::Punctuation, ":".to_string()),
            (TokenKind::Identifier, "loop".to_string()),
            (TokenKind::Punctuation, "{".to_string()),
            (TokenKind::Quoted, "'x'".to_string()),
            (TokenKind::Punctuation, "}".to_string()),
            (TokenKind::Quoted, "r#\"q\"#".to_string()),
            (TokenKind::Punctuation, ">>=".to_string()),
        ]
    );
    let lines: Vec<usize> = tokens("a\n/* x\ny */ b\n\"c\nd\" e")
        .iter()
        .map(|token| token.line)
        .collect();
    assert_eq!(lines, vec![1, 3, 4, 5]);
}

// Rule: A-CI.023
#[test]
fn the_collection_reading_finds_the_rejected_names() {
    // The seven lines of the first seven runs of case 40.
    assert_eq!(collection_count("let m: HashMap<i64, i64> = make();"), 1);
    assert_eq!(collection_count("let m: FxHashMap<i64, i64> = make();"), 1);
    assert_eq!(collection_count("let s: HashSet<i64> = make();"), 1);
    assert_eq!(collection_count("let t: HashTable<i64> = make();"), 1);
    assert_eq!(collection_count("let m: BTreeMap<i64, i64> = make();"), 0);
    assert_eq!(collection_count("// a HashMap would not keep its order"), 0);
    assert_eq!(collection_count("let hash_map_count = 0;"), 0);
    // A path, a string, and a name that only starts with a rejected name.
    assert_eq!(
        collection_count("use std::collections::hash_map::HashMap;"),
        1
    );
    assert_eq!(
        collection_count("let a = \"HashSet\"; let b: HashMapLike = c;"),
        0
    );
}

// Rule: A-CI.024
#[test]
fn the_static_reading_finds_changeable_values() {
    // The seven items of case 41.
    assert_eq!(static_count("static mut COUNT: i64 = 0;"), 1);
    assert_eq!(static_count("fn f() { static mut COUNT: i64 = 0; }"), 1);
    assert_eq!(
        static_count("static COUNT: AtomicI64 = AtomicI64::new(0);"),
        1
    );
    assert_eq!(static_count("static LOCK: Mutex<i64> = Mutex::new(0);"), 1);
    assert_eq!(static_count("thread_local! { static COUNT: i64 = 0; }"), 1);
    assert_eq!(static_count("static TABLE: [i64; 4] = [1, 2, 4, 8];"), 0);
    assert_eq!(static_count("const LIMIT: i64 = 8;"), 0);
    // The other names of part (b), in paths and inside other types.
    for name in [
        "Cell",
        "RefCell",
        "UnsafeCell",
        "OnceCell",
        "LazyCell",
        "RwLock",
        "OnceLock",
        "LazyLock",
    ] {
        assert_eq!(
            static_count(&format!("static A: core::cell::{name}<i64> = make();")),
            1,
            "{name}"
        );
    }
    assert_eq!(static_count("pub static A: [AtomicBool; 2] = make();"), 1);
    assert_eq!(static_count("static A: Option<Box<Mutex<u8>>>= make();"), 1);
    assert_eq!(static_count("lazy_static! { static ref A: i64 = 1; }"), 1);
    assert_eq!(
        static_count("unsafe extern \"C\" { static mut ERRNO: i32; }"),
        1
    );
    // The type ends at its `=` or `;`; what follows is no part of it.
    assert_eq!(
        static_count("static A: i64 = { let b: Cell<i64> = make(); 0 };"),
        0
    );
    assert_eq!(
        static_count("static A: &dyn Iterator<Item = i64> = &E; let m: Mutex<i64> = x;"),
        0
    );
    assert_eq!(
        static_count("static A: [i64; 2] = [0; 2]; fn f(c: RefCell<i64>) {}"),
        0
    );
    // A lifetime `'static`, a constant, a string and a comment hold no item `static`.
    assert_eq!(
        static_count("fn f(a: &'static mut Cell<i64>) {} const B: Mutex<i64> = make();"),
        0
    );
    assert_eq!(
        static_count("let a = \"static mut A: i64 = 0;\"; // thread_local!"),
        0
    );
}

// Rule: A-CI.022, A-CI.023, A-CI.024
#[test]
fn the_source_text_of_the_simulation_passes_the_three_readings() {
    let directory = crate_directory();
    let files = sources::library_files(&directory).unwrap();
    let paths: Vec<&Path> = files.iter().map(|file| file.path.as_path()).collect();
    // The first group holds the build script and the files of `src` and `build`.
    assert!(paths.contains(&directory.join("build.rs").as_path()));
    assert!(paths.contains(&directory.join("build/readings.rs").as_path()));
    assert!(paths.contains(&directory.join("src/lib.rs").as_path()));
    // It holds no file of the directories `tests` and `probes`.
    assert!(
        paths
            .iter()
            .all(|path| !path.starts_with(directory.join("tests")))
    );
    assert!(
        paths
            .iter()
            .all(|path| !path.starts_with(directory.join("probes")))
    );
    for file in &files {
        assert_eq!(all_findings(&file.text), vec![], "{}", file.path.display());
    }
    // The probe files hold what the readings reject, each for one rule.
    let probes = ["float_type", "hash_map", "static_mut"].map(String::from);
    let probe_files = sources::probe_files(&directory, &probes).unwrap();
    let rules: Vec<Vec<&str>> = probe_files
        .iter()
        .map(|file| {
            let mut rules: Vec<&str> = all_findings(&file.text)
                .iter()
                .map(|finding| finding.rule)
                .collect();
            rules.dedup();
            rules
        })
        .collect();
    assert_eq!(
        rules,
        vec![vec!["A-CI.022"], vec!["A-CI.023"], vec!["A-CI.024"]]
    );
}

// Rule: A-CI.006, A-CI.008
#[test]
fn a_test_build_declares_the_probe_files_that_it_names() {
    let directory = crate_directory();
    assert_eq!(sources::probe_files(&directory, &[]).unwrap().len(), 0);
    let without_probe = sources::probe_module_text(&[]);
    assert!(!without_probe.contains("mod "));
    let probes = sources::probe_files(&directory, &["hash_map".to_string()]).unwrap();
    let with_probe = sources::probe_module_text(&probes);
    assert!(with_probe.contains("pub mod probe_hash_map;"));
    assert_eq!(all_findings(&with_probe), vec![]);
    assert!(sources::probe_files(&directory, &["absent".to_string()]).is_err());
    assert!(sources::probe_files(&directory, &["../src/lib".to_string()]).is_err());
}

// Rule: A-CI.022
#[test]
fn the_manifest_names_dependencies_of_the_library() {
    assert!(!sources::declares_dependencies(
        "[package]\nname = \"sim\"\n\n[dependencies]\n# none\n"
    ));
    assert!(sources::declares_dependencies(
        "[dependencies]\nlibm = \"0.2\"\n"
    ));
    assert!(sources::declares_dependencies(
        "[dependencies.libm]\nversion = \"0.2\"\n"
    ));
    assert!(sources::declares_dependencies(
        "[target.'cfg(unix)'.dependencies]\nlibm = \"0.2\"\n"
    ));
    assert!(sources::declares_dependencies(
        "[target.'cfg(unix)'.dependencies.libm]\nversion = \"0.2\"\n"
    ));
    // A dependency of the tests or of the build script alone is none.
    assert!(!sources::declares_dependencies(
        "[dev-dependencies]\nlibm = \"0.2\"\n[build-dependencies]\ncc = \"1\"\n"
    ));
    assert!(!sources::declares_dependencies(
        "[target.'cfg(unix)'.dev-dependencies]\nlibm = \"0.2\"\n"
    ));
}

// Rule: A-CI.022
#[test]
fn the_third_group_follows_the_dependencies_of_the_library_outside_the_repository() {
    // The packages of `cargo metadata --format-version 1`, shortened to what the walk reads: the
    // library depends on `outside`, which depends on `deeper`; `inside` stands in the repository;
    // `tested` is a dependency of the tests only and `built` of the build script of `outside` only.
    let metadata = r#"{
      "packages": [
        {"id": "sim-id", "manifest_path": "/repository/crates/sim/Cargo.toml"},
        {"id": "outside-id", "manifest_path": "/registry/outside-1.0.0/Cargo.toml"},
        {"id": "deeper-id", "manifest_path": "/registry/deeper-2.0.0/Cargo.toml"},
        {"id": "inside-id", "manifest_path": "/repository/tools/inside/Cargo.toml"},
        {"id": "tested-id", "manifest_path": "/registry/tested-1.0.0/Cargo.toml"},
        {"id": "built-id", "manifest_path": "/registry/built-1.0.0/Cargo.toml"}
      ],
      "resolve": {"nodes": [
        {"id": "sim-id", "deps": [
          {"name": "outside", "pkg": "outside-id", "dep_kinds": [{"kind": null, "target": null}]},
          {"name": "inside", "pkg": "inside-id", "dep_kinds": [{"kind": null, "target": "cfg(unix)"}]},
          {"name": "tested", "pkg": "tested-id", "dep_kinds": [{"kind": "dev", "target": null}]}
        ]},
        {"id": "outside-id", "deps": [
          {"name": "deeper", "pkg": "deeper-id", "dep_kinds": [{"kind": "build", "target": null}, {"kind": null, "target": null}]},
          {"name": "built", "pkg": "built-id", "dep_kinds": [{"kind": "build", "target": null}]}
        ]},
        {"id": "deeper-id", "deps": []},
        {"id": "inside-id", "deps": []},
        {"id": "tested-id", "deps": []},
        {"id": "built-id", "deps": []}
      ]},
      "escaped": "\"\\\/\b\f\n\r\té😀", "number": -1.5e3, "flags": [true, false]
    }"#;
    let parsed = sources::parse_json(metadata).unwrap();
    assert_eq!(
        parsed.get("escaped").and_then(sources::Json::text),
        Some("\"\\/\u{8}\u{c}\n\r\té\u{1F600}")
    );
    let directories = sources::dependency_source_directories(
        &parsed,
        Path::new("/repository/crates/sim/Cargo.toml"),
        Path::new("/repository"),
    )
    .unwrap();
    assert_eq!(
        directories,
        vec![
            PathBuf::from("/registry/deeper-2.0.0/src"),
            PathBuf::from("/registry/outside-1.0.0/src")
        ]
    );
    assert!(sources::parse_json("{\"a\": [1, 2,]}").is_err());
}
