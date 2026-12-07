//! `spec-index` reads the rule files of `spec/` and `spec/params.toml`,
//! checks them, and produces the text of `spec/index.md`.
//!
//! The formats this program reads are stated in `spec/README.md`.
//! The program fails in three cases:
//!
//! 1. two rules have the same identifier;
//! 2. a rule has no identifier;
//! 3. a rule file refers to a parameter that `spec/params.toml` lacks.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

/// Files of `spec/` that are not rule files. The program does not scan them.
pub const NON_RULE_FILES: [&str; 7] = [
    "README.md",
    "glossary.md",
    "index.md",
    "questions.md",
    "changes.md",
    "tests.md",
    "first-playable.md",
];

/// The marker that starts a parameter reference in a rule file.
const PARAM_MARKER: &str = "param:";

/// One rule found in a rule file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub id: String,
    pub file: String,
    pub line: usize,
    /// `active` or `withdrawn`.
    pub status: String,
    /// Text of the `Origin:` line; empty if the rule has none.
    pub origin: String,
    /// Parameter identifiers referred to inside the rule, sorted.
    pub params: BTreeSet<String>,
}

/// One failed check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckError {
    DuplicateIdentifier {
        id: String,
        first_file: String,
        first_line: usize,
        file: String,
        line: usize,
    },
    RuleWithoutIdentifier {
        file: String,
        line: usize,
        text: String,
    },
    UndefinedParameter {
        param: String,
        file: String,
        line: usize,
    },
    InvalidParamsFile {
        message: String,
    },
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckError::DuplicateIdentifier {
                id,
                first_file,
                first_line,
                file,
                line,
            } => write!(
                f,
                "{file}:{line}: duplicate rule identifier {id}; first stated at {first_file}:{first_line}"
            ),
            CheckError::RuleWithoutIdentifier { file, line, text } => write!(
                f,
                "{file}:{line}: rule without identifier: \"{text}\""
            ),
            CheckError::UndefinedParameter { param, file, line } => write!(
                f,
                "{file}:{line}: parameter \"{param}\" is not defined in params.toml"
            ),
            CheckError::InvalidParamsFile { message } => {
                write!(f, "params.toml: {message}")
            }
        }
    }
}

/// Result of a successful run of all checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Index {
    pub rules: Vec<Rule>,
    pub rule_files: usize,
    pub parameters: usize,
    /// The complete text of `index.md`.
    pub text: String,
}

/// True if `text` is a rule identifier: a system identifier, a dot and a
/// number of at least three digits. A system identifier is one or more
/// capital letters, a hyphen, and one or more capital letters or digits.
/// Example: `W-WATER.014`.
pub fn is_rule_identifier(text: &str) -> bool {
    let Some((system, number)) = text.split_once('.') else {
        return false;
    };
    let Some((group, name)) = system.split_once('-') else {
        return false;
    };
    !group.is_empty()
        && group.bytes().all(|b| b.is_ascii_uppercase())
        && !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        && number.len() >= 3
        && number.bytes().all(|b| b.is_ascii_digit())
}

/// Reads the text of `params.toml` and returns the parameter identifiers.
/// A parameter is a table that has the key `value`. Its identifier is the
/// dotted path of the table, for example `tower.range_base`.
pub fn parameter_identifiers(params_toml: &str) -> Result<BTreeSet<String>, CheckError> {
    let table: toml::Table = params_toml.parse().map_err(|e: toml::de::Error| {
        CheckError::InvalidParamsFile {
            message: e.to_string(),
        }
    })?;
    let mut found = BTreeSet::new();
    collect_parameters(&table, "", &mut found);
    Ok(found)
}

fn collect_parameters(table: &toml::Table, path: &str, found: &mut BTreeSet<String>) {
    if !path.is_empty() && table.contains_key("value") {
        found.insert(path.to_string());
    }
    for (key, value) in table {
        if let toml::Value::Table(inner) = value {
            let inner_path = if path.is_empty() {
                key.clone()
            } else {
                format!("{path}.{key}")
            };
            collect_parameters(inner, &inner_path, found);
        }
    }
}

/// Returns the parameter identifiers that `line` refers to. A reference is
/// the text `param:` followed directly by the identifier. The identifier
/// ends at the first character that is not a small letter, a digit, an
/// underscore or a dot; dots at its end are not part of it.
fn parameter_references(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = line;
    while let Some(position) = rest.find(PARAM_MARKER) {
        rest = &rest[position + PARAM_MARKER.len()..];
        let end = rest
            .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.'))
            .unwrap_or(rest.len());
        found.push(rest[..end].trim_end_matches('.').to_string());
        rest = &rest[end..];
    }
    found
}

/// Returns the level and the text of a Markdown heading line, or `None`.
fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.bytes().take_while(|b| *b == b'#').count();
    if level == 0 || level > 6 {
        return None;
    }
    let rest = &line[level..];
    if !rest.is_empty() && !rest.starts_with(' ') {
        return None;
    }
    Some((level, rest.trim().trim_end_matches('#').trim()))
}

/// True if the text of a level-2 heading names the section "Rules".
/// A number and a dot before the word are allowed: `## 4. Rules`.
fn is_rules_heading(text: &str) -> bool {
    let name = text.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ' ');
    name.eq_ignore_ascii_case("Rules")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// Outside the section "Rules".
    Outside,
    /// Inside the section "Rules", before the first rule heading.
    BeforeFirstRule,
    /// Inside a rule with a valid identifier; the value is its position in the list.
    InRule(usize),
    /// Inside a rule whose heading had no valid identifier.
    InBadRule,
}

/// Scans one rule file. Appends its rules and its errors.
fn scan_file(
    name: &str,
    text: &str,
    parameters: &BTreeSet<String>,
    rules: &mut Vec<Rule>,
    errors: &mut Vec<CheckError>,
) {
    let mut place = Place::Outside;
    let mut in_code_block = false;
    for (index, raw) in text.lines().enumerate() {
        let line_number = index + 1;
        let line = raw.trim_end();
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_code_block = !in_code_block;
            continue;
        }
        if in_code_block {
            continue;
        }

        let mut is_heading_line = false;
        if let Some((level, title)) = heading(line) {
            is_heading_line = true;
            if level <= 2 {
                place = if level == 2 && is_rules_heading(title) {
                    Place::BeforeFirstRule
                } else {
                    Place::Outside
                };
            } else if level == 3 && place != Place::Outside {
                if is_rule_identifier(title) {
                    rules.push(Rule {
                        id: title.to_string(),
                        file: name.to_string(),
                        line: line_number,
                        status: "active".to_string(),
                        origin: String::new(),
                        params: BTreeSet::new(),
                    });
                    place = Place::InRule(rules.len() - 1);
                } else {
                    errors.push(CheckError::RuleWithoutIdentifier {
                        file: name.to_string(),
                        line: line_number,
                        text: title.to_string(),
                    });
                    place = Place::InBadRule;
                }
            }
        }

        if !is_heading_line && place == Place::BeforeFirstRule && !trimmed.is_empty() {
            errors.push(CheckError::RuleWithoutIdentifier {
                file: name.to_string(),
                line: line_number,
                text: trimmed.to_string(),
            });
            // Report the text once, not once per line.
            place = Place::InBadRule;
        }

        if let Place::InRule(position) = place {
            if let Some(value) = trimmed.strip_prefix("Status:") {
                rules[position].status = value.trim().to_string();
            } else if let Some(value) = trimmed.strip_prefix("Origin:") {
                rules[position].origin = value.trim().to_string();
            }
        }

        for param in parameter_references(line) {
            if !parameters.contains(&param) {
                errors.push(CheckError::UndefinedParameter {
                    param: param.clone(),
                    file: name.to_string(),
                    line: line_number,
                });
            }
            if let Place::InRule(position) = place {
                rules[position].params.insert(param);
            }
        }
    }
}

/// Sort key of a rule identifier: the system identifier, then the number as a number.
fn sort_key(id: &str) -> (String, u64) {
    let (system, number) = id.split_once('.').unwrap_or((id, "0"));
    (system.to_string(), number.parse().unwrap_or(u64::MAX))
}

/// Checks the given files and builds the index.
///
/// `files` holds the name and the text of each Markdown file of `spec/`.
/// Files named in [`NON_RULE_FILES`] are ignored. `params_toml` is the text
/// of `params.toml`; an empty text means the file has no parameter.
pub fn build_index(files: &[(String, String)], params_toml: &str) -> Result<Index, Vec<CheckError>> {
    let mut errors = Vec::new();
    let parameters = match parameter_identifiers(params_toml) {
        Ok(found) => found,
        Err(error) => {
            errors.push(error);
            BTreeSet::new()
        }
    };

    let mut rule_files: Vec<&(String, String)> = files
        .iter()
        .filter(|(name, _)| name.ends_with(".md") && !NON_RULE_FILES.contains(&name.as_str()))
        .collect();
    rule_files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut rules = Vec::new();
    for (name, text) in &rule_files {
        scan_file(name, text, &parameters, &mut rules, &mut errors);
    }

    let mut first_seen: BTreeMap<&str, &Rule> = BTreeMap::new();
    for rule in &rules {
        match first_seen.get(rule.id.as_str()) {
            Some(first) => errors.push(CheckError::DuplicateIdentifier {
                id: rule.id.clone(),
                first_file: first.file.clone(),
                first_line: first.line,
                file: rule.file.clone(),
                line: rule.line,
            }),
            None => {
                first_seen.insert(rule.id.as_str(), rule);
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    rules.sort_by_key(|rule| sort_key(&rule.id));
    let text = render(&rules, rule_files.len(), parameters.len());
    Ok(Index {
        rules,
        rule_files: rule_files.len(),
        parameters: parameters.len(),
        text,
    })
}

/// Makes a text safe for one cell of a Markdown table.
fn cell(text: &str) -> String {
    if text.is_empty() {
        "-".to_string()
    } else {
        text.replace('|', "\\|")
    }
}

fn render(rules: &[Rule], rule_files: usize, parameters: usize) -> String {
    let mut out = String::new();
    out.push_str("# Rule index\n\n");
    out.push_str(
        "This file is generated by `tools/spec-index`. Do not edit it. \
         `spec/README.md` states its format.\n\n",
    );
    out.push_str(&format!("- Rules: {}\n", rules.len()));
    out.push_str(&format!("- Rule files: {rule_files}\n"));
    out.push_str(&format!("- Parameters in `params.toml`: {parameters}\n\n"));
    out.push_str("| Rule | Status | Stated in | Origin | Parameters | Tests | Source files |\n");
    out.push_str("|---|---|---|---|---|---|---|\n");
    for rule in rules {
        let params = rule
            .params
            .iter()
            .map(|p| format!("`{p}`"))
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!(
            "| `{}` | {} | `{}` line {} | {} | {} | - | - |\n",
            rule.id,
            cell(&rule.status),
            rule.file,
            rule.line,
            cell(&rule.origin),
            cell(&params),
        ));
    }
    out
}

/// Numbers that the command line prints after a successful run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub rules: usize,
    pub rule_files: usize,
    pub parameters: usize,
}

/// Why a run did not write `index.md`.
#[derive(Debug)]
pub enum RunError {
    /// A file or directory could not be read or written.
    Io(String),
    /// At least one check failed.
    Checks(Vec<CheckError>),
}

/// Reads `<dir>/*.md` and `<dir>/params.toml`, and writes `<dir>/index.md`.
/// A missing `params.toml` is treated as a file without parameters.
/// If a check fails, `index.md` is not written.
pub fn run(dir: &Path) -> Result<Summary, RunError> {
    let entries = fs::read_dir(dir)
        .map_err(|e| RunError::Io(format!("cannot read directory {}: {e}", dir.display())))?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| RunError::Io(format!("cannot read {}: {e}", dir.display())))?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if !path.is_file() || !name.ends_with(".md") || NON_RULE_FILES.contains(&name.as_str()) {
            continue;
        }
        let text = fs::read_to_string(&path)
            .map_err(|e| RunError::Io(format!("cannot read {}: {e}", path.display())))?;
        files.push((name, text));
    }

    let params_path = dir.join("params.toml");
    let params = match fs::read_to_string(&params_path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            return Err(RunError::Io(format!(
                "cannot read {}: {e}",
                params_path.display()
            )))
        }
    };

    let index = build_index(&files, &params).map_err(RunError::Checks)?;
    let index_path = dir.join("index.md");
    fs::write(&index_path, &index.text)
        .map_err(|e| RunError::Io(format!("cannot write {}: {e}", index_path.display())))?;
    Ok(Summary {
        rules: index.rules.len(),
        rule_files: index.rule_files,
        parameters: index.parameters,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARAMS: &str = r#"
[tower.range_base]
value  = "6"
unit   = "cells"
status = "decided"
gdd    = "§4.3"
rules  = ["S-TOWER.007"]
"#;

    fn file(name: &str, text: &str) -> (String, String) {
        (name.to_string(), text.to_string())
    }

    fn rule_file(rules: &str) -> String {
        format!("# S2 Towers\n\n## 1. Header\n\nStatus: draft\n\n## 4. Rules\n\n{rules}\n## 5. Parameters\n\n- param:tower.range_base\n")
    }

    #[test]
    fn valid_file_gives_index() {
        let text = rule_file(
            "### S-TOWER.007\n\nA tower attacks targets within param:tower.range_base.\n\nOrigin: GDD §4.3\n\n\
             ### S-TOWER.002\n\nWithdrawn text.\n\nOrigin: GDD §4.3\nStatus: withdrawn\n",
        );
        let index = build_index(&[file("S2-towers.md", &text)], PARAMS).unwrap();
        assert_eq!(index.rules.len(), 2);
        assert_eq!(index.rules[0].id, "S-TOWER.002");
        assert_eq!(index.rules[0].status, "withdrawn");
        assert_eq!(index.rules[1].id, "S-TOWER.007");
        assert_eq!(index.rules[1].status, "active");
        assert!(index.text.contains(
            "| `S-TOWER.007` | active | `S2-towers.md` line 9 | GDD §4.3 | `tower.range_base` | - | - |"
        ));
    }

    #[test]
    fn duplicate_identifier_in_one_file_fails() {
        let text = rule_file("### S-TOWER.007\n\nFirst.\n\n### S-TOWER.007\n\nSecond.\n");
        let errors = build_index(&[file("S2-towers.md", &text)], PARAMS).unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(matches!(
            &errors[0],
            CheckError::DuplicateIdentifier { id, first_line: 9, line: 13, .. } if id == "S-TOWER.007"
        ));
    }

    #[test]
    fn duplicate_identifier_in_two_files_fails() {
        let a = "## Rules\n\n### W-WATER.014\n\nText.\n";
        let b = "## Rules\n\n### W-WATER.014\n\nOther text.\n";
        let errors =
            build_index(&[file("W2-water.md", a), file("W3-channels.md", b)], "").unwrap_err();
        assert!(matches!(
            &errors[0],
            CheckError::DuplicateIdentifier { first_file, file, .. }
                if first_file == "W2-water.md" && file == "W3-channels.md"
        ));
    }

    #[test]
    fn rule_heading_without_identifier_fails() {
        let text = "## 4. Rules\n\n### Towers attack the nearest target\n\nText.\n";
        let errors = build_index(&[file("S2-towers.md", text)], "").unwrap_err();
        assert_eq!(
            errors,
            vec![CheckError::RuleWithoutIdentifier {
                file: "S2-towers.md".to_string(),
                line: 3,
                text: "Towers attack the nearest target".to_string(),
            }]
        );
    }

    #[test]
    fn rule_text_before_first_identifier_fails() {
        let text = "## 4. Rules\n\nA tower attacks the nearest target.\nIt attacks once per second.\n\n### S-TOWER.001\n\nText.\n";
        let errors = build_index(&[file("S2-towers.md", text)], "").unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(matches!(
            &errors[0],
            CheckError::RuleWithoutIdentifier { line: 3, .. }
        ));
    }

    #[test]
    fn malformed_identifiers_are_rejected() {
        for bad in ["W-WATER.14", "W-WATER", "w-water.014", "WATER.014", "W-WATER.014 extra", "W-WATER.01a"] {
            assert!(!is_rule_identifier(bad), "{bad}");
        }
        for good in ["W-WATER.014", "A-L10N.001", "F-FIX.1000"] {
            assert!(is_rule_identifier(good), "{good}");
        }
    }

    #[test]
    fn parameter_missing_from_params_fails() {
        let text = rule_file("### S-TOWER.007\n\nA tower costs param:tower.cost_wood wood.\n");
        let errors = build_index(&[file("S2-towers.md", &text)], PARAMS).unwrap_err();
        assert_eq!(
            errors,
            vec![CheckError::UndefinedParameter {
                param: "tower.cost_wood".to_string(),
                file: "S2-towers.md".to_string(),
                line: 11,
            }]
        );
    }

    #[test]
    fn parameter_reference_fails_when_params_file_is_empty() {
        let text = "## Rules\n\n### S-TOWER.007\n\nRange is param:tower.range_base.\n";
        let errors = build_index(&[file("S2-towers.md", text)], "").unwrap_err();
        assert!(matches!(&errors[0], CheckError::UndefinedParameter { param, .. } if param == "tower.range_base"));
    }

    #[test]
    fn non_rule_files_and_code_blocks_are_not_scanned() {
        let readme = "## Rules\n\n### not an identifier\n\nparam:missing.value\n";
        let rule = "## Rules\n\n### F-FIX.001\n\nText.\n\n```\n### not an identifier\nparam:missing.value\n```\n";
        let index = build_index(
            &[file("README.md", readme), file("questions.md", readme), file("F1-numbers-time-jobs.md", rule)],
            "",
        )
        .unwrap();
        assert_eq!(index.rules.len(), 1);
        assert_eq!(index.rule_files, 1);
    }

    #[test]
    fn empty_specification_gives_empty_index() {
        let index = build_index(&[], "").unwrap();
        assert!(index.rules.is_empty());
        assert!(index.text.contains("- Rules: 0\n"));
        assert!(index.text.ends_with("|---|---|---|---|---|---|---|\n"));
    }

    #[test]
    fn invalid_params_file_fails() {
        let errors = build_index(&[], "[tower.range_base\nvalue = ").unwrap_err();
        assert!(matches!(&errors[0], CheckError::InvalidParamsFile { .. }));
    }

    #[test]
    fn run_treats_missing_params_file_as_empty_and_writes_index() {
        let dir = std::env::temp_dir().join(format!("spec-index-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("README.md"), "# Readme\n").unwrap();
        fs::write(dir.join("F1-numbers-time-jobs.md"), "## 4. Rules\n\n### F-FIX.001\n\nText.\n").unwrap();
        let summary = run(&dir).unwrap();
        assert_eq!(summary, Summary { rules: 1, rule_files: 1, parameters: 0 });
        let written = fs::read_to_string(dir.join("index.md")).unwrap();
        assert!(written.contains("`F-FIX.001`"));

        fs::write(dir.join("W2-water.md"), "## 4. Rules\n\n### F-FIX.001\n\nText.\n").unwrap();
        fs::remove_file(dir.join("index.md")).unwrap();
        assert!(matches!(run(&dir), Err(RunError::Checks(_))));
        assert!(!dir.join("index.md").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
