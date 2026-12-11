//! The rows of the tables "State" of the rule files (F-STATE.002): the build reads the table of
//! the section "State" of every rule file in the directory `spec` of the repository, and from
//! each row the cell "Name" and the cell "Kind". A test build reads the rows that its case states
//! in place of the rows of the same name, and the rows of its probe values (A-CI.006, part (c);
//! section 9 of `F2-state-snapshots.md`); the environment variable `SIM_TEST_ROWS` names them as
//! `<name>=<mark>`, separated by commas.
//!
//! `build.rs` writes the rows into the file `rows.rs` of `OUT_DIR`, which
//! `src/state/registry.rs` includes as the constant `ROWS`.

use std::fs;
use std::path::{Path, PathBuf};

/// The environment variable that names the rows of a test build.
pub const ROWS_VARIABLE: &str = "SIM_TEST_ROWS";

/// The file that the script generates in `OUT_DIR`.
pub const GENERATED_FILE: &str = "rows.rs";

/// The directory of the rule files, in the repository.
pub const SPECIFICATION_DIRECTORY: &str = "spec";

/// The files of `spec` that are not rule files (`spec/README.md`, section 1).
const NOT_RULE_FILES: &[&str] = &[
    "README.md",
    "glossary.md",
    "index.md",
    "questions.md",
    "changes.md",
    "tests.md",
    "first-playable.md",
];

/// The heading of the section "State" of a rule file.
const STATE_HEADING: &str = "## 4. State";

/// The two marks of the cell "Kind".
const MARKS: &[&str] = &["reversible", "ledger"];

/// The name and the mark of one row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateRow {
    pub name: String,
    pub mark: String,
}

/// The rule files of the directory `directory`: every file whose name ends with `.md`, except
/// the files that are not rule files, in ascending order of the names.
/// Rule: F-STATE.002
pub fn rule_files(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("cannot read the directory {}: {error}", directory.display()))?;
    let mut files = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|error| format!("cannot read the directory {}: {error}", directory.display()))?
            .path();
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if path.is_file() && name.ends_with(".md") && !NOT_RULE_FILES.contains(&name.as_str()) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// The cells of a line of a table, without the outer bars, each trimmed.
fn cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|').trim_end_matches('|');
    inner
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

/// The rows of the table of the section "State" of the text of one rule file: the cell "Name"
/// without its backticks and the cell "Kind". A section without a table has no row.
/// Rule: F-STATE.002
pub fn rows_of_text(text: &str) -> Result<Vec<StateRow>, String> {
    let mut rows = Vec::new();
    let mut inside = false;
    // The place of the cell "Name", counted from the first cell, and of the cell "Kind", counted
    // from the last cell, so that a bar inside another cell does not move them.
    let mut columns: Option<(usize, usize)> = None;
    for line in text.lines() {
        if line.starts_with("## ") {
            inside = line.trim_end() == STATE_HEADING;
            continue;
        }
        if !inside || !line.trim_start().starts_with('|') {
            continue;
        }
        let row = cells(line);
        let Some((name_column, kind_from_end)) = columns else {
            // The first line of the table names the columns.
            let name_column = row.iter().position(|cell| cell == "Name");
            let kind_column = row.iter().position(|cell| cell == "Kind");
            match (name_column, kind_column) {
                (Some(name), Some(kind)) => columns = Some((name, row.len() - kind)),
                _ => {
                    return Err(format!(
                        "the table State has no column Name or Kind: {line}"
                    ));
                }
            }
            continue;
        };
        if row
            .iter()
            .all(|cell| cell.chars().all(|c| c == '-' || c == ':'))
        {
            continue;
        }
        let kind = row
            .len()
            .checked_sub(kind_from_end)
            .and_then(|kind| row.get(kind));
        let (Some(name), Some(kind)) = (row.get(name_column), kind) else {
            return Err(format!("a row of the table State lacks a cell: {line}"));
        };
        rows.push(StateRow {
            name: name.trim_matches('`').to_string(),
            mark: kind.to_string(),
        });
    }
    Ok(rows)
}

/// The rows that the environment variable of a test build names: `<name>=<mark>`, separated by
/// commas.
/// Rule: F-STATE.002, A-CI.006
pub fn rows_of_variable(text: &str) -> Result<Vec<StateRow>, String> {
    text.split(',')
        .map(str::trim)
        .filter(|row| !row.is_empty())
        .map(|row| match row.split_once('=') {
            Some((name, mark)) => Ok(StateRow {
                name: name.trim().to_string(),
                mark: mark.trim().to_string(),
            }),
            None => Err(format!(
                "the row `{row}` of {ROWS_VARIABLE} is not in the form <name>=<mark>"
            )),
        })
        .collect()
}

/// The rows that the build reads: the rows of every rule file of `directory`, each name once,
/// and the rows of the test build `test_rows`, each of which stands in place of the row of the
/// same name or is added. A mark other than `reversible` and `ledger`, and a name that two rule
/// files mark differently, stop the build.
/// Rule: F-STATE.002, A-CI.006
pub fn rows(directory: &Path, test_rows: &[StateRow]) -> Result<Vec<StateRow>, String> {
    let mut rows: Vec<StateRow> = Vec::new();
    for file in rule_files(directory)? {
        let text = fs::read_to_string(&file)
            .map_err(|error| format!("cannot read the file {}: {error}", file.display()))?;
        for row in rows_of_text(&text).map_err(|error| format!("{}: {error}", file.display()))? {
            if !MARKS.contains(&row.mark.as_str()) {
                return Err(format!(
                    "F-STATE.002: the row `{}` of {} has the mark `{}`, which is neither \
                     reversible nor ledger",
                    row.name,
                    file.display(),
                    row.mark
                ));
            }
            match rows.iter().find(|known| known.name == row.name) {
                Some(known) if known.mark != row.mark => {
                    return Err(format!(
                        "F-STATE.002: two rows of the rule files name `{}` with different marks",
                        row.name
                    ));
                }
                Some(_) => {}
                None => rows.push(row),
            }
        }
    }
    for row in test_rows {
        if !MARKS.contains(&row.mark.as_str()) {
            return Err(format!(
                "F-STATE.002: the row `{}` of {ROWS_VARIABLE} has the mark `{}`, which is \
                 neither reversible nor ledger",
                row.name, row.mark
            ));
        }
        match rows.iter_mut().find(|known| known.name == row.name) {
            Some(known) => known.mark = row.mark.clone(),
            None => rows.push(row.clone()),
        }
    }
    Ok(rows)
}

/// The text of the file `rows.rs`.
/// Rule: F-STATE.002
pub fn generated_text(rows: &[StateRow]) -> String {
    let mut text = String::from(
        "// Written by the build script of crates/sim (F-STATE.002): the name and the mark of\n\
         // each row of the tables State of the rule files.\n\
         /// The rows of the tables State that the build reads (F-STATE.002).\n\
         pub const ROWS: &[Row] = &[\n",
    );
    for row in rows {
        let part = if row.mark == "ledger" {
            "Ledger"
        } else {
            "Reversible"
        };
        text.push_str(&format!(
            "    Row::new({:?}, crate::state::Part::{part}),\n",
            row.name
        ));
    }
    text.push_str("];\n");
    text
}
