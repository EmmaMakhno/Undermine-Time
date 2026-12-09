//! The checks of `PLAN.md` Part 5.9 on the form of a rule file.
//! `spec/README.md` sections 4, 5.2 and 10 state each form; section 7 of
//! that file lists every case in which the program reports an error.
//!
//! | Check of Part 5.9 | Kind of [`CheckError`] |
//! |---|---|
//! | 1. Twelve sections in their order | `MissingSection`, `MalformedFile` (in `lib.rs`) |
//! | 2. Rules and coverage table | `Coverage` |
//! | 3. Every rule in a test | `RuleWithoutTest` |
//! | 4. Parameters cited and listed | `ParameterList` |
//! | 5. Mark "reversible" or "ledger" | `StateWithoutKind` |
//! | 6. Interactions | `Interaction`, `UnknownRule` (in `lib.rs`) |
//! | 7. Open wording and replaced words | `OpenWording`, `ReplacedWord` |
//! | 8. Numbers in a rule | `NumberInRule` |
//! | 9. Computed numbers | `ComputedNumber` |
//! | 10. Open question in a reviewed or accepted file | `OpenQuestion` |
//!
//! Every other difference from a form of `spec/README.md` section 10 is a
//! `MalformedFile`.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    decision_files, gdd_citations, heading, is_decimal_text, parameter_references, rule_citations, CalcOutputs,
    CheckError, ParameterKind, Rule, PARAM_MARKER, RULE_FILES, SECTIONS,
};

/// The words that leave a reading open (`PLAN.md` Part 5.8, condition 7).
/// `spec/README.md` section 11 holds the same list; a test compares the two.
pub const OPEN_WORDS: &[&str] = &[
    "about",
    "roughly",
    "approximately",
    "usually",
    "normally",
    "generally",
    "typically",
    "should",
    "may",
    "might",
    "and so on",
    "etc",
    "for example",
    "e.g",
    "quickly",
    "soon",
    "shortly",
    "eventually",
    "nearby",
    "close to",
    "as needed",
    "if needed",
    "if necessary",
    "if possible",
];

/// The numbers that may stand in a rule outside a parameter reference
/// (`spec/README.md` section 4).
pub const ALLOWED_NUMBERS: &[&str] = &["0", "1"];

/// The sentence that a section holds when it has nothing to state, by
/// position of the section in [`SECTIONS`] (`spec/README.md` section 10.10).
pub const EMPTY_SENTENCES: [Option<&str>; 12] = [
    None,
    None,
    Some("This file covers no sentence of the GDD."),
    Some("This file stores no value."),
    None,
    Some("This file uses no parameter."),
    Some("This file has no command and no event."),
    Some("This file has no interaction."),
    Some("This file has no test."),
    Some("This file has no question."),
    Some("This file makes no choice."),
    None,
];

const RULES: usize = 4;
const COVERAGE: usize = 2;
const STATE: usize = 3;
const PARAMETERS: usize = 5;
const COMMANDS: usize = 6;
const INTERACTIONS: usize = 7;
const TESTS: usize = 8;
const QUESTIONS: usize = 9;
const CHOICES: usize = 10;
const HISTORY: usize = 11;

const COVERAGE_COLUMNS: [&str; 3] = ["GDD section", "Sentence", "Stated by"];
const STATE_COLUMNS: [&str; 6] = ["Name", "Type", "Unit", "Range", "Start", "Kind"];
const INTERACTION_COLUMNS: [&str; 4] = ["Rule", "Kind", "Other rule", "State value"];
const CHOICE_COLUMNS: [&str; 3] = ["Choice", "Rule", "Why a player cannot see or use the difference"];

/// The four kinds of line of a test case.
const CASE_KEYS: [&str; 4] = ["Rules", "Start", "Action", "Expected"];

/// The three marks of a row of the coverage table.
const MARKS: [&str; 3] = ["Explanation:", "Other file:", "Question:"];

/// The kinds of an interaction, each with the kind that the other file writes.
const INTERACTION_KINDS: [(&str, &str); 4] = [
    ("reads", "is read by"),
    ("changes", "is changed by"),
    ("is read by", "reads"),
    ("is changed by", "changes"),
];

/// The text after a question identifier in section 10 that marks a file
/// as written for the recommended option of an open question.
pub const RECOMMENDED_MARK: &str = "(written for the recommended option)";

/// What the scan of one rule file keeps for the checks of this module.
pub struct RuleFile {
    pub name: String,
    /// Value of the header line `- Status:`.
    pub status: String,
    /// Value of the header line `- Version:`.
    pub version: String,
    /// The sections that the header line `- GDD sections:` cites.
    pub gdd_sections: Vec<String>,
    /// The lines of each section outside fenced code blocks, without the
    /// heading of the section: line number and text.
    pub sections: [Vec<(usize, String)>; 12],
    pub seen_sections: [bool; 12],
    /// The lines of the statements: position of the rule, line number, text.
    pub statements: Vec<(usize, usize, String)>,
    /// The `Question:` lines of the rules: position of the rule, line number, text.
    pub rule_questions: Vec<(usize, usize, String)>,
}

impl RuleFile {
    pub fn new(name: &str) -> Self {
        RuleFile {
            name: name.to_string(),
            status: String::new(),
            version: String::new(),
            gdd_sections: Vec::new(),
            sections: Default::default(),
            seen_sections: [false; 12],
            statements: Vec::new(),
            rule_questions: Vec::new(),
        }
    }

    /// Reads one line of the section "Header".
    pub fn read_header_line(&mut self, trimmed: &str) {
        if let Some(value) = trimmed.strip_prefix("- Status:") {
            self.status = value.trim().to_string();
        } else if let Some(value) = trimmed.strip_prefix("- Version:") {
            self.version = value.trim().to_string();
        } else if let Some(value) = trimmed.strip_prefix("- GDD sections:") {
            self.gdd_sections = gdd_citations(value);
        }
    }
}

/// The file code of a rule file: the text before the first hyphen of its
/// name. `F1-numbers-time-jobs.md` gives `F1`.
pub fn file_code(name: &str) -> &str {
    let stem = name.strip_suffix(".md").unwrap_or(name);
    stem.split_once('-').map_or(stem, |(code, _)| code)
}

/// The table "Chosen words" of `spec/glossary.md`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GlossaryWords {
    /// Each replaced word in small letters, with the word chosen for it.
    pub replaced: Vec<(String, String)>,
    /// Every chosen word, in small letters.
    pub chosen: Vec<String>,
}

/// Reads the table that follows the heading "Chosen words" of the
/// glossary. The second column holds the replaced words, separated by
/// commas. A replaced word that is followed by a condition in brackets,
/// such as "defeated (of a player)", is not read: the program cannot
/// decide the condition.
pub fn glossary_words(glossary_md: &str) -> GlossaryWords {
    let mut words = GlossaryWords::default();
    let mut inside = false;
    for line in glossary_md.lines() {
        if let Some((_, title)) = heading(line) {
            inside = title == "Chosen words";
            continue;
        }
        if !inside || !line.trim_start().starts_with('|') {
            continue;
        }
        let cells = split_row(line);
        if cells.len() < 2 || is_separator(&cells) || cells[0] == "Chosen word" {
            continue;
        }
        words.chosen.push(cells[0].to_lowercase());
        for word in cells[1].split(',') {
            let word = word.trim();
            if !word.is_empty() && !word.contains('(') {
                words.replaced.push((word.to_lowercase(), cells[0].clone()));
            }
        }
    }
    words
}

/// What the checks of this module need to know beside the rule files.
pub struct Context<'a> {
    pub parameters: &'a BTreeMap<String, ParameterKind>,
    /// Every question of `questions.md` with its status.
    pub question_statuses: &'a BTreeMap<String, String>,
    pub words: &'a GlossaryWords,
    pub calc: &'a CalcOutputs,
}

/// The cells of one table row.
fn split_row(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    let inner = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut escaped = false;
    for character in inner.chars() {
        if character == '|' && !escaped {
            cells.push(cell.trim().to_string());
            cell.clear();
        } else {
            cell.push(character);
        }
        escaped = character == '\\' && !escaped;
    }
    cells.push(cell.trim().to_string());
    cells
}

fn is_separator(cells: &[String]) -> bool {
    cells.iter().all(|c| !c.is_empty() && c.chars().all(|x| x == '-' || x == ':'))
}

fn malformed(file: &str, line: usize, message: String) -> CheckError {
    CheckError::MalformedFile {
        file: file.to_string(),
        line,
        message,
    }
}

/// True if a line of the section is exactly `sentence`.
fn has_sentence(lines: &[(usize, String)], sentence: &str) -> bool {
    lines.iter().any(|(_, line)| line.trim() == sentence)
}

/// The line number to report for a section without content.
fn first_line(lines: &[(usize, String)]) -> usize {
    lines.first().map_or(1, |(number, _)| *number)
}

/// Reads the table of a section. Returns `None` if the section has no
/// table row. Reports a first row that is not `columns` and a row with
/// another count of cells or with an empty cell; such rows are not returned.
fn read_table(
    file: &str,
    position: usize,
    lines: &[(usize, String)],
    columns: &[&str],
    errors: &mut Vec<CheckError>,
) -> Option<Vec<(usize, Vec<String>)>> {
    let mut rows: Vec<(usize, Vec<String>)> = lines
        .iter()
        .filter(|(_, line)| line.trim_start().starts_with('|'))
        .map(|(number, line)| (*number, split_row(line)))
        .collect();
    if rows.is_empty() {
        return None;
    }
    let (head_line, head) = rows.remove(0);
    if head != columns {
        errors.push(malformed(
            file,
            head_line,
            format!(
                "the table of the section `## {}` must have the columns {}",
                SECTIONS[position],
                columns.join(" | ")
            ),
        ));
        return Some(Vec::new());
    }
    let mut data = Vec::new();
    for (number, cells) in rows {
        if is_separator(&cells) {
            continue;
        }
        if cells.len() != columns.len() || cells.iter().any(String::is_empty) {
            errors.push(malformed(
                file,
                number,
                format!(
                    "a row of the section `## {}` needs {} cells, and none of them empty",
                    SECTIONS[position],
                    columns.len()
                ),
            ));
            continue;
        }
        data.push((number, cells));
    }
    Some(data)
}

/// Reports a section that has neither content nor its sentence, a section
/// that has both, and a section that holds its sentence and any other
/// text. "Content" is what the form of the section reads: a table row, a
/// block or a listed line.
fn check_empty_sentence(file: &RuleFile, position: usize, has_content: bool, errors: &mut Vec<CheckError>) {
    let Some(sentence) = EMPTY_SENTENCES[position] else {
        return;
    };
    let lines = &file.sections[position];
    let stated = has_sentence(lines, sentence);
    if !has_content && !stated {
        errors.push(malformed(
            &file.name,
            first_line(lines),
            format!(
                "the section `## {}` states nothing; a section that has nothing to state holds the sentence \"{sentence}\"",
                SECTIONS[position]
            ),
        ));
    } else if has_content && stated {
        errors.push(malformed(
            &file.name,
            first_line(lines),
            format!("the section `## {}` has content and the sentence \"{sentence}\"", SECTIONS[position]),
        ));
    } else if stated {
        let other = lines.iter().find(|(_, line)| !line.trim().is_empty() && line.trim() != sentence);
        if let Some((number, _)) = other {
            errors.push(malformed(
                &file.name,
                *number,
                format!(
                    "the section `## {}` holds the sentence \"{sentence}\" and other text; a section that holds its sentence holds nothing else",
                    SECTIONS[position]
                ),
            ));
        }
    }
}

/// Reports a heading inside a section that has none in its form
/// (`spec/README.md` section 2): every section except "Rules",
/// "Commands and events" and "Tests". In the last two, a heading of a
/// level other than 3 is reported. The scan of the file checks the
/// headings of the section "Rules".
fn check_headings(file: &RuleFile, errors: &mut Vec<CheckError>) {
    for (position, lines) in file.sections.iter().enumerate() {
        if position == RULES {
            continue;
        }
        let with_blocks = position == COMMANDS || position == TESTS;
        for (number, line) in lines {
            match heading(line) {
                Some((level, _)) if !(with_blocks && level == 3) => errors.push(malformed(
                    &file.name,
                    *number,
                    if with_blocks {
                        format!("the section `## {}` has headings of level 3 only", SECTIONS[position])
                    } else {
                        format!("the section `## {}` has no heading below its own", SECTIONS[position])
                    },
                )),
                _ => {}
            }
        }
    }
}

/// The question identifiers that the section "Questions for the owner"
/// of the file lists, in any form of line that starts with `- Q-`.
fn listed_questions(file: &RuleFile) -> BTreeSet<String> {
    file.sections[QUESTIONS]
        .iter()
        .filter_map(|(_, line)| line.trim().strip_prefix("- "))
        .map(|rest| unquoted(rest.split_whitespace().next().unwrap_or("")).to_string())
        .filter(|id| id.starts_with("Q-"))
        .collect()
}

/// True if `name` has the form of a name of a state value or of an
/// expected number: it starts with a small letter and holds small letters,
/// digits, underscores and dots.
fn is_value_name(name: &str) -> bool {
    name.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'.')
        && !name.ends_with('.')
}

fn unquoted(cell: &str) -> &str {
    cell.trim().trim_matches('`')
}

/// True if `cell` holds rule identifiers, commas, spaces and backticks only.
fn only_identifiers(cell: &str) -> bool {
    let mut rest = cell.to_string();
    for id in rule_citations(cell) {
        rest = rest.replace(&id, "");
    }
    rest.chars().all(|c| c == ',' || c == '`' || c.is_whitespace())
}

fn is_word_character(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

/// Finds `needle` in `text` as a whole word or phrase. Both are in small
/// letters. With `plural`, the needle followed by one "s" is found too.
/// Returns the byte ranges.
fn find_words(text: &str, needle: &str, plural: bool) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let needle_starts_word = needle.chars().next().is_some_and(is_word_character);
    let needle_ends_word = needle.chars().last().is_some_and(is_word_character);
    for (start, _) in text.match_indices(needle) {
        let mut end = start + needle.len();
        let before = text[..start].chars().last();
        if needle_starts_word && before.is_some_and(is_word_character) {
            continue;
        }
        let mut after = text[end..].chars();
        let mut next = after.next();
        if plural && next == Some('s') {
            end += 1;
            next = after.next();
        }
        if needle_ends_word && next.is_some_and(is_word_character) {
            continue;
        }
        found.push((start, end));
    }
    found
}

/// Replaces by spaces every part of `line` that holds digits and is not a
/// number of the rule: parameter references, rule identifiers, question
/// identifiers and citations of GDD sections.
fn without_references(line: &str) -> String {
    let mut bytes = line.as_bytes().to_vec();
    let mut blank = |start: usize, end: usize| {
        for byte in &mut bytes[start..end] {
            *byte = b' ';
        }
    };
    let extend = |start: usize, allowed: &dyn Fn(char) -> bool| -> usize {
        line[start..]
            .char_indices()
            .find(|(_, c)| !allowed(*c))
            .map_or(line.len(), |(offset, _)| start + offset)
    };
    for (start, _) in line.match_indices(PARAM_MARKER) {
        let end = extend(start + PARAM_MARKER.len(), &|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.'
        });
        blank(start, end);
    }
    for id in rule_citations(line) {
        for (start, _) in line.match_indices(&id) {
            blank(start, start + id.len());
        }
    }
    for (start, _) in line.match_indices("Q-") {
        if line[..start].chars().last().is_some_and(is_word_character) {
            continue;
        }
        let end = extend(start, &|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-');
        blank(start, end);
    }
    for (start, sign) in line.match_indices('§') {
        let end = extend(start + sign.len(), &|c| c.is_ascii_digit() || c == '.');
        blank(start, end);
    }
    String::from_utf8(bytes).unwrap_or_default()
}

/// Returns the numbers of a statement line: each run of digits, with
/// decimal points or commas between digits, that has no letter and no
/// underscore directly before it. `F1`, `step_3` and `L10N` hold no
/// number. A run that has letters, digits or underscores directly after
/// it is returned with them, as one text: `30s`, `2x`, `1e6`, `0x10`.
/// Such a text is a quantity with its unit or a number in another
/// notation, and it is never one of [`ALLOWED_NUMBERS`].
pub fn numbers_of_statement(line: &str) -> Vec<String> {
    let text = without_references(line);
    let characters: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < characters.len() {
        if !characters[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        while i < characters.len()
            && (characters[i].is_ascii_digit()
                || ((characters[i] == '.' || characters[i] == ',')
                    && characters.get(i + 1).is_some_and(char::is_ascii_digit)))
        {
            i += 1;
        }
        let part_of_name = |c: Option<&char>| c.is_some_and(|c| c.is_alphabetic() || *c == '_');
        let before = if start == 0 { None } else { characters.get(start - 1) };
        let touches_after = part_of_name(characters.get(i));
        while touches_after && i < characters.len() && (characters[i].is_alphanumeric() || characters[i] == '_') {
            i += 1;
        }
        if !part_of_name(before) {
            found.push(characters[start..i].iter().collect());
        }
    }
    found
}

/// One block of the section "Commands and events" or "Tests": the heading
/// and the list lines `- <Key>: <text>` below it.
struct Block {
    line: usize,
    title: String,
    /// Key, line number, text after the colon.
    items: Vec<(String, usize, String)>,
}

impl Block {
    fn item(&self, key: &str) -> Option<&(String, usize, String)> {
        self.items.iter().find(|(k, _, _)| k == key)
    }
}

/// Splits the lines of a section into the blocks under its headings of level 3.
fn blocks(lines: &[(usize, String)]) -> Vec<Block> {
    let mut found: Vec<Block> = Vec::new();
    for (number, line) in lines {
        match heading(line) {
            Some((3, title)) => found.push(Block {
                line: *number,
                title: title.to_string(),
                items: Vec::new(),
            }),
            Some(_) => {}
            None => {
                let item = line.strip_prefix("- ").and_then(|rest| rest.split_once(':'));
                if let (Some(block), Some((key, value))) = (found.last_mut(), item) {
                    block.items.push((key.trim().to_string(), *number, value.trim().to_string()));
                }
            }
        }
    }
    found
}

/// One expected number of a test case.
struct Expected {
    line: usize,
    case: String,
    name: String,
    number: String,
    computed: bool,
}

/// Reads the text after `- Expected:`: `<name> = <number> <unit>; <source>`.
/// The source is `GDD §<section>` or `computed <file code>.py`.
fn read_expected(text: &str, code: &str) -> Result<(String, String, bool), String> {
    let form = "the form is `- Expected: <name> = <number> <unit>; GDD §<section>` or `...; computed <file code>.py`";
    let (result, source) = text.split_once(';').ok_or_else(|| format!("an expected number names no source; {form}"))?;
    let (name, value) = result.split_once('=').ok_or_else(|| format!("an expected number has no `=`; {form}"))?;
    let name = unquoted(name);
    if !is_value_name(name) {
        return Err(format!(
            "\"{name}\" is not a name of an expected number: small letters, digits, underscores and dots"
        ));
    }
    if value.contains('=') {
        return Err(format!("an `Expected:` line states one number; \"{}\" holds a second `=`", value.trim()));
    }
    let number = value.split_whitespace().next().unwrap_or("");
    if !is_decimal_text(number) {
        return Err(format!("\"{number}\" is not a number in exact decimal text; {form}"));
    }
    let source = source.trim();
    if let Some(script) = source.strip_prefix("computed") {
        let wanted = format!("{code}.py");
        if unquoted(script) != wanted {
            return Err(format!("a computed number of this file names the script `{wanted}`; found \"{source}\""));
        }
        Ok((name.to_string(), number.to_string(), true))
    } else if gdd_citations(source).first().is_some_and(|section| !section.is_empty() && source == format!("GDD §{section}")) {
        Ok((name.to_string(), number.to_string(), false))
    } else {
        Err(format!("the source \"{source}\" is neither `GDD §<section>` nor `computed <file code>.py`"))
    }
}

/// Reads the output of a calculation script: one line
/// `case <number>: <name> = <number>` per computed number.
fn read_calc_output(output: &str) -> Result<BTreeMap<(String, String), String>, String> {
    let mut found = BTreeMap::new();
    for line in output.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let parsed = line
            .strip_prefix("case ")
            .and_then(|rest| rest.split_once(':'))
            .and_then(|(case, rest)| Some((case, rest.split_once('=')?)));
        let Some((case, (name, number))) = parsed else {
            return Err(format!(
                "the script printed the line \"{line}\"; the form is `case <number>: <name> = <number>`"
            ));
        };
        let key = (case.trim().to_string(), name.trim().to_string());
        if !is_decimal_text(number.trim()) {
            return Err(format!("the script printed \"{}\", which is not exact decimal text", number.trim()));
        }
        if found.insert(key, number.trim().to_string()).is_some() {
            return Err(format!("the script printed case {}: {} twice", case.trim(), name.trim()));
        }
    }
    Ok(found)
}

/// One row of the table of interactions.
struct InteractionRow {
    line: usize,
    rule: String,
    kind: usize,
    other: String,
    value: String,
}

/// Runs the checks of `PLAN.md` Part 5.9 on every rule file. `rules` holds
/// the rules of all files in the order of the scan; the positions of
/// [`RuleFile::statements`] refer to it.
pub fn check_rule_files(files: &[RuleFile], rules: &[Rule], context: &Context, errors: &mut Vec<CheckError>) {
    // The files that state each rule identifier.
    let mut files_of_rule: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for rule in rules {
        files_of_rule.entry(&rule.id).or_default().insert(&rule.file);
    }

    // Section 4 of every file: the names of the state values.
    let mut state_names: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    let mut first_owner: BTreeMap<String, &str> = BTreeMap::new();
    for file in files.iter().filter(|file| file.seen_sections[STATE]) {
        let rows = read_table(&file.name, STATE, &file.sections[STATE], &STATE_COLUMNS, errors);
        check_empty_sentence(file, STATE, rows.is_some(), errors);
        let names = state_names.entry(&file.name).or_default();
        for (line, cells) in rows.unwrap_or_default() {
            let name = unquoted(&cells[0]).to_string();
            if !is_value_name(&name) {
                errors.push(malformed(
                    &file.name,
                    line,
                    format!("\"{name}\" is not a name of a state value: small letters, digits, underscores and dots"),
                ));
            }
            if cells[5] != "reversible" && cells[5] != "ledger" {
                errors.push(CheckError::StateWithoutKind {
                    file: file.name.clone(),
                    line,
                    name: name.clone(),
                    found: cells[5].clone(),
                });
            }
            match first_owner.get(&name) {
                Some(owner) => errors.push(malformed(
                    &file.name,
                    line,
                    format!("the state value `{name}` is already listed in {owner}; one file lists a value"),
                )),
                None => {
                    first_owner.insert(name.clone(), &file.name);
                }
            }
            names.insert(name);
        }
    }

    // Section 8 of every file: the rows of the interactions.
    let mut interactions: BTreeMap<&str, Vec<InteractionRow>> = BTreeMap::new();
    for file in files.iter().filter(|file| file.seen_sections[INTERACTIONS]) {
        let rows = read_table(&file.name, INTERACTIONS, &file.sections[INTERACTIONS], &INTERACTION_COLUMNS, errors);
        check_empty_sentence(file, INTERACTIONS, rows.is_some(), errors);
        let list = interactions.entry(&file.name).or_default();
        for (line, cells) in rows.unwrap_or_default() {
            let Some(kind) = INTERACTION_KINDS.iter().position(|(kind, _)| *kind == cells[1]) else {
                errors.push(CheckError::Interaction {
                    file: file.name.clone(),
                    line,
                    message: format!(
                        "the kind \"{}\" is not one of reads, changes, is read by, is changed by",
                        cells[1]
                    ),
                });
                continue;
            };
            list.push(InteractionRow {
                line,
                rule: unquoted(&cells[0]).to_string(),
                kind,
                other: unquoted(&cells[2]).to_string(),
                value: unquoted(&cells[3]).to_string(),
            });
        }
    }

    for file in files {
        let own_rules: Vec<(usize, &Rule)> = rules
            .iter()
            .enumerate()
            .filter(|(_, rule)| rule.file == file.name)
            .collect();
        let own_ids: BTreeSet<&str> = own_rules.iter().map(|(_, rule)| rule.id.as_str()).collect();
        let active = |position: usize| rules[position].status == "active";
        let code = file_code(&file.name);

        if file.seen_sections[1] && file.sections[1].iter().all(|(_, line)| line.trim().is_empty()) {
            errors.push(malformed(&file.name, 1, "the section `## 2. Function` has no text".to_string()));
        }
        if file.seen_sections[COVERAGE] {
            check_coverage(file, &own_rules, &own_ids, &files_of_rule, context, errors);
        }
        if file.seen_sections[PARAMETERS] {
            check_parameters(file, &own_rules, context, errors);
        }
        if file.seen_sections[COMMANDS] {
            check_commands(file, errors);
        }
        if file.seen_sections[INTERACTIONS] {
            check_interactions(file, &own_ids, &files_of_rule, &interactions, &state_names, errors);
        }
        if file.seen_sections[TESTS] {
            check_tests(file, code, &own_rules, context, errors);
        }
        if file.seen_sections[QUESTIONS] {
            check_questions(file, code, rules, context, errors);
        }
        if file.seen_sections[CHOICES] {
            let rows = read_table(&file.name, CHOICES, &file.sections[CHOICES], &CHOICE_COLUMNS, errors);
            check_empty_sentence(file, CHOICES, rows.is_some(), errors);
            for (line, cells) in rows.unwrap_or_default() {
                let cited = rule_citations(&cells[1]);
                if cited.is_empty() || !only_identifiers(&cells[1]) || cited.iter().any(|id| !own_ids.contains(id.as_str())) {
                    errors.push(malformed(
                        &file.name,
                        line,
                        "the cell \"Rule\" of a choice holds the identifiers of rules of this file, and nothing else"
                            .to_string(),
                    ));
                }
            }
        }
        if file.seen_sections[HISTORY] {
            check_history(file, errors);
        }
        check_headings(file, errors);

        // Checks 7 and 8: the statements of the active rules. The lines of
        // one statement are joined with one space for the search of words,
        // so that a phrase of several words is found across a line break.
        // The error names the line on which the word or phrase starts.
        let mut index = 0;
        while index < file.statements.len() {
            let position = file.statements[index].0;
            let mut end = index;
            while end < file.statements.len() && file.statements[end].0 == position {
                end += 1;
            }
            let lines = &file.statements[index..end];
            index = end;
            if !active(position) {
                continue;
            }
            let id = &rules[position].id;
            let mut joined = String::new();
            // Byte offset in `joined` at which each line starts.
            let mut starts: Vec<usize> = Vec::new();
            for (_, _, text) in lines {
                if !joined.is_empty() {
                    joined.push(' ');
                }
                starts.push(joined.len());
                joined.push_str(&text.to_lowercase());
            }
            // Position in `lines` of the line that holds the byte `offset`.
            let line_of = |offset: usize| starts.iter().rposition(|start| *start <= offset).unwrap_or(0);
            let mut open_words: Vec<Vec<&str>> = vec![Vec::new(); lines.len()];
            for word in OPEN_WORDS {
                for (start, _) in find_words(&joined, word, false) {
                    let found = &mut open_words[line_of(start)];
                    if !found.contains(word) {
                        found.push(word);
                    }
                }
            }
            let mut replaced_words: Vec<Vec<(&str, &str)>> = vec![Vec::new(); lines.len()];
            for (word, chosen) in &context.words.replaced {
                // An occurrence inside a chosen word is that chosen word:
                // "alert" inside "attack alert".
                let inside_chosen: Vec<(usize, usize)> = context
                    .words
                    .chosen
                    .iter()
                    .filter(|c| c.len() > word.len() && c.contains(word.as_str()))
                    .flat_map(|c| find_words(&joined, c, true))
                    .collect();
                for (start, end) in find_words(&joined, word, true) {
                    if inside_chosen.iter().any(|(s, e)| *s <= start && end <= *e) {
                        continue;
                    }
                    let found = &mut replaced_words[line_of(start)];
                    if !found.contains(&(word.as_str(), chosen.as_str())) {
                        found.push((word, chosen));
                    }
                }
            }
            for (at, (_, line, text)) in lines.iter().enumerate() {
                for word in &open_words[at] {
                    errors.push(CheckError::OpenWording {
                        id: id.clone(),
                        file: file.name.clone(),
                        line: *line,
                        word: (*word).to_string(),
                    });
                }
                for (word, chosen) in &replaced_words[at] {
                    errors.push(CheckError::ReplacedWord {
                        id: id.clone(),
                        file: file.name.clone(),
                        line: *line,
                        word: (*word).to_string(),
                        chosen: (*chosen).to_string(),
                    });
                }
                for number in numbers_of_statement(text) {
                    if !ALLOWED_NUMBERS.contains(&number.as_str()) {
                        errors.push(CheckError::NumberInRule {
                            id: id.clone(),
                            file: file.name.clone(),
                            line: *line,
                            number,
                        });
                    }
                }
            }
        }
    }
}

/// Check 2 of Part 5.9, and the form of the coverage table.
fn check_coverage(
    file: &RuleFile,
    own_rules: &[(usize, &Rule)],
    own_ids: &BTreeSet<&str>,
    files_of_rule: &BTreeMap<&str, BTreeSet<&str>>,
    context: &Context,
    errors: &mut Vec<CheckError>,
) {
    let mut fail = |line: usize, message: String| {
        errors.push(CheckError::Coverage {
            file: file.name.clone(),
            line,
            message,
        })
    };
    let mut table_errors = Vec::new();
    let rows = read_table(&file.name, COVERAGE, &file.sections[COVERAGE], &COVERAGE_COLUMNS, &mut table_errors);
    let mut covered: BTreeSet<String> = BTreeSet::new();
    let listed = listed_questions(file);
    for (line, cells) in rows.iter().flatten() {
        let cited_sections = gdd_citations(&cells[0]);
        let section_ok = cells[0].starts_with('§') && cited_sections.len() == 1 && cells[0] == format!("§{}", cited_sections[0]);
        if !section_ok {
            fail(*line, format!("the cell \"GDD section\" holds \"{}\"; it must hold one section, written as §<number>", cells[0]));
        } else if !file
            .gdd_sections
            .iter()
            .any(|own| cited_sections[0] == *own || cited_sections[0].starts_with(&format!("{own}.")))
        {
            fail(
                *line,
                format!("§{} is not a section of the header line `- GDD sections:`, and no part of one", cited_sections[0]),
            );
        }
        let stated_by = cells[2].as_str();
        if let Some(mark) = MARKS.iter().find(|mark| stated_by.starts_with(**mark)) {
            let reason = stated_by[mark.len()..].trim();
            match *mark {
                "Explanation:" if reason.is_empty() => {
                    fail(*line, "the mark \"Explanation:\" needs a reason".to_string())
                }
                "Other file:" => {
                    // Every word of the reason that ends with `.md`.
                    let named: Vec<&str> = reason
                        .split_whitespace()
                        .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()))
                        .filter(|word| word.ends_with(".md"))
                        .collect();
                    if named.is_empty() {
                        fail(*line, "the mark \"Other file:\" names the rule file, for example `W2-water.md`".to_string());
                    }
                    for name in named {
                        if name == file.name {
                            fail(*line, format!("the mark \"Other file:\" names {name}, which is this file"));
                        } else if !RULE_FILES.contains(&name) {
                            fail(*line, format!("the mark \"Other file:\" names {name}, which is not a rule file of PLAN.md Part 5.5"));
                        }
                    }
                }
                "Question:" => {
                    let question = unquoted(reason.split_whitespace().next().unwrap_or(""));
                    if !context.question_statuses.contains_key(question) {
                        fail(*line, format!("the mark \"Question:\" cites \"{question}\", which is not a question of questions.md"));
                    } else if file.seen_sections[QUESTIONS] && !listed.contains(question) {
                        fail(
                            *line,
                            format!("the mark \"Question:\" cites {question}, and the section `## 10. Questions for the owner` does not list it"),
                        );
                    }
                }
                _ => {}
            }
            continue;
        }
        let cited = rule_citations(stated_by);
        if cited.is_empty() || !only_identifiers(stated_by) {
            fail(
                *line,
                format!(
                    "the cell \"Stated by\" holds \"{stated_by}\"; it must hold rule identifiers, or start with one of the marks {}",
                    MARKS.join(", ")
                ),
            );
        }
        for id in cited {
            // A rule that does not exist is reported as a citation (case 12).
            if !own_ids.contains(id.as_str()) && files_of_rule.contains_key(id.as_str()) {
                fail(*line, format!("{id} is a rule of another file; such a row carries the mark \"Other file:\""));
            }
            covered.insert(id);
        }
    }
    for (_, rule) in own_rules {
        let exempt = rule.status != "active" || !decision_files(&rule.origin).is_empty();
        if !exempt && !covered.contains(&rule.id) {
            fail(
                rule.line,
                format!("rule {} stands in no row of the coverage table, and its origin is not an owner decision", rule.id),
            );
        }
    }
    errors.extend(table_errors);
    check_empty_sentence(file, COVERAGE, rows.is_some(), errors);
}

/// Check 4 of Part 5.9, and the form of the section "Parameters".
fn check_parameters(file: &RuleFile, own_rules: &[(usize, &Rule)], context: &Context, errors: &mut Vec<CheckError>) {
    let mut fail = |line: usize, message: String| {
        errors.push(CheckError::ParameterList {
            file: file.name.clone(),
            line,
            message,
        })
    };
    let sentence = EMPTY_SENTENCES[PARAMETERS].unwrap_or_default();
    let mut listed: BTreeMap<String, usize> = BTreeMap::new();
    for (line, text) in &file.sections[PARAMETERS] {
        let trimmed = text.trim();
        if trimmed.is_empty() || trimmed == sentence {
            continue;
        }
        let references = parameter_references(trimmed);
        if references.len() != 1 || trimmed != format!("- {PARAM_MARKER}{}", references[0]) {
            fail(*line, format!("the line \"{trimmed}\" does not have the form `- param:<identifier>`"));
            continue;
        }
        if listed.insert(references[0].clone(), *line).is_some() {
            fail(*line, format!("the parameter {} is listed twice", references[0]));
        }
    }
    let mut cited: BTreeMap<&str, &Rule> = BTreeMap::new();
    for (_, rule) in own_rules.iter().filter(|(_, rule)| rule.status == "active") {
        for param in &rule.params {
            cited.entry(param).or_insert(rule);
        }
    }
    for (param, rule) in &cited {
        // A parameter that params.toml lacks is reported as case 11.
        if !listed.contains_key(*param) && context.parameters.contains_key(*param) {
            fail(rule.line, format!("rule {} cites {param}, and the section `## 6. Parameters` does not list it", rule.id));
        }
    }
    for (param, line) in &listed {
        if !cited.contains_key(param.as_str()) {
            fail(*line, format!("{param} is listed, and no active rule of the file cites it"));
        }
    }
    check_empty_sentence(file, PARAMETERS, !listed.is_empty(), errors);
}

/// The form of the section "Commands and events".
fn check_commands(file: &RuleFile, errors: &mut Vec<CheckError>) {
    let found = blocks(&file.sections[COMMANDS]);
    check_empty_sentence(file, COMMANDS, !found.is_empty(), errors);
    for block in found {
        let (kind, keys, rule_key): (&str, &[&str], &str) = if block.title.starts_with("Command: ") {
            ("command", &["Given by", "Arguments", "Rejected by"], "Rejected by")
        } else if block.title.starts_with("Event: ") {
            ("event", &["Reported to", "Content", "Reported by"], "Reported by")
        } else {
            errors.push(malformed(
                &file.name,
                block.line,
                format!("the heading \"{}\" must start with `Command: ` or `Event: `", block.title),
            ));
            continue;
        };
        for key in keys {
            match block.item(key) {
                None => errors.push(malformed(&file.name, block.line, format!("the {kind} has no line `- {key}:`"))),
                Some((_, line, text)) if text.is_empty() => {
                    errors.push(malformed(&file.name, *line, format!("the line `- {key}:` is empty")))
                }
                Some((_, line, text)) if *key == rule_key && rule_citations(text).is_empty() => errors.push(malformed(
                    &file.name,
                    *line,
                    format!("the line `- {key}:` of a {kind} cites a rule identifier"),
                )),
                Some(_) => {}
            }
        }
    }
}

/// Check 6 of Part 5.9.
fn check_interactions(
    file: &RuleFile,
    own_ids: &BTreeSet<&str>,
    files_of_rule: &BTreeMap<&str, BTreeSet<&str>>,
    interactions: &BTreeMap<&str, Vec<InteractionRow>>,
    state_names: &BTreeMap<&str, BTreeSet<String>>,
    errors: &mut Vec<CheckError>,
) {
    let mut fail = |line: usize, message: String| {
        errors.push(CheckError::Interaction {
            file: file.name.clone(),
            line,
            message,
        })
    };
    let lists = |name: &str, value: &str| state_names.get(name).is_some_and(|names| names.contains(value));
    for row in interactions.get(file.name.as_str()).into_iter().flatten() {
        let (kind, inverse) = INTERACTION_KINDS[row.kind];
        if !own_ids.contains(row.rule.as_str()) {
            fail(row.line, format!("the cell \"Rule\" holds \"{}\", which is not a rule of this file", row.rule));
        }
        if own_ids.contains(row.other.as_str()) {
            fail(row.line, format!("the cell \"Other rule\" holds {}, a rule of this file", row.other));
            continue;
        }
        // A rule that does not exist is reported as a citation (case 12).
        let Some(other_files) = files_of_rule.get(row.other.as_str()) else {
            if rule_citations(&row.other).len() != 1 {
                fail(row.line, format!("the cell \"Other rule\" holds \"{}\", which is not one rule identifier", row.other));
            }
            continue;
        };
        // The value belongs to the file whose rule is read or changed.
        let this_file_owns = kind.starts_with("is ");
        for other_file in other_files {
            let owner = if this_file_owns { file.name.as_str() } else { other_file };
            if !lists(owner, &row.value) {
                fail(
                    row.line,
                    format!("the state value `{}` is not listed in the section `## 4. State` of {owner}", row.value),
                );
            }
            let mirrored = interactions.get(other_file).into_iter().flatten().any(|other| {
                other.rule == row.other
                    && INTERACTION_KINDS[other.kind].0 == inverse
                    && other.other == row.rule
                    && other.value == row.value
            });
            if !mirrored {
                fail(
                    row.line,
                    format!(
                        "{other_file} does not list the same interaction from its side: | {} | {inverse} | {} | {} |",
                        row.other, row.rule, row.value
                    ),
                );
            }
        }
    }
}

/// Checks 3 and 9 of Part 5.9, and the form of a test case.
fn check_tests(
    file: &RuleFile,
    code: &str,
    own_rules: &[(usize, &Rule)],
    context: &Context,
    errors: &mut Vec<CheckError>,
) {
    let found = blocks(&file.sections[TESTS]);
    check_empty_sentence(file, TESTS, !found.is_empty(), errors);
    // Every line of a case is one of the four kinds of line. Another line
    // would not be read, so a number in it would not be checked.
    let mut in_case = false;
    for (line, text) in &file.sections[TESTS] {
        if heading(text).is_some() {
            in_case = true;
            continue;
        }
        let one_of_four = text
            .strip_prefix("- ")
            .and_then(|rest| rest.split_once(':'))
            .is_some_and(|(key, _)| CASE_KEYS.contains(&key));
        if in_case && !text.trim().is_empty() && !one_of_four {
            errors.push(malformed(
                &file.name,
                *line,
                format!(
                    "the line \"{}\" stands in a test case and is not one of its four kinds of line: `- Rules:`, `- Start:`, `- Action:`, `- Expected:`, each from the first column",
                    text.trim()
                ),
            ));
        }
    }
    let mut tested: BTreeSet<String> = BTreeSet::new();
    let mut case_numbers: BTreeSet<String> = BTreeSet::new();
    let mut computed: Vec<Expected> = Vec::new();
    for block in &found {
        let number = block
            .title
            .strip_prefix("Case ")
            .and_then(|rest| rest.split_once(':'))
            .map(|(number, _)| number.trim())
            .filter(|number| number.parse::<u32>().is_ok_and(|n| n >= 1 && n.to_string() == *number));
        let Some(number) = number else {
            errors.push(malformed(
                &file.name,
                block.line,
                format!("the heading \"{}\" does not have the form `Case <whole number from 1>: <title>`", block.title),
            ));
            continue;
        };
        if !case_numbers.insert(number.to_string()) {
            errors.push(malformed(&file.name, block.line, format!("the case number {number} stands twice")));
        }
        for key in CASE_KEYS {
            match block.item(key) {
                None => errors.push(malformed(&file.name, block.line, format!("case {number} has no line `- {key}:`"))),
                Some((_, line, text)) if text.is_empty() => {
                    errors.push(malformed(&file.name, *line, format!("the line `- {key}:` of case {number} is empty")))
                }
                Some(_) => {}
            }
        }
        for (key, line, text) in &block.items {
            match key.as_str() {
                "Rules" => {
                    let cited = rule_citations(text);
                    if cited.is_empty() && !text.is_empty() {
                        errors.push(malformed(&file.name, *line, format!("the line `- Rules:` of case {number} cites no rule identifier")));
                    }
                    tested.extend(cited);
                }
                "Expected" if !text.is_empty() => match read_expected(text, code) {
                    Ok((name, value, is_computed)) => {
                        if is_computed {
                            computed.push(Expected {
                                line: *line,
                                case: number.to_string(),
                                name,
                                number: value,
                                computed: is_computed,
                            });
                        }
                    }
                    Err(message) => errors.push(malformed(&file.name, *line, message)),
                },
                _ => {}
            }
        }
    }
    for (_, rule) in own_rules {
        if rule.status == "active" && !tested.contains(&rule.id) {
            errors.push(CheckError::RuleWithoutTest {
                id: rule.id.clone(),
                file: file.name.clone(),
                line: rule.line,
            });
        }
    }

    // Check 9: the computed numbers against the output of the script.
    let mut fail = |line: usize, message: String| {
        errors.push(CheckError::ComputedNumber {
            file: file.name.clone(),
            line,
            message,
        })
    };
    let Some(first) = computed.iter().find(|expected| expected.computed) else {
        return;
    };
    let output = match context.calc.get(code) {
        None => {
            fail(first.line, format!("the file has computed numbers, and the script calc/{code}.py does not exist"));
            return;
        }
        Some(Err(reason)) => {
            fail(first.line, format!("the script calc/{code}.py gave no output: {reason}"));
            return;
        }
        Some(Ok(output)) => match read_calc_output(output) {
            Ok(output) => output,
            Err(reason) => {
                fail(first.line, format!("calc/{code}.py: {reason}"));
                return;
            }
        },
    };
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    for expected in &computed {
        let key = (expected.case.clone(), expected.name.clone());
        if !seen.insert(key.clone()) {
            fail(expected.line, format!("case {} states {} twice", expected.case, expected.name));
        }
        match output.get(&key) {
            None => fail(
                expected.line,
                format!("calc/{code}.py printed no line `case {}: {} = ...`", expected.case, expected.name),
            ),
            Some(number) if *number != expected.number => fail(
                expected.line,
                format!(
                    "case {}: {} is {} in the file, and calc/{code}.py computes {number}",
                    expected.case, expected.name, expected.number
                ),
            ),
            Some(_) => {}
        }
    }
}

/// Check 10 of Part 5.9, and the form of the section "Questions for the owner".
fn check_questions(file: &RuleFile, code: &str, rules: &[Rule], context: &Context, errors: &mut Vec<CheckError>) {
    // Identifier -> line and whether the line carries the mark.
    let mut listed: BTreeMap<String, (usize, bool)> = BTreeMap::new();
    for (line, text) in &file.sections[QUESTIONS] {
        let Some(rest) = text.trim().strip_prefix("- ") else {
            continue;
        };
        let (id, tail) = rest.split_once(' ').unwrap_or((rest, ""));
        let id = unquoted(id);
        let tail = tail.trim();
        if !id.starts_with("Q-") || !(tail.is_empty() || tail == RECOMMENDED_MARK) {
            errors.push(malformed(
                &file.name,
                *line,
                format!("the line \"{}\" does not have the form `- <question identifier>` or `- <question identifier> {RECOMMENDED_MARK}`", text.trim()),
            ));
            continue;
        }
        if !context.question_statuses.contains_key(id) {
            errors.push(malformed(&file.name, *line, format!("cited question {id} does not exist in questions.md")));
            continue;
        }
        listed.insert(id.to_string(), (*line, tail == RECOMMENDED_MARK));
    }
    check_empty_sentence(file, QUESTIONS, !listed.is_empty(), errors);

    let own_prefix = format!("Q-{code}-");
    for id in context.question_statuses.keys().filter(|id| id.starts_with(&own_prefix)) {
        if !listed.contains_key(id) {
            errors.push(malformed(
                &file.name,
                first_line(&file.sections[QUESTIONS]),
                format!("questions.md holds {id}, and the section `## 10. Questions for the owner` does not list it"),
            ));
        }
    }
    let answered = |id: &str| context.question_statuses.get(id).is_some_and(|status| status == "answered");
    for (position, line, text) in &file.rule_questions {
        let id = unquoted(text);
        let rule = &rules[*position].id;
        if !context.question_statuses.contains_key(id) {
            errors.push(malformed(&file.name, *line, format!("rule {rule}: cited question {id} does not exist in questions.md")));
        } else if answered(id) {
            errors.push(malformed(
                &file.name,
                *line,
                format!("rule {rule} is marked with {id}, and the question is answered; remove the line `Question:`"),
            ));
        } else if !listed.contains_key(id) {
            errors.push(malformed(
                &file.name,
                *line,
                format!("rule {rule} is marked with {id}, and the section `## 10. Questions for the owner` does not list it"),
            ));
        }
    }
    for (id, (line, marked)) in &listed {
        let mut open = |message: &str| {
            errors.push(CheckError::OpenQuestion {
                file: file.name.clone(),
                line: *line,
                question: id.clone(),
                message: message.to_string(),
            })
        };
        if answered(id) {
            if *marked {
                errors.push(malformed(
                    &file.name,
                    *line,
                    format!("{id} is answered; remove the text {RECOMMENDED_MARK}"),
                ));
            }
        } else if file.status == "accepted" {
            open("the file has the status accepted, and the question is not answered");
        } else if file.status == "reviewed" && !*marked {
            open("the file has the status reviewed, the question is not answered, and the file is not marked as written for the recommended option");
        }
    }
}

/// The form of the section "Change history".
fn check_history(file: &RuleFile, errors: &mut Vec<CheckError>) {
    let mut versions = Vec::new();
    for (line, text) in &file.sections[HISTORY] {
        let Some(rest) = text.trim().strip_prefix("- ") else {
            continue;
        };
        let parsed = rest.strip_prefix("Version ").and_then(|rest| {
            let (head, what) = rest.split_once(':')?;
            let (version, date) = head.split_once(',')?;
            let date = date.trim();
            let date_ok = date.len() == 10
                && date.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
            (date_ok && !what.trim().is_empty()).then(|| version.trim().to_string())
        });
        match parsed {
            Some(version) => versions.push(version),
            None => errors.push(malformed(
                &file.name,
                *line,
                format!("the line \"{}\" does not have the form `- Version <number>, <YYYY-MM-DD>: <what changed>`", text.trim()),
            )),
        }
    }
    if !file.version.is_empty() && !versions.contains(&file.version) {
        errors.push(malformed(
            &file.name,
            first_line(&file.sections[HISTORY]),
            format!("the section `## 12. Change history` has no line for version {} of the header", file.version),
        ));
    }
}
