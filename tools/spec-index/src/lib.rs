//! `spec-index` reads the files of `spec/` and `GDD.md`, checks them, and
//! produces the text of `spec/index.md`.
//!
//! The formats this program reads are stated in `spec/README.md`. Section 7
//! of that file lists every case in which the program reports an error.
//! Each case is one kind of [`CheckError`]. The cases of `PLAN.md` Part 5.3
//! are implemented as follows:
//!
//! - duplicate identifier: [`CheckError::DuplicateIdentifier`];
//! - citation of an identifier that does not exist: [`CheckError::UnknownRule`];
//! - parameter that is used and not defined: [`CheckError::UndefinedParameter`];
//! - cited GDD section that does not exist: [`CheckError::UnknownGddSection`];
//! - rule of a built system without a test, and parameter that is defined
//!   and not used: not implemented. They need tests and source code to
//!   exist (`spec/README.md` section 9).
//!
//! The ten checks of `PLAN.md` Part 5.9 are implemented in the module
//! [`forms`]. Its documentation names the kind of [`CheckError`] of each.
//!
//! A parameter is an entry of `spec/params.toml` with a value, with
//! `value_missing = true` or with `formula_only = true`. A rule file may
//! refer to all three kinds.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

/// Files of `spec/` that are not rule files. The program reads no rule
/// from them.
pub const NON_RULE_FILES: [&str; 7] = [
    "README.md",
    "glossary.md",
    "index.md",
    "questions.md",
    "changes.md",
    "tests.md",
    "first-playable.md",
];

/// Files of `spec/` that are not rule files and that cite rules and
/// parameters. The program checks their citations.
pub const CITING_FILES: [&str; 2] = ["tests.md", "first-playable.md"];

/// The file of `spec/` that holds the questions for the owner.
pub const QUESTIONS_FILE: &str = "questions.md";

/// The file of `spec/` that holds the table of chosen words.
pub const GLOSSARY_FILE: &str = "glossary.md";

/// The twelve level-2 headings of a rule file, in their order
/// (`PLAN.md` Part 5.2, `spec/README.md` section 2).
pub const SECTIONS: [&str; 12] = [
    "1. Header",
    "2. Function",
    "3. Coverage of the GDD",
    "4. State",
    "5. Rules",
    "6. Parameters",
    "7. Commands and events",
    "8. Interactions",
    "9. Tests",
    "10. Questions for the owner",
    "11. Choices of the specification",
    "12. Change history",
];

/// Position of the section "Rules" in [`SECTIONS`].
const RULES_SECTION: usize = 4;

/// The five lines of the header of a rule file.
const HEADER_KEYS: [&str; 5] = ["Systems", "GDD sections", "Needs", "Status", "Version"];

/// The values of "Status" in the header of a rule file.
const FILE_STATUSES: [&str; 3] = ["draft", "reviewed", "accepted"];

/// The system identifiers of `PLAN.md` Part 5.5. A rule identifier starts
/// with one of them.
pub const SYSTEMS: &[&str] = &[
    "A-ACCESS", "A-BALANCE", "A-CI", "A-COMP", "A-L10N", "A-REPLAY", "A-SAVE", "A-TELEM",
    "A-TUTOR", "E-FARM", "E-FOREST", "E-MARKET", "E-MINE", "E-POP", "E-RECYCLE", "E-RES",
    "F-FIX", "F-JOBS", "F-PARAM", "F-SETUP", "F-SNAP", "F-STATE", "F-TICK", "G-AA", "G-BUILD",
    "G-FLIGHT", "N-BRIDGE", "N-FFI", "N-NET", "N-ONLINE", "N-PROTO", "N-SERVER", "N-VIEW",
    "P-COMBINE", "P-PROD", "P-RESEARCH", "S-BUILD", "S-GATE", "S-HP", "S-TOWER", "S-UNDER",
    "S-WALL", "S-ZONE", "T-CRYSTAL", "T-REWIND", "T-WORM", "U-ALERT", "U-AUTO", "U-BRUTE",
    "U-COMBAT", "U-HEAL", "U-INTEL", "U-MERGE", "U-MOVE", "U-MUTANT", "U-SIGHT", "U-UNIT",
    "U-WORK", "V-AUDIO", "V-BUILD", "V-CAMERA", "V-DRAW", "V-FX", "V-HUD", "V-MENU",
    "V-ORDERS", "V-TERRAIN", "V-UNITS", "V-VIEWS", "W-CHANNEL", "W-FLOOD", "W-MAPGEN",
    "W-SLUICE", "W-SOIL", "W-SUPPORT", "W-TERRAIN", "W-WATER", "X-DIG", "X-SPOIL", "X-TUNNEL",
    "Y-BCONV", "Y-BOMB", "Y-CONVERT", "Y-CRYSTAL", "Y-DETECT", "Y-MEDIC", "Y-SABOTAGE", "Y-SPY",
];

/// The 57 rule files of `PLAN.md` Part 5.5, in the order of that table.
/// A test compares the list with `PLAN.md`.
pub const RULE_FILES: [&str; 57] = [
    "F1-numbers-time-jobs.md",
    "F2-state-snapshots.md",
    "A1-automated-build.md",
    "F3-parameters-match-setup.md",
    "N1-protocol-server-bridge.md",
    "W1-terrain.md",
    "U1-units.md",
    "V7-menus-setup-screen.md",
    "A6-statistics-crash-reports.md",
    "W2-water.md",
    "U2-movement.md",
    "E1-resources.md",
    "V2-terrain-water-drawing.md",
    "W3-channels.md",
    "U4-combat.md",
    "U3-workers-unit-behaviour.md",
    "S1-buildings.md",
    "X1-digging-tunnels.md",
    "W4-soil.md",
    "S2-towers.md",
    "E2-farming.md",
    "E3-forestry.md",
    "E5-market.md",
    "V3-units-buildings-look.md",
    "S3-walls.md",
    "S4-structure-damage.md",
    "S5-zone-victory.md",
    "W5-flooding-sluices-pumps.md",
    "W6-structural-support.md",
    "W7-map-generation.md",
    "U5-sight-fog.md",
    "E4-mining-recycling.md",
    "E6-population.md",
    "T1-crystals-rewind.md",
    "S6-gates-attack-alert.md",
    "X2-spoil-underground-buildings.md",
    "P1-production-combining.md",
    "T2-time-worms.md",
    "N2-player-views.md",
    "V1-camera-views.md",
    "U7-siege-brutes.md",
    "U8-mutants-healing.md",
    "P2-research.md",
    "G1-gliders-anti-air.md",
    "N3-network-online-services.md",
    "V4-effects-sound.md",
    "V5-orders-drawing-tools.md",
    "A2-computer-players-balance-matches.md",
    "U6-intelligence-field-merging.md",
    "Y1-spies-detection.md",
    "V6-panels.md",
    "Y2-crystal-powers-explosives.md",
    "Y4-sabotage-field-medic.md",
    "A3-saving-recordings-spectators.md",
    "A4-tutorial.md",
    "A5-accessibility-localization.md",
    "Y3-conversion.md",
];

/// The unit texts that an entry of `params.toml` may hold
/// (`spec/README.md` section 5.4).
pub const ALLOWED_UNITS: &[&str] = &[
    "none",
    "not stated in GDD",
    "percent",
    "percent per minute",
    "percent per second",
    "percent per level",
    "s",
    "minutes",
    "ticks",
    "ticks per second",
    "cells",
    "cells per second",
    "cells per soldier",
    "levels",
    "degrees",
    "prisms",
    "hit points",
    "hit points per level",
    "hit points per second",
    "damage per second",
    "hits per second",
    "soldiers",
    "workers",
    "spies",
    "units",
    "worms",
    "gliders",
    "population",
    "players",
    "slides per update",
    "loads",
    "levels per second squared",
    "resources",
    "food",
    "timber",
    "stone",
    "metal",
    "crystals",
    "crystals per second",
];

/// The keys that an entry of `params.toml` may have.
const ENTRY_KEYS: &[&str] = &[
    "value",
    "value_missing",
    "formula_only",
    "unit",
    "status",
    "gdd",
    "gdd_rows",
    "gdd_text",
    "gdd_results",
    "origin",
    "formula",
    "derived_from",
    "rules",
    "range",
    "note",
    "question",
    "report",
];

/// The marker that starts a parameter reference in a rule file.
pub(crate) const PARAM_MARKER: &str = "param:";

/// What an entry of `params.toml` holds in place of a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ParameterKind {
    /// The entry has the key `value`.
    Value,
    /// The entry has `value_missing = true`: `GDD.md` states no value yet.
    ValueMissing,
    /// The entry has `formula_only = true`: it holds a formula and no number.
    FormulaOnly,
}

impl ParameterKind {
    /// The text that `index.md` shows for the kind.
    pub fn label(self) -> &'static str {
        match self {
            ParameterKind::Value => "value",
            ParameterKind::ValueMissing => "value missing",
            ParameterKind::FormulaOnly => "formula only",
        }
    }
}

/// Number of parameters of each kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ParameterCounts {
    pub with_value: usize,
    pub value_missing: usize,
    pub formula_only: usize,
}

impl ParameterCounts {
    pub fn total(&self) -> usize {
        self.with_value + self.value_missing + self.formula_only
    }

    fn of(parameters: &BTreeMap<String, ParameterKind>) -> Self {
        let mut counts = ParameterCounts::default();
        for kind in parameters.values() {
            match kind {
                ParameterKind::Value => counts.with_value += 1,
                ParameterKind::ValueMissing => counts.value_missing += 1,
                ParameterKind::FormulaOnly => counts.formula_only += 1,
            }
        }
        counts
    }
}

/// One rule found in a rule file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub id: String,
    pub file: String,
    pub line: usize,
    /// `active` or `withdrawn`.
    pub status: String,
    /// Text of the `Origin:` line.
    pub origin: String,
    /// Text of the `Withdrawn by:` line; empty for an active rule.
    pub withdrawn_by: String,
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
    /// A heading with the form of a rule identifier that is not a heading
    /// of level 3 inside the section "Rules".
    MisplacedRuleHeading {
        file: String,
        line: usize,
        text: String,
    },
    /// The system identifier of a rule is not one of `PLAN.md` Part 5.5.
    UnknownSystem {
        id: String,
        file: String,
        line: usize,
    },
    RuleWithoutStatement {
        id: String,
        file: String,
        line: usize,
    },
    /// The rule has no `Origin:` line, or the line names neither a GDD
    /// section nor a file `docs/decisions/<name>.md`.
    RuleWithoutOrigin {
        id: String,
        file: String,
        line: usize,
    },
    /// The text after `Status:` is neither `active` nor `withdrawn`.
    InvalidStatus {
        id: String,
        file: String,
        line: usize,
        text: String,
    },
    /// A withdrawn rule has no `Withdrawn by:` line, or an active rule has one.
    WithdrawnWithoutDecision {
        id: String,
        file: String,
        line: usize,
    },
    /// A rule file lacks one of the twelve sections.
    MissingSection {
        file: String,
        section: String,
    },
    /// A heading of level 2 or a line of the header does not have the form
    /// of the template.
    MalformedFile {
        file: String,
        line: usize,
        message: String,
    },
    UndefinedParameter {
        param: String,
        file: String,
        line: usize,
    },
    /// A file cites a rule identifier that no rule file states.
    UnknownRule {
        id: String,
        file: String,
        line: usize,
    },
    /// A file cites a section that `GDD.md` does not have.
    UnknownGddSection {
        section: String,
        file: String,
        line: usize,
    },
    InvalidParamsFile {
        message: String,
    },
    /// An entry of `params.toml` does not have the form of
    /// `spec/README.md` section 5.
    InvalidParameter {
        id: String,
        message: String,
    },
    /// `PLAN.md` Part 5.9, check 2: a rule that no row of the coverage
    /// table cites, or a row that cites no rule and carries no mark.
    Coverage {
        file: String,
        line: usize,
        message: String,
    },
    /// Part 5.9, check 3: an active rule that no test case of section 9 names.
    RuleWithoutTest {
        id: String,
        file: String,
        line: usize,
    },
    /// Part 5.9, check 4: section 6 and the rules of the file do not name
    /// the same parameters.
    ParameterList {
        file: String,
        line: usize,
        message: String,
    },
    /// Part 5.9, check 5: a value of section 4 without the mark
    /// "reversible" or "ledger".
    StateWithoutKind {
        file: String,
        line: usize,
        name: String,
        found: String,
    },
    /// Part 5.9, check 6: an interaction that cites a rule that does not
    /// exist, or that the other file does not list.
    Interaction {
        file: String,
        line: usize,
        message: String,
    },
    /// Part 5.9, check 7, first half: a rule contains a word that leaves
    /// a reading open.
    OpenWording {
        id: String,
        file: String,
        line: usize,
        word: String,
    },
    /// Part 5.9, check 7, second half: a rule contains a word that the
    /// glossary lists as replaced.
    ReplacedWord {
        id: String,
        file: String,
        line: usize,
        word: String,
        chosen: String,
    },
    /// Part 5.9, check 8: a number stands in a rule outside a parameter
    /// reference.
    NumberInRule {
        id: String,
        file: String,
        line: usize,
        number: String,
    },
    /// Part 5.9, check 9: an expected number marked "computed" differs
    /// from the output of the calculation script, or the script gave none.
    ComputedNumber {
        file: String,
        line: usize,
        message: String,
    },
    /// Part 5.9, check 10: a reviewed or accepted file has an open question.
    OpenQuestion {
        file: String,
        line: usize,
        question: String,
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
            CheckError::RuleWithoutIdentifier { file, line, text } => {
                write!(f, "{file}:{line}: rule without identifier: \"{text}\"")
            }
            CheckError::MisplacedRuleHeading { file, line, text } => write!(
                f,
                "{file}:{line}: the heading \"{text}\" has the form of a rule identifier and is not a heading of level 3 inside the section \"4. Rules\""
            ),
            CheckError::UnknownSystem { id, file, line } => write!(
                f,
                "{file}:{line}: the system identifier of {id} is not listed in PLAN.md Part 5.5"
            ),
            CheckError::RuleWithoutStatement { id, file, line } => {
                write!(f, "{file}:{line}: rule {id} has no statement")
            }
            CheckError::RuleWithoutOrigin { id, file, line } => write!(
                f,
                "{file}:{line}: rule {id} has no `Origin:` line that names a GDD section (§) or a file docs/decisions/<name>.md"
            ),
            CheckError::InvalidStatus {
                id,
                file,
                line,
                text,
            } => write!(
                f,
                "{file}:{line}: rule {id} has the status \"{text}\"; allowed are active and withdrawn"
            ),
            CheckError::WithdrawnWithoutDecision { id, file, line } => write!(
                f,
                "{file}:{line}: rule {id}: a withdrawn rule needs a `Withdrawn by:` line, and an active rule may not have one"
            ),
            CheckError::MissingSection { file, section } => {
                write!(f, "{file}: the section `## {section}` is missing")
            }
            CheckError::MalformedFile {
                file,
                line,
                message,
            } => write!(f, "{file}:{line}: {message}"),
            CheckError::UndefinedParameter { param, file, line } => write!(
                f,
                "{file}:{line}: parameter \"{param}\" is not defined in params.toml"
            ),
            CheckError::UnknownRule { id, file, line } => {
                write!(f, "{file}:{line}: cited rule {id} does not exist")
            }
            CheckError::UnknownGddSection {
                section,
                file,
                line,
            } => write!(
                f,
                "{file}:{line}: cited section §{section} does not exist in GDD.md"
            ),
            CheckError::InvalidParamsFile { message } => {
                write!(f, "params.toml: {message}")
            }
            CheckError::InvalidParameter { id, message } => {
                write!(f, "params.toml: [{id}]: {message}")
            }
            CheckError::Coverage { file, line, message } => {
                write!(f, "{file}:{line}: coverage of the GDD: {message}")
            }
            CheckError::RuleWithoutTest { id, file, line } => write!(
                f,
                "{file}:{line}: rule {id} is named by no test case of the section \"9. Tests\""
            ),
            CheckError::ParameterList { file, line, message } => {
                write!(f, "{file}:{line}: parameters: {message}")
            }
            CheckError::StateWithoutKind { file, line, name, found } => write!(
                f,
                "{file}:{line}: the state value `{name}` has the kind \"{found}\"; it must be reversible or ledger"
            ),
            CheckError::Interaction { file, line, message } => {
                write!(f, "{file}:{line}: interaction: {message}")
            }
            CheckError::OpenWording { id, file, line, word } => write!(
                f,
                "{file}:{line}: rule {id} contains \"{word}\", which leaves a reading open"
            ),
            CheckError::ReplacedWord { id, file, line, word, chosen } => write!(
                f,
                "{file}:{line}: rule {id} contains \"{word}\"; the glossary chose \"{chosen}\""
            ),
            CheckError::NumberInRule { id, file, line, number } => write!(
                f,
                "{file}:{line}: rule {id} contains the number {number} outside a parameter reference"
            ),
            CheckError::ComputedNumber { file, line, message } => {
                write!(f, "{file}:{line}: computed number: {message}")
            }
            CheckError::OpenQuestion { file, line, question, message } => {
                write!(f, "{file}:{line}: question {question}: {message}")
            }
        }
    }
}

/// Result of a successful run of all checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Index {
    pub rules: Vec<Rule>,
    pub rule_files: usize,
    /// Every parameter of `params.toml` with its kind, sorted by identifier.
    pub parameters: BTreeMap<String, ParameterKind>,
    pub parameter_counts: ParameterCounts,
    /// The complete text of `index.md`.
    pub text: String,
}

/// Splits a text of the form `<letters>-<letter><letters or digits>.<digits>`
/// into the system identifier and the number. Returns `None` for any other
/// text. The number may have any count of digits.
pub(crate) fn identifier_parts(text: &str) -> Option<(&str, &str)> {
    let (system, number) = text.split_once('.')?;
    let (group, name) = system.split_once('-')?;
    let well_formed = !group.is_empty()
        && group.bytes().all(|b| b.is_ascii_uppercase())
        && name.bytes().next().is_some_and(|b| b.is_ascii_uppercase())
        && name
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        && !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit());
    well_formed.then_some((system, number))
}

/// True if `text` is a rule identifier: a system identifier, a dot and a
/// number of exactly three digits that is not `000`. A system identifier
/// is one or more capital letters, a hyphen, a capital letter, and then
/// capital letters or digits. Example: `W-WATER.014`.
pub fn is_rule_identifier(text: &str) -> bool {
    identifier_parts(text).is_some_and(|(_, number)| number.len() == 3 && number != "000")
}

/// True if `system` is a system identifier of `PLAN.md` Part 5.5.
pub fn is_known_system(system: &str) -> bool {
    SYSTEMS.contains(&system)
}

/// Returns every text in `line` that has the form of a rule identifier,
/// with any count of digits. The text must not touch a letter, a digit or
/// a hyphen on either side.
pub(crate) fn rule_citations(line: &str) -> Vec<String> {
    let bytes = line.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let at_start = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'-');
        if !(at_start && bytes[i].is_ascii_uppercase()) {
            i += 1;
            continue;
        }
        let mut end = i;
        while end < bytes.len()
            && (bytes[end].is_ascii_uppercase()
                || bytes[end].is_ascii_digit()
                || bytes[end] == b'-'
                || bytes[end] == b'.')
        {
            end += 1;
        }
        let candidate = line[i..end].trim_end_matches('.');
        let touches_letter = bytes
            .get(i + candidate.len())
            .is_some_and(|b| b.is_ascii_alphanumeric());
        if !touches_letter && identifier_parts(candidate).is_some() {
            found.push(candidate.to_string());
        }
        i = end.max(i + 1);
    }
    found
}

/// Returns the section numbers that `line` cites with the sign `§`:
/// `§10.5` gives `10.5`. A dot at the end is not part of the number.
pub fn gdd_citations(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    for part in line.split('§').skip(1) {
        let end = part
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(part.len());
        found.push(part[..end].trim_end_matches('.').to_string());
    }
    found
}

/// Returns the section numbers of `GDD.md`: the number at the start of
/// every heading. `# 4. TOWERS` gives `4`, `## 5.2 Wall height` gives `5.2`.
pub fn gdd_sections(gdd: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for line in gdd.lines() {
        let Some((_, title)) = heading(line) else {
            continue;
        };
        let end = title
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(title.len());
        let number = title[..end].trim_end_matches('.');
        if !number.is_empty() {
            found.insert(number.to_string());
        }
    }
    found
}

/// Returns the question identifiers of `questions.md`: the text before the
/// colon of every heading of level 3 that starts with `Q-`. Headings
/// inside fenced code blocks are not read.
pub fn question_identifiers(questions_md: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut fence = None;
    for line in questions_md.lines() {
        if fence_step(&mut fence, line) {
            continue;
        }
        if let Some((3, title)) = heading(line) {
            if let Some((id, _)) = title.split_once(':') {
                if id.starts_with("Q-") {
                    found.insert(id.trim().to_string());
                }
            }
        }
    }
    found
}

/// Returns the status of every question of `questions.md`: the text of the
/// line `- Status:` that follows the heading of the question. A question
/// without such a line has the status "" (empty).
pub fn question_statuses(questions_md: &str) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let mut fence = None;
    let mut current: Option<String> = None;
    for line in questions_md.lines() {
        if fence_step(&mut fence, line) {
            continue;
        }
        if let Some((level, title)) = heading(line) {
            current = None;
            if level == 3 {
                if let Some((id, _)) = title.split_once(':') {
                    if id.starts_with("Q-") {
                        found.insert(id.trim().to_string(), String::new());
                        current = Some(id.trim().to_string());
                    }
                }
            }
        } else if let (Some(id), Some(status)) = (&current, line.trim().strip_prefix("- Status:")) {
            found.insert(id.clone(), status.trim().to_string());
        }
    }
    found
}

/// The defects of the questions of `questions.md` that would let
/// [`question_statuses`] take a wrong status (`spec/README.md` section 6):
/// a question identifier that stands twice, a second line `- Status:` of
/// one question, and a status that is neither `open` nor `answered`.
/// A question without a line `- Status:` is read as not answered and is
/// not reported.
pub fn question_errors(questions_md: &str) -> Vec<CheckError> {
    let malformed = |line: usize, message: String| CheckError::MalformedFile {
        file: QUESTIONS_FILE.to_string(),
        line,
        message,
    };
    let mut errors = Vec::new();
    let mut first_line: BTreeMap<String, usize> = BTreeMap::new();
    let mut fence = None;
    // The question the scan is inside, and whether it has a line `- Status:`.
    let mut current: Option<(String, bool)> = None;
    for (index, line) in questions_md.lines().enumerate() {
        let number = index + 1;
        if fence_step(&mut fence, line) {
            continue;
        }
        if let Some((level, title)) = heading(line) {
            current = None;
            let id = title.split_once(':').map(|(id, _)| id.trim()).filter(|id| level == 3 && id.starts_with("Q-"));
            if let Some(id) = id {
                match first_line.get(id) {
                    Some(first) => errors.push(malformed(
                        number,
                        format!("the question {id} stands twice; its first heading is at line {first}"),
                    )),
                    None => {
                        first_line.insert(id.to_string(), number);
                    }
                }
                current = Some((id.to_string(), false));
            }
        } else if let (Some((id, has_status)), Some(status)) = (&mut current, line.trim().strip_prefix("- Status:")) {
            let status = status.trim();
            if *has_status {
                errors.push(malformed(number, format!("the question {id} has a second line `- Status:`")));
            }
            *has_status = true;
            if status != "open" && status != "answered" {
                errors.push(malformed(
                    number,
                    format!("the status of the question {id} is \"{status}\"; allowed are open and answered"),
                ));
            }
        }
    }
    errors
}

/// Returns the name of every decision file that `text` names: the text
/// `docs/decisions/` followed directly by a name of letters, digits,
/// hyphens, underscores and dots that ends with `.md`.
/// `docs/decisions/2027-01-15-tower-targets.md` gives
/// `2027-01-15-tower-targets.md`. The text `docs/decisions/` alone names
/// no file.
pub fn decision_files(text: &str) -> Vec<String> {
    const DIRECTORY: &str = "docs/decisions/";
    let mut found = Vec::new();
    for (start, _) in text.match_indices(DIRECTORY) {
        let rest = &text[start + DIRECTORY.len()..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.'))
            .unwrap_or(rest.len());
        let name = rest[..end].trim_end_matches('.');
        if name.len() > ".md".len() && name.ends_with(".md") {
            found.push(name.to_string());
        }
    }
    found
}

/// True if `text` is exact decimal text: an optional `-`, digits, and an
/// optional decimal point followed by digits.
pub fn is_decimal_text(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, "0"));
    !whole.is_empty()
        && whole.bytes().all(|b| b.is_ascii_digit())
        && !fraction.is_empty()
        && fraction.bytes().all(|b| b.is_ascii_digit())
}

/// Reads the text of `params.toml` and returns every parameter with its kind.
/// A parameter is a table that has the key `value`, the key
/// `value_missing = true` or the key `formula_only = true`. Its identifier is
/// the dotted path of the table, for example `tower.range.base`.
pub fn parameters(params_toml: &str) -> Result<BTreeMap<String, ParameterKind>, CheckError> {
    let table = parse_params(params_toml)?;
    let mut found = BTreeMap::new();
    for (path, entry) in entries(&table) {
        if let Some(kind) = parameter_kind(entry) {
            found.insert(path, kind);
        }
    }
    Ok(found)
}

fn parse_params(params_toml: &str) -> Result<toml::Table, CheckError> {
    params_toml
        .parse()
        .map_err(|e: toml::de::Error| CheckError::InvalidParamsFile {
            message: e.to_string(),
        })
}

/// The kind of the parameter that `table` states, or `None` if the table
/// has none of the three keys. If a table has several, `value` is read
/// first and `value_missing` second; [`check_entry`] reports such a table.
fn parameter_kind(table: &toml::Table) -> Option<ParameterKind> {
    let flag = |key: &str| table.get(key).and_then(toml::Value::as_bool) == Some(true);
    if table.contains_key("value") {
        Some(ParameterKind::Value)
    } else if flag("value_missing") {
        Some(ParameterKind::ValueMissing)
    } else if flag("formula_only") {
        Some(ParameterKind::FormulaOnly)
    } else {
        None
    }
}

/// Returns every table of `params.toml` that has a key whose value is not
/// a table, with its dotted path. Each of them must be an entry. Keys
/// outside every table have the path "" (empty).
fn entries(root: &toml::Table) -> Vec<(String, &toml::Table)> {
    fn walk<'a>(table: &'a toml::Table, path: &str, found: &mut Vec<(String, &'a toml::Table)>) {
        if table.values().any(|v| !v.is_table()) {
            found.push((path.to_string(), table));
        }
        for (key, value) in table {
            if let toml::Value::Table(inner) = value {
                let inner_path = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                walk(inner, &inner_path, found);
            }
        }
    }
    let mut found = Vec::new();
    walk(root, "", &mut found);
    found
}

/// The units that the last part of a parameter identifier allows, or
/// `None` if the last part allows every unit of [`ALLOWED_UNITS`] that is
/// not a percent unit (`spec/README.md` section 5.4).
fn units_of_quantity(quantity: &str) -> Option<&'static [&'static str]> {
    let ends = |word: &str| {
        quantity == word
            || quantity
                .strip_suffix(word)
                .is_some_and(|rest| rest.ends_with('_'))
    };
    if ends("percent") {
        Some(&["percent", "percent per minute", "percent per second", "percent per level"])
    } else if ends("factor") || ends("fraction") {
        Some(&["none"])
    } else if ends("time") {
        Some(&["s", "minutes"])
    } else if ends("interval") {
        Some(&["s", "minutes", "ticks"])
    } else if ends("radius") {
        Some(&["cells"])
    } else if ends("speed") {
        Some(&["cells per second"])
    } else if ends("hit_points") {
        Some(&["hit points", "hit points per level"])
    } else {
        None
    }
}

/// What the checks of one entry need to know about the other files.
struct EntryContext<'a> {
    parameters: &'a BTreeMap<String, ParameterKind>,
    /// For each parameter, the rules whose text refers to it.
    citing_rules: &'a BTreeMap<&'a str, BTreeSet<&'a str>>,
    rule_ids: &'a BTreeSet<&'a str>,
    questions: &'a BTreeSet<String>,
    gdd_sections: &'a BTreeSet<String>,
}

/// Checks one entry of `params.toml` against `spec/README.md` section 5
/// (`PLAN.md` Part 5.4). Appends one error per difference.
fn check_entry(id: &str, table: &toml::Table, context: &EntryContext, errors: &mut Vec<CheckError>) {
    let mut fail = |message: String| {
        errors.push(CheckError::InvalidParameter {
            id: id.to_string(),
            message,
        })
    };
    let text = |key: &str| table.get(key).and_then(toml::Value::as_str);
    // `Some(None)`: the key exists and is not an array of strings.
    let texts = |key: &str| -> Option<Option<Vec<&str>>> {
        table.get(key).map(|value| {
            value
                .as_array()
                .and_then(|array| array.iter().map(toml::Value::as_str).collect())
        })
    };

    // Identifier: system.subject.quantity.
    let parts: Vec<&str> = id.split('.').collect();
    let part_ok = |part: &&str| {
        part.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
            && part
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    };
    if parts.len() != 3 || !parts.iter().all(part_ok) {
        fail("the identifier must have three parts `system.subject.quantity`; each part starts with a small letter and holds small letters, digits and underscores".to_string());
    }
    if table.values().any(toml::Value::is_table) {
        fail("an entry may not contain another table".to_string());
    }
    for key in table.keys() {
        if !ENTRY_KEYS.contains(&key.as_str()) && !table[key].is_table() {
            fail(format!("unknown key `{key}`"));
        }
    }

    // Exactly one of the three kinds.
    let has_value = table.contains_key("value");
    let mut kinds = usize::from(has_value);
    for key in ["value_missing", "formula_only"] {
        match table.get(key) {
            None => {}
            Some(toml::Value::Boolean(true)) => kinds += 1,
            Some(_) => fail(format!("`{key}` must be `true` or absent")),
        }
    }
    if kinds != 1 {
        fail("needs exactly one of `value`, `value_missing = true`, `formula_only = true`".to_string());
    }
    let formula_only = table.get("formula_only").and_then(toml::Value::as_bool) == Some(true);
    if has_value && !text("value").is_some_and(is_decimal_text) {
        fail("`value` must be exact decimal text in a string, for example \"0.5\"".to_string());
    }

    // Unit, and the scale that the last part of the identifier fixes.
    let quantity = parts.last().copied().unwrap_or("");
    match text("unit") {
        None => fail("the key `unit` is missing or is not a string".to_string()),
        Some(unit) if !ALLOWED_UNITS.contains(&unit) => {
            fail(format!("unit `{unit}` is not in the list of allowed units"))
        }
        Some(unit) => match units_of_quantity(quantity) {
            Some(allowed) if !allowed.contains(&unit) => fail(format!(
                "unit `{unit}` does not fit the last part `{quantity}`; allowed: {}",
                allowed.join(", ")
            )),
            None if unit.starts_with("percent") => fail(format!(
                "unit `{unit}` needs an identifier that ends with `_percent`"
            )),
            _ => {}
        },
    }

    // Status.
    let status = text("status").unwrap_or("");
    if !["decided", "provisional", "set"].contains(&status) {
        fail(format!("status `{status}` is not decided, provisional or set"));
    }
    if status == "set" && text("report").is_none_or(str::is_empty) {
        fail("status `set` needs the key `report`".to_string());
    }

    // GDD section.
    match text("gdd") {
        None => fail("the key `gdd` is missing or is not a string".to_string()),
        Some(gdd) => {
            let cited = gdd_citations(gdd);
            if cited.is_empty() {
                fail(format!("`gdd` is `{gdd}` and names no section with the sign §"));
            }
            for section in cited {
                if !context.gdd_sections.contains(&section) {
                    fail(format!("cited section §{section} does not exist in GDD.md"));
                }
            }
        }
    }

    // Where the number comes from: rows of §23, or a part of the plan.
    let rows = texts("gdd_rows");
    match (&rows, table.get("origin")) {
        (None, None) => fail("needs `gdd_rows` or `origin`".to_string()),
        (Some(_), Some(_)) => fail("has both `gdd_rows` and `origin`; one is allowed".to_string()),
        (Some(rows), None) => {
            if !rows.as_ref().is_some_and(|rows| !rows.is_empty()) {
                fail("`gdd_rows` must be an array of strings that is not empty".to_string());
            }
        }
        (None, Some(origin)) => {
            let named = origin
                .as_str()
                .is_some_and(|o| o.starts_with("PLAN.md Part ") || o.starts_with("docs/decisions/"));
            if !named {
                fail("`origin` must start with `PLAN.md Part ` or `docs/decisions/`".to_string());
            }
        }
    }
    if table.contains_key("gdd_text") && !(has_value && rows.is_some() && text("gdd_text").is_some()) {
        fail("`gdd_text` must be a string, and needs `value` and `gdd_rows`".to_string());
    }
    if let Some(results) = texts("gdd_results") {
        if !(formula_only && rows.is_some() && results.is_some()) {
            fail("`gdd_results` must be an array of strings, and needs `formula_only = true` and `gdd_rows`".to_string());
        }
    }

    // Formula and derivation.
    if table.contains_key("formula") && text("formula").is_none_or(str::is_empty) {
        fail("`formula` must be a string that is not empty".to_string());
    }
    let derived = texts("derived_from");
    if formula_only {
        if text("formula").is_none() {
            fail("`formula_only = true` needs the key `formula`".to_string());
        }
        match &derived {
            Some(Some(sources)) => {
                for source in sources {
                    if *source == id || !context.parameters.contains_key(*source) {
                        fail(format!("`derived_from` names `{source}`, which is not another entry"));
                    }
                }
            }
            _ => fail("`formula_only = true` needs the key `derived_from`, an array of entry identifiers".to_string()),
        }
    } else if derived.is_some() {
        fail("`derived_from` is allowed only with `formula_only = true`".to_string());
    }

    // Range.
    if let Some(range) = texts("range") {
        let limits = range.unwrap_or_default();
        let ordered = limits.len() == 2
            && limits.iter().all(|limit| is_decimal_text(limit))
            && limits[0].parse::<f64>().unwrap_or(f64::NAN) <= limits[1].parse::<f64>().unwrap_or(f64::NAN);
        if !ordered {
            fail("`range` must be two decimal texts, the lower limit first".to_string());
        }
        if status == "decided" {
            fail("`range` must be absent for a decided value".to_string());
        }
    }

    // Rules: the same set as the rules whose text refers to the entry.
    if let Some(rules) = texts("rules") {
        let listed: BTreeSet<&str> = rules.clone().unwrap_or_default().into_iter().collect();
        if rules.is_none() {
            fail("`rules` must be an array of strings".to_string());
        }
        for rule in &listed {
            if !context.rule_ids.contains(rule) {
                fail(format!("`rules` cites {rule}, which does not exist"));
            }
        }
        let citing = context.citing_rules.get(id).cloned().unwrap_or_default();
        for rule in listed.intersection(context.rule_ids) {
            if !citing.contains(rule) {
                fail(format!("`rules` names {rule}, and the text of that rule does not refer to the entry"));
            }
        }
        for rule in citing.difference(&listed) {
            fail(format!("the text of rule {rule} refers to the entry, and `rules` does not name it"));
        }
    }

    // Question.
    if table.contains_key("question") {
        match text("question") {
            Some(question) if context.questions.contains(question) => {}
            Some(question) => fail(format!("cited question {question} does not exist in questions.md")),
            None => fail("`question` must be a string".to_string()),
        }
    }
    for key in ["note", "report"] {
        if table.contains_key(key) && text(key).is_none() {
            fail(format!("`{key}` must be a string"));
        }
    }
}

/// Returns the parameter identifiers that `line` refers to. A reference is
/// the text `param:` followed directly by the identifier. The identifier
/// ends at the first character that is not a small letter, a digit, an
/// underscore or a dot; dots at its end are not part of it.
pub(crate) fn parameter_references(line: &str) -> Vec<String> {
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
pub(crate) fn heading(line: &str) -> Option<(usize, &str)> {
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

/// The open fenced code block: its character and the length of its fence.
pub(crate) type Fence = Option<(char, usize)>;

/// Follows the fenced code blocks of a Markdown text. Call it once per
/// line, in order. Returns true if the line is a fence line or stands
/// inside a fenced code block.
///
/// A block opens with a line that starts with three or more backticks or
/// three or more tildes. It closes with a line that holds only the same
/// character, at least as many times as the opening line. A shorter fence
/// or a fence of the other character inside the block is text of the block.
pub(crate) fn fence_step(fence: &mut Fence, line: &str) -> bool {
    let trimmed = line.trim();
    let marker = trimmed.chars().next().filter(|c| *c == '`' || *c == '~');
    let length = marker.map_or(0, |c| trimmed.chars().take_while(|x| *x == c).count());
    match (*fence, marker) {
        (None, Some(character)) if length >= 3 => {
            *fence = Some((character, length));
            true
        }
        (None, _) => false,
        (Some((character, open_length)), Some(found)) => {
            if found == character && length >= open_length && trimmed.len() == length {
                *fence = None;
            }
            true
        }
        (Some(_), None) => true,
    }
}

/// A citation found in a file, kept until every rule is known.
struct Citation {
    text: String,
    file: String,
    line: usize,
}

/// Everything the scan of the files collects.
#[derive(Default)]
struct Scan {
    rules: Vec<Rule>,
    rule_citations: Vec<Citation>,
    errors: Vec<CheckError>,
    /// What the checks of [`forms`] need of each rule file.
    files: Vec<forms::RuleFile>,
}

impl Scan {
    /// Checks the parameter references, the GDD citations and the rule
    /// citations of one line outside a code block. Returns the parameters
    /// the line refers to.
    fn check_line(
        &mut self,
        file: &str,
        line_number: usize,
        line: &str,
        parameters: &BTreeMap<String, ParameterKind>,
        sections: &BTreeSet<String>,
        scan_rule_citations: bool,
    ) -> Vec<String> {
        let params = parameter_references(line);
        for param in &params {
            if !parameters.contains_key(param) {
                self.errors.push(CheckError::UndefinedParameter {
                    param: param.clone(),
                    file: file.to_string(),
                    line: line_number,
                });
            }
        }
        for section in gdd_citations(line) {
            if !sections.contains(&section) {
                self.errors.push(CheckError::UnknownGddSection {
                    section,
                    file: file.to_string(),
                    line: line_number,
                });
            }
        }
        if scan_rule_citations {
            for text in rule_citations(line) {
                self.rule_citations.push(Citation {
                    text,
                    file: file.to_string(),
                    line: line_number,
                });
            }
        }
        params
    }
}

/// The rule that the scan of a rule file is inside.
struct OpenRule {
    position: usize,
    has_statement: bool,
    /// Text of the `Status:` line, if the rule has one.
    status: Option<String>,
}

/// Ends the rule `open`: checks its statement, origin and status.
fn close_rule(open: Option<OpenRule>, scan: &mut Scan) {
    let Some(open) = open else {
        return;
    };
    let rule = &mut scan.rules[open.position];
    let (id, file, line) = (rule.id.clone(), rule.file.clone(), rule.line);
    if !open.has_statement {
        scan.errors.push(CheckError::RuleWithoutStatement {
            id: id.clone(),
            file: file.clone(),
            line,
        });
    }
    if !(rule.origin.contains('§') || !decision_files(&rule.origin).is_empty()) {
        scan.errors.push(CheckError::RuleWithoutOrigin {
            id: id.clone(),
            file: file.clone(),
            line,
        });
    }
    let status = open.status.unwrap_or_else(|| "active".to_string());
    if status != "active" && status != "withdrawn" {
        scan.errors.push(CheckError::InvalidStatus {
            id,
            file,
            line,
            text: status,
        });
        return;
    }
    if (status == "withdrawn") == rule.withdrawn_by.is_empty() {
        scan.errors.push(CheckError::WithdrawnWithoutDecision { id, file, line });
    }
    rule.status = status;
}

/// Scans one rule file. Appends its rules, its citations and its errors.
fn scan_rule_file(
    name: &str,
    text: &str,
    parameters: &BTreeMap<String, ParameterKind>,
    sections: &BTreeSet<String>,
    scan: &mut Scan,
) {
    let malformed = |line: usize, message: String| CheckError::MalformedFile {
        file: name.to_string(),
        line,
        message,
    };
    // Position in `SECTIONS` of the section the scan is inside.
    let mut section: Option<usize> = None;
    let mut seen_sections = [false; SECTIONS.len()];
    let mut seen_header_keys = [false; HEADER_KEYS.len()];
    let mut open: Option<OpenRule> = None;
    // Inside the section "Rules": text was found that belongs to no rule.
    let mut loose_text_reported = false;
    let mut fence: Fence = None;
    let mut data = forms::RuleFile::new(name);
    // The first line with text was read; it must be the title line.
    let mut title_read = false;
    // A heading of level 2 was read.
    let mut section_read = false;
    // Text before the first heading of level 2 was reported.
    let mut early_text_reported = false;
    let title_start = format!("{} ", forms::file_code(name));

    for (index, raw) in text.lines().enumerate() {
        let line_number = index + 1;
        let line = raw.trim_end();
        let trimmed = line.trim_start();
        let fence_was_open = fence.is_some();
        let in_fence = fence_step(&mut fence, line);

        // The title line `# <file code> <title>` is the first line with
        // text, and no other text stands before the first section
        // (`spec/README.md` section 2).
        let is_title_line = !title_read && !trimmed.is_empty();
        if is_title_line {
            title_read = true;
            let title_ok = !in_fence
                && matches!(heading(line), Some((1, title)) if title.strip_prefix(&title_start).is_some_and(|rest| !rest.trim().is_empty()));
            if !title_ok {
                scan.errors.push(malformed(
                    line_number,
                    format!("the file does not start with the title line `# {title_start}<title>`"),
                ));
            }
        }
        let is_section_heading = !in_fence && matches!(heading(line), Some((2, _)));
        if !is_title_line && !section_read && !is_section_heading && !trimmed.is_empty() && !early_text_reported {
            scan.errors.push(malformed(
                line_number,
                "text stands between the title line and the section `## 1. Header`".to_string(),
            ));
            early_text_reported = true;
        }
        section_read = section_read || is_section_heading;

        if in_fence {
            // The tool does not read a fenced code block, so a word, a
            // number or a parameter of a rule that stands in one would
            // pass every check (`spec/README.md` section 4).
            if !fence_was_open && section == Some(RULES_SECTION) {
                scan.errors.push(malformed(
                    line_number,
                    "a fenced code block stands in the section `## 5. Rules`; the tool does not read it, so a rule holds none"
                        .to_string(),
                ));
            }
            continue;
        }

        let found_heading = heading(line);
        let mut is_rule_heading = false;
        if let Some((level, title)) = found_heading {
            let in_rules = section == Some(RULES_SECTION);
            if level == 1 && !is_title_line {
                scan.errors.push(malformed(
                    line_number,
                    "a rule file has one heading of level 1, the title line".to_string(),
                ));
            }
            // A heading of level 4 or deeper inside a rule is text of the
            // statement: the checks of words and numbers read it.
            if let (true, Some(rule)) = (level >= 4 && in_rules && !title.is_empty(), open.as_ref()) {
                data.statements.push((rule.position, line_number, title.to_string()));
            }
            if level <= 2 {
                close_rule(open.take(), scan);
                loose_text_reported = false;
            }
            if level == 2 {
                match SECTIONS.iter().position(|s| *s == title) {
                    None => {
                        scan.errors.push(malformed(
                            line_number,
                            format!("the heading `## {title}` is not one of the twelve section headings of a rule file"),
                        ));
                        section = None;
                    }
                    Some(position) => {
                        if seen_sections[position] {
                            scan.errors.push(malformed(
                                line_number,
                                format!("the section `## {title}` stands twice"),
                            ));
                        } else if seen_sections[position..].iter().any(|seen| *seen) {
                            scan.errors.push(malformed(
                                line_number,
                                format!("the section `## {title}` stands after a later section"),
                            ));
                        }
                        seen_sections[position] = true;
                        section = Some(position);
                    }
                }
            } else if level == 3 && in_rules {
                close_rule(open.take(), scan);
                if is_rule_identifier(title) {
                    is_rule_heading = true;
                    let system = title.split_once('.').map_or("", |(system, _)| system);
                    if !is_known_system(system) {
                        scan.errors.push(CheckError::UnknownSystem {
                            id: title.to_string(),
                            file: name.to_string(),
                            line: line_number,
                        });
                    }
                    scan.rules.push(Rule {
                        id: title.to_string(),
                        file: name.to_string(),
                        line: line_number,
                        status: "active".to_string(),
                        origin: String::new(),
                        withdrawn_by: String::new(),
                        params: BTreeSet::new(),
                    });
                    open = Some(OpenRule {
                        position: scan.rules.len() - 1,
                        has_statement: false,
                        status: None,
                    });
                } else {
                    // Reported here; not reported again as a citation.
                    is_rule_heading = identifier_parts(title).is_some();
                    scan.errors.push(CheckError::RuleWithoutIdentifier {
                        file: name.to_string(),
                        line: line_number,
                        text: title.to_string(),
                    });
                    // The text under this heading is reported with the heading.
                    loose_text_reported = true;
                }
            } else if level != 1 && identifier_parts(title).is_some() {
                is_rule_heading = true;
                scan.errors.push(CheckError::MisplacedRuleHeading {
                    file: name.to_string(),
                    line: line_number,
                    text: title.to_string(),
                });
            }
        }

        let in_rules = section == Some(RULES_SECTION);
        if found_heading.is_none() && !trimmed.is_empty() {
            if section == Some(0) {
                check_header_line(name, line_number, trimmed, &mut seen_header_keys, &mut scan.errors);
                data.read_header_line(trimmed);
            }
            if in_rules {
                match open.as_mut() {
                    Some(rule) => {
                        let stored = &mut scan.rules[rule.position];
                        if let Some(value) = trimmed.strip_prefix("Status:") {
                            rule.status = Some(value.trim().to_string());
                        } else if let Some(value) = trimmed.strip_prefix("Origin:") {
                            stored.origin = value.trim().to_string();
                        } else if let Some(value) = trimmed.strip_prefix("Withdrawn by:") {
                            stored.withdrawn_by = value.trim().to_string();
                        } else if let Some(value) = trimmed.strip_prefix("Question:") {
                            data.rule_questions.push((rule.position, line_number, value.trim().to_string()));
                        } else {
                            rule.has_statement = true;
                            data.statements.push((rule.position, line_number, trimmed.to_string()));
                        }
                    }
                    None if !loose_text_reported => {
                        scan.errors.push(CheckError::RuleWithoutIdentifier {
                            file: name.to_string(),
                            line: line_number,
                            text: trimmed.to_string(),
                        });
                        // Report the text once, not once per line.
                        loose_text_reported = true;
                    }
                    None => {}
                }
            }
        }

        let params = scan.check_line(name, line_number, line, parameters, sections, !is_rule_heading);
        if let Some(rule) = &open {
            scan.rules[rule.position].params.extend(params);
        }
        if let Some(position) = section {
            if !matches!(found_heading, Some((level, _)) if level <= 2) {
                data.sections[position].push((line_number, line.to_string()));
            }
        }
    }
    close_rule(open.take(), scan);
    data.seen_sections = seen_sections;
    scan.files.push(data);

    for (position, seen) in seen_sections.iter().enumerate() {
        if !seen {
            scan.errors.push(CheckError::MissingSection {
                file: name.to_string(),
                section: SECTIONS[position].to_string(),
            });
        }
    }
    if seen_sections[0] {
        for (position, seen) in seen_header_keys.iter().enumerate() {
            if !seen {
                scan.errors.push(malformed(
                    1,
                    format!("the header has no line `- {}:`", HEADER_KEYS[position]),
                ));
            }
        }
    }
}

/// Checks one line of the section "Header" of a rule file.
fn check_header_line(
    name: &str,
    line_number: usize,
    trimmed: &str,
    seen: &mut [bool; HEADER_KEYS.len()],
    errors: &mut Vec<CheckError>,
) {
    let mut fail = |message: String| {
        errors.push(CheckError::MalformedFile {
            file: name.to_string(),
            line: line_number,
            message,
        })
    };
    let parsed = trimmed
        .strip_prefix("- ")
        .and_then(|rest| rest.split_once(':'))
        .and_then(|(key, value)| {
            let position = HEADER_KEYS.iter().position(|k| *k == key)?;
            Some((position, value.trim()))
        });
    let Some((position, value)) = parsed else {
        fail(format!(
            "the header holds the line \"{trimmed}\"; allowed are the five lines `- Systems:`, `- GDD sections:`, `- Needs:`, `- Status:`, `- Version:`"
        ));
        return;
    };
    if seen[position] {
        fail(format!("the header has the line `- {}:` twice", HEADER_KEYS[position]));
    }
    seen[position] = true;
    if value.is_empty() {
        fail(format!("the header line `- {}:` is empty", HEADER_KEYS[position]));
        return;
    }
    match HEADER_KEYS[position] {
        "Systems" => {
            for system in value.split(',') {
                let system = system.trim().trim_matches('`');
                if !is_known_system(system) {
                    fail(format!("the system identifier `{system}` is not listed in PLAN.md Part 5.5"));
                }
            }
        }
        "Status" if !FILE_STATUSES.contains(&value) => {
            fail(format!("the status of the file is \"{value}\"; allowed are draft, reviewed and accepted"));
        }
        "Version" if !value.parse::<u32>().is_ok_and(|version| version >= 1) => {
            fail(format!("the version is \"{value}\"; it must be a whole number, starting at 1"));
        }
        _ => {}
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
/// Rules are read from the rule files. `tests.md` and `first-playable.md`
/// are checked for their citations. The question identifiers are read from
/// `questions.md`. The other files named in [`NON_RULE_FILES`] are ignored.
/// `params_toml` is the text of `params.toml`; an empty text means the file
/// has no parameter. `gdd` is the text of `GDD.md`.
pub fn build_index(
    files: &[(String, String)],
    params_toml: &str,
    gdd: &str,
) -> Result<Index, Vec<CheckError>> {
    build_index_with(files, params_toml, gdd, &BTreeMap::new())
}

/// The output of the calculation scripts, by file code (`F1` for
/// `F1-numbers-time-jobs.md`): the text a script printed, or the reason
/// why it gave no output. A file code without an entry has no script.
pub type CalcOutputs = BTreeMap<String, Result<String, String>>;

/// As [`build_index`], with the output of the calculation scripts
/// (`PLAN.md` Part 5.9, check 9). `glossary.md` among `files` gives the
/// replaced words of check 7.
pub fn build_index_with(
    files: &[(String, String)],
    params_toml: &str,
    gdd: &str,
    calc: &CalcOutputs,
) -> Result<Index, Vec<CheckError>> {
    build_index_checked(files, params_toml, gdd, calc, None)
}

/// As [`build_index_with`]. `decisions` holds the names of the files of
/// `docs/decisions/`. With it, a rule whose line `Origin:` or `Withdrawn
/// by:` names a decision file that the set lacks is an error. `None`
/// means that the directory was not read, and the names are not checked.
pub fn build_index_checked(
    files: &[(String, String)],
    params_toml: &str,
    gdd: &str,
    calc: &CalcOutputs,
    decisions: Option<&BTreeSet<String>>,
) -> Result<Index, Vec<CheckError>> {
    let mut scan = Scan::default();
    let params_table = match parse_params(params_toml) {
        Ok(table) => table,
        Err(error) => {
            scan.errors.push(error);
            toml::Table::new()
        }
    };
    let entry_tables = entries(&params_table);
    let parameters: BTreeMap<String, ParameterKind> = entry_tables
        .iter()
        .filter_map(|(path, table)| Some((path.clone(), parameter_kind(table)?)))
        .collect();
    let sections = gdd_sections(gdd);
    let questions_text = files
        .iter()
        .find(|(name, _)| name == QUESTIONS_FILE)
        .map_or("", |(_, text)| text.as_str());
    let questions = question_identifiers(questions_text);
    let question_statuses = question_statuses(questions_text);
    scan.errors.extend(question_errors(questions_text));
    let glossary = files
        .iter()
        .find(|(name, _)| name == GLOSSARY_FILE)
        .map_or("", |(_, text)| text.as_str());

    let mut sorted: Vec<&(String, String)> =
        files.iter().filter(|(name, _)| name.ends_with(".md")).collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let mut rule_files = 0;
    for (name, text) in sorted {
        if CITING_FILES.contains(&name.as_str()) {
            let mut fence: Fence = None;
            for (index, line) in text.lines().enumerate() {
                if !fence_step(&mut fence, line) {
                    scan.check_line(name, index + 1, line, &parameters, &sections, true);
                }
            }
        } else if !NON_RULE_FILES.contains(&name.as_str()) {
            rule_files += 1;
            scan_rule_file(name, text, &parameters, &sections, &mut scan);
        }
    }
    let Scan {
        mut rules,
        rule_citations,
        mut errors,
        files: rule_file_data,
    } = scan;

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
    for citation in rule_citations {
        if !first_seen.contains_key(citation.text.as_str()) {
            errors.push(CheckError::UnknownRule {
                id: citation.text,
                file: citation.file,
                line: citation.line,
            });
        }
    }

    if let Some(decisions) = decisions {
        for rule in &rules {
            for (key, text) in [("Origin", &rule.origin), ("Withdrawn by", &rule.withdrawn_by)] {
                for decision in decision_files(text) {
                    if !decisions.contains(&decision) {
                        errors.push(CheckError::MalformedFile {
                            file: rule.file.clone(),
                            line: rule.line,
                            message: format!(
                                "rule {}: the line `{key}:` names docs/decisions/{decision}, and that file does not exist",
                                rule.id
                            ),
                        });
                    }
                }
            }
        }
    }

    let rule_ids: BTreeSet<&str> = first_seen.keys().copied().collect();
    let mut citing_rules: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for rule in &rules {
        for param in &rule.params {
            citing_rules.entry(param).or_default().insert(&rule.id);
        }
    }
    let context = EntryContext {
        parameters: &parameters,
        citing_rules: &citing_rules,
        rule_ids: &rule_ids,
        questions: &questions,
        gdd_sections: &sections,
    };
    for (path, table) in &entry_tables {
        if path.is_empty() {
            errors.push(CheckError::InvalidParamsFile {
                message: "a key stands outside every table".to_string(),
            });
        } else {
            check_entry(path, table, &context, &mut errors);
        }
    }

    forms::check_rule_files(
        &rule_file_data,
        &rules,
        &forms::Context {
            parameters: &parameters,
            question_statuses: &question_statuses,
            words: &forms::glossary_words(glossary),
            calc,
        },
        &mut errors,
    );

    if !errors.is_empty() {
        return Err(errors);
    }

    rules.sort_by_key(|rule| sort_key(&rule.id));
    let parameter_counts = ParameterCounts::of(&parameters);
    let text = render(&rules, rule_files, &parameters, parameter_counts);
    Ok(Index {
        rules,
        rule_files,
        parameters,
        parameter_counts,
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

/// A parameter as a cell shows it: the identifier, and the kind in
/// brackets if the parameter has no value.
fn parameter_text(id: &str, parameters: &BTreeMap<String, ParameterKind>) -> String {
    match parameters.get(id) {
        Some(ParameterKind::Value) | None => format!("`{id}`"),
        Some(kind) => format!("`{id}` ({})", kind.label()),
    }
}

fn render(
    rules: &[Rule],
    rule_files: usize,
    parameters: &BTreeMap<String, ParameterKind>,
    counts: ParameterCounts,
) -> String {
    let mut out = String::new();
    out.push_str("# Rule index\n\n");
    out.push_str(
        "This file is generated by `tools/spec-index`. Do not edit it. \
         `spec/README.md` states its format.\n\n",
    );
    out.push_str(&format!("- Rules: {}\n", rules.len()));
    out.push_str(&format!("- Rule files: {rule_files}\n"));
    out.push_str(&format!("- Parameters in `params.toml`: {}\n", counts.total()));
    out.push_str(&format!("- Parameters with a value: {}\n", counts.with_value));
    out.push_str(&format!("- Parameters with a missing value: {}\n", counts.value_missing));
    out.push_str(&format!("- Parameters that are formula only: {}\n\n", counts.formula_only));
    out.push_str("## Rules\n\n");
    out.push_str(
        "| Rule | Status | Withdrawn by | Stated in | Origin | Parameters | Tests | Source files |\n",
    );
    out.push_str("|---|---|---|---|---|---|---|---|\n");
    for rule in rules {
        let params = rule
            .params
            .iter()
            .map(|p| parameter_text(p, parameters))
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!(
            "| `{}` | {} | {} | `{}` line {} | {} | {} | - | - |\n",
            rule.id,
            cell(&rule.status),
            cell(&rule.withdrawn_by),
            rule.file,
            rule.line,
            cell(&rule.origin),
            cell(&params),
        ));
    }
    out.push_str("\n## Parameters\n\n");
    out.push_str("| Parameter | Kind | Rules |\n");
    out.push_str("|---|---|---|\n");
    for (id, kind) in parameters {
        // `rules` is sorted, so the identifiers of a cell are sorted too.
        let citing = rules
            .iter()
            .filter(|rule| rule.params.contains(id))
            .map(|rule| format!("`{}`", rule.id))
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!("| `{id}` | {} | {} |\n", kind.label(), cell(&citing)));
    }
    out
}

/// Numbers that the command line prints after a successful run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub rules: usize,
    pub rule_files: usize,
    pub parameters: ParameterCounts,
}

/// Why a run did not write `index.md`.
#[derive(Debug)]
pub enum RunError {
    /// A file or directory could not be read or written.
    Io(String),
    /// At least one check failed.
    Checks(Vec<CheckError>),
}

/// Reads a file. A file that does not exist is read as an empty text.
fn read_or_empty(path: &Path) -> Result<String, RunError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(RunError::Io(format!("cannot read {}: {e}", path.display()))),
    }
}

/// The program that runs the calculation scripts. The environment variable
/// `SPEC_INDEX_PYTHON` names another one.
const PYTHON: &str = "python3";

/// Runs `python3 <script> <params.toml>` and returns what the script
/// printed. The script needs no network: it may import only the standard
/// library of Python. An exit code other than 0, or a program that cannot
/// be started, gives the reason as the error.
fn run_calc_script(script: &Path, params: &Path) -> Result<String, String> {
    let python = std::env::var("SPEC_INDEX_PYTHON").unwrap_or_else(|_| PYTHON.to_string());
    let output = std::process::Command::new(&python)
        .arg(script)
        .arg(params)
        .output()
        .map_err(|e| format!("cannot start `{python}`: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let last = stderr.lines().last().unwrap_or("no message");
        return Err(format!("{} ended with {}: {last}", script.display(), output.status));
    }
    String::from_utf8(output.stdout).map_err(|_| format!("{} printed text that is not UTF-8", script.display()))
}

/// Reads `<dir>/*.md`, `<dir>/params.toml`, `<dir>/../GDD.md` and the
/// names of the files of `<dir>/../docs/decisions`, runs each
/// `<dir>/calc/<file code>.py` that belongs to a rule file, and writes
/// `<dir>/index.md`. A missing `params.toml` is treated as a file
/// without parameters. A missing `GDD.md` is treated as a file without
/// sections, so every citation of a GDD section then fails.
/// If a check fails, `index.md` is not written.
pub fn run(dir: &Path) -> Result<Summary, RunError> {
    let entries = fs::read_dir(dir)
        .map_err(|e| RunError::Io(format!("cannot read directory {}: {e}", dir.display())))?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| RunError::Io(format!("cannot read {}: {e}", dir.display())))?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if !path.is_file() || !name.ends_with(".md") {
            continue;
        }
        let text = fs::read_to_string(&path)
            .map_err(|e| RunError::Io(format!("cannot read {}: {e}", path.display())))?;
        files.push((name, text));
    }
    let params = read_or_empty(&dir.join("params.toml"))?;
    let gdd = read_or_empty(&dir.join("..").join("GDD.md"))?;

    // PLAN.md Part 5.9, check 9: run the calculation script of each rule file.
    let mut calc = CalcOutputs::new();
    for (name, _) in &files {
        if NON_RULE_FILES.contains(&name.as_str()) {
            continue;
        }
        let code = forms::file_code(name);
        let script = dir.join("calc").join(format!("{code}.py"));
        if script.is_file() {
            calc.insert(code.to_string(), run_calc_script(&script, &dir.join("params.toml")));
        }
    }

    // The decision files that a rule may name. Without the directory
    // `<dir>/../docs/decisions` the names are not checked.
    let decisions_dir = dir.join("..").join("docs").join("decisions");
    let decisions: Option<BTreeSet<String>> = if decisions_dir.is_dir() {
        let entries = fs::read_dir(&decisions_dir)
            .map_err(|e| RunError::Io(format!("cannot read directory {}: {e}", decisions_dir.display())))?;
        Some(entries.flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect())
    } else {
        None
    };

    let index =
        build_index_checked(&files, &params, &gdd, &calc, decisions.as_ref()).map_err(RunError::Checks)?;
    let index_path = dir.join("index.md");
    fs::write(&index_path, &index.text)
        .map_err(|e| RunError::Io(format!("cannot write {}: {e}", index_path.display())))?;
    Ok(Summary {
        rules: index.rules.len(),
        rule_files: index.rule_files,
        parameters: index.parameter_counts,
    })
}

pub mod forms;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod forms_tests;
