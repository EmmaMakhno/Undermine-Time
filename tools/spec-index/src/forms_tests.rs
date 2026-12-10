//! Tests of the checks of `PLAN.md` Part 5.9 (`spec/README.md` section 7,
//! cases 16 to 25 and the forms of case 10). Each test changes the worked
//! example of `spec/README.md` section 12 so that it has exactly one
//! defect, and expects the error of that defect.
//!
//! The tests read `spec/README.md`, `spec/params.toml`, `spec/glossary.md`
//! and `GDD.md` of the repository.

use super::forms::*;
use super::tests::{file, rule_file};
use super::*;

/// The text of a file of the repository.
fn repo_file(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(relative);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// The questions of the repository without the sections of `W1-terrain.md`
/// and `S2-towers.md`. The tests write example files under these two names,
/// and the real questions of those files are not listed in the examples.
fn repo_questions() -> String {
    let text = repo_file("spec/questions.md");
    let mut out = String::new();
    let mut skip = false;
    for line in text.lines() {
        if line.starts_with("## ") {
            skip = line == "## W1-terrain.md" || line == "## S2-towers.md";
        }
        if !skip {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// The content of the first fenced code block after the heading `title`
/// of `spec/README.md`.
fn readme_block(title: &str) -> String {
    let readme = repo_file("spec/README.md");
    let after = readme.split_once(&format!("\n{title}\n")).unwrap_or_else(|| panic!("no heading {title}")).1;
    let mut lines = after.lines().skip_while(|line| !line.starts_with("```"));
    let fence: String = lines.next().unwrap().chars().take_while(|c| *c == '`').collect();
    let block: Vec<&str> = lines.take_while(|line| *line != fence).collect();
    block.join("\n") + "\n"
}

/// The rule file of `spec/README.md` section 12.1.
fn example() -> String {
    readme_block("### 12.1 The rule file `S2-towers.md`")
}

/// The file of the other side of the interaction of the example. Its
/// sections 4 and 8 are those of `spec/README.md` section 12.3.
fn companion() -> String {
    let sections = readme_block("### 12.3 The other side of the interaction, in `W1-terrain.md`");
    let (state, interactions) = sections.split_once("## 8. Interactions").unwrap();
    format!(
        "# W1 Terrain\n\n## 1. Header\n\n- Systems: `W-TERRAIN`\n- GDD sections: §3.1\n- Needs: none\n- Status: draft\n\
         - Version: 1\n\n## 2. Function\n\nText.\n\n## 3. Coverage of the GDD\n\n| GDD section | Sentence | Stated by |\n\
         |---|---|---|\n| §3.1 | The terrain has levels | W-TERRAIN.001 |\n\n{state}## 5. Rules\n\n### W-TERRAIN.001\n\n\
         Every cell has one `terrain.ground_level`.\n\nOrigin: GDD §3.1\n\n## 6. Parameters\n\nThis file uses no parameter.\n\n\
         ## 7. Commands and events\n\nThis file has no command and no event.\n\n## 8. Interactions{interactions}\n\
         ## 9. Tests\n\n### Case 1: a cell\n\n- Rules: W-TERRAIN.001\n- Start: a map\n- Action: none\n\
         - Expected: terrain.ground_level = 0 levels; GDD §3.1\n\n## 10. Questions for the owner\n\n\
         This file has no question.\n\n## 11. Choices of the specification\n\nThis file makes no choice.\n\n\
         ## 12. Change history\n\n- Version 1, 2027-01-10: first version.\n"
    )
}

const QUESTIONS: &str = "## S2-towers.md\n\n### Q-S2-001: Does the size of the garrison change the tower range?\n\n- Status: open\n";

/// What the script of `spec/README.md` section 12.2 prints.
const CALC: &str = "case 1: height_advantage = 5\ncase 1: tower_range = 11\ncase 2: height_advantage = 0\n\
                    case 3: tower.commands_rejected = 0\ncase 4: tower.commands_rejected = 0\n\
                    case 5: tower.commands_rejected = 1\ncase 6: height_advantage = 0\n\
                    case 7: height_advantage = 0\ncase 8: height_advantage = 1\n";

/// The errors of the tool for the example `text`, the other file
/// `other`, the questions and the output of the calculation script.
/// `questions` is added to the questions of the repository, which the
/// entries of `spec/params.toml` cite.
fn check_with(text: &str, other: &str, questions: &str, calc: Option<Result<String, String>>) -> Vec<CheckError> {
    let files = [
        file("S2-towers.md", text),
        file("W1-terrain.md", other),
        file("questions.md", &format!("{}\n{questions}", repo_questions())),
        file("glossary.md", &repo_file("spec/glossary.md")),
    ];
    let mut outputs = CalcOutputs::new();
    if let Some(output) = calc {
        outputs.insert("S2".to_string(), output);
    }
    match build_index_with(&files, &repo_file("spec/params.toml"), &repo_file("GDD.md"), &outputs) {
        Ok(_) => Vec::new(),
        Err(errors) => errors,
    }
}

fn check(text: &str) -> Vec<CheckError> {
    check_with(text, &companion(), QUESTIONS, Some(Ok(CALC.to_string())))
}

/// The example with `from` replaced by `to`. Fails if nothing changed.
fn changed(from: &str, to: &str) -> String {
    let good = example();
    let text = good.replace(from, to);
    assert_ne!(text, good, "the example does not contain: {from}");
    text
}

/// The errors of the example with `from` replaced by `to`.
fn errors_after(from: &str, to: &str) -> Vec<CheckError> {
    check(&changed(from, to))
}

/// Asserts that `errors` holds exactly one error, and that its text
/// contains `wanted`.
fn assert_one(errors: &[CheckError], wanted: &str) {
    let texts: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(texts.len(), 1, "wanted one error with \"{wanted}\": {texts:#?}");
    assert!(texts[0].contains(wanted), "wanted \"{wanted}\": {texts:#?}");
}

// The example of spec/README.md section 12 obeys every form.
#[test]
fn worked_example_of_the_readme_is_accepted() {
    assert_eq!(check(&example()), vec![]);
}

// PLAN.md Part 5.9, check 2, first half: a rule in no row of the coverage table.
#[test]
fn rule_missing_from_the_coverage_table_fails() {
    // S-TOWER.003 stands in no row. With an owner decision as origin that is allowed.
    let errors = errors_after("Origin: docs/decisions/2027-01-15-tower-commands.md", "Origin: GDD §4.3");
    assert_one(&errors, "rule S-TOWER.003 stands in no row of the coverage table");
    assert!(matches!(&errors[0], CheckError::Coverage { .. }));
    // A row with a mark does not count as a row of the rule.
    let errors = errors_after("| S-TOWER.001, S-TOWER.002 |", "| S-TOWER.002 |");
    assert_one(&errors, "rule S-TOWER.001 stands in no row");
}

// PLAN.md Part 5.9, check 2, second half: a row with neither a rule nor a mark.
#[test]
fn coverage_row_without_rule_or_mark_fails() {
    for (from, to, wanted) in [
        ("| Explanation: restates the formula of S-TOWER.002 in words |", "| see the formula |", "it must hold rule identifiers"),
        ("| Explanation: restates the formula of S-TOWER.002 in words |", "| S-TOWER.002 and the formula |", "it must hold rule identifiers"),
        ("| Explanation: restates the formula of S-TOWER.002 in words |", "| Explanation: |", "needs a reason"),
        ("| Other file: `U5-sight-fog.md` states the sight radius of a tower |", "| Other file: the file of sight |", "names the rule file"),
        ("| Question: Q-S2-001 |", "| Question: Q-S2-009 |", "is not a question of questions.md"),
        ("| §4.3 | Each level", "| §4.2 | Each level", "§4.2 is not a section of the header"),
        ("| §4.3 | Each level", "| 4.3 | Each level", "it must hold one section"),
        ("| S-TOWER.002 |\n", "| S-TOWER.002, W-TERRAIN.001 |\n", "W-TERRAIN.001 is a rule of another file"),
    ] {
        let errors = errors_after(from, to);
        assert_one(&errors, wanted);
        assert!(matches!(&errors[0], CheckError::Coverage { file, .. } if file == "S2-towers.md"), "{errors:?}");
    }
    // A row that cites a rule that does not exist: the citation fails (case 12).
    let errors = errors_after("| S-TOWER.002 |\n", "| S-TOWER.099 |\n");
    assert!(matches!(errors.as_slice(), [CheckError::UnknownRule { id, .. }] if id == "S-TOWER.099"), "{errors:?}");
}

// PLAN.md Part 5.9, check 3.
#[test]
fn rule_without_test_case_fails() {
    // No case names S-TOWER.001: cases 1 and 2 name it with S-TOWER.002, cases 6 to 8 alone.
    let text = changed("- Rules: S-TOWER.001, S-TOWER.002", "- Rules: S-TOWER.002").replace("- Rules: S-TOWER.001\n", "- Rules: S-TOWER.002\n");
    let errors = check(&text);
    assert_eq!(
        errors,
        vec![CheckError::RuleWithoutTest { id: "S-TOWER.001".to_string(), file: "S2-towers.md".to_string(), line: 36 }]
    );
}

// PLAN.md Part 5.9, check 4, both directions.
#[test]
fn parameters_cited_and_listed_must_agree() {
    let errors = errors_after("- param:tower.range.base", "This file uses no parameter.");
    assert_one(&errors, "rule S-TOWER.002 cites tower.range.base, and the section `## 6. Parameters` does not list it");
    assert!(matches!(&errors[0], CheckError::ParameterList { .. }));
    let errors = errors_after("- param:tower.range.base", "- param:tower.range.base\n- param:unit.move.speed");
    assert_one(&errors, "unit.move.speed is listed, and no active rule of the file cites it");
    assert!(matches!(&errors[0], CheckError::ParameterList { .. }));
    let errors = errors_after("- param:tower.range.base", "- param:tower.range.base\n- param:tower.range.base");
    assert_one(&errors, "listed twice");
    let errors = errors_after("- param:tower.range.base", "- param:tower.range.base, the base range");
    assert!(errors.iter().any(|e| e.to_string().contains("does not have the form `- param:<identifier>`")), "{errors:?}");
}

// PLAN.md Part 5.9, check 5.
#[test]
fn state_value_without_reversible_or_ledger_fails() {
    for kind in ["persistent", "reversible state", "Ledger", "-"] {
        let errors = errors_after("| 0 | ledger |", &format!("| 0 | {kind} |"));
        assert_eq!(
            errors,
            vec![CheckError::StateWithoutKind {
                file: "S2-towers.md".to_string(),
                line: 32,
                name: "tower.commands_rejected".to_string(),
                found: kind.to_string(),
            }]
        );
    }
    // An empty cell is a malformed row.
    assert_one(&errors_after("| 0 | ledger |", "| 0 | |"), "needs 6 cells, and none of them empty");
}

// PLAN.md Part 5.9, check 6, first half: the interaction cites a rule that does not exist.
#[test]
fn interaction_with_a_rule_that_does_not_exist_fails() {
    // The other file lists no interaction here, so the citation is the one defect.
    let other = companion().replace("| W-TERRAIN.001 | is read by | S-TOWER.001 | `terrain.ground_level` |\n", "");
    assert_ne!(other, companion());
    let other = other.replace("| Rule | Kind | Other rule | State value |\n|---|---|---|---|\n", "This file has no interaction.\n");
    let text = changed("| reads | W-TERRAIN.001 |", "| reads | W-TERRAIN.002 |");
    let errors = check_with(&text, &other, QUESTIONS, Some(Ok(CALC.to_string())));
    assert!(matches!(errors.as_slice(), [CheckError::UnknownRule { id, .. }] if id == "W-TERRAIN.002"), "{errors:?}");
    let errors = errors_after("| S-TOWER.001 | reads |", "| S-TOWER.004 | reads |");
    assert!(errors.iter().any(|e| matches!(e, CheckError::UnknownRule { id, .. } if id == "S-TOWER.004")), "{errors:?}");
    assert!(errors.iter().any(|e| matches!(e, CheckError::Interaction { .. })), "{errors:?}");
}

// PLAN.md Part 5.9, check 6, second half: both files list the interaction.
#[test]
fn interaction_that_the_other_file_does_not_list_fails() {
    let table = "| Rule | Kind | Other rule | State value |\n|---|---|---|---|\n";
    // The other file lacks the row.
    let other = companion().replace(
        &format!("{table}| W-TERRAIN.001 | is read by | S-TOWER.001 | `terrain.ground_level` |"),
        "This file has no interaction.",
    );
    assert_ne!(other, companion());
    let errors = check_with(&example(), &other, QUESTIONS, Some(Ok(CALC.to_string())));
    assert_one(&errors, "W1-terrain.md does not list the same interaction from its side: | W-TERRAIN.001 | is read by | S-TOWER.001 | terrain.ground_level |");
    assert!(matches!(&errors[0], CheckError::Interaction { file, .. } if file == "S2-towers.md"));
    // This file lacks the row.
    let errors = errors_after(
        &format!("{table}| S-TOWER.001 | reads | W-TERRAIN.001 | `terrain.ground_level` |"),
        "This file has no interaction.",
    );
    assert_one(&errors, "S2-towers.md does not list the same interaction from its side");
    assert!(matches!(&errors[0], CheckError::Interaction { file, .. } if file == "W1-terrain.md"));
    // The two rows name different kinds: both rows fail.
    let errors = errors_after("| S-TOWER.001 | reads |", "| S-TOWER.001 | changes |");
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors.iter().all(|e| matches!(e, CheckError::Interaction { .. })));
}

#[test]
fn malformed_interaction_rows_fail() {
    for (from, to, wanted) in [
        ("| S-TOWER.001 | reads |", "| S-TOWER.001 | uses |", "the kind \"uses\" is not one of"),
        ("| reads | W-TERRAIN.001 |", "| reads | S-TOWER.002 |", "holds S-TOWER.002, a rule of this file"),
        ("| reads | W-TERRAIN.001 |", "| reads | the terrain |", "is not one rule identifier"),
        ("| W-TERRAIN.001 | `terrain.ground_level` |", "| W-TERRAIN.001 | `terrain.height` |", "`terrain.height` is not listed in the section `## 4. State` of W1-terrain.md"),
    ] {
        let errors = errors_after(from, to);
        assert!(errors.iter().any(|e| matches!(e, CheckError::Interaction { .. }) && e.to_string().contains(wanted)), "{wanted}: {errors:?}");
    }
}

// PLAN.md Part 5.9, check 7, first half: every word of the list.
#[test]
fn every_open_word_in_a_rule_fails() {
    for word in OPEN_WORDS {
        let errors = errors_after("A result below 0 is replaced by 0.", &format!("A result below 0 is {word} replaced by 0."));
        assert_eq!(
            errors,
            vec![CheckError::OpenWording {
                id: "S-TOWER.001".to_string(),
                file: "S2-towers.md".to_string(),
                line: 38,
                word: (*word).to_string(),
            }],
            "{word}"
        );
    }
    // Capital letters are ignored; a part of another word is not a word of the list.
    assert_one(&errors_after("A result below 0", "Usually a result below 0"), "\"usually\"");
    let errors = errors_after("A result below 0", "The mayor's soonest roundabout: a result below 0");
    assert_eq!(errors, vec![]);
}

#[test]
fn the_readme_holds_the_list_of_open_words() {
    let readme = repo_file("spec/README.md");
    let line = readme.lines().find(|line| line.starts_with("**The list.**")).expect("the line of the list");
    let quoted: Vec<&str> = line.split('"').skip(1).step_by(2).collect();
    assert_eq!(quoted, OPEN_WORDS, "spec/README.md section 11 and OPEN_WORDS differ");
    // The eleven words of PLAN.md Part 5.8, condition 7.
    for word in ["about", "roughly", "usually", "normally", "should", "may", "and so on", "for example", "quickly", "soon", "nearby"] {
        assert!(OPEN_WORDS.contains(&word), "{word}");
    }
}

// PLAN.md Part 5.9, check 7, second half: the list comes from spec/glossary.md.
#[test]
fn replaced_word_of_the_glossary_in_a_rule_fails() {
    for (word, chosen) in [("top unit", "garrison"), ("opponent", "enemy"), ("opponents", "enemy"), ("Weapon Range", "tower range"), ("alert", "attack alert")] {
        let errors = errors_after("that names a unit whose", &format!("that names a {word} whose"));
        let stored = word.to_lowercase();
        let stored = if word == "opponents" { "opponent" } else { stored.as_str() };
        assert_eq!(
            errors,
            vec![CheckError::ReplacedWord {
                id: "S-TOWER.003".to_string(),
                file: "S2-towers.md".to_string(),
                line: 51,
                word: stored.to_string(),
                chosen: chosen.to_string(),
            }],
            "{word}"
        );
    }
    // A chosen word that contains a replaced word, a word with a condition
    // in brackets, and a part of another word are not reported.
    for word in ["unit with an attack alert", "defeated unit", "unhealthy unit"] {
        assert_eq!(errors_after("that names a unit whose", &format!("that names a {word} whose")), vec![], "{word}");
    }
}

#[test]
fn replaced_words_are_read_from_the_glossary() {
    let words = glossary_words(&repo_file("spec/glossary.md"));
    assert!(words.replaced.len() >= 35, "{}", words.replaced.len());
    for (word, chosen) in [("elevation level", "level"), ("terrain level", "level"), ("health", "hit points"), ("2 · 2 · 2", "2 Melee · 2 Magic · 2 Ranged")] {
        assert!(words.replaced.contains(&(word.to_string(), chosen.to_string())), "{word}");
    }
    assert!(words.replaced.iter().all(|(word, _)| !word.contains('(')));
    assert!(!words.replaced.iter().any(|(word, _)| word.starts_with("defeated") || word.starts_with("combining")));
    assert!(words.chosen.contains(&"attack alert".to_string()));

    let sample = "## Words\n\n### Chosen words\n\nText.\n\n| Chosen word | Words no longer used in the GDD | Still used |\n|---|---|---|\n\
                  | pile | spoil heap, heap | |\n| barracks | | text |\n| eliminated | defeated (of a player) | |\n\n### Short forms\n\n| a | b, c | |\n";
    assert_eq!(
        glossary_words(sample),
        GlossaryWords {
            replaced: vec![("spoil heap".to_string(), "pile".to_string()), ("heap".to_string(), "pile".to_string())],
            chosen: vec!["pile".to_string(), "barracks".to_string(), "eliminated".to_string()],
        }
    );
    // Without glossary.md no word is replaced.
    assert_eq!(glossary_words(""), GlossaryWords::default());
}

// PLAN.md Part 5.9, check 8.
#[test]
fn number_in_a_rule_outside_a_parameter_reference_fails() {
    for (to, number) in [
        ("A result below 2 is replaced by 0.", "2"),
        ("A result below 0 is replaced by 0. The base is 6 cells.", "6"),
        ("A result below 0 is replaced by 0.5.", "0.5"),
        ("A result below 0 is replaced by 1,400.", "1,400"),
        ("A result below 0 is replaced by 0, in 100 percent of the cases.", "100"),
    ] {
        let errors = errors_after("A result below 0 is replaced by 0.", to);
        assert_eq!(
            errors,
            vec![CheckError::NumberInRule {
                id: "S-TOWER.001".to_string(),
                file: "S2-towers.md".to_string(),
                line: 38,
                number: number.to_string(),
            }],
            "{to}"
        );
    }
    assert_eq!(
        numbers_of_statement("F1, step_3, W-WATER.014, §4.3, param:a.b2.c_3, Q-F1-003, A-L10N.002; 0 and 1; 0.5, 1,400 and 12."),
        ["0", "1", "0.5", "1,400", "12"]
    );
    // docs/tasks/PP1-18-review.md, T 1: digits that a letter follows directly
    // are a number, reported with the letters, and never an allowed number.
    for (sentence, number) in [
        ("It lasts 30s.", "30s"),
        ("It adds 5cells.", "5cells"),
        ("It adds 2x the range.", "2x"),
        ("It adds 3rd.", "3rd"),
        ("It adds 1e6.", "1e6"),
        ("It adds 0x10.", "0x10"),
        ("It is the 1st unit.", "1st"),
        ("It lasts 0s.", "0s"),
        ("It lasts 1.5s.", "1.5s"),
    ] {
        let errors = errors_after("A result below 0 is replaced by 0.", &format!("A result below 0 is replaced by 0. {sentence}"));
        assert_eq!(
            errors,
            vec![CheckError::NumberInRule {
                id: "S-TOWER.001".to_string(),
                file: "S2-towers.md".to_string(),
                line: 38,
                number: number.to_string(),
            }],
            "{sentence}"
        );
    }
    assert_eq!(numbers_of_statement("30s, 2x and 0x10; F1, step_3, L10N and x2"), ["30s", "2x", "0x10"]);
    assert_eq!(ALLOWED_NUMBERS, ["0", "1"]);
}

// spec/README.md section 8, choice 17: the checks of words and numbers,
// of coverage and of tests do not apply to a withdrawn rule.
#[test]
fn withdrawn_rule_is_not_checked_for_words_numbers_coverage_and_tests() {
    let rules = "### S-TOWER.001\n\nText.\n\nOrigin: GDD §4.3\n\n### S-TOWER.002\n\nA tower should usually hit an opponent within 6 cells.\n\n\
                 Origin: GDD §4.3\nStatus: withdrawn\nWithdrawn by: docs/decisions/2027-01-15-tower-targets.md\n";
    let text = rule_file(rules).replace("S-TOWER.001, S-TOWER.002", "S-TOWER.001");
    let files = [file("S2-towers.md", &text), file("glossary.md", &repo_file("spec/glossary.md"))];
    assert!(build_index(&files, super::tests::PARAMS, super::tests::GDD).is_ok());
    // The same rule, active, fails each check.
    let active = text.replace("Status: withdrawn\nWithdrawn by: docs/decisions/2027-01-15-tower-targets.md\n", "");
    let files = [file("S2-towers.md", &active), file("glossary.md", &repo_file("spec/glossary.md"))];
    let errors = build_index(&files, super::tests::PARAMS, super::tests::GDD).unwrap_err();
    let kinds: Vec<&str> = errors
        .iter()
        .map(|e| match e {
            CheckError::Coverage { .. } => "coverage",
            CheckError::RuleWithoutTest { .. } => "test",
            CheckError::OpenWording { .. } => "open word",
            CheckError::ReplacedWord { .. } => "replaced word",
            CheckError::NumberInRule { .. } => "number",
            _ => "other",
        })
        .collect();
    assert_eq!(kinds, ["coverage", "test", "open word", "open word", "replaced word", "number"], "{errors:?}");
}

// PLAN.md Part 5.9, check 9.
#[test]
fn computed_number_that_differs_from_the_script_fails() {
    let errors = errors_after("tower_range = 11 cells; computed S2.py", "tower_range = 12 cells; computed S2.py");
    assert_one(&errors, "case 1: tower_range is 12 in the file, and calc/S2.py computes 11");
    assert!(matches!(&errors[0], CheckError::ComputedNumber { line: 87, .. }), "{errors:?}");
    // The comparison is a comparison of text.
    assert_one(&errors_after("tower_range = 11 cells; computed", "tower_range = 11.0 cells; computed"), "is 11.0 in the file");

    let run = |calc: Option<Result<String, String>>| check_with(&example(), &companion(), QUESTIONS, calc);
    assert_one(&run(None), "the script calc/S2.py does not exist");
    assert_one(&run(Some(Err("exit status: 1: NameError".to_string()))), "gave no output: exit status: 1: NameError");
    assert_one(&run(Some(Ok(CALC.replace("case 2: height_advantage = 0\n", "")))), "printed no line `case 2: height_advantage = ...`");
    assert_one(&run(Some(Ok(format!("{CALC}done\n")))), "the script printed the line \"done\"");
    assert_one(&run(Some(Ok(format!("{CALC}case 6: x = 1/3\n")))), "which is not exact decimal text");
    assert_one(&run(Some(Ok(format!("{CALC}case 1: tower_range = 11\n")))), "printed case 1: tower_range twice");
    // A line that no expected number names is not an error.
    assert_eq!(run(Some(Ok(format!("{CALC}case 9: other = 3\n")))), vec![]);
    assert!(run(None).iter().all(|e| matches!(e, CheckError::ComputedNumber { .. })));
}

/// A directory `<temporary directory>/<name>/spec` with the example, the
/// other file, the script of the example and the files of the repository
/// that the tool reads.
fn scratch_spec(name: &str, script: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("spec-index-forms-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let dir = root.join("spec");
    fs::create_dir_all(dir.join("calc")).unwrap();
    fs::write(root.join("GDD.md"), repo_file("GDD.md")).unwrap();
    fs::write(dir.join("params.toml"), repo_file("spec/params.toml")).unwrap();
    fs::write(dir.join("glossary.md"), repo_file("spec/glossary.md")).unwrap();
    fs::write(dir.join("questions.md"), format!("{}\n{QUESTIONS}", repo_questions())).unwrap();
    fs::write(dir.join("S2-towers.md"), example()).unwrap();
    fs::write(dir.join("W1-terrain.md"), companion()).unwrap();
    fs::write(dir.join("calc").join("S2.py"), script).unwrap();
    dir
}

// PLAN.md Part 5.9, check 9: the tool runs the script itself.
#[test]
fn run_executes_the_calculation_script() {
    let script = readme_block("### 12.2 The calculation script `calc/S2.py`");
    let dir = scratch_spec("calc", &script);
    let summary = run(&dir).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(summary.rules, 4);
    assert_eq!(summary.rule_files, 2);

    // The output of the script of the README is the text that the other tests use.
    let python = std::env::var("SPEC_INDEX_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let output = std::process::Command::new(python)
        .arg(dir.join("calc").join("S2.py"))
        .arg(dir.join("params.toml"))
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(output.stdout).unwrap(), CALC);

    // A changed parameter changes the output, and the file then fails.
    let params = repo_file("spec/params.toml").replace("[tower.range.base]\nvalue = \"6\"", "[tower.range.base]\nvalue = \"7\"");
    assert_ne!(params, repo_file("spec/params.toml"));
    fs::write(dir.join("params.toml"), params).unwrap();
    fs::remove_file(dir.join("index.md")).unwrap();
    let Err(RunError::Checks(errors)) = run(&dir) else {
        panic!("the run must fail");
    };
    assert!(errors.iter().any(|e| e.to_string().contains("case 1: tower_range is 11 in the file, and calc/S2.py computes 12")), "{errors:?}");
    assert!(!dir.join("index.md").exists());
    fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}

#[test]
fn run_fails_when_the_calculation_script_fails() {
    let dir = scratch_spec("calcfail", "import sys\nprint('case 1: height_advantage = 5')\nsys.exit(3)\n");
    let Err(RunError::Checks(errors)) = run(&dir) else {
        panic!("the run must fail");
    };
    assert_one(&errors, "gave no output");
    assert!(matches!(&errors[0], CheckError::ComputedNumber { .. }));
    // Without the script the file fails too.
    fs::remove_file(dir.join("calc").join("S2.py")).unwrap();
    let Err(RunError::Checks(errors)) = run(&dir) else {
        panic!("the run must fail");
    };
    assert_one(&errors, "the script calc/S2.py does not exist");
    fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}

// PLAN.md Part 5.9, check 10, as spec/README.md section 10.7 states it.
#[test]
fn open_question_in_a_reviewed_or_accepted_file_fails() {
    const MARKED: &str = "- Q-S2-001 (written for the recommended option)";
    // Reviewed, and not marked as written for the recommended option.
    let text = changed("- Status: draft", "- Status: reviewed").replace(MARKED, "- Q-S2-001");
    let errors = check(&text);
    assert_one(&errors, "question Q-S2-001: the file has the status reviewed, the question is not answered");
    assert!(matches!(&errors[0], CheckError::OpenQuestion { question, .. } if question == "Q-S2-001"));
    // Accepted: the mark does not help.
    let errors = errors_after("- Status: draft", "- Status: accepted");
    assert_one(&errors, "question Q-S2-001: the file has the status accepted, and the question is not answered");
    assert!(matches!(&errors[0], CheckError::OpenQuestion { .. }));
    // A question without a line `- Status:` is not answered.
    let no_status = QUESTIONS.replace("- Status: open\n", "");
    let errors = check_with(&changed("- Status: draft", "- Status: accepted"), &companion(), &no_status, Some(Ok(CALC.to_string())));
    assert!(matches!(errors.as_slice(), [CheckError::OpenQuestion { .. }]), "{errors:?}");

    // Reviewed with the mark (docs/decisions/2026-12-09-pipeline.md), and a draft: no error.
    assert_eq!(errors_after("- Status: draft", "- Status: reviewed"), vec![]);
    assert_eq!(check(&example().replace(MARKED, "- Q-S2-001")), vec![]);

    // Answered: the file can be accepted once the marks are removed.
    let answered = QUESTIONS.replace("- Status: open", "- Status: answered");
    let accepted = changed("- Status: draft", "- Status: accepted");
    let errors = check_with(&accepted, &companion(), &answered, Some(Ok(CALC.to_string())));
    let texts: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(texts.len(), 2, "{texts:?}");
    assert!(texts.iter().any(|e| e.contains("rule S-TOWER.002 is marked with Q-S2-001, and the question is answered")));
    assert!(texts.iter().any(|e| e.contains("Q-S2-001 is answered; remove the text")));
    let clean = accepted.replace(MARKED, "- Q-S2-001").replace("Origin: GDD §4.3\nQuestion: Q-S2-001\n", "Origin: GDD §4.3\n");
    assert_eq!(check_with(&clean, &companion(), &answered, Some(Ok(CALC.to_string()))), vec![]);
}

#[test]
fn questions_of_the_file_must_be_listed() {
    const MARKED: &str = "- Q-S2-001 (written for the recommended option)";
    for (to, wanted) in [
        ("This file has no question.", "questions.md holds Q-S2-001"),
        ("- Q-S2-001 (open)", "does not have the form `- <question identifier>`"),
        ("- Q-S2-001 (written for the recommended option)\n- Q-S2-002", "cited question Q-S2-002 does not exist"),
        ("", "states nothing"),
    ] {
        let errors = errors_after(MARKED, to);
        assert!(errors.iter().any(|e| matches!(e, CheckError::MalformedFile { .. }) && e.to_string().contains(wanted)), "{wanted}: {errors:?}");
    }
    assert_one(&errors_after("Question: Q-S2-001\n", "Question: Q-S2-007\n"), "rule S-TOWER.002: cited question Q-S2-007 does not exist");
    // A question with another file code that a rule depends on must be listed.
    let questions = format!("{QUESTIONS}\n## Other\n\n### Q-GEN-901: A question?\n\n- Status: open\n\n### Q-GEN-902: No status?\n");
    let text = changed("Question: Q-S2-001\n", "Question: Q-GEN-901\n");
    let errors = check_with(&text, &companion(), &questions, Some(Ok(CALC.to_string())));
    assert_one(&errors, "rule S-TOWER.002 is marked with Q-GEN-901, and the section `## 10. Questions for the owner` does not list it");
    assert_eq!(
        question_statuses(&questions).into_iter().collect::<Vec<_>>(),
        [
            ("Q-GEN-901".to_string(), "open".to_string()),
            ("Q-GEN-902".to_string(), String::new()),
            ("Q-S2-001".to_string(), "open".to_string())
        ]
    );
}

// spec/README.md section 7, case 10: the forms of section 10.
#[test]
fn forms_of_the_sections_are_checked() {
    for (from, to, wanted) in [
        // Section 2.
        ("A tower attacks enemy units inside its tower range. The tower range grows with the height of the top of the tower above the ground on which the target stands. A player can name the unit that a tower attacks.\n", "", "the section `## 2. Function` has no text"),
        // Tables.
        ("| GDD section | Sentence | Stated by |", "| Section | Sentence | Rules |", "the table of the section `## 3. Coverage of the GDD` must have the columns GDD section | Sentence | Stated by"),
        ("| Name | Type | Unit | Range | Start | Kind |\n|---|---|---|---|---|---|", "| Name | Type | Unit | Range | Start |\n|---|---|---|---|---|", "the table of the section `## 4. State` must have the columns"),
        ("| whole number | none | 0 or more | 0 | ledger |", "| whole number | 0 or more | 0 | ledger |", "needs 6 cells"),
        ("| `tower.height` |", "| `Tower Height` |", "is not a name of a state value"),
        ("| Choice | Rule | Why a player cannot see or use the difference |", "| Choice | Rule | Reason |", "the table of the section `## 11. Choices of the specification` must have the columns"),
        ("not after | S-TOWER.001, S-TOWER.002 |", "not after | the rule of the range |", "the cell \"Rule\" of a choice holds the identifiers of rules of this file"),
        ("not after | S-TOWER.001, S-TOWER.002 |", "not after | W-TERRAIN.001 |", "the cell \"Rule\" of a choice holds the identifiers of rules of this file"),
        // A section that states nothing.
        ("- param:tower.range.base\n", "", "the section `## 6. Parameters` states nothing; a section that has nothing to state holds the sentence \"This file uses no parameter.\""),
        ("- param:tower.range.base\n", "- param:tower.range.base\n\nThis file uses no parameter.\n", "has content and the sentence"),
        // Commands and events.
        ("### Command: `tower_target`", "### `tower_target`", "must start with `Command: ` or `Event: `"),
        ("- Given by: the player who owns the tower\n", "", "the command has no line `- Given by:`"),
        ("- Arguments: tower (identifier of a tower of the player), unit (identifier of an enemy unit)", "- Arguments:", "the line `- Arguments:` is empty"),
        ("- Rejected by: S-TOWER.003", "- Rejected by: the rule of the range", "the line `- Rejected by:` of a command cites a rule identifier"),
        ("- Reported by: S-TOWER.003\n", "", "the event has no line `- Reported by:`"),
        ("- Content: tower (identifier of the tower), unit (identifier of the unit)\n", "", "the event has no line `- Content:`"),
        // Tests.
        ("### Case 2: the unit", "### Test 2: the unit", "does not have the form `Case <whole number from 1>: <title>`"),
        ("### Case 2: the unit", "### Case 1: the unit", "the case number 1 stands twice"),
        ("### Case 5: the unit", "### Case 05: the unit", "does not have the form `Case <whole number from 1>: <title>`"),
        ("- Action: one tick\n- Expected: height_advantage = 5", "- Expected: height_advantage = 5", "case 1 has no line `- Action:`"),
        ("- Expected: tower.commands_rejected = 1; computed S2.py\n", "", "case 5 has no line `- Expected:`"),
        ("- Rules: S-TOWER.003\n- Start: the state of case 3; the distance is 12 cells", "- Rules: the rule of rejection\n- Start: the state of case 3; the distance is 12 cells", "the line `- Rules:` of case 5 cites no rule identifier"),
        ("tower_range = 6 cells; GDD §4.3", "tower_range = 6 cells", "an expected number names no source"),
        ("tower_range = 6 cells; GDD §4.3", "tower_range is 6 cells; GDD §4.3", "an expected number has no `=`"),
        ("tower_range = 6 cells; GDD §4.3", "tower_range = six cells; GDD §4.3", "\"six\" is not a number in exact decimal text"),
        ("tower_range = 6 cells; GDD §4.3", "Tower Range = 6 cells; GDD §4.3", "is not a name of an expected number"),
        ("tower_range = 6 cells; GDD §4.3", "tower_range = 6 cells; typed by hand", "is neither `GDD §<section>` nor `computed <file code>.py`"),
        ("height_advantage = 0 levels; computed S2.py", "height_advantage = 0 levels; computed S3.py", "a computed number of this file names the script `S2.py`"),
        // Change history.
        ("- Version 2, 2027-01-15: S-TOWER.003 added for the decision on tower commands.\n", "", "has no line for version 2 of the header"),
        ("- Version 1, 2027-01-14: first version.", "- Version 1, 14 January 2027: first version.", "does not have the form `- Version <number>, <YYYY-MM-DD>: <what changed>`"),
    ] {
        let errors = errors_after(from, to);
        assert!(
            errors.iter().any(|e| matches!(e, CheckError::MalformedFile { file, .. } if file == "S2-towers.md") && e.to_string().contains(wanted)),
            "{wanted}: {errors:#?}"
        );
    }
}

// spec/README.md section 10.3: one file lists a state value.
#[test]
fn state_value_listed_in_two_files_fails() {
    let errors = errors_after("| `tower.height` |", "| `terrain.ground_level` |");
    assert!(
        errors.iter().any(|e| e.to_string().contains("the state value `terrain.ground_level` is already listed in S2-towers.md")),
        "{errors:?}"
    );
}

#[test]
fn file_code_is_the_text_before_the_first_hyphen() {
    assert_eq!(file_code("F1-numbers-time-jobs.md"), "F1");
    assert_eq!(file_code("S2-towers.md"), "S2");
    assert_eq!(file_code("notes.md"), "notes");
}

// The differences of docs/tasks/PP1-18-review.md. Each test below gives the
// tool the form of a defect that the review found accepted, and expects
// the error.

// T 2 (checks 4, 7 and 8): a fenced code block inside a rule is not read,
// so it is an error itself.
#[test]
fn fenced_code_block_in_a_rule_fails() {
    for block in [
        "```\ncost = param:tower.build.cost * 3\n```",
        "```\nrange = base + 6\n```",
        "~~~text\nthe tower should usually attack about 7 units\n~~~",
    ] {
        let errors = errors_after("The unit of the sum is cells.\n", &format!("The unit of the sum is cells.\n\n{block}\n"));
        assert_one(&errors, "a fenced code block stands in the section `## 5. Rules`");
        assert!(matches!(&errors[0], CheckError::MalformedFile { line: 46, .. }), "{errors:?}");
    }
    // A block in another section is not an error.
    assert_eq!(errors_after("A player can name the unit that a tower attacks.\n", "A player can name the unit.\n\n```\nrange = base + 6\n```\n"), vec![]);
}

// T 3 (checks 7 and 8): the text of a heading of level 4 inside a rule is
// part of the statement.
#[test]
fn heading_of_level_4_inside_a_rule_is_checked() {
    let with = |heading: &str| errors_after("The unit of the sum is cells.\n", &format!("The unit of the sum is cells.\n\n{heading}\n"));
    let errors = with("#### Usually nearby");
    let words: Vec<String> = errors
        .iter()
        .map(|e| match e {
            CheckError::OpenWording { id, line: 46, word, .. } if id == "S-TOWER.002" => word.clone(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(words, ["usually", "nearby"]);
    let errors = with("#### Table of 6 values");
    assert!(matches!(errors.as_slice(), [CheckError::NumberInRule { id, line: 46, number, .. }] if id == "S-TOWER.002" && number == "6"), "{errors:?}");
    let errors = with("##### The top unit");
    assert!(matches!(errors.as_slice(), [CheckError::ReplacedWord { word, .. }] if word == "top unit"), "{errors:?}");
    assert_eq!(with("#### The sum"), vec![]);
}

// T 4 (check 7): a phrase of several words that a line break divides.
#[test]
fn phrase_broken_over_two_lines_fails() {
    for (first, second, word) in [
        ("It attacks and so", "on.", "and so on"),
        ("It attacks for", "example a unit.", "for example"),
        ("It attacks a unit close", "to it.", "close to"),
        ("It attacks if", "possible.", "if possible"),
    ] {
        let errors = errors_after("A result below 0 is replaced by 0.", &format!("A result below 0 is replaced by 0.\n{first}\n{second}"));
        assert_eq!(
            errors,
            vec![CheckError::OpenWording {
                id: "S-TOWER.001".to_string(),
                file: "S2-towers.md".to_string(),
                // The line on which the phrase starts.
                line: 39,
                word: word.to_string(),
            }],
            "{word}"
        );
    }
    // A replaced word of the glossary, also across an empty line.
    for between in ["\n", "\n\n"] {
        let errors = errors_after("that names a unit whose", &format!("that names a top{between}unit whose"));
        assert_eq!(
            errors,
            vec![CheckError::ReplacedWord {
                id: "S-TOWER.003".to_string(),
                file: "S2-towers.md".to_string(),
                line: 51,
                word: "top unit".to_string(),
                chosen: "garrison".to_string(),
            }]
        );
    }
    // The last word of one rule and the first word of the next rule are not one phrase.
    let errors = errors_after("A result below 0 is replaced by 0.\n\nOrigin: GDD §4.3\n\n### S-TOWER.002\n\nIn the tick step", "A result below 0 is replaced by 0, if\n\nOrigin: GDD §4.3\n\n### S-TOWER.002\n\nPossible in the tick step");
    assert_eq!(errors, vec![]);
}

// T 5 (check 9): a line of a case that is not one of the four kinds of
// line is not read, so it is an error itself.
#[test]
fn line_of_a_case_that_is_not_one_of_the_four_kinds_fails() {
    let good = "- Expected: tower_range = 11 cells; computed S2.py\n";
    for line in [
        "  - Expected: tower_range = 12 cells; computed S2.py",
        "* Expected: tower_range = 12 cells; computed S2.py",
        "- expected: tower_range = 12 cells; computed S2.py",
        "The tower range is 12 cells (computed).",
        "- Note: the tower range is 12 cells",
        "#### tower_range = 12",
        "| tower_range | 12 |",
    ] {
        let errors = errors_after(good, &format!("{good}{line}\n"));
        assert_eq!(errors.len(), 1, "{line}: {errors:?}");
        assert!(matches!(&errors[0], CheckError::MalformedFile { line: 88, .. }), "{line}: {errors:?}");
    }
    assert_one(
        &errors_after(good, &format!("{good}The tower range is 12 cells (computed).\n")),
        "stands in a test case and is not one of its four kinds of line",
    );
    // A second number on one line, and text after the source.
    assert_one(
        &errors_after(good, "- Expected: tower_range = 11 cells, other = 99; computed S2.py\n"),
        "an `Expected:` line states one number; \"11 cells, other = 99\" holds a second `=`",
    );
    assert_one(
        &errors_after("tower_range = 6 cells; GDD §4.3", "tower_range = 6 cells; GDD §4.3; other = 99"),
        "is neither `GDD §<section>` nor `computed <file code>.py`",
    );
    // Text before the first case is allowed (spec/README.md section 10.6).
    assert_eq!(errors_after("## 9. Tests\n", "## 9. Tests\n\nA probe is a rule that exists only in a test.\n"), vec![]);
}

// T 6 (check 10): a question that a row of the coverage table cites is
// listed in section 10, and check 10 then reads its status.
#[test]
fn question_of_the_coverage_table_must_be_listed() {
    let questions = format!("{QUESTIONS}\n## Other\n\n### Q-GEN-901: A question?\n\n- Status: open\n");
    let cited = changed("| Question: Q-S2-001 |", "| Question: Q-GEN-901 |");
    let errors = check_with(&cited, &companion(), &questions, Some(Ok(CALC.to_string())));
    assert_one(&errors, "the mark \"Question:\" cites Q-GEN-901, and the section `## 10. Questions for the owner` does not list it");
    assert!(matches!(&errors[0], CheckError::Coverage { .. }));
    // The form of the review: accepted, the question of the file answered, and
    // the cited question open and not listed.
    let answered = questions.replace("- Status: open\n\n## Other", "- Status: answered\n\n## Other");
    assert_ne!(answered, questions);
    let accepted = cited
        .replace("- Status: draft", "- Status: accepted")
        .replace("- Q-S2-001 (written for the recommended option)", "- Q-S2-001")
        .replace("Origin: GDD §4.3\nQuestion: Q-S2-001\n", "Origin: GDD §4.3\n");
    let errors = check_with(&accepted, &companion(), &answered, Some(Ok(CALC.to_string())));
    assert_one(&errors, "the mark \"Question:\" cites Q-GEN-901");
    // Once listed, check 10 fails for the accepted file.
    let listed = accepted.replace("- Q-S2-001\n", "- Q-S2-001\n- Q-GEN-901\n");
    let errors = check_with(&listed, &companion(), &answered, Some(Ok(CALC.to_string())));
    assert_one(&errors, "question Q-GEN-901: the file has the status accepted, and the question is not answered");
    assert!(matches!(&errors[0], CheckError::OpenQuestion { .. }));
}

// T 7 (check 10): a question that stands twice, a second status line, and
// a status that is neither open nor answered.
#[test]
fn defects_of_the_status_of_a_question_fail() {
    let accepted = changed("- Status: draft", "- Status: accepted")
        .replace("- Q-S2-001 (written for the recommended option)", "- Q-S2-001")
        .replace("Origin: GDD §4.3\nQuestion: Q-S2-001\n", "Origin: GDD §4.3\n");
    for (addition, wanted) in [
        ("\n### Q-S2-001: again\n\n- Status: answered\n", "the question Q-S2-001 stands twice"),
        ("- Status: answered\n", "the question Q-S2-001 has a second line `- Status:`"),
    ] {
        let errors = check_with(&accepted, &companion(), &format!("{QUESTIONS}{addition}"), Some(Ok(CALC.to_string())));
        assert_one(&errors, wanted);
        assert!(matches!(&errors[0], CheckError::MalformedFile { file, .. } if file == "questions.md"), "{errors:?}");
    }
    for status in ["decided", "Answered", "answered (pending owner)", ""] {
        let questions = QUESTIONS.replace("- Status: open", &format!("- Status: {status}"));
        let errors = check_with(&example(), &companion(), &questions, Some(Ok(CALC.to_string())));
        assert_one(&errors, &format!("the status of the question Q-S2-001 is \"{status}\"; allowed are open and answered"));
    }
    assert_eq!(question_errors(QUESTIONS), vec![]);
    // A heading or a status line inside a fenced code block is not read.
    assert_eq!(question_errors(&format!("```\n{QUESTIONS}- Status: x\n```\n{QUESTIONS}")), vec![]);
    // The questions of the repository have none of the three defects.
    assert_eq!(question_errors(&repo_file("spec/questions.md")), vec![]);
}

// T 8 (check 2): the exception for an owner decision needs the path of a
// decision file, and the file must exist.
#[test]
fn origin_must_name_a_decision_file_that_exists() {
    const ORIGIN: &str = "Origin: docs/decisions/2027-01-15-tower-commands.md";
    // The directory without a file name names no decision.
    let errors = errors_after(ORIGIN, "Origin: docs/decisions/");
    assert!(errors.iter().any(|e| matches!(e, CheckError::RuleWithoutOrigin { id, .. } if id == "S-TOWER.003")), "{errors:?}");
    assert!(errors.iter().any(|e| e.to_string().contains("rule S-TOWER.003 stands in no row of the coverage table")), "{errors:?}");
    for origin in ["Origin: GDD §4.3, not docs/decisions/", "Origin: GDD §4.3 and docs/decisions/.md", "Origin: GDD §4.3 and docs/decisions/notes.txt"] {
        let errors = errors_after(ORIGIN, origin);
        assert_one(&errors, "rule S-TOWER.003 stands in no row of the coverage table");
    }
    assert_eq!(
        decision_files("docs/decisions/2027-01-15-a.md, docs/decisions/, docs/decisions/b_c.md. `docs/decisions/d.md`"),
        ["2027-01-15-a.md", "b_c.md", "d.md"]
    );

    // With the names of the directory, a file that does not exist is an error.
    let files = [
        file("S2-towers.md", &example()),
        file("W1-terrain.md", &companion()),
        file("questions.md", &format!("{}\n{QUESTIONS}", repo_questions())),
        file("glossary.md", &repo_file("spec/glossary.md")),
    ];
    let mut outputs = CalcOutputs::new();
    outputs.insert("S2".to_string(), Ok(CALC.to_string()));
    let check = |decisions: &[&str]| {
        let names: BTreeSet<String> = decisions.iter().map(ToString::to_string).collect();
        build_index_checked(&files, &repo_file("spec/params.toml"), &repo_file("GDD.md"), &outputs, Some(&names))
            .map(|_| ())
            .unwrap_or_else(|errors| panic_unless_one(&errors))
    };
    fn panic_unless_one(errors: &[CheckError]) {
        assert_one(errors, "rule S-TOWER.003: the line `Origin:` names docs/decisions/2027-01-15-tower-commands.md, and that file does not exist");
    }
    assert!(build_index_checked(&files, &repo_file("spec/params.toml"), &repo_file("GDD.md"), &outputs, Some(&BTreeSet::new())).is_err());
    check(&[]);
    check(&["2026-12-09-pipeline.md"]);
    let names: BTreeSet<String> = ["2027-01-15-tower-commands.md".to_string()].into();
    assert!(build_index_checked(&files, &repo_file("spec/params.toml"), &repo_file("GDD.md"), &outputs, Some(&names)).is_ok());
}

// T 8: the command line reads the names of `docs/decisions`.
#[test]
fn run_checks_that_a_decision_file_exists() {
    let script = readme_block("### 12.2 The calculation script `calc/S2.py`");
    let dir = scratch_spec("decisions", &script);
    let decisions = dir.parent().unwrap().join("docs").join("decisions");
    fs::create_dir_all(&decisions).unwrap();
    let Err(RunError::Checks(errors)) = run(&dir) else {
        panic!("the run must fail");
    };
    assert_one(&errors, "names docs/decisions/2027-01-15-tower-commands.md, and that file does not exist");
    assert!(!dir.join("index.md").exists());
    fs::write(decisions.join("2027-01-15-tower-commands.md"), "# Decision\n").unwrap();
    run(&dir).unwrap_or_else(|e| panic!("{e:?}"));
    fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}

// T 9 (check 2): the mark "Other file:" names another rule file of
// PLAN.md Part 5.5.
#[test]
fn other_file_mark_names_another_rule_file() {
    const ROW: &str = "| Other file: `U5-sight-fog.md` states the sight radius of a tower |";
    for (to, wanted) in [
        ("| Other file: `S2-towers.md` states the sight radius of a tower |", "names S2-towers.md, which is this file"),
        ("| Other file: `nothing.md` states the sight radius of a tower |", "names nothing.md, which is not a rule file of PLAN.md Part 5.5"),
        ("| Other file: `U5-sight-fog.md` and README.md state the sight radius |", "names README.md, which is not a rule file"),
        ("| Other file: (U5-sight.md). |", "names U5-sight.md, which is not a rule file"),
    ] {
        let errors = errors_after(ROW, to);
        assert_one(&errors, wanted);
        assert!(matches!(&errors[0], CheckError::Coverage { .. }));
    }
    assert_eq!(errors_after(ROW, "| Other file: W2-water.md, and `U5-sight-fog.md`. |"), vec![]);
}

// The list of rule files that the tool holds is the table of PLAN.md Part 5.5.
#[test]
fn rule_files_are_those_of_the_plan() {
    let plan = repo_file("PLAN.md");
    let part = plan.split_once("\n## 5.5 ").expect("Part 5.5").1;
    let part = part.split_once("\n## 5.6 ").expect("Part 5.6").0;
    let names: Vec<&str> = part
        .lines()
        .filter(|line| line.starts_with("| ") && line.contains(".md`"))
        .map(|line| line.split('`').nth(1).unwrap())
        .collect();
    assert_eq!(names, RULE_FILES);
    assert_eq!(names.len(), 57);
}

// T 10 (checks 5 and 6): a section that holds its sentence holds nothing else.
#[test]
fn section_with_its_sentence_and_other_text_fails() {
    let state = "| Name | Type | Unit | Range | Start | Kind |\n|---|---|---|---|---|---|\n\
                 | `tower.foundation_level` | whole number | levels | -7 to 7 | the level of the ground on which the tower is built | reversible |\n\
                 | `tower.height` | whole number | levels | 0 or more | 0 | reversible |\n\
                 | `tower.commands_rejected` | whole number | none | 0 or more | 0 | ledger |\n";
    let errors = errors_after(state, "This file stores no value.\n\nThe tower keeps tower.height and tower.foundation_level.\n");
    assert_one(&errors, "the section `## 4. State` holds the sentence \"This file stores no value.\" and other text");
    assert!(matches!(&errors[0], CheckError::MalformedFile { line: 30, .. }), "{errors:?}");
    // The sentence alone is accepted.
    assert_eq!(errors_after(state, "This file stores no value.\n"), vec![]);

    // Section 8: the sentence and a sentence that describes an interaction.
    let table = "| Rule | Kind | Other rule | State value |\n|---|---|---|---|\n";
    let other = companion().replace(
        &format!("{table}| W-TERRAIN.001 | is read by | S-TOWER.001 | `terrain.ground_level` |"),
        "This file has no interaction.\n\n- S-TOWER.001 reads the ground level.",
    );
    assert_ne!(other, companion());
    let text = changed(
        &format!("{table}| S-TOWER.001 | reads | W-TERRAIN.001 | `terrain.ground_level` |"),
        "This file has no interaction.\n\nS-TOWER.001 reads `terrain.ground_level` of W-TERRAIN.001.",
    );
    let errors = check_with(&text, &other, QUESTIONS, Some(Ok(CALC.to_string())));
    let texts: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(texts.len(), 2, "{texts:#?}");
    assert!(texts.iter().all(|e| e.contains("the section `## 8. Interactions` holds the sentence \"This file has no interaction.\" and other text")), "{texts:#?}");
    for (from, to, section) in [
        ("This file has no question.", "This file has no question.\n\nSee Q-S2-001.", "10. Questions for the owner"),
        ("This file makes no choice.", "This file makes no choice.\n\nThe order of two towers is free.", "11. Choices of the specification"),
        ("This file has no command and no event.", "This file has no command and no event.\n\n- Command: none", "7. Commands and events"),
        ("This file uses no parameter.", "This file uses no parameter.\n\nThe range is fixed.", "6. Parameters"),
    ] {
        let other = companion().replace(from, to);
        assert_ne!(other, companion(), "{from}");
        let errors = check_with(&example(), &other, QUESTIONS, Some(Ok(CALC.to_string())));
        assert!(
            errors.iter().any(|e| matches!(e, CheckError::MalformedFile { file, .. } | CheckError::ParameterList { file, .. } if file == "W1-terrain.md")),
            "{section}: {errors:?}"
        );
        assert!(!errors.is_empty(), "{section}");
    }
}

// T 11 (check 1): the title line, text before the first section, and
// headings in a section that has none.
#[test]
fn text_outside_the_form_of_the_template_fails() {
    for (from, to, wanted) in [
        ("# S2 Towers\n\n", "", "the file does not start with the title line `# S2 <title>`"),
        ("# S2 Towers\n", "# Towers\n", "the file does not start with the title line `# S2 <title>`"),
        ("# S2 Towers\n", "# S2\n", "the file does not start with the title line `# S2 <title>`"),
        ("# S2 Towers\n", "S2 Towers\n", "the file does not start with the title line `# S2 <title>`"),
        ("# S2 Towers\n", "# S2 Towers\n\nA paragraph before the header.\n", "text stands between the title line and the section `## 1. Header`"),
        ("## 3. Coverage of the GDD\n", "### 2.1 Extra subsection\n\nText.\n\n## 3. Coverage of the GDD\n", "the section `## 2. Function` has no heading below its own"),
        ("## 5. Rules\n", "#### Notes\n\n## 5. Rules\n", "the section `## 4. State` has no heading below its own"),
        ("### Case 2: the unit", "#### Case 2: the unit", "the section `## 9. Tests` has headings of level 3 only"),
        ("## 12. Change history\n", "# Appendix\n\n## 12. Change history\n", "a rule file has one heading of level 1, the title line"),
    ] {
        let errors = errors_after(from, to);
        assert!(
            errors.iter().any(|e| matches!(e, CheckError::MalformedFile { file, .. } if file == "S2-towers.md") && e.to_string().contains(wanted)),
            "{wanted}: {errors:#?}"
        );
    }
    // Each of the first five is the one defect of its file.
    assert_one(&errors_after("# S2 Towers\n\n", ""), "the file does not start with the title line");
    assert_one(&errors_after("# S2 Towers\n", "# S2 Towers\n\nA paragraph before the header.\n"), "text stands between the title line");
    assert_one(&errors_after("## 3. Coverage of the GDD\n", "### 2.1 Extra subsection\n\nText.\n\n## 3. Coverage of the GDD\n"), "has no heading below its own");
}

// R 1 and R 2 of the review: the worked example has the three cases of
// each limit, and every rule names its step of the tick.
#[test]
fn worked_example_has_the_cases_of_both_limits_and_names_the_tick_step() {
    let text = example();
    for case in ["### Case 3:", "### Case 4:", "### Case 5:", "### Case 6:", "### Case 7:", "### Case 8:"] {
        assert!(text.contains(case), "{case}");
    }
    let rules = text.split_once("## 5. Rules").unwrap().1.split_once("## 6. Parameters").unwrap().0;
    let statements: Vec<&str> = rules.lines().filter(|line| line.contains("tick step")).collect();
    assert_eq!(statements.len(), 3, "{statements:?}");
    assert!(statements.iter().all(|line| line.starts_with("In the tick step in which ")));
}
