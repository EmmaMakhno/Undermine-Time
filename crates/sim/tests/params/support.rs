//! What the tests of the parameters share: the expected numbers of the cases, which the tests read
//! from the rule files so that no expected number is copied by hand, and the test parameter files
//! of section 9 of `F1-numbers-time-jobs.md`, of `F2-state-snapshots.md` and of
//! `F3-parameters-match-setup.md`, written as changes of the text of `spec/params.toml`.

use std::fs;
use std::path::PathBuf;

/// The rule file of the parameters and of match setup.
pub const F3: &str = "spec/F3-parameters-match-setup.md";

/// The rule file of the numbers, of the tick and of the jobs.
pub const F1: &str = "spec/F1-numbers-time-jobs.md";

/// The parameter file of the repository.
const PARAMETER_FILE: &str = "spec/params.toml";

pub fn repository_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn repository_file(path: &str) -> String {
    fs::read_to_string(repository_directory().join(path))
        .unwrap_or_else(|error| panic!("cannot read {path}: {error}"))
}

/// The text of the expected number `name` of case `case` of the rule file `file`, without its
/// unit and without the note after the semicolon.
pub fn expected(file: &str, case: u32, name: &str) -> String {
    let text = repository_file(file);
    let heading = format!("### Case {case}:");
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with('#') {
            inside = line.starts_with(&heading);
            continue;
        }
        if !inside {
            continue;
        }
        let Some(rest) = line.strip_prefix("- Expected: ") else {
            continue;
        };
        let Some((found, value)) = rest.split_once(" = ") else {
            continue;
        };
        if found == name {
            let value = value.split(';').next().unwrap_or_default();
            return value.split(' ').next().unwrap_or_default().to_string();
        }
    }
    panic!("case {case} of {file} has no expected number {name}");
}

/// The texts in double quotation marks of the line `Start:` of case `case` of the rule file
/// `file`, in the order of the line.
pub fn start_texts(file: &str, case: u32) -> Vec<String> {
    let text = repository_file(file);
    let heading = format!("### Case {case}:");
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with('#') {
            inside = line.starts_with(&heading);
            continue;
        }
        if let (true, Some(rest)) = (inside, line.strip_prefix("- Start: ")) {
            return rest
                .split('"')
                .skip(1)
                .step_by(2)
                .map(str::to_string)
                .collect();
        }
    }
    panic!("case {case} of {file} has no line Start");
}

/// An expected number of `F3-parameters-match-setup.md` that is a whole number.
pub fn f3(case: u32, name: &str) -> i128 {
    let text = expected(F3, case, name);
    text.parse()
        .unwrap_or_else(|_| panic!("the expected number {name} of case {case} is {text}"))
}

/// An expected number of `F1-numbers-time-jobs.md` that is a whole number.
pub fn f1(case: u32, name: &str) -> i128 {
    let text = expected(F1, case, name);
    text.parse()
        .unwrap_or_else(|_| panic!("the expected number {name} of case {case} is {text}"))
}

/// The text of a parameter file, changed entry by entry.
#[derive(Clone, Debug)]
pub struct ParameterFile {
    lines: Vec<String>,
}

impl ParameterFile {
    /// `spec/params.toml` as it is.
    pub fn repository() -> ParameterFile {
        ParameterFile {
            lines: repository_file(PARAMETER_FILE)
                .lines()
                .map(str::to_string)
                .collect(),
        }
    }

    /// The test parameter file in which no entry is named: `sim.slow_update.interval` is 4 ticks
    /// and `soil.slide.tick_count_max` is 500 soil slides per tick (section 9 of
    /// `F1-numbers-time-jobs.md`).
    pub fn test() -> ParameterFile {
        ParameterFile::repository()
            .value("sim.slow_update.interval", "4")
            .value("soil.slide.tick_count_max", "500")
    }

    /// The small test parameter file (section 9 of `F2-state-snapshots.md`).
    pub fn small() -> ParameterFile {
        ParameterFile::test()
            .value("snapshot.save.interval", "0.5")
            .value("snapshot.keep.window_time", "0.05")
            .value("rewind.player.allowance_time", "0.05")
    }

    /// The setup test parameter file: the small test parameter file in which
    /// `map.size.side_max` is 256 cells (section 9 of `F3-parameters-match-setup.md`).
    pub fn setup() -> ParameterFile {
        ParameterFile::small().value("map.size.side_max", "256")
    }

    /// The lines from the line `[identifier]` to the end of the entry, the heading excluded.
    fn entry_lines(&self, identifier: &str) -> (usize, usize) {
        let heading = format!("[{identifier}]");
        let start = self
            .lines
            .iter()
            .position(|line| line.trim() == heading)
            .unwrap_or_else(|| panic!("the parameter file has no entry {identifier}"));
        let end = self.lines[start + 1..]
            .iter()
            .position(|line| line.trim_start().starts_with('['))
            .map_or(self.lines.len(), |offset| start + 1 + offset);
        (start + 1, end)
    }

    fn key_line(&self, identifier: &str, key: &str) -> Option<usize> {
        let (start, end) = self.entry_lines(identifier);
        (start..end).find(|&index| {
            self.lines[index]
                .split_once('=')
                .is_some_and(|(name, _)| name.trim() == key)
        })
    }

    /// Sets the key `key` of the entry `identifier` to the TOML value `toml_value`, written as
    /// TOML text, and adds the key if the entry lacks it.
    pub fn key(mut self, identifier: &str, key: &str, toml_value: &str) -> ParameterFile {
        let line = format!("{key} = {toml_value}");
        match self.key_line(identifier, key) {
            Some(index) => self.lines[index] = line,
            None => {
                let (start, _) = self.entry_lines(identifier);
                self.lines.insert(start, line);
            }
        }
        self
    }

    /// Removes the key `key` of the entry `identifier`.
    pub fn without(mut self, identifier: &str, key: &str) -> ParameterFile {
        if let Some(index) = self.key_line(identifier, key) {
            self.lines.remove(index);
        }
        self
    }

    /// Gives the entry `identifier` the decimal text `text` as its value.
    pub fn value(self, identifier: &str, text: &str) -> ParameterFile {
        self.without(identifier, "value_missing")
            .without(identifier, "formula_only")
            .key(identifier, "value", &format!("{text:?}"))
    }

    /// Marks the entry `identifier` `value_missing`, without a value.
    pub fn value_missing(self, identifier: &str) -> ParameterFile {
        self.without(identifier, "value")
            .without(identifier, "formula_only")
            .key(identifier, "value_missing", "true")
    }

    /// Gives the entry the status `provisional` and the key `gdd_rows` in place of `origin`.
    pub fn changeable(self, identifier: &str) -> ParameterFile {
        let rows = format!("['{identifier}']");
        self.key(identifier, "status", "\"provisional\"")
            .without(identifier, "origin")
            .key(identifier, "gdd_rows", &rows)
    }

    pub fn text(&self) -> String {
        let mut text = self.lines.join("\n");
        text.push('\n');
        text
    }
}
