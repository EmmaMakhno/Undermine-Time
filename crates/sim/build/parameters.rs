//! The loader of the parameter file (`spec/F3-parameters-match-setup.md`, system `F-PARAM`).
//!
//! The build script reads the parameter file of the build (F-PARAM.001): `spec/params.toml` of
//! the repository, or the file that the environment variable `SIM_PARAMETER_FILE` names, which
//! a test build sets to the test parameter file of its case (A-CI.006, part (a)). It checks the
//! form of every entry (F-PARAM.010) and writes the generated file `parameters.rs`, which
//! `src/params/mod.rs` includes. The generated file holds:
//!
//! - `ENTRIES`, one base value for each entry that has the key `value`, without its number: the
//!   identifier, the decimal text, the status, the mark of the row of the parameter table and
//!   the unit (F-PARAM.001). The entries stand in ascending order of their identifiers, compared
//!   byte by byte, so that match setup finds an identifier by a binary search.
//! - `NUMBERS`, the number of each base value, which the compiler forms with the conversions of
//!   the library while it evaluates the constant (F-FIX.009, F-FIX.010, F-FIX.021, F-TICK.024),
//!   so that a conversion that fails stops the build.
//! - `FORMULAS`, one record for each entry marked `formula_only` (F-PARAM.003).
//! - The macros `param!` and `formula!`, through which a rule cites an entry. Their expansion
//!   stops the build with `compile_error!` where a rule cites an entry marked `value_missing`
//!   (F-FIX.022), an entry marked `formula_only` whose formula reaches such an entry
//!   (F-PARAM.009), or an identifier that the parameter file does not hold.
//!
//! An entry marked `value_missing` receives no base value and no number (F-PARAM.002).
//!
//! `build.rs` and the tests in `crates/sim/tests` include this file.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// The environment variable that names the parameter file of a build (F-PARAM.001, A-CI.006).
pub const PARAMETER_FILE_VARIABLE: &str = "SIM_PARAMETER_FILE";

/// The path of the parameter file of the repository, from the root of the repository.
pub const REPOSITORY_PARAMETER_FILE: [&str; 2] = ["spec", "params.toml"];

/// The file that the build script writes in `OUT_DIR` and that `src/params/mod.rs` includes.
pub const GENERATED_FILE: &str = "parameters.rs";

/// The keys of an entry that F-PARAM.010 reads.
const VALUE_KEY: &str = "value";
const VALUE_MISSING_KEY: &str = "value_missing";
const FORMULA_ONLY_KEY: &str = "formula_only";
const UNIT_KEY: &str = "unit";
const STATUS_KEY: &str = "status";
const ROWS_KEY: &str = "gdd_rows";
const ORIGIN_KEY: &str = "origin";
const DERIVED_FROM_KEY: &str = "derived_from";

/// The three texts of the key `status` (F-PARAM.010, part (d)), with the name of the value of
/// the type `Status` of the library.
const STATUSES: [(&str, &str); 3] = [
    ("decided", "Decided"),
    ("provisional", "Provisional"),
    ("set", "Set"),
];

/// The sign and the decimal point of a decimal text (F-PARAM.005, part (d)).
const MINUS: char = '-';
const POINT: char = '.';

/// The kind of an entry: exactly one of the three keys of part (a) of F-PARAM.010.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The key `value`, with its decimal text.
    Value(String),
    /// The key `value_missing` with the value true.
    ValueMissing,
    /// The key `formula_only` with the value true, with the identifiers of `derived_from`.
    FormulaOnly(Vec<String>),
}

/// One entry of the parameter file in the form of F-PARAM.010.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub identifier: String,
    pub kind: Kind,
    pub unit: String,
    pub status: String,
    /// True if the entry has the key `gdd_rows`, false if it has the key `origin`.
    pub in_parameter_table: bool,
}

/// True if `text` has the form of part (d) of F-PARAM.005: the sign `-` or no sign, at least one
/// digit, and either nothing or a decimal point followed by at least one digit; a digit is one
/// of the ten ASCII digits.
/// Rule: F-PARAM.005, F-PARAM.010
pub fn is_decimal_text(text: &str) -> bool {
    let unsigned = text.strip_prefix(MINUS).unwrap_or(text);
    let (integer, fraction) = match unsigned.split_once(POINT) {
        Some((integer, fraction)) => (integer, Some(fraction)),
        None => (unsigned, None),
    };
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    digits(integer) && fraction.is_none_or(digits)
}

/// True if `value` is the boolean true of TOML.
fn is_true(value: Option<&toml::Value>) -> bool {
    matches!(value, Some(toml::Value::Boolean(true)))
}

/// Checks one entry against F-PARAM.010 and returns it in the form that the build reads.
/// Rule: F-PARAM.010
fn entry_of(identifier: &str, table: &toml::Table) -> Result<Entry, String> {
    let fail = |what: &str| {
        Err(format!(
            "F-PARAM.010: the entry `{identifier}` of the parameter file {what}"
        ))
    };
    // (a) Exactly one of the three keys.
    let has_value = table.contains_key(VALUE_KEY);
    let value_missing = is_true(table.get(VALUE_MISSING_KEY));
    let formula_only = is_true(table.get(FORMULA_ONLY_KEY));
    let count = [has_value, value_missing, formula_only]
        .iter()
        .filter(|present| **present)
        .count();
    if count != 1 {
        return fail(
            "does not have exactly one of the keys `value`, `value_missing` with the value true \
             and `formula_only` with the value true (part (a))",
        );
    }
    // (b) The value is a text in the form of part (d) of F-PARAM.005.
    let kind = if has_value {
        match table.get(VALUE_KEY) {
            Some(toml::Value::String(text)) if is_decimal_text(text) => Kind::Value(text.clone()),
            Some(toml::Value::String(text)) => {
                return fail(&format!(
                    "has the value `{text}`, which is not a decimal text (part (b))"
                ));
            }
            _ => return fail("has a value that is no text (part (b))"),
        }
    } else if value_missing {
        Kind::ValueMissing
    } else {
        // (f) An entry with the key `formula_only` has the key `derived_from`. The build reads
        // the identifiers that it names; an element that is no text names no entry.
        match table.get(DERIVED_FROM_KEY) {
            Some(toml::Value::Array(names)) => Kind::FormulaOnly(
                names
                    .iter()
                    .filter_map(|name| name.as_str().map(str::to_string))
                    .collect(),
            ),
            Some(toml::Value::String(name)) => Kind::FormulaOnly(vec![name.clone()]),
            Some(_) => Kind::FormulaOnly(Vec::new()),
            None => {
                return fail("is marked `formula_only` and has no key `derived_from` (part (f))");
            }
        }
    };
    // (c) The key `unit`, whose value is a text.
    let unit = match table.get(UNIT_KEY) {
        Some(toml::Value::String(unit)) => unit.clone(),
        Some(_) => return fail("has a unit that is no text (part (c))"),
        None => return fail("has no key `unit` (part (c))"),
    };
    // (d) The key `status`, one of three texts.
    let status = match table.get(STATUS_KEY) {
        Some(toml::Value::String(status)) if STATUSES.iter().any(|(text, _)| text == status) => {
            status.clone()
        }
        Some(_) => {
            return fail(
                "has a status that is none of the texts `decided`, `provisional` and `set` \
                 (part (d))",
            );
        }
        None => return fail("has no key `status` (part (d))"),
    };
    // (e) Exactly one of the keys `gdd_rows` and `origin`.
    let rows = table.contains_key(ROWS_KEY);
    let origin = table.contains_key(ORIGIN_KEY);
    if rows == origin {
        return fail("does not have exactly one of the keys `gdd_rows` and `origin` (part (e))");
    }
    Ok(Entry {
        identifier: identifier.to_string(),
        kind,
        unit,
        status,
        in_parameter_table: rows,
    })
}

/// Collects the entries of `table` and of every table inside it. An entry is a table that holds
/// at least one key of its own, that is, a key whose value is no table (F-PARAM.010).
fn collect_entries(
    path: &str,
    table: &toml::Table,
    entries: &mut Vec<Entry>,
) -> Result<(), String> {
    let own_key = table.values().any(|value| !value.is_table());
    if own_key {
        entries.push(entry_of(path, table)?);
    }
    for (key, value) in table {
        if let toml::Value::Table(inner) = value {
            let inner_path = if path.is_empty() {
                key.clone()
            } else {
                format!("{path}.{key}")
            };
            collect_entries(&inner_path, inner, entries)?;
        }
    }
    Ok(())
}

/// Reads the text of a parameter file: it must be TOML (F-PARAM.001), and every entry must have
/// the form of F-PARAM.010. The entries are returned in ascending order of their identifiers,
/// compared byte by byte.
/// Rule: F-PARAM.001, F-PARAM.010
pub fn entries_of_text(text: &str) -> Result<Vec<Entry>, String> {
    let table: toml::Table = text.parse().map_err(|error| {
        format!("F-PARAM.001: the parameter file of the build is not in the form TOML: {error}")
    })?;
    let mut entries = Vec::new();
    collect_entries("", &table, &mut entries)?;
    entries.sort_by(|left, right| left.identifier.as_bytes().cmp(right.identifier.as_bytes()));
    Ok(entries)
}

/// Reads the parameter file at `path`. The build fails if it is absent (F-PARAM.001).
/// Rule: F-PARAM.001
pub fn entries_of_file(path: &Path) -> Result<Vec<Entry>, String> {
    let text = fs::read_to_string(path).map_err(|error| {
        format!(
            "F-PARAM.001: the parameter file of the build, {}, cannot be read: {error}",
            path.display()
        )
    })?;
    entries_of_text(&text)
}

/// The entry marked `value_missing` that the formula of the entry `identifier` reaches through
/// its `derived_from`, directly or through further entries marked `formula_only`, if one exists.
/// Rule: F-PARAM.009
pub fn missing_entry_reached(entries: &[Entry], identifier: &str) -> Option<String> {
    let find = |name: &str| entries.iter().find(|entry| entry.identifier == name);
    let mut visited: Vec<String> = Vec::new();
    let mut pending = vec![identifier.to_string()];
    while let Some(name) = pending.pop() {
        if visited.contains(&name) {
            continue;
        }
        visited.push(name.clone());
        let Some(entry) = find(&name) else { continue };
        match &entry.kind {
            Kind::ValueMissing if name != identifier => return Some(name),
            Kind::FormulaOnly(derived_from) => pending.extend(derived_from.iter().cloned()),
            _ => {}
        }
    }
    None
}

/// The name of the value of the type `Status` of the library for a status text.
fn status_name(status: &str) -> &'static str {
    STATUSES
        .iter()
        .find(|(text, _)| *text == status)
        .map(|(_, name)| *name)
        .unwrap_or_default()
}

/// The text of the generated file for the entries of the parameter file `source`.
/// Rule: F-PARAM.001, F-PARAM.002, F-PARAM.003, F-PARAM.009, F-FIX.022
pub fn generated_text(entries: &[Entry], source: &Path) -> String {
    let values: Vec<&Entry> = entries
        .iter()
        .filter(|entry| matches!(entry.kind, Kind::Value(_)))
        .collect();
    let formulas: Vec<&Entry> = entries
        .iter()
        .filter(|entry| matches!(entry.kind, Kind::FormulaOnly(_)))
        .collect();
    let mut text = String::new();
    let _ = writeln!(
        text,
        "// Written by the build script of crates/sim from the parameter file {:?} (F-PARAM.001).",
        source.display().to_string()
    );
    let _ = writeln!(
        text,
        "// One base value for each entry with a value; none for an entry marked value_missing \
         or formula_only (F-PARAM.002).\n"
    );

    // The base values without their numbers.
    let _ = writeln!(
        text,
        "/// The count of base values of the program (F-PARAM.001)."
    );
    let _ = writeln!(
        text,
        "pub const BASE_VALUE_COUNT: usize = {};\n",
        values.len()
    );
    let _ = writeln!(
        text,
        "/// The base values of the program without their numbers, in ascending order of the \
         identifiers (F-PARAM.001)."
    );
    let _ = writeln!(text, "pub const ENTRIES: [Entry; BASE_VALUE_COUNT] = [");
    for entry in &values {
        let Kind::Value(value) = &entry.kind else {
            continue;
        };
        let _ = writeln!(
            text,
            "    Entry {{ identifier: {:?}, text: {:?}, status: Status::{}, in_parameter_table: {}, unit: {:?} }},",
            entry.identifier,
            value,
            status_name(&entry.status),
            entry.in_parameter_table,
            entry.unit
        );
    }
    let _ = writeln!(text, "];\n");

    // The numbers, one line for each base value, so that an error of the compiler names the
    // line of the entry whose conversion fails.
    let _ = writeln!(
        text,
        "/// The number of each base value, formed by the compiler (F-FIX.009, F-FIX.010, \
         F-FIX.021, F-TICK.024)."
    );
    let _ = writeln!(text, "pub const NUMBERS: [Number; BASE_VALUE_COUNT] = [");
    for (index, entry) in values.iter().enumerate() {
        let _ = writeln!(
            text,
            "    Number::of_base_value(&ENTRIES[{index}]), // {}",
            entry.identifier
        );
    }
    let _ = writeln!(text, "];\n");

    // The entries marked formula_only.
    let _ = writeln!(
        text,
        "/// The count of entries marked formula_only (F-PARAM.003)."
    );
    let _ = writeln!(
        text,
        "pub const FORMULA_COUNT: usize = {};\n",
        formulas.len()
    );
    let _ = writeln!(
        text,
        "/// The entries marked formula_only, in ascending order of the identifiers (F-PARAM.003)."
    );
    let _ = writeln!(
        text,
        "pub const FORMULAS: [FormulaEntry; FORMULA_COUNT] = ["
    );
    for entry in &formulas {
        let Kind::FormulaOnly(derived_from) = &entry.kind else {
            continue;
        };
        let _ = writeln!(
            text,
            "    FormulaEntry {{ identifier: {:?}, status: Status::{}, in_parameter_table: {}, unit: {:?}, derived_from: &{:?} }},",
            entry.identifier,
            status_name(&entry.status),
            entry.in_parameter_table,
            entry.unit,
            derived_from
        );
    }
    let _ = writeln!(text, "];\n");

    // The macro `param!`.
    let _ = writeln!(
        text,
        "/// Cites an entry of the parameter file that has a value, as `param!(\"tower.range.base\")`; \
         `param!(id, whole)`, `param!(id, duration)` and `param!(id, rate)` cite it in a place that \
         needs a whole number (F-FIX.021), a duration or a rate (F-PARAM.011). The build fails for \
         an entry without a value (F-FIX.022) and for an identifier that the parameter file does \
         not hold."
    );
    let _ = writeln!(text, "#[macro_export]\nmacro_rules! param {{");
    for entry in entries {
        let identifier = &entry.identifier;
        match &entry.kind {
            Kind::Value(_) => {
                let index = values
                    .iter()
                    .position(|value| value.identifier == *identifier)
                    .unwrap_or_default();
                let at = format!("$crate::params::Parameter::at({index})");
                let _ = writeln!(text, "    ({identifier:?}) => {{ {at} }};");
                let _ = writeln!(
                    text,
                    "    ({identifier:?}, whole) => {{{{ const PARAMETER: $crate::params::Parameter = $crate::params::checks::whole_number({at}); PARAMETER }}}};"
                );
                let _ = writeln!(
                    text,
                    "    ({identifier:?}, duration) => {{{{ const PARAMETER: $crate::params::Duration = $crate::params::Duration::of({at}); PARAMETER }}}};"
                );
                let _ = writeln!(
                    text,
                    "    ({identifier:?}, rate) => {{{{ const PARAMETER: $crate::params::Rate = $crate::params::Rate::of({at}); PARAMETER }}}};"
                );
            }
            Kind::ValueMissing => {
                let message = format!(
                    "F-FIX.022: a rule cites the entry `{identifier}`, which the parameter file of \
                     the build marks `value_missing`"
                );
                let _ = writeln!(
                    text,
                    "    ({identifier:?} $(, $kind:ident)?) => {{ compile_error!({message:?}) }};"
                );
            }
            Kind::FormulaOnly(_) => {
                let message = format!(
                    "F-PARAM.002: the entry `{identifier}` is marked `formula_only` and has no \
                     base value; the rule computes its number (F-PARAM.003) and cites it with \
                     formula!"
                );
                let _ = writeln!(
                    text,
                    "    ({identifier:?} $(, $kind:ident)?) => {{ compile_error!({message:?}) }};"
                );
            }
        }
    }
    let _ = writeln!(
        text,
        "    ($identifier:literal $(, $kind:ident)?) => {{ compile_error!(concat!(\"F-PARAM.004: a rule cites the entry `\", $identifier, \"`, which the parameter file of the build does not hold\")) }};"
    );
    let _ = writeln!(text, "}}\n");

    // The macro `formula!`.
    let _ = writeln!(
        text,
        "/// Cites an entry of the parameter file marked formula_only, as \
         `formula!(\"gate.open.time\")` (F-PARAM.003). The build fails if its formula reaches an \
         entry marked value_missing (F-PARAM.009)."
    );
    let _ = writeln!(text, "#[macro_export]\nmacro_rules! formula {{");
    for entry in entries {
        let identifier = &entry.identifier;
        match &entry.kind {
            Kind::FormulaOnly(_) => match missing_entry_reached(entries, identifier) {
                None => {
                    let index = formulas
                        .iter()
                        .position(|formula| formula.identifier == *identifier)
                        .unwrap_or_default();
                    let _ = writeln!(
                        text,
                        "    ({identifier:?}) => {{ $crate::params::FORMULAS[{index}] }};"
                    );
                }
                Some(missing) => {
                    let message = format!(
                        "F-PARAM.009: a rule cites the entry `{identifier}`, marked \
                         `formula_only`, whose formula reaches the entry `{missing}`, which the \
                         parameter file of the build marks `value_missing`"
                    );
                    let _ = writeln!(
                        text,
                        "    ({identifier:?}) => {{ compile_error!({message:?}) }};"
                    );
                }
            },
            Kind::ValueMissing => {
                let message = format!(
                    "F-FIX.022: a rule cites the entry `{identifier}`, which the parameter file of \
                     the build marks `value_missing`"
                );
                let _ = writeln!(
                    text,
                    "    ({identifier:?}) => {{ compile_error!({message:?}) }};"
                );
            }
            Kind::Value(_) => {
                let message = format!(
                    "F-PARAM.003: the entry `{identifier}` has a value and is not marked \
                     `formula_only`; a rule cites it with param!"
                );
                let _ = writeln!(
                    text,
                    "    ({identifier:?}) => {{ compile_error!({message:?}) }};"
                );
            }
        }
    }
    let _ = writeln!(
        text,
        "    ($identifier:literal) => {{ compile_error!(concat!(\"F-PARAM.004: a rule cites the entry `\", $identifier, \"`, which the parameter file of the build does not hold\")) }};"
    );
    let _ = writeln!(text, "}}");
    text
}
