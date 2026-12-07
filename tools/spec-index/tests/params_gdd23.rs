//! Compares `spec/params.toml` with the parameter table of `GDD.md` §23.
//!
//! Link between the two files: every entry of `params.toml` that comes from
//! §23 has the key `gdd_rows`. It is an array of strings. Each string is the
//! exact text of the first cell of one row of §23. `spec/README.md`
//! section 5.3 states the method and the checks.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

/// One row of a table of GDD §23.
#[derive(Debug, Clone)]
struct Row {
    parameter: String,
    value: String,
    status: String,
    section: String,
    line: usize,
}

/// One table of `params.toml` that has the key `gdd_rows`.
#[derive(Debug)]
struct Entry {
    id: String,
    table: toml::Table,
}

fn repo_file(relative: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// Returns the rows of every table between the heading `# 23.` and the next
/// heading of level 1. A header row and a separator row are not rows.
fn gdd23_rows(gdd: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut inside = false;
    for (index, line) in gdd.lines().enumerate() {
        if line.starts_with("# ") {
            inside = line.starts_with("# 23.");
            continue;
        }
        if !inside || !line.starts_with('|') {
            continue;
        }
        let inner = line.trim().trim_start_matches('|').trim_end_matches('|');
        let cells: Vec<String> = inner.split('|').map(|c| c.trim().to_string()).collect();
        if cells.iter().all(|c| c.chars().all(|ch| ch == '-' || ch == ':')) {
            continue; // separator row
        }
        if cells[0] == "Parameter" {
            continue; // header row
        }
        assert_eq!(
            cells.len(),
            4,
            "GDD.md line {}: a row of §23 must have 4 cells, found {}",
            index + 1,
            cells.len()
        );
        rows.push(Row {
            parameter: cells[0].clone(),
            value: cells[1].clone(),
            status: cells[2].clone(),
            section: cells[3].clone(),
            line: index + 1,
        });
    }
    rows
}

/// Removes every formula span `\( ... \)` from `text`.
fn without_formulas(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("\\(") {
        out.push_str(&rest[..start]);
        match rest[start..].find("\\)") {
            Some(end) => rest = &rest[start + end + 2..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

/// Returns the numbers written with digits in `text`, as decimal text.
///
/// - A number is a run of digits. It may contain groups of a comma and
///   three digits (`1,400`), which are read without the comma, and one
///   decimal point followed by digits (`0.5`).
/// - The minus sign U+2212 directly before the number makes it negative.
///   The hyphen `-` does the same only at the start of the text or after
///   a space, so the hyphen of `n-1` is not a sign.
/// - Digits directly after `_` are a subscript (`H_0`) and are no number.
fn numbers(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        let mut number = String::new();
        while i < chars.len() {
            if chars[i].is_ascii_digit() {
                number.push(chars[i]);
                i += 1;
            } else if chars[i] == ','
                && i + 3 < chars.len()
                && chars[i + 1..i + 4].iter().all(|c| c.is_ascii_digit())
                && !chars.get(i + 4).is_some_and(|c| c.is_ascii_digit())
            {
                number.extend(&chars[i + 1..i + 4]);
                i += 4;
            } else {
                break;
            }
        }
        if i + 1 < chars.len() && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
            number.push('.');
            i += 1;
            while i < chars.len() && chars[i].is_ascii_digit() {
                number.push(chars[i]);
                i += 1;
            }
        }
        if start > 0 && chars[start - 1] == '_' {
            continue;
        }
        let negative = start > 0
            && (chars[start - 1] == '\u{2212}'
                || (chars[start - 1] == '-' && (start == 1 || chars[start - 2] == ' ')));
        found.push(if negative { format!("-{number}") } else { number });
    }
    found
}

/// Reads decimal text as a number. Panics with `context` if it is none.
fn decimal(text: &str, context: &str) -> f64 {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let well_formed = !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit() || c == '.')
        && digits.matches('.').count() <= 1
        && !digits.starts_with('.')
        && !digits.ends_with('.');
    assert!(well_formed, "{context}: `{text}` is not exact decimal text");
    text.parse().unwrap()
}

fn collect_entries(table: &toml::Table, path: &str, found: &mut Vec<Entry>) {
    if table.contains_key("gdd_rows") {
        found.push(Entry {
            id: path.to_string(),
            table: table.clone(),
        });
    }
    for (key, value) in table {
        if let toml::Value::Table(inner) = value {
            let inner_path = if path.is_empty() {
                key.clone()
            } else {
                format!("{path}.{key}")
            };
            collect_entries(inner, &inner_path, found);
        }
    }
}

fn entries(params_toml: &str) -> Vec<Entry> {
    let table: toml::Table = params_toml.parse().expect("spec/params.toml is not valid TOML");
    let mut found = Vec::new();
    collect_entries(&table, "", &mut found);
    found
}

fn text<'a>(entry: &'a Entry, key: &str) -> Option<&'a str> {
    entry.table.get(key).and_then(|v| v.as_str())
}

fn flag(entry: &Entry, key: &str) -> bool {
    entry.table.get(key).and_then(|v| v.as_bool()) == Some(true)
}

fn cited_rows(entry: &Entry) -> Vec<String> {
    let array = entry
        .table
        .get("gdd_rows")
        .and_then(|v| v.as_array())
        .unwrap_or_else(|| panic!("[{}]: `gdd_rows` must be an array of strings", entry.id));
    array
        .iter()
        .map(|v| {
            v.as_str()
                .unwrap_or_else(|| panic!("[{}]: `gdd_rows` must be an array of strings", entry.id))
                .to_string()
        })
        .collect()
}

/// Checks the two files against each other and returns every difference.
fn differences(gdd: &str, params_toml: &str) -> Vec<String> {
    let rows = gdd23_rows(gdd);
    let entries = entries(params_toml);
    let mut errors = Vec::new();

    let mut by_name: BTreeMap<&str, &Row> = BTreeMap::new();
    for row in &rows {
        if by_name.insert(&row.parameter, row).is_some() {
            errors.push(format!(
                "GDD.md line {}: two rows of §23 have the first cell `{}`",
                row.line, row.parameter
            ));
        }
    }

    let mut citing: BTreeMap<&str, Vec<&Entry>> = BTreeMap::new();
    for entry in &entries {
        let id = &entry.id;

        // Form of the entry.
        let has_value = entry.table.contains_key("value");
        let kinds = [has_value, flag(entry, "value_missing"), flag(entry, "formula_only")];
        if kinds.iter().filter(|k| **k).count() != 1 {
            errors.push(format!(
                "[{id}]: needs exactly one of `value`, `value_missing = true`, `formula_only = true`"
            ));
        }
        if has_value {
            match text(entry, "value") {
                Some(value) => {
                    decimal(value, &format!("[{id}]"));
                }
                None => errors.push(format!("[{id}]: `value` must be a string")),
            }
        }
        if flag(entry, "formula_only") && text(entry, "formula").is_none() {
            errors.push(format!("[{id}]: `formula_only = true` needs the key `formula`"));
        }
        for key in ["unit", "status", "gdd"] {
            if text(entry, key).map_or(true, str::is_empty) {
                errors.push(format!("[{id}]: the key `{key}` is missing or empty"));
            }
        }
        let status = text(entry, "status").unwrap_or("");
        if !["decided", "provisional", "set"].contains(&status) {
            errors.push(format!("[{id}]: status `{status}` is not decided, provisional or set"));
        }

        // Link to §23.
        let cited = cited_rows(entry);
        if cited.is_empty() {
            errors.push(format!("[{id}]: `gdd_rows` is empty"));
        }
        for name in &cited {
            let Some(row) = by_name.get(name.as_str()) else {
                errors.push(format!("[{id}]: §23 has no row with the first cell `{name}`"));
                continue;
            };
            citing.entry(&row.parameter).or_default().push(entry);

            if text(entry, "gdd") != Some(row.section.as_str()) {
                errors.push(format!(
                    "[{id}]: gdd is `{}`, the row `{name}` cites `{}`",
                    text(entry, "gdd").unwrap_or(""),
                    row.section
                ));
            }
            let allowed: &[&str] = match row.status.as_str() {
                "settled" => &["decided"],
                "provisional" | "open" => &["provisional", "set"],
                _ => &["decided", "provisional", "set"], // mixed status cell: not compared
            };
            if !allowed.contains(&status) {
                errors.push(format!(
                    "[{id}]: status is `{status}`, the row `{name}` has the status `{}`",
                    row.status
                ));
            }
            // No value in the row: no value in the entry.
            if row.value == "—" && !flag(entry, "value_missing") {
                errors.push(format!(
                    "[{id}]: the row `{name}` has no value, so the entry needs `value_missing = true`"
                ));
            }
            // Nothing open in the row: the entry may not lack a value.
            let anything_open = row.value == "—" || row.value.contains("open") || row.status.contains("open");
            if !anything_open && flag(entry, "value_missing") {
                errors.push(format!(
                    "[{id}]: `value_missing = true`, but the row `{name}` marks nothing as open"
                ));
            }
            // Every value of an entry is a number that the row states.
            if let Some(value) = text(entry, "value") {
                let wanted = decimal(value, &format!("[{id}]"));
                let stated = numbers(&row.value);
                if !stated.iter().any(|n| decimal(n, "GDD §23") == wanted) {
                    errors.push(format!(
                        "[{id}]: value `{value}` is not a number of the row `{name}` (`{}`)",
                        row.value
                    ));
                }
            }
        }
    }

    for row in &rows {
        let of_row = citing.get(row.parameter.as_str()).cloned().unwrap_or_default();
        if of_row.is_empty() {
            errors.push(format!(
                "GDD.md line {}: no entry of params.toml cites the row `{}`",
                row.line, row.parameter
            ));
            continue;
        }
        // A row whose value cell holds a single number outside formulas:
        // one entry of the row must have exactly that value.
        let single = numbers(&without_formulas(&row.value));
        if single.len() == 1 {
            let wanted = decimal(&single[0], "GDD §23");
            let agrees = of_row
                .iter()
                .any(|e| text(e, "value").is_some_and(|v| decimal(v, &e.id) == wanted));
            if !agrees {
                errors.push(format!(
                    "GDD.md line {}: the row `{}` holds the number {}, and no entry that cites it has this value",
                    row.line, row.parameter, single[0]
                ));
            }
        }
        // A row whose value cell holds a formula: one entry records it.
        if row.value.contains("\\(") && !of_row.iter().any(|e| text(e, "formula").is_some()) {
            errors.push(format!(
                "GDD.md line {}: the row `{}` holds a formula, and no entry that cites it has the key `formula`",
                row.line, row.parameter
            ));
        }
    }
    errors
}

#[test]
fn every_row_of_gdd_23_has_an_entry_and_the_values_agree() {
    let gdd = repo_file("GDD.md");
    let params = repo_file("spec/params.toml");
    let rows = gdd23_rows(&gdd);
    assert!(!rows.is_empty(), "GDD.md: no table rows found under the heading `# 23.`");
    let errors = differences(&gdd, &params);
    assert!(
        errors.is_empty(),
        "{} differences between GDD §23 and spec/params.toml:\n{}",
        errors.len(),
        errors.join("\n")
    );
}

#[test]
fn entry_identifiers_are_unique_and_well_formed() {
    let found = entries(&repo_file("spec/params.toml"));
    let mut seen = BTreeSet::new();
    for entry in &found {
        assert!(seen.insert(entry.id.clone()), "[{}] is defined twice", entry.id);
        for part in entry.id.split('.') {
            let well_formed = !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
            assert!(well_formed, "[{}]: the part `{part}` is not small letters, digits and underscores", entry.id);
        }
    }
}

#[test]
fn numbers_are_read_from_cell_text() {
    assert_eq!(numbers("15, from \u{2212}7 to +7"), ["15", "-7", "7"]);
    assert_eq!(numbers("1,400 per level"), ["1400"]);
    assert_eq!(numbers("one cube passed every 0.5 s"), ["0.5"]);
    assert_eq!(numbers("\\(S_0\\,2^d\\); \\(S_0\\) open"), ["2"]);
    assert_eq!(numbers("\\(e^{n-1}\\): 1×, 2.7×, 7.4×"), ["1", "1", "2.7", "7.4"]);
    assert_eq!(numbers("1 level per 90° turn"), ["1", "90"]);
    assert_eq!(numbers("workers 5, spies 10"), ["5", "10"]);
    assert_eq!(numbers("—"), Vec::<String>::new());
    assert_eq!(without_formulas("\\(6+h\\) cells, \\(n\\) soldiers"), " cells,  soldiers");
}

const GDD_SAMPLE: &str = "# 23. PARAMETER TABLE\n\n| Parameter | Value | Status | Section |\n|---|---|---|---|\n| Unwalled zone radius | 5 cells | settled | §5.8 |\n| Swimming speed | — | open | §7.6 |\n\n# 24. NEXT\n\n| Not a row | 9 | settled | §1 |\n";

const PARAMS_SAMPLE: &str = "[zone.unwalled_radius]\nvalue = \"5\"\nunit = \"cells\"\nstatus = \"decided\"\ngdd = \"§5.8\"\ngdd_rows = ['Unwalled zone radius']\n\n[unit.swim_speed]\nvalue_missing = true\nunit = \"cells per second\"\nstatus = \"provisional\"\ngdd = \"§7.6\"\ngdd_rows = ['Swimming speed']\n";

#[test]
fn matching_sample_has_no_difference() {
    assert_eq!(gdd23_rows(GDD_SAMPLE).len(), 2);
    assert_eq!(differences(GDD_SAMPLE, PARAMS_SAMPLE), Vec::<String>::new());
}

#[test]
fn row_without_entry_is_reported() {
    let params = PARAMS_SAMPLE.replace("'Swimming speed'", "'Unwalled zone radius'");
    let errors = differences(GDD_SAMPLE, &params);
    assert!(errors.iter().any(|e| e.contains("no entry of params.toml cites the row `Swimming speed`")), "{errors:?}");
}

#[test]
fn different_value_is_reported() {
    let params = PARAMS_SAMPLE.replace("value = \"5\"", "value = \"6\"");
    let errors = differences(GDD_SAMPLE, &params);
    assert!(errors.iter().any(|e| e.contains("value `6` is not a number of the row")), "{errors:?}");
    assert!(errors.iter().any(|e| e.contains("holds the number 5")), "{errors:?}");
}

#[test]
fn different_status_section_and_invented_value_are_reported() {
    let params = PARAMS_SAMPLE
        .replace("status = \"decided\"", "status = \"provisional\"")
        .replace("gdd = \"§7.6\"", "gdd = \"§7.7\"")
        .replace("value_missing = true", "value = \"3\"");
    let errors = differences(GDD_SAMPLE, &params);
    assert!(errors.iter().any(|e| e.contains("status is `provisional`")), "{errors:?}");
    assert!(errors.iter().any(|e| e.contains("gdd is `§7.7`")), "{errors:?}");
    assert!(errors.iter().any(|e| e.contains("needs `value_missing = true`")), "{errors:?}");
}

#[test]
fn unknown_row_is_reported() {
    let params = PARAMS_SAMPLE.replace("'Swimming speed'", "'Swim speed'");
    let errors = differences(GDD_SAMPLE, &params);
    assert!(errors.iter().any(|e| e.contains("§23 has no row with the first cell `Swim speed`")), "{errors:?}");
}
