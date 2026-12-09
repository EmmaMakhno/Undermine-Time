//! Compares `spec/params.toml` with the parameter table of `GDD.md` §23
//! (`PLAN.md` Part 5.4: "A test compares every row of §23 with its entry,
//! so the two cannot differ").
//!
//! Link between the two files: every entry of `params.toml` that comes from
//! §23 has the key `gdd_rows`, the exact text of the first cell of each row
//! it belongs to. An entry with a value also has `gdd_text`, the exact part
//! of the value cell that states the value. `spec/README.md` section 5.3
//! states the method and the checks.
//!
//! The form of an entry (keys, unit, status, identifier) is checked by the
//! library of `spec-index`; this file calls it, so one list of differences
//! covers both.

use std::collections::BTreeMap;
use std::fs;
use std::ops::Range;
use std::path::PathBuf;

/// A number that a value cell of §23 states outside a formula and that is
/// not a parameter: the first cell of the row, the exact part of the value
/// cell that holds the number, and the reason.
type NotAParameter = (&'static str, &'static str, &'static str);

/// Every number of §23 that no entry claims. A number that is missing here
/// and that no entry claims fails the test.
const NOT_A_PARAMETER: &[NotAParameter] = &[(
    "Mutant hit on a structure",
    "1/",
    "numerator of the fraction 1/3; the entry mutant.structure_hit.divisor holds the 3",
)];

/// The status cells of §23 that hold more than one word, and the status
/// that an entry of each kind must then have: an entry with
/// `formula_only = true`, and an entry with `value_missing = true`.
/// `None`: the row may not have an entry of that kind. A row with such a
/// status cell may not have an entry with a value.
const MIXED_STATUS_CELLS: &[(&str, Option<&str>, Option<&str>)] = &[
    ("settled form; \\(C\\), \\(a\\), \\(H_0\\) open", Some("decided"), Some("provisional")),
    ("\\(\\beta\\) open", None, Some("provisional")),
    ("settled form", Some("decided"), None),
];

/// One row of a table of GDD §23.
#[derive(Debug, Clone)]
struct Row {
    parameter: String,
    value: String,
    status: String,
    section: String,
    line: usize,
}

/// One entry of `params.toml`.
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

/// Returns the byte range of every formula span `\( ... \)` of `text`.
fn formula_spans(text: &str) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut from = 0;
    while let Some(start) = text[from..].find("\\(") {
        let start = from + start;
        let end = text[start..].find("\\)").map_or(text.len(), |end| start + end + 2);
        spans.push(start..end);
        from = end;
    }
    spans
}

/// Returns the numbers written with digits in `text`: the byte position of
/// the first digit, and the number as decimal text.
///
/// - A number is a run of digits. It may contain groups of a comma and
///   three digits (`1,400`), which are read without the comma, and one
///   decimal point followed by digits (`0.5`).
/// - The minus sign U+2212 directly before the number makes it negative.
///   The hyphen `-` does the same only at the start of the text or after
///   a space, so the hyphen of `n-1` is not a sign.
/// - Digits directly after `_` are a subscript (`H_0`) and are no number.
fn numbers(text: &str) -> Vec<(usize, String)> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let digit = |i: usize| chars.get(i).is_some_and(|(_, c)| c.is_ascii_digit());
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !digit(i) {
            i += 1;
            continue;
        }
        let start = i;
        let mut number = String::new();
        loop {
            if digit(i) {
                number.push(chars[i].1);
                i += 1;
            } else if i < chars.len() && chars[i].1 == ',' && digit(i + 1) && digit(i + 2) && digit(i + 3) && !digit(i + 4) {
                number.extend(chars[i + 1..i + 4].iter().map(|(_, c)| c));
                i += 4;
            } else {
                break;
            }
        }
        if i < chars.len() && chars[i].1 == '.' && digit(i + 1) {
            number.push('.');
            i += 1;
            while digit(i) {
                number.push(chars[i].1);
                i += 1;
            }
        }
        if start > 0 && chars[start - 1].1 == '_' {
            continue;
        }
        let negative = start > 0
            && (chars[start - 1].1 == '\u{2212}'
                || (chars[start - 1].1 == '-' && (start == 1 || chars[start - 2].1 == ' ')));
        found.push((chars[start].0, if negative { format!("-{number}") } else { number }));
    }
    found
}

/// Returns the byte range of `part` in `cell` if `part` occurs exactly once.
fn single_occurrence(cell: &str, part: &str) -> Option<Range<usize>> {
    let mut matches = cell.match_indices(part);
    let (start, _) = matches.next()?;
    if part.is_empty() || matches.next().is_some() {
        return None;
    }
    Some(start..start + part.len())
}

fn collect_entries(table: &toml::Table, path: &str, found: &mut Vec<Entry>) {
    if table.values().any(|v| !v.is_table()) {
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

/// Every table of `params.toml` that has a key of its own.
fn entries(params_toml: &str) -> Vec<Entry> {
    let Ok(table) = params_toml.parse::<toml::Table>() else {
        return Vec::new(); // the library reports the file
    };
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

fn texts(entry: &Entry, key: &str) -> Vec<String> {
    entry
        .table
        .get(key)
        .and_then(|v| v.as_array())
        .map(|array| array.iter().filter_map(|v| v.as_str()).map(str::to_string).collect())
        .unwrap_or_default()
}

/// The status that `entry` must have in a row with the status cell
/// `row_status`, as a list of allowed values. `Err` if the row may not have
/// an entry of this kind.
fn allowed_status(entry: &Entry, row_status: &str) -> Result<Vec<&'static str>, String> {
    match row_status {
        "settled" => Ok(vec!["decided"]),
        "provisional" | "open" => Ok(vec!["provisional", "set"]),
        mixed => {
            let Some((_, formula_only, value_missing)) =
                MIXED_STATUS_CELLS.iter().find(|(cell, _, _)| *cell == mixed)
            else {
                return Err(format!("the status cell `{mixed}` is not in the list MIXED_STATUS_CELLS of the test"));
            };
            let wanted = if flag(entry, "formula_only") {
                *formula_only
            } else if flag(entry, "value_missing") {
                *value_missing
            } else {
                None
            };
            wanted
                .map(|status| vec![status])
                .ok_or_else(|| format!("a row with the status cell `{mixed}` may not have an entry of this kind"))
        }
    }
}

/// Compares the entries with the rows of §23 and returns every difference.
/// `spec/README.md` section 5.3 numbers the checks; the comments below
/// carry the numbers.
fn differences(gdd: &str, params_toml: &str, not_a_parameter: &[NotAParameter]) -> Vec<String> {
    let rows = gdd23_rows(gdd);
    let entries = entries(params_toml);
    let mut errors = Vec::new();

    let mut by_name: BTreeMap<&str, &Row> = BTreeMap::new();
    for row in &rows {
        if by_name.insert(&row.parameter, row).is_some() {
            // Check 1.
            errors.push(format!(
                "GDD.md line {}: two rows of §23 have the first cell `{}`",
                row.line, row.parameter
            ));
        }
    }

    let mut citing: BTreeMap<&str, Vec<&Entry>> = BTreeMap::new();
    // For each row: the parts of the value cell that are claimed, with the claimant.
    let mut claims: BTreeMap<&str, Vec<(Range<usize>, String)>> = BTreeMap::new();
    for (row_name, part, _) in not_a_parameter {
        let claimant = format!("the list NOT_A_PARAMETER (`{part}`)");
        match by_name.get(row_name).map(|row| (row, single_occurrence(&row.value, part))) {
            Some((row, Some(span))) => claims.entry(&row.parameter).or_default().push((span, claimant)),
            Some((row, None)) => errors.push(format!(
                "{claimant}: the text does not occur exactly once in the value cell `{}`",
                row.value
            )),
            None => errors.push(format!("{claimant}: §23 has no row with the first cell `{row_name}`")),
        }
    }

    for entry in &entries {
        let id = &entry.id;
        let cited = texts(entry, "gdd_rows");
        let status = text(entry, "status").unwrap_or("");
        for name in &cited {
            // Check 2.
            let Some(row) = by_name.get(name.as_str()) else {
                errors.push(format!("[{id}]: §23 has no row with the first cell `{name}`"));
                continue;
            };
            citing.entry(&row.parameter).or_default().push(entry);

            // Check 3.
            if text(entry, "gdd") != Some(row.section.as_str()) {
                errors.push(format!(
                    "[{id}]: gdd is `{}`, the row `{name}` cites `{}`",
                    text(entry, "gdd").unwrap_or(""),
                    row.section
                ));
            }
            // Check 4.
            match allowed_status(entry, &row.status) {
                Ok(allowed) if allowed.contains(&status) => {}
                Ok(_) => errors.push(format!(
                    "[{id}]: status is `{status}`, the row `{name}` has the status `{}`",
                    row.status
                )),
                Err(message) => errors.push(format!("[{id}]: row `{name}`: {message}")),
            }
            // Check 5.
            if row.value == "—" && !flag(entry, "value_missing") {
                errors.push(format!(
                    "[{id}]: the row `{name}` has no value, so the entry needs `value_missing = true`"
                ));
            }
            let anything_open = row.value == "—" || row.value.contains("open") || row.status.contains("open");
            if !anything_open && flag(entry, "value_missing") {
                errors.push(format!(
                    "[{id}]: `value_missing = true`, but the row `{name}` marks nothing as open"
                ));
            }
        }

        // Checks 6 and 7: the parts of the value cell that the entry claims.
        let value = text(entry, "value");
        let mut parts: Vec<String> = texts(entry, "gdd_results");
        match (value, text(entry, "gdd_text")) {
            (Some(_), Some(part)) => parts.push(part.to_string()),
            (Some(_), None) if !cited.is_empty() => {
                errors.push(format!("[{id}]: an entry with `value` and `gdd_rows` needs `gdd_text`"))
            }
            _ => {}
        }
        if parts.is_empty() {
            continue;
        }
        let row = match cited.as_slice() {
            [name] => by_name.get(name.as_str()),
            _ => {
                errors.push(format!("[{id}]: an entry with `gdd_text` or `gdd_results` must cite exactly one row"));
                None
            }
        };
        let Some(row) = row else {
            continue;
        };
        for part in &parts {
            let Some(span) = single_occurrence(&row.value, part) else {
                errors.push(format!(
                    "[{id}]: `{part}` does not occur exactly once in the value cell `{}` of the row `{}`",
                    row.value, row.parameter
                ));
                continue;
            };
            if let Some(value) = value {
                let stated: Vec<String> = numbers(&row.value)
                    .into_iter()
                    .filter(|(position, _)| span.contains(position))
                    .map(|(_, number)| number)
                    .collect();
                if stated != [value] {
                    errors.push(format!(
                        "[{id}]: value is `{value}`, and `gdd_text` (`{part}`) states {} in the row `{}`",
                        if stated.is_empty() { "no number".to_string() } else { stated.join(", ") },
                        row.parameter
                    ));
                }
            }
            claims.entry(&row.parameter).or_default().push((span, format!("[{id}]")));
        }
    }

    for row in &rows {
        let of_row = citing.get(row.parameter.as_str()).cloned().unwrap_or_default();
        // Check 1.
        if of_row.is_empty() {
            errors.push(format!(
                "GDD.md line {}: no entry of params.toml cites the row `{}`",
                row.line, row.parameter
            ));
            continue;
        }
        // Check 8: every number outside a formula is claimed exactly once.
        let formulas = formula_spans(&row.value);
        let of_claims = claims.get(row.parameter.as_str()).cloned().unwrap_or_default();
        for (position, number) in numbers(&row.value) {
            if formulas.iter().any(|span| span.contains(&position)) {
                continue;
            }
            let claimants: Vec<&str> = of_claims
                .iter()
                .filter(|(span, _)| span.contains(&position))
                .map(|(_, claimant)| claimant.as_str())
                .collect();
            if claimants.len() != 1 {
                errors.push(format!(
                    "GDD.md line {}: the row `{}` states the number {number} (`{}`), and {} it",
                    row.line,
                    row.parameter,
                    row.value,
                    if claimants.is_empty() {
                        "no entry and no line of NOT_A_PARAMETER claims".to_string()
                    } else {
                        format!("{} claim", claimants.join(" and "))
                    }
                ));
            }
        }
        // Check 9.
        if !formulas.is_empty() && !of_row.iter().any(|e| text(e, "formula").is_some()) {
            errors.push(format!(
                "GDD.md line {}: the row `{}` holds a formula, and no entry that cites it has the key `formula`",
                row.line, row.parameter
            ));
        }
    }
    errors
}

/// Every difference: the checks of the library on the form of the entries,
/// then the comparison with §23.
fn all_differences(
    gdd: &str,
    params_toml: &str,
    questions_md: &str,
    not_a_parameter: &[NotAParameter],
) -> Vec<String> {
    let files = [("questions.md".to_string(), questions_md.to_string())];
    let mut errors: Vec<String> = match spec_index::build_index(&files, params_toml, gdd) {
        Ok(_) => Vec::new(),
        Err(found) => found.iter().map(ToString::to_string).collect(),
    };
    errors.extend(differences(gdd, params_toml, not_a_parameter));
    errors
}

/// The differences of the files of the repository after `change` was
/// applied to the text of `spec/params.toml`. Panics if `change` changes
/// nothing, so a test cannot pass because its change no longer applies.
fn differences_after(change: impl Fn(&str) -> String) -> Vec<String> {
    let params = repo_file("spec/params.toml");
    let changed = change(&params);
    assert_ne!(params, changed, "the change did not change spec/params.toml");
    all_differences(&repo_file("GDD.md"), &changed, &repo_file("spec/questions.md"), NOT_A_PARAMETER)
}

/// Replaces the value of `key` in the entry `[id]` of `params` by `new`,
/// which is TOML text. Panics if the entry or the key does not exist.
fn set_key(params: &str, id: &str, key: &str, new: &str) -> String {
    let header = format!("[{id}]\n");
    let start = params.find(&header).unwrap_or_else(|| panic!("no entry [{id}]")) + header.len();
    let end = params[start..].find("\n[").map_or(params.len(), |end| start + end);
    let line_start = params[start..end]
        .match_indices('\n')
        .map(|(position, _)| start + position + 1)
        .chain([start])
        .find(|position| params[*position..].starts_with(&format!("{key} = ")))
        .unwrap_or_else(|| panic!("[{id}] has no key `{key}`"));
    let line_end = params[line_start..].find('\n').map_or(params.len(), |e| line_start + e);
    format!("{}{key} = {new}{}", &params[..line_start], &params[line_end..])
}

fn assert_reported(errors: &[String], wanted: &str) {
    assert!(errors.iter().any(|e| e.contains(wanted)), "`{wanted}` is not reported: {errors:#?}");
}

// PLAN.md Part 5.4: "A test compares every row of §23 with its entry, so the two cannot differ."
#[test]
fn every_row_of_gdd_23_has_an_entry_and_the_values_agree() {
    let gdd = repo_file("GDD.md");
    let rows = gdd23_rows(&gdd);
    assert!(!rows.is_empty(), "GDD.md: no table rows found under the heading `# 23.`");
    let errors = all_differences(
        &gdd,
        &repo_file("spec/params.toml"),
        &repo_file("spec/questions.md"),
        NOT_A_PARAMETER,
    );
    assert!(
        errors.is_empty(),
        "{} differences between GDD §23 and spec/params.toml:\n{}",
        errors.len(),
        errors.join("\n")
    );
}

// The seven changes of finding 15 of docs/tasks/PP0-02-review.md. Each
// passed the first version of this test and must fail now.

// Change 1. The review exchanged gate.open_time (1) and gate.close_time (3).
// Since the decision of 2026-12-09 (item WT-04) §23 has one row for the
// closing time, 3 s, and one for the opening time, "the closing time
// divided by 3". The change is made to the closing time, and then to the
// divisor, which is moved to the row of the closing time.
#[test]
fn mutation_1_gate_times_exchanged_fails() {
    let errors = differences_after(|p| set_key(p, "gate.close.time", "value", "\"1\""));
    assert_reported(&errors, "[gate.close.time]: value is `1`, and `gdd_text` (`3 s`) states 3");
    let errors = differences_after(|p| {
        let p = set_key(p, "gate.open.time_divisor", "gdd_rows", "['Gate closing time']");
        set_key(&p, "gate.open.time_divisor", "gdd_text", "'3 s'")
    });
    assert_reported(&errors, "states the number 3 (`3 s`), and [gate.close.time] and [gate.open.time_divisor] claim it");
    assert_reported(&errors, "states the number 3 (`the closing time divided by 3`), and no entry and no line of NOT_A_PARAMETER claims it");
}

// Change 2. Since the decision of 2026-12-09 (item TD-05) the hill speeds
// are 61.8% and 161.8%, in the row "Hill speed".
#[test]
fn mutation_2_uphill_and_downhill_exchanged_fails() {
    let errors = differences_after(|p| {
        let p = set_key(p, "unit.move.uphill_percent", "value", "\"161.8\"");
        set_key(&p, "unit.move.downhill_percent", "value", "\"61.8\"")
    });
    assert_reported(&errors, "[unit.move.uphill_percent]: value is `161.8`, and `gdd_text` (`about 61.8%`) states 61.8");
    assert_reported(&errors, "[unit.move.downhill_percent]: value is `61.8`, and `gdd_text` (`about 161.8%`) states 161.8");
}

// Change 3.
#[test]
fn mutation_3_flood_grace_and_damage_exchanged_fails() {
    let errors = differences_after(|p| {
        let p = set_key(p, "unit.flood.grace_time", "value", "\"10\"");
        set_key(&p, "unit.flood.damage_rate", "value", "\"7\"")
    });
    assert_reported(&errors, "[unit.flood.grace_time]: value is `10`");
    assert_reported(&errors, "[unit.flood.damage_rate]: value is `7`");
}

// Change 4. 0.4 is a number of the same cell, inside the formula.
#[test]
fn mutation_4_other_number_of_the_formula_fails() {
    let errors = differences_after(|p| set_key(p, "unit.range.base", "value", "\"0.4\""));
    assert_reported(&errors, "[unit.range.base]: value is `0.4`, and `gdd_text` (`4.6+`) states 4.6");
}

// Change 5. 1.2 is a number of the same cell, outside a formula.
#[test]
fn mutation_5_other_number_of_the_cell_fails() {
    let errors = differences_after(|p| set_key(p, "forest.research.clones_factor", "value", "\"1.2\""));
    assert_reported(&errors, "[forest.research.clones_factor]: value is `1.2`, and `gdd_text` (`clones 1.4`) states 1.4");
}

// Change 6.
#[test]
fn mutation_6_changed_unit_fails() {
    let errors = differences_after(|p| set_key(p, "tower.range.base", "unit", "\"furlongs\""));
    assert_reported(&errors, "[tower.range.base]: unit `furlongs` is not in the list of allowed units");
    // An allowed unit that does not fit the identifier fails too.
    let errors = differences_after(|p| set_key(p, "zone.unwalled.radius", "unit", "\"s\""));
    assert_reported(&errors, "[zone.unwalled.radius]: unit `s` does not fit the last part `radius`");
    let errors = differences_after(|p| set_key(p, "unit.move.uphill_percent", "unit", "\"none\""));
    assert_reported(&errors, "[unit.move.uphill_percent]: unit `none` does not fit the last part `uphill_percent`");
}

// Change 7. A table with a value and no other key.
#[test]
fn mutation_7_table_without_gdd_rows_fails() {
    let errors = differences_after(|p| format!("{p}\n[invented.number]\nvalue = \"42\"\n"));
    assert_reported(&errors, "[invented.number]: needs `gdd_rows` or `origin`");
    assert_reported(&errors, "[invented.number]: the key `unit` is missing");
    // The same with a well-formed identifier and every key but the origin.
    let errors = differences_after(|p| {
        format!("{p}\n[invented.number.amount]\nvalue = \"42\"\nunit = \"cells\"\nstatus = \"decided\"\ngdd = \"§4.3\"\n")
    });
    assert_eq!(errors, ["params.toml: [invented.number.amount]: needs `gdd_rows` or `origin`"]);
    // An origin that names no part of the plan and no decision.
    let errors = differences_after(|p| {
        format!("{p}\n[invented.number.amount]\nvalue = \"42\"\nunit = \"cells\"\nstatus = \"decided\"\ngdd = \"§4.3\"\norigin = \"a session\"\n")
    });
    assert_eq!(errors, ["params.toml: [invented.number.amount]: `origin` must start with `PLAN.md Part ` or `docs/decisions/`"]);
}

// Finding 16 of docs/tasks/PP0-02-review.md: the status of the three rows
// whose status cell holds more than one word.
#[test]
fn status_of_rows_with_a_mixed_status_cell_is_compared() {
    for (id, status) in [
        ("tower.build.cost", "provisional"),
        ("tower.build.cost_scale", "decided"),
        ("wall.build.cost_fraction", "decided"),
        ("wall.underground.depth_cost", "provisional"),
    ] {
        let errors = differences_after(|p| set_key(p, id, "status", &format!("\"{status}\"")));
        assert_reported(&errors, &format!("[{id}]: status is `{status}`"));
    }
}

// A value that two entries would claim, a number that an entry stops to
// claim, and an entry that cites a question that does not exist.
#[test]
fn claims_and_questions_are_checked() {
    let errors = differences_after(|p| set_key(p, "sight.spy.radius", "gdd_text", "'workers 5'"));
    assert_reported(&errors, "[sight.spy.radius]: value is `10`, and `gdd_text` (`workers 5`) states 5");
    assert_reported(&errors, "states the number 10 (");
    let errors = differences_after(|p| set_key(p, "ladder.reach.max", "gdd_results", "[]"));
    assert_reported(&errors, "the row `Ladder reach` states the number 13");
    let errors = differences_after(|p| set_key(p, "gate.close.time", "question", "\"Q-GEN-999\""));
    assert_reported(&errors, "[gate.close.time]: cited question Q-GEN-999 does not exist in questions.md");
    let errors = differences_after(|p| set_key(p, "glider.launch.time", "gdd", "\"§13.8\""));
    assert_reported(&errors, "[glider.launch.time]: gdd is `§13.8`, the row `Launch time` cites `§13.7`");
}

#[test]
fn numbers_are_read_from_cell_text() {
    let read = |text: &str| numbers(text).into_iter().map(|(_, n)| n).collect::<Vec<_>>();
    assert_eq!(read("15, from \u{2212}7 to +7"), ["15", "-7", "7"]);
    assert_eq!(read("1,400 per level"), ["1400"]);
    assert_eq!(read("one cube passed every 0.5 s"), ["0.5"]);
    assert_eq!(read("\\(S_0\\,2^d\\); \\(S_0\\) open"), ["2"]);
    assert_eq!(read("\\(e^{n-1}\\): 1×, 2.7×, 7.4×"), ["1", "1", "2.7", "7.4"]);
    assert_eq!(read("1 level per 90° turn"), ["1", "90"]);
    assert_eq!(read("workers 5, spies 10"), ["5", "10"]);
    assert_eq!(read("—"), Vec::<String>::new());
    assert_eq!(numbers("a 12, b 3"), [(2, "12".to_string()), (8, "3".to_string())]);
    assert_eq!(formula_spans("\\(6+h\\) cells, \\(n\\) soldiers"), [0..7, 15..20]);
    assert_eq!(single_occurrence("1 s and 3 s", "3 s"), Some(8..11));
    assert_eq!(single_occurrence("1 s and 3 s", " s"), None);
    assert_eq!(single_occurrence("1 s and 3 s", "5 s"), None);
}

const GDD_SAMPLE: &str = "# 5. WALLS\n\n## 5.8 Zone\n\n# 7. WATER\n\n## 7.6 Flooding\n\n# 23. PARAMETER TABLE\n\n| Parameter | Value | Status | Section |\n|---|---|---|---|\n| Unwalled zone radius | 5 cells | settled | §5.8 |\n| Swimming speed | — | open | §7.6 |\n| Flooded unit | 7 s without damage, then 10 hit points per second | settled | §7.6 |\n\n# 24. NEXT\n\n| Not a row | 9 | settled | §1 |\n";

const PARAMS_SAMPLE: &str = "[zone.unwalled.radius]\nvalue = \"5\"\nunit = \"cells\"\nstatus = \"decided\"\ngdd = \"§5.8\"\ngdd_rows = ['Unwalled zone radius']\ngdd_text = '5 cells'\n\n[unit.swim.speed]\nvalue_missing = true\nunit = \"cells per second\"\nstatus = \"provisional\"\ngdd = \"§7.6\"\ngdd_rows = ['Swimming speed']\n\n[unit.flood.grace_time]\nvalue = \"7\"\nunit = \"s\"\nstatus = \"decided\"\ngdd = \"§7.6\"\ngdd_rows = ['Flooded unit']\ngdd_text = '7 s'\n\n[unit.flood.damage_rate]\nvalue = \"10\"\nunit = \"hit points per second\"\nstatus = \"decided\"\ngdd = \"§7.6\"\ngdd_rows = ['Flooded unit']\ngdd_text = 'then 10'\n";

fn sample_differences(params: &str) -> Vec<String> {
    all_differences(GDD_SAMPLE, params, "", &[])
}

#[test]
fn matching_sample_has_no_difference() {
    assert_eq!(gdd23_rows(GDD_SAMPLE).len(), 3);
    assert_eq!(sample_differences(PARAMS_SAMPLE), Vec::<String>::new());
}

#[test]
fn row_without_entry_is_reported() {
    let params = PARAMS_SAMPLE.replace("'Swimming speed'", "'Unwalled zone radius'");
    assert_reported(&sample_differences(&params), "no entry of params.toml cites the row `Swimming speed`");
}

#[test]
fn different_value_is_reported() {
    let params = PARAMS_SAMPLE.replace("value = \"5\"", "value = \"6\"");
    assert_reported(&sample_differences(&params), "[zone.unwalled.radius]: value is `6`, and `gdd_text` (`5 cells`) states 5");
}

#[test]
fn number_that_no_entry_claims_is_reported() {
    let params = PARAMS_SAMPLE.replace("gdd_text = 'then 10'\n", "");
    let errors = sample_differences(&params);
    assert_reported(&errors, "[unit.flood.damage_rate]: an entry with `value` and `gdd_rows` needs `gdd_text`");
    assert_reported(&errors, "the row `Flooded unit` states the number 10");
    // The list NOT_A_PARAMETER can claim the number, with a reason.
    let errors = all_differences(GDD_SAMPLE, &params, "", &[("Flooded unit", "then 10", "a reason")]);
    assert_eq!(errors.len(), 1, "{errors:?}");
    let errors = all_differences(GDD_SAMPLE, PARAMS_SAMPLE, "", &[("Flooded unit", "then 10", "a reason")]);
    assert_reported(&errors, "the list NOT_A_PARAMETER (`then 10`) and [unit.flood.damage_rate] claim it");
    let errors = all_differences(GDD_SAMPLE, PARAMS_SAMPLE, "", &[("Flooded unit", "20", "a reason")]);
    assert_reported(&errors, "does not occur exactly once");
}

#[test]
fn different_status_section_and_invented_value_are_reported() {
    let params = PARAMS_SAMPLE
        .replacen("status = \"decided\"", "status = \"provisional\"", 1)
        .replacen("gdd = \"§7.6\"", "gdd = \"§5.8\"", 1)
        .replace("value_missing = true", "value = \"3\"\ngdd_text = '—'");
    let errors = sample_differences(&params);
    assert_reported(&errors, "[zone.unwalled.radius]: status is `provisional`");
    assert_reported(&errors, "[unit.swim.speed]: gdd is `§5.8`");
    assert_reported(&errors, "[unit.swim.speed]: the row `Swimming speed` has no value, so the entry needs `value_missing = true`");
    assert_reported(&errors, "[unit.swim.speed]: value is `3`, and `gdd_text` (`—`) states no number");
    let params = PARAMS_SAMPLE.replace("value = \"5\"\n", "value_missing = true\n").replace("gdd_text = '5 cells'\n", "");
    assert_reported(&sample_differences(&params), "marks nothing as open");
}

#[test]
fn unknown_row_and_unknown_status_cell_are_reported() {
    let params = PARAMS_SAMPLE.replace("'Swimming speed'", "'Swim speed'");
    assert_reported(&sample_differences(&params), "§23 has no row with the first cell `Swim speed`");
    let gdd = GDD_SAMPLE.replace("5 cells | settled", "5 cells | settled, more or less");
    assert_reported(
        &all_differences(&gdd, PARAMS_SAMPLE, "", &[]),
        "the status cell `settled, more or less` is not in the list MIXED_STATUS_CELLS",
    );
}

// Every entry of the repository has the form `system.subject.quantity`,
// and the file holds no entry outside the three kinds.
#[test]
fn entries_of_the_repository_are_counted() {
    let found = spec_index::parameters(&repo_file("spec/params.toml")).unwrap();
    let all = entries(&repo_file("spec/params.toml"));
    assert_eq!(found.len(), all.len(), "a table of params.toml is not an entry");
    for entry in &all {
        assert_eq!(entry.id.split('.').count(), 3, "[{}]", entry.id);
    }
}
