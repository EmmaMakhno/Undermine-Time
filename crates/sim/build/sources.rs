//! The files of the source text of the simulation (A-CI.022): the files of the directory
//! `crates/sim` without its tests and probes (first group), the files that the build generates
//! (second group, which `build.rs` adds), and the files of the directory `src` of each library
//! outside the repository that the library depends on (third group).
//!
//! `build.rs` and the tests in `crates/sim/tests` include this file.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// One file of the source text of the simulation.
#[derive(Clone, Debug)]
pub struct SourceFile {
    pub path: PathBuf,
    pub text: String,
}

/// The directories of `crates/sim` whose files are no source text of the simulation (A-CI.022).
pub const EXCLUDED_DIRECTORIES: &[&str] = &["tests", "probes"];

/// The directory of the probe files of test builds (A-CI.006).
pub const PROBE_DIRECTORY: &str = "probes";

fn is_rust_file(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "rs")
}

/// Every file of Rust source text below `directory`, in ascending order of the paths.
fn rust_files_below(directory: &Path, excluded: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    let mut pending = vec![directory.to_path_buf()];
    while let Some(current) = pending.pop() {
        let entries = fs::read_dir(&current)
            .map_err(|error| format!("cannot read the directory {}: {error}", current.display()))?;
        for entry in entries {
            let path = entry
                .map_err(|error| {
                    format!("cannot read the directory {}: {error}", current.display())
                })?
                .path();
            if path.is_dir() {
                if !excluded.contains(&path) {
                    pending.push(path);
                }
            } else if path.is_file() && is_rust_file(&path) {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

fn read_files(paths: Vec<PathBuf>) -> Result<Vec<SourceFile>, String> {
    paths
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path)
                .map_err(|error| format!("cannot read the file {}: {error}", path.display()))?;
            Ok(SourceFile { path, text })
        })
        .collect()
}

/// The first group of A-CI.022: every file of Rust source text in the directory of the library,
/// the build script included, except the files of its directories `tests` and `probes`.
/// Rule: A-CI.022
pub fn library_files(crate_directory: &Path) -> Result<Vec<SourceFile>, String> {
    let excluded: Vec<PathBuf> = EXCLUDED_DIRECTORIES
        .iter()
        .map(|name| crate_directory.join(name))
        .collect();
    read_files(rust_files_below(crate_directory, &excluded)?)
}

/// The probe files that a test build names (A-CI.006, part (b)), in the order of the names. A
/// name is the name of a file of the directory `probes` without its ending `.rs`.
/// Rule: A-CI.006, A-CI.008
pub fn probe_files(crate_directory: &Path, names: &[String]) -> Result<Vec<SourceFile>, String> {
    let mut paths = Vec::new();
    for name in names {
        let valid = !name.is_empty()
            && name.chars().all(|character| {
                character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
            });
        if !valid {
            return Err(format!(
                "the probe name `{name}` is no name of a file of {}",
                crate_directory.join(PROBE_DIRECTORY).display()
            ));
        }
        let path = crate_directory
            .join(PROBE_DIRECTORY)
            .join(format!("{name}.rs"));
        if !path.is_file() {
            return Err(format!("the probe file {} does not exist", path.display()));
        }
        paths.push(path);
    }
    read_files(paths)
}

/// The text with which a probe file declares entries of the state registry of its test build
/// (`F2-state-snapshots.md`, section 9).
pub const PROBE_REGISTRY_DECLARATION: &str = "pub const REGISTRY:";

/// The text of the file that declares the probe files of a test build as modules of the
/// library, and the constant `PROBE_REGISTRIES`, which names the constant `REGISTRY` of each
/// probe file that declares one (F-STATE.002). For a build with no probe it declares no module
/// and an empty list.
/// Rule: A-CI.006, A-CI.008, F-STATE.002
pub fn probe_module_text(probes: &[SourceFile]) -> String {
    let mut text =
        String::from("// Written by the build script of crates/sim (A-CI.006, A-CI.008).\n");
    let mut registries = Vec::new();
    for probe in probes {
        let name = probe
            .path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        let path = probe.path.to_string_lossy();
        text.push_str(&format!("#[path = {path:?}]\npub mod probe_{name};\n"));
        if probe.text.contains(PROBE_REGISTRY_DECLARATION) {
            registries.push(format!("probe_{name}::REGISTRY"));
        }
    }
    text.push_str(&format!(
        "/// The entries of the state registry that the probe files add (F-STATE.002).\n\
         pub const PROBE_REGISTRIES: &[&[crate::state::RegistryEntry]] = &[{}];\n",
        registries.join(", ")
    ));
    text
}

/// Whether the manifest of a package names a dependency of the library itself: an entry of the
/// table `dependencies` or of a table `target.<condition>.dependencies`. A dependency of the
/// tests or of the build script alone is none (A-CI.022, third group).
/// Rule: A-CI.022
pub fn declares_dependencies(manifest: &str) -> bool {
    let mut in_dependency_table = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            let header = line
                .trim_start_matches('[')
                .split(']')
                .next()
                .unwrap_or("")
                .trim();
            let named_table = header.starts_with("dependencies.")
                || (header.starts_with("target.") && header.contains(".dependencies."));
            if named_table {
                return true;
            }
            in_dependency_table = header == "dependencies"
                || (header.starts_with("target.") && header.ends_with(".dependencies"));
            continue;
        }
        let top_level_entry =
            line.starts_with("dependencies.") || line.starts_with("dependencies =");
        if (in_dependency_table && line.contains('=')) || top_level_entry {
            return true;
        }
    }
    false
}

/// A value of the JSON text that `cargo metadata` writes.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Truth(bool),
    Number(String),
    Text(String),
    List(Vec<Json>),
    Table(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Table(entries) => entries
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Json::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn entries(&self) -> &[Json] {
        match self {
            Json::List(entries) => entries,
            _ => &[],
        }
    }
}

/// Reads JSON text.
pub fn parse_json(text: &str) -> Result<Json, String> {
    let characters: Vec<char> = text.chars().collect();
    let mut position = 0;
    let value = json_value(&characters, &mut position)?;
    skip_json_space(&characters, &mut position);
    if position != characters.len() {
        return Err("text follows the JSON value".to_string());
    }
    Ok(value)
}

fn skip_json_space(characters: &[char], position: &mut usize) {
    while characters
        .get(*position)
        .is_some_and(|character| character.is_whitespace())
    {
        *position += 1;
    }
}

fn expect_json(characters: &[char], position: &mut usize, expected: char) -> Result<(), String> {
    skip_json_space(characters, position);
    if characters.get(*position) == Some(&expected) {
        *position += 1;
        Ok(())
    } else {
        Err(format!(
            "JSON: `{expected}` expected at character {position}"
        ))
    }
}

fn json_value(characters: &[char], position: &mut usize) -> Result<Json, String> {
    skip_json_space(characters, position);
    let rest: String = characters[*position..].iter().take("false".len()).collect();
    match characters.get(*position) {
        Some('{') => {
            *position += 1;
            let mut entries = Vec::new();
            skip_json_space(characters, position);
            if characters.get(*position) == Some(&'}') {
                *position += 1;
                return Ok(Json::Table(entries));
            }
            loop {
                skip_json_space(characters, position);
                let key = json_string(characters, position)?;
                expect_json(characters, position, ':')?;
                let value = json_value(characters, position)?;
                entries.push((key, value));
                skip_json_space(characters, position);
                match characters.get(*position) {
                    Some(',') => *position += 1,
                    Some('}') => {
                        *position += 1;
                        return Ok(Json::Table(entries));
                    }
                    _ => {
                        return Err(format!(
                            "JSON: `,` or `}}` expected at character {position}"
                        ));
                    }
                }
            }
        }
        Some('[') => {
            *position += 1;
            let mut entries = Vec::new();
            skip_json_space(characters, position);
            if characters.get(*position) == Some(&']') {
                *position += 1;
                return Ok(Json::List(entries));
            }
            loop {
                entries.push(json_value(characters, position)?);
                skip_json_space(characters, position);
                match characters.get(*position) {
                    Some(',') => *position += 1,
                    Some(']') => {
                        *position += 1;
                        return Ok(Json::List(entries));
                    }
                    _ => return Err(format!("JSON: `,` or `]` expected at character {position}")),
                }
            }
        }
        Some('"') => Ok(Json::Text(json_string(characters, position)?)),
        _ if rest.starts_with("null") => {
            *position += "null".len();
            Ok(Json::Null)
        }
        _ if rest.starts_with("true") => {
            *position += "true".len();
            Ok(Json::Truth(true))
        }
        _ if rest.starts_with("false") => {
            *position += "false".len();
            Ok(Json::Truth(false))
        }
        Some(character) if *character == '-' || character.is_ascii_digit() => {
            let start = *position;
            while characters
                .get(*position)
                .is_some_and(|character| "+-.eE".contains(*character) || character.is_ascii_digit())
            {
                *position += 1;
            }
            Ok(Json::Number(characters[start..*position].iter().collect()))
        }
        _ => Err(format!("JSON: a value expected at character {position}")),
    }
}

fn json_string(characters: &[char], position: &mut usize) -> Result<String, String> {
    if characters.get(*position) != Some(&'"') {
        return Err(format!("JSON: a string expected at character {position}"));
    }
    *position += 1;
    let mut text = String::new();
    let mut pending_high_half: Option<u32> = None;
    loop {
        let character = *characters
            .get(*position)
            .ok_or_else(|| "JSON: unterminated string".to_string())?;
        *position += 1;
        match character {
            '"' => return Ok(text),
            '\\' => {
                let escaped = *characters
                    .get(*position)
                    .ok_or_else(|| "JSON: unterminated string".to_string())?;
                *position += 1;
                match escaped {
                    '"' | '\\' | '/' => text.push(escaped),
                    'b' => text.push('\u{8}'),
                    'f' => text.push('\u{c}'),
                    'n' => text.push('\n'),
                    'r' => text.push('\r'),
                    't' => text.push('\t'),
                    'u' => {
                        let digits: String =
                            characters[*position..].iter().take("0000".len()).collect();
                        *position += digits.len();
                        let unit = u32::from_str_radix(&digits, 16)
                            .map_err(|_| "JSON: a bad escape \\u".to_string())?;
                        if (0xD800..0xDC00).contains(&unit) {
                            pending_high_half = Some(unit);
                            continue;
                        }
                        let code = match pending_high_half.take() {
                            Some(high) if (0xDC00..0xE000).contains(&unit) => {
                                0x10000 + ((high - 0xD800) << 10) + (unit - 0xDC00)
                            }
                            _ => unit,
                        };
                        text.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    }
                    _ => return Err("JSON: a bad escape".to_string()),
                }
            }
            _ => text.push(character),
        }
    }
}

/// The directories `src` of the libraries outside the repository that the package with the
/// manifest `crate_manifest` depends on, directly or through another library, as dependencies of
/// the library itself and not only of its tests or its build script (A-CI.022, third group).
/// `metadata` is the output of `cargo metadata --format-version 1`.
/// Rule: A-CI.022
pub fn dependency_source_directories(
    metadata: &Json,
    crate_manifest: &Path,
    repository: &Path,
) -> Result<Vec<PathBuf>, String> {
    let same_file = |left: &Path, right: &Path| {
        left == right
            || matches!((fs::canonicalize(left), fs::canonicalize(right)), (Ok(a), Ok(b)) if a == b)
    };
    let packages = metadata.get("packages").map(Json::entries).unwrap_or(&[]);
    let manifest_of = |id: &str| {
        packages
            .iter()
            .find(|package| package.get("id").and_then(Json::text) == Some(id))
            .and_then(|package| package.get("manifest_path").and_then(Json::text))
            .map(PathBuf::from)
    };
    let root = packages
        .iter()
        .find(|package| {
            package
                .get("manifest_path")
                .and_then(Json::text)
                .is_some_and(|path| same_file(Path::new(path), crate_manifest))
        })
        .and_then(|package| package.get("id").and_then(Json::text))
        .ok_or_else(|| {
            format!(
                "cargo metadata names no package with the manifest {}",
                crate_manifest.display()
            )
        })?
        .to_string();
    let nodes = metadata
        .get("resolve")
        .and_then(|resolve| resolve.get("nodes"))
        .map(Json::entries)
        .unwrap_or(&[]);
    let mut reached = vec![root.clone()];
    let mut pending = vec![root.clone()];
    while let Some(id) = pending.pop() {
        let Some(node) = nodes
            .iter()
            .find(|node| node.get("id").and_then(Json::text) == Some(id.as_str()))
        else {
            continue;
        };
        for dependency in node.get("deps").map(Json::entries).unwrap_or(&[]) {
            let of_library = dependency
                .get("dep_kinds")
                .map(Json::entries)
                .unwrap_or(&[])
                .iter()
                .any(|kind| kind.get("kind") == Some(&Json::Null));
            let Some(package) = dependency.get("pkg").and_then(Json::text) else {
                continue;
            };
            if of_library && !reached.iter().any(|known| known == package) {
                reached.push(package.to_string());
                pending.push(package.to_string());
            }
        }
    }
    let repository = fs::canonicalize(repository).unwrap_or_else(|_| repository.to_path_buf());
    let mut directories = Vec::new();
    for id in reached.iter().filter(|id| **id != root) {
        let manifest =
            manifest_of(id).ok_or_else(|| format!("cargo metadata names no manifest for {id}"))?;
        let package_directory = manifest.parent().map(Path::to_path_buf).unwrap_or_default();
        let canonical =
            fs::canonicalize(&package_directory).unwrap_or_else(|_| package_directory.clone());
        if !canonical.starts_with(&repository) {
            directories.push(package_directory.join("src"));
        }
    }
    directories.sort();
    directories.dedup();
    Ok(directories)
}

/// The third group of A-CI.022 for the library in `crate_directory`, and the directories that
/// hold its files. `cargo` is the Cargo program of the build; it is started only if the manifest
/// of the library names a dependency.
/// Rule: A-CI.022
pub fn dependency_files(
    crate_directory: &Path,
    repository: &Path,
    cargo: &Path,
) -> Result<(Vec<SourceFile>, Vec<PathBuf>), String> {
    let manifest_path = crate_directory.join("Cargo.toml");
    let manifest = fs::read_to_string(&manifest_path)
        .map_err(|error| format!("cannot read the file {}: {error}", manifest_path.display()))?;
    if !declares_dependencies(&manifest) {
        return Ok((Vec::new(), Vec::new()));
    }
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--manifest-path"])
        .arg(&manifest_path)
        .output()
        .map_err(|error| format!("cannot start cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let metadata = parse_json(&String::from_utf8_lossy(&output.stdout))?;
    let directories = dependency_source_directories(&metadata, &manifest_path, repository)?;
    let mut files = Vec::new();
    for directory in &directories {
        if directory.is_dir() {
            files.extend(read_files(rust_files_below(directory, &[])?)?);
        }
    }
    Ok((files, directories))
}
