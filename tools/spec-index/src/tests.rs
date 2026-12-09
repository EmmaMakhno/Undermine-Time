//! Tests of the checks of `spec-index`. Each test names the case of
//! `spec/README.md` section 7 or of `PLAN.md` Part 5.3 that it proves.

use super::*;

pub(crate) const GDD: &str = "# 4. TOWERS\n\n## 4.3 Range\n\n# 7. WATER\n\n## 7.2 Pressure\n\n## 7.6 Flooding\n";

pub(crate) const PARAMS: &str = r#"
[tower.range.base]
value  = "6"
unit   = "cells"
status = "decided"
gdd    = "§4.3"
gdd_rows = ['Tower range and sight']
gdd_text = '6'

[unit.swim.speed]
value_missing = true
unit   = "cells per second"
status = "provisional"
gdd    = "§7.6"
gdd_rows = ['Swimming speed']

[water.pressure.head]
formula_only = true
unit   = "not stated in GDD"
status = "decided"
gdd    = "§7.2"
origin = "PLAN.md Part 5.4"
formula = 'p = rho * g * h'
derived_from = []
"#;

pub(crate) fn file(name: &str, text: &str) -> (String, String) {
    (name.to_string(), text.to_string())
}

/// A complete rule file with the twelve sections. `rules` is the content
/// of the section "Rules"; its first line is line 21 of the file. The
/// coverage table and one test case name every rule of `rules`, and the
/// section "Parameters" lists the parameters of [`PARAMS`] that `rules` cites.
pub(crate) fn rule_file(rules: &str) -> String {
    rule_file_listing(rules, true)
}

/// As [`rule_file`]. With `list_parameters` false, the section
/// "Parameters" lists nothing.
pub(crate) fn rule_file_listing(rules: &str, list_parameters: bool) -> String {
    let mut ids: Vec<&str> = Vec::new();
    let mut fence: Fence = None;
    for line in rules.lines() {
        if fence_step(&mut fence, line) {
            continue;
        }
        if let Some(id) = line.strip_prefix("### ") {
            if is_rule_identifier(id) && !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    let (stated_by, tests) = if ids.is_empty() {
        ("Explanation: it states no rule".to_string(), "This file has no test.\n".to_string())
    } else {
        let all = ids.join(", ");
        (
            all.clone(),
            format!("### Case 1: every rule\n\n- Rules: {all}\n- Start: text\n- Action: text\n- Expected: result = 1; GDD §4.3\n"),
        )
    };
    let mut listed = String::new();
    for param in ["tower.range.base", "unit.swim.speed", "water.pressure.head"] {
        if list_parameters && rules.contains(&format!("param:{param}")) {
            listed.push_str(&format!("- param:{param}\n"));
        }
    }
    if listed.is_empty() {
        listed.push_str("This file uses no parameter.\n");
    }
    format!(
        "# S2 Towers\n## 1. Header\n- Systems: `S-TOWER`, `W-WATER`\n- GDD sections: §4.3\n- Needs: none\n\
         - Status: draft\n- Version: 1\n## 2. Function\nText.\n## 3. Coverage of the GDD\n\
         | GDD section | Sentence | Stated by |\n|---|---|---|\n| §4.3 | A tower | {stated_by} |\n\
         ## 4. State\nThis file stores no value.\n\n\n\n## 5. Rules\n\n{rules}\n\
         ## 6. Parameters\n\n{listed}\n## 7. Commands and events\n\nThis file has no command and no event.\n\n\
         ## 8. Interactions\n\nThis file has no interaction.\n\n## 9. Tests\n\n{tests}\n\
         ## 10. Questions for the owner\n\nThis file has no question.\n\n\
         ## 11. Choices of the specification\n\nThis file makes no choice.\n\n\
         ## 12. Change history\n\n- Version 1, 2026-12-09: first version.\n"
    )
}

/// The text of [`rule_file`] for a file with another name: the title line
/// starts with the file code of that name.
pub(crate) fn titled(text: &str, title: &str) -> String {
    let changed = text.replacen("# S2 Towers\n", &format!("# {title}\n"), 1);
    assert_ne!(changed, text);
    changed
}

/// The text of [`rule_file`] with `addition` after the text of the
/// section "Function". The first line of `addition` is line 10 of the file.
pub(crate) fn with_function_text(text: &str, addition: &str) -> String {
    let from = "## 2. Function\nText.\n";
    assert!(text.contains(from));
    text.replacen(from, &format!("{from}{addition}"), 1)
}

/// One rule with a statement and an origin.
pub(crate) fn rule(id: &str) -> String {
    format!("### {id}\n\nText.\n\nOrigin: GDD §4.3\n\n")
}

/// The errors of one rule file named `S2-towers.md`, checked with [`PARAMS`].
fn errors_of(text: &str) -> Vec<CheckError> {
    match build_index(&[file("S2-towers.md", text)], PARAMS, GDD) {
        Ok(_) => Vec::new(),
        Err(errors) => errors,
    }
}

/// The errors of [`PARAMS`] with `addition` appended, without rule files.
fn param_errors(addition: &str) -> Vec<String> {
    let questions = file("questions.md", "## General\n\n### Q-GEN-001: A question?\n");
    match build_index(&[questions], &format!("{PARAMS}\n{addition}"), GDD) {
        Ok(_) => Vec::new(),
        Err(errors) => errors.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn valid_file_gives_index() {
    let text = rule_file(
        "### S-TOWER.007\n\nA tower attacks targets within param:tower.range.base.\n\nOrigin: GDD §4.3\n\n\
         ### S-TOWER.002\n\nWithdrawn text.\n\nOrigin: GDD §4.3\nStatus: withdrawn\n\
         Withdrawn by: docs/decisions/2027-01-15-tower-targets.md\n",
    );
    let index = build_index(&[file("S2-towers.md", &text)], PARAMS, GDD).unwrap();
    assert_eq!(index.rules.len(), 2);
    assert_eq!(index.rules[0].id, "S-TOWER.002");
    assert_eq!(index.rules[0].status, "withdrawn");
    assert_eq!(index.rules[1].id, "S-TOWER.007");
    assert_eq!(index.rules[1].status, "active");
    assert!(index.text.contains(
        "| `S-TOWER.007` | active | - | `S2-towers.md` line 21 | GDD §4.3 | `tower.range.base` | - | - |"
    ));
    assert!(index.text.contains(
        "| `S-TOWER.002` | withdrawn | docs/decisions/2027-01-15-tower-targets.md | `S2-towers.md` line 27 |"
    ));
}

// PLAN.md Part 5.3, case "a duplicate identifier".
#[test]
fn duplicate_identifier_in_one_file_fails() {
    let text = rule_file(&format!("{}{}", rule("S-TOWER.007"), rule("S-TOWER.007")));
    let errors = errors_of(&text);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(matches!(
        &errors[0],
        CheckError::DuplicateIdentifier { id, first_line: 21, line: 27, .. } if id == "S-TOWER.007"
    ));
}

#[test]
fn duplicate_identifier_in_two_files_fails() {
    let a = rule_file(&rule("W-WATER.014"));
    let files = [file("W2-water.md", &titled(&a, "W2 Water")), file("W3-channels.md", &titled(&a, "W3 Channels"))];
    let errors = build_index(&files, "", GDD).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(matches!(
        &errors[0],
        CheckError::DuplicateIdentifier { first_file, file, .. }
            if first_file == "W2-water.md" && file == "W3-channels.md"
    ));
}

#[test]
fn rule_heading_without_identifier_fails() {
    let text = rule_file("### Towers attack the nearest target\n\nText.\n");
    assert_eq!(
        errors_of(&text),
        vec![CheckError::RuleWithoutIdentifier {
            file: "S2-towers.md".to_string(),
            line: 21,
            text: "Towers attack the nearest target".to_string(),
        }]
    );
}

#[test]
fn rule_text_before_first_identifier_fails() {
    let text = rule_file(&format!(
        "A tower attacks the nearest target.\nIt attacks once per second.\n\n{}",
        rule("S-TOWER.001")
    ));
    let errors = errors_of(&text);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(matches!(&errors[0], CheckError::RuleWithoutIdentifier { line: 21, .. }));
}

// spec/README.md section 3: exactly three digits, not 000.
#[test]
fn malformed_identifiers_are_rejected() {
    for bad in [
        "W-WATER.14",
        "W-WATER.0014",
        "W-WATER.1000",
        "W-WATER.000",
        "W-WATER",
        "w-water.014",
        "WATER.014",
        "W-WATER.014 extra",
        "W-WATER.01a",
        "W-9WATER.014",
    ] {
        assert!(!is_rule_identifier(bad), "{bad}");
    }
    for good in ["W-WATER.014", "A-L10N.001", "F-FIX.999"] {
        assert!(is_rule_identifier(good), "{good}");
    }
}

// Review finding 6: two spellings of one number are not two rules.
#[test]
fn rule_number_with_four_digits_fails() {
    let text = rule_file(&format!("{}{}", rule("W-WATER.014"), rule("W-WATER.0014")));
    let errors = errors_of(&text);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(matches!(&errors[0], CheckError::RuleWithoutIdentifier { text, .. } if text == "W-WATER.0014"));
}

// Review finding 7: the system identifier is one of PLAN.md Part 5.5.
#[test]
fn unknown_system_identifier_fails() {
    let errors = errors_of(&rule_file(&rule("Z-NOSYSTEM.001")));
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(matches!(&errors[0], CheckError::UnknownSystem { id, line: 21, .. } if id == "Z-NOSYSTEM.001"));
    assert_eq!(SYSTEMS.len(), 88);
    assert!(is_known_system("Y-SPY") && is_known_system("A-ACCESS"));
}

// Review finding 4: a rule under a section heading that is not "5. Rules".
#[test]
fn identifier_heading_outside_rules_section_fails() {
    let text = rule_file(&rule("W-WATER.001")).replace("## 5. Rules", "## 5. Rule");
    let errors = errors_of(&text);
    assert!(errors.iter().any(|e| matches!(e, CheckError::MalformedFile { line: 19, .. })), "{errors:?}");
    assert!(
        errors.iter().any(
            |e| matches!(e, CheckError::MisplacedRuleHeading { line: 21, text, .. } if text == "W-WATER.001")
        ),
        "{errors:?}"
    );
    assert!(
        errors.iter().any(|e| matches!(e, CheckError::MissingSection { section, .. } if section == "5. Rules")),
        "{errors:?}"
    );
}

#[test]
fn identifier_heading_of_level_4_fails() {
    let text = rule_file(&format!("{}#### W-WATER.015\n\nText.\n", rule("W-WATER.001")));
    let errors = errors_of(&text);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(matches!(&errors[0], CheckError::MisplacedRuleHeading { line: 27, .. }));
    // A heading of level 4 with other text is allowed inside a rule.
    let text = rule_file(&format!("{}#### Example\n\nText.\n", rule("W-WATER.001")));
    assert_eq!(errors_of(&text), vec![]);
}

#[test]
fn rule_file_without_rules_section_fails() {
    let text = "# W3 Channels\n";
    let errors = build_index(&[file("W3-channels.md", text)], "", GDD).unwrap_err();
    assert_eq!(errors.len(), 12, "{errors:?}");
    assert!(errors.contains(&CheckError::MissingSection {
        file: "W3-channels.md".to_string(),
        section: "5. Rules".to_string(),
    }));
}

// Review finding 10: header and the twelve sections (`PLAN.md` Part 5.9, check 1).
#[test]
fn sections_and_header_are_checked() {
    let good = rule_file(&rule("S-TOWER.001"));
    for (from, to, wanted) in [
        ("## 8. Interactions\n\nThis file has no interaction.\n\n", "", "`## 8. Interactions` is missing"),
        ("## 3. Coverage of the GDD\n", "", "`## 3. Coverage of the GDD` is missing"),
        ("## 11. Choices of the specification\n\nThis file makes no choice.\n\n", "", "`## 11. Choices of the specification` is missing"),
        ("## 5. Rules", "## Rules", "`## Rules` is not one of the twelve"),
        ("## 5. Rules", "## 9.9 RULES", "is not one of the twelve"),
        ("## 4. State\nThis file stores no value.\n\n\n\n## 5. Rules\n", "## 5. Rules\n\n\n\n## 4. State\nThis file stores no value.\n", "stands after a later section"),
        ("## 12. Change history", "## 12. Change history\n\n## 2. Function", "`## 2. Function` stands twice"),
        ("- Needs: none\n", "", "no line `- Needs:`"),
        ("- Status: draft", "- Status: banana", "allowed are draft, reviewed and accepted"),
        ("- Version: 1", "- Version: one", "whole number"),
        ("`S-TOWER`, `W-WATER`", "`S-TOWR`", "`S-TOWR` is not listed"),
        ("- Needs: none", "- Needs: none\nFree text.", "the header holds the line"),
    ] {
        let text = good.replace(from, to);
        assert_ne!(text, good, "{from}");
        let errors: Vec<String> = errors_of(&text).iter().map(ToString::to_string).collect();
        assert!(errors.iter().any(|e| e.contains(wanted)), "{wanted}: {errors:?}");
    }
}

// Review finding 5: status and decision of a withdrawn rule.
#[test]
fn status_and_withdrawal_are_checked() {
    let banana = rule_file("### W-WATER.014\n\nText.\n\nOrigin: GDD §4.3\nStatus: banana\n");
    assert!(matches!(
        errors_of(&banana).as_slice(),
        [CheckError::InvalidStatus { text, .. }] if text == "banana"
    ));
    let no_decision = rule_file("### W-WATER.014\n\nText.\n\nOrigin: GDD §4.3\nStatus: withdrawn\n");
    assert!(matches!(errors_of(&no_decision).as_slice(), [CheckError::WithdrawnWithoutDecision { .. }]));
    let active_with_decision =
        rule_file("### W-WATER.014\n\nText.\n\nOrigin: GDD §4.3\nStatus: active\nWithdrawn by: docs/decisions/x.md\n");
    assert!(matches!(
        errors_of(&active_with_decision).as_slice(),
        [CheckError::WithdrawnWithoutDecision { .. }]
    ));
}

// Review finding 9: statement and origin of a rule.
#[test]
fn rule_without_origin_or_statement_fails() {
    let no_origin = rule_file("### W-WATER.014\n\nText.\n");
    assert!(matches!(errors_of(&no_origin).as_slice(), [CheckError::RuleWithoutOrigin { line: 21, .. }]));
    let empty_origin = rule_file("### W-WATER.014\n\nText.\n\nOrigin: the designer\n");
    assert!(matches!(errors_of(&empty_origin).as_slice(), [CheckError::RuleWithoutOrigin { .. }]));
    let decision = rule_file("### W-WATER.014\n\nText.\n\nOrigin: docs/decisions/2027-01-15-water.md\n");
    assert_eq!(errors_of(&decision), vec![]);
    let no_statement = rule_file("### W-WATER.014\n\nOrigin: GDD §4.3\n\n### W-WATER.015\n\nText.\n\nOrigin: GDD §4.3\n");
    assert!(matches!(
        errors_of(&no_statement).as_slice(),
        [CheckError::RuleWithoutStatement { id, .. }] if id == "W-WATER.014"
    ));
}

// PLAN.md Part 5.3, case "a citation of an identifier that does not exist".
#[test]
fn citation_of_nonexistent_rule_fails() {
    let text = rule_file(&format!(
        "{}### S-TOWER.002\n\nAs S-TOWER.001, and unlike W-WATER.999 (see W-WATER.14).\n\nOrigin: GDD §4.3\n",
        rule("S-TOWER.001")
    ));
    let errors = errors_of(&text);
    assert_eq!(
        errors,
        vec![
            CheckError::UnknownRule { id: "W-WATER.999".to_string(), file: "S2-towers.md".to_string(), line: 29 },
            CheckError::UnknownRule { id: "W-WATER.14".to_string(), file: "S2-towers.md".to_string(), line: 29 },
        ]
    );
    // A citation in another section of the file is checked too.
    let text = with_function_text(&rule_file(&rule("S-TOWER.001")), "See F-FIX.003.\n");
    assert!(matches!(errors_of(&text).as_slice(), [CheckError::UnknownRule { id, .. }] if id == "F-FIX.003"));
}

#[test]
fn rule_citations_are_read_from_text() {
    assert_eq!(
        rule_citations("See W-WATER.014, (S-TOWER.007) and A-L10N.001. Not PP0-02, W2-water.md, XW-WATER.014a."),
        ["W-WATER.014", "S-TOWER.007", "A-L10N.001"]
    );
    assert_eq!(rule_citations("Q-W2-001 and §4.3 and param:tower.range.base"), Vec::<String>::new());
}

// Review finding 11: tests.md and first-playable.md are read for citations.
#[test]
fn citing_files_are_checked() {
    let rules = rule_file(&rule("S-TOWER.001"));
    let citing = "S-TOWER.001 with param:tower.range.base (§4.3).\n\nparam:not.defined.here and W-WATER.999, §99.1\n";
    let errors = build_index(&[file("S2-towers.md", &rules), file("tests.md", citing)], PARAMS, GDD).unwrap_err();
    assert_eq!(errors.len(), 3, "{errors:?}");
    assert!(errors.iter().all(|e| matches!(
        e,
        CheckError::UndefinedParameter { line: 3, .. }
            | CheckError::UnknownRule { line: 3, .. }
            | CheckError::UnknownGddSection { line: 3, .. }
    )));
    let errors =
        build_index(&[file("S2-towers.md", &rules), file("first-playable.md", "- S-TOWER.002\n")], PARAMS, GDD)
            .unwrap_err();
    assert!(matches!(errors.as_slice(), [CheckError::UnknownRule { id, .. }] if id == "S-TOWER.002"));
}

// PLAN.md Part 5.3, case "a GDD section cited that no longer exists".
#[test]
fn citation_of_nonexistent_gdd_section_fails() {
    let text = rule_file("### S-TOWER.001\n\nText.\n\nOrigin: GDD §4.9\n");
    assert_eq!(
        errors_of(&text),
        vec![CheckError::UnknownGddSection {
            section: "4.9".to_string(),
            file: "S2-towers.md".to_string(),
            line: 25,
        }]
    );
    assert_eq!(gdd_citations("(§10.5, §4.3). And §7."), ["10.5", "4.3", "7"]);
    assert_eq!(
        gdd_sections(GDD).into_iter().collect::<Vec<_>>(),
        ["4", "4.3", "7", "7.2", "7.6"]
    );
    let errors = param_errors("[a.b.c]\nvalue = \"1\"\nunit = \"none\"\nstatus = \"decided\"\ngdd = \"§4.4\"\norigin = \"PLAN.md Part 5.4\"\n");
    assert_eq!(errors, ["params.toml: [a.b.c]: cited section §4.4 does not exist in GDD.md"]);
}

// PLAN.md Part 5.3, case "a parameter that is used and not defined".
#[test]
fn parameter_missing_from_params_fails() {
    let text = rule_file("### S-TOWER.007\n\nA tower costs param:tower.cost.wood wood and param: nothing.\n\nOrigin: GDD §4.3\n");
    assert_eq!(
        errors_of(&text),
        vec![
            CheckError::UndefinedParameter {
                param: "tower.cost.wood".to_string(),
                file: "S2-towers.md".to_string(),
                line: 23,
            },
            CheckError::UndefinedParameter { param: String::new(), file: "S2-towers.md".to_string(), line: 23 },
        ]
    );
}

#[test]
fn all_three_kinds_of_parameter_are_read_and_counted() {
    let found = parameters(PARAMS).unwrap();
    assert_eq!(
        found.into_iter().collect::<Vec<_>>(),
        vec![
            ("tower.range.base".to_string(), ParameterKind::Value),
            ("unit.swim.speed".to_string(), ParameterKind::ValueMissing),
            ("water.pressure.head".to_string(), ParameterKind::FormulaOnly),
        ]
    );
    let index = build_index(&[], PARAMS, GDD).unwrap();
    assert_eq!(
        index.parameter_counts,
        ParameterCounts { with_value: 1, value_missing: 1, formula_only: 1 }
    );
    assert_eq!(index.parameter_counts.total(), 3);
    assert!(index.text.contains(
        "- Parameters in `params.toml`: 3\n- Parameters with a value: 1\n\
         - Parameters with a missing value: 1\n- Parameters that are formula only: 1\n"
    ));
}

#[test]
fn reference_to_parameter_without_value_is_accepted_and_shown() {
    let text = rule_file(
        "### S-TOWER.007\n\nRange param:tower.range.base, speed param:unit.swim.speed.\n\nOrigin: GDD §4.3\n\n\
         ### W-WATER.001\n\nPressure is param:water.pressure.head.\n\nOrigin: GDD §7.2\n",
    );
    let index = build_index(&[file("S2-towers.md", &text)], PARAMS, GDD).unwrap();
    assert!(index.text.contains(
        "| `S-TOWER.007` | active | - | `S2-towers.md` line 21 | GDD §4.3 | `tower.range.base`, `unit.swim.speed` (value missing) | - | - |"
    ));
    assert!(index.text.contains(
        "| `W-WATER.001` | active | - | `S2-towers.md` line 27 | GDD §7.2 | `water.pressure.head` (formula only) | - | - |"
    ));
    assert!(index.text.ends_with(
        "| Parameter | Kind | Rules |\n|---|---|---|\n\
         | `tower.range.base` | value | `S-TOWER.007` |\n\
         | `unit.swim.speed` | value missing | `S-TOWER.007` |\n\
         | `water.pressure.head` | formula only | `W-WATER.001` |\n"
    ));
}

#[test]
fn parameter_reference_fails_when_params_file_is_empty() {
    // The section "Parameters" lists nothing here, so the one reference is the one error.
    let text = rule_file_listing("### S-TOWER.007\n\nRange is param:tower.range.base.\n\nOrigin: GDD §4.3\n", false);
    let errors = build_index(&[file("S2-towers.md", &text)], "", GDD).unwrap_err();
    assert!(matches!(errors.as_slice(), [CheckError::UndefinedParameter { param, .. }] if param == "tower.range.base"));
}

// Review finding 12: the entries of params.toml against PLAN.md Part 5.4.
#[test]
fn malformed_entries_of_params_fail() {
    const BASE: &str = "unit = \"cells\"\nstatus = \"provisional\"\ngdd = \"§4.3\"\norigin = \"PLAN.md Part 5.4\"\n";
    assert_eq!(param_errors(&format!("[a.b.c]\nvalue = \"1\"\n{BASE}question = \"Q-GEN-001\"\nrange = [\"0\", \"2\"]\n")), Vec::<String>::new());
    for (entry, wanted) in [
        (format!("[a.b.c]\nvalue = 6\n{BASE}"), "`value` must be exact decimal text"),
        (format!("[a.b.c]\nvalue = \"six\"\n{BASE}"), "`value` must be exact decimal text"),
        (format!("[a.b.c]\nvalue = \"6\"\nvalue_missing = true\n{BASE}"), "exactly one of"),
        (format!("[a.b.c]\nnote = \"no kind\"\n{BASE}"), "exactly one of"),
        (format!("[a.b.c]\nvalue_missing = false\n{BASE}"), "`value_missing` must be `true` or absent"),
        (format!("[a.b]\nvalue = \"6\"\n{BASE}"), "three parts"),
        (format!("[a.b.c.d]\nvalue = \"6\"\n{BASE}"), "three parts"),
        (format!("[a.B.c]\nvalue = \"6\"\n{BASE}"), "three parts"),
        (format!("[a.b.c]\nvalue = \"6\"\n{BASE}colour = \"red\"\n"), "unknown key `colour`"),
        (format!("[a.b.c]\nvalue = \"6\"\n{}", BASE.replace("provisional", "open")), "status `open`"),
        (format!("[a.b.c]\nvalue = \"6\"\n{}", BASE.replace("provisional", "set")), "status `set` needs the key `report`"),
        (format!("[a.b.c]\nvalue = \"6\"\n{}", BASE.replace("cells", "furlongs")), "unit `furlongs` is not in the list"),
        (format!("[a.b.c]\nvalue = \"6\"\n{}", BASE.replace("unit = \"cells\"\n", "")), "the key `unit` is missing"),
        (format!("[a.b.c]\nvalue = \"6\"\n{}", BASE.replace("gdd = \"§4.3\"\n", "")), "the key `gdd` is missing"),
        (format!("[a.b.c]\nvalue = \"6\"\n{}", BASE.replace("§4.3", "4.3")), "names no section"),
        (format!("[a.b.c]\nvalue = \"6\"\n{}", BASE.replace("origin = \"PLAN.md Part 5.4\"\n", "")), "needs `gdd_rows` or `origin`"),
        (format!("[a.b.c]\nvalue = \"6\"\n{}", BASE.replace("PLAN.md Part 5.4", "a session")), "`origin` must start with"),
        (format!("[a.b.c]\nvalue = \"6\"\n{BASE}gdd_rows = ['Row']\n"), "both `gdd_rows` and `origin`"),
        (format!("[a.b.c]\nvalue = \"6\"\n{}", BASE.replace("origin = \"PLAN.md Part 5.4\"", "gdd_rows = []")), "`gdd_rows` must be an array"),
        (format!("[a.b.c]\nvalue = \"6\"\n{BASE}gdd_text = '6'\n"), "`gdd_text` must be a string, and needs"),
        (format!("[a.b.c]\nvalue = \"6\"\n{BASE}derived_from = []\n"), "`derived_from` is allowed only"),
        (format!("[a.b.c]\nformula_only = true\nformula = 'x'\n{BASE}"), "needs the key `derived_from`"),
        (format!("[a.b.c]\nformula_only = true\nderived_from = []\n{BASE}"), "needs the key `formula`"),
        (format!("[a.b.c]\nformula_only = true\nformula = 'x'\nderived_from = [\"no.such.entry\"]\n{BASE}"), "which is not another entry"),
        (format!("[a.b.c]\nformula_only = true\nformula = 'x'\nderived_from = [\"a.b.c\"]\n{BASE}"), "which is not another entry"),
        (format!("[a.b.c]\nvalue = \"6\"\n{BASE}question = \"Q-GEN-002\"\n"), "cited question Q-GEN-002 does not exist"),
        (format!("[a.b.c]\nvalue = \"6\"\n{BASE}range = [\"8\", \"4\"]\n"), "`range` must be two decimal texts"),
        (format!("[a.b.c]\nvalue = \"6\"\n{}range = [\"4\", \"8\"]\n", BASE.replace("provisional", "decided")), "`range` must be absent for a decided value"),
        (format!("[a.b.c]\nvalue = \"6\"\n{BASE}rules = [\"S-TOWER.007\"]\n"), "`rules` cites S-TOWER.007, which does not exist"),
        (format!("[a.b.c]\nvalue = \"6\"\n{BASE}\n[a.b.c.d]\nvalue = \"1\"\n"), "may not contain another table"),
        (format!("loose = 1\n[a.b.c]\nvalue = \"6\"\n{BASE}"), "a key stands outside every table"),
    ] {
        // `loose = 1` must stand before the first table, so that entry replaces PARAMS.
        let errors = if entry.starts_with("loose") {
            build_index(&[], &entry, GDD).unwrap_err().iter().map(ToString::to_string).collect()
        } else {
            param_errors(&entry)
        };
        assert!(errors.iter().any(|e| e.contains(wanted)), "{wanted}: {errors:?}\n{entry}");
    }
}

// spec/README.md section 5.4: the last part of the identifier fixes the scale.
#[test]
fn scale_of_an_entry_follows_its_identifier() {
    const BASE: &str = "status = \"provisional\"\ngdd = \"§4.3\"\norigin = \"PLAN.md Part 5.4\"\n";
    for (id, unit, wanted) in [
        ("a.b.speed_percent", "none", "does not fit the last part `speed_percent`"),
        ("a.b.speed_factor", "percent", "does not fit the last part `speed_factor`"),
        ("a.b.cost_fraction", "percent", "does not fit the last part `cost_fraction`"),
        ("a.b.damage", "percent", "needs an identifier that ends with `_percent`"),
        ("a.b.grace_time", "cells", "does not fit the last part `grace_time`"),
        ("a.b.time", "ticks", "does not fit the last part `time`"),
        ("a.b.interval", "cells", "does not fit the last part `interval`"),
        ("a.b.radius", "s", "does not fit the last part `radius`"),
        ("a.b.speed", "cells", "does not fit the last part `speed`"),
        ("a.b.hit_points", "percent", "does not fit the last part `hit_points`"),
    ] {
        let errors = param_errors(&format!("[{id}]\nvalue = \"6\"\nunit = \"{unit}\"\n{BASE}"));
        assert!(errors.iter().any(|e| e.contains(wanted)), "{wanted}: {errors:?}");
    }
    for (id, unit) in [
        ("a.b.speed_percent", "percent"),
        ("a.b.change_percent", "percent per minute"),
        ("a.b.speed_factor", "none"),
        ("a.b.time", "minutes"),
        ("a.b.interval", "ticks"),
        ("a.b.overtime", "cells"),
    ] {
        let errors = param_errors(&format!("[{id}]\nvalue = \"6\"\nunit = \"{unit}\"\n{BASE}"));
        assert_eq!(errors, Vec::<String>::new(), "{id}");
    }
}

// Review finding 12: `rules` of an entry against the rules that cite it.
#[test]
fn rules_key_must_equal_the_citing_rules() {
    let text = rule_file(
        "### S-TOWER.007\n\nRange param:tower.range.base.\n\nOrigin: GDD §4.3\n\n\
         ### S-TOWER.008\n\nText.\n\nOrigin: GDD §4.3\n",
    );
    let check = |rules: &str| -> Vec<String> {
        let params = PARAMS.replace("gdd_text = '6'", &format!("gdd_text = '6'\nrules = {rules}"));
        match build_index(&[file("S2-towers.md", &text)], &params, GDD) {
            Ok(_) => Vec::new(),
            Err(errors) => errors.iter().map(ToString::to_string).collect(),
        }
    };
    assert_eq!(check("[\"S-TOWER.007\"]"), Vec::<String>::new());
    assert!(check("[]")[0].contains("the text of rule S-TOWER.007 refers to the entry"));
    assert!(check("[\"S-TOWER.007\", \"S-TOWER.008\"]")[0].contains("does not refer to the entry"));
    assert!(check("[\"S-TOWER.007\", \"S-TOWER.009\"]")[0].contains("`rules` cites S-TOWER.009, which does not exist"));
}

#[test]
fn question_identifiers_are_read_from_headings() {
    let text = "## Format\n\n```markdown\n### Q-W2-001: <the question>\n```\n\n## General\n\n### Q-GEN-001: Is it so?\n\n### Not a question\n";
    assert_eq!(question_identifiers(text).into_iter().collect::<Vec<_>>(), ["Q-GEN-001"]);
}

#[test]
fn non_rule_files_and_code_blocks_are_not_scanned() {
    let readme = "## Rules\n\n### not an identifier\n\nparam:missing.value W-WATER.999 §99\n";
    // The fenced code block stands in the section "Function": a block in
    // the section "Rules" is an error (`fenced_code_block_in_a_rule_fails`).
    let rules = with_function_text(
        &titled(&rule_file(&rule("F-FIX.001")), "F1 Numbers"),
        "```\n### not an identifier\nparam:missing.value W-WATER.999 §99\n```\n",
    );
    let index = build_index(
        &[file("README.md", readme), file("questions.md", readme), file("glossary.md", readme), file("F1-numbers-time-jobs.md", &rules)],
        "",
        GDD,
    )
    .unwrap();
    assert_eq!(index.rules.len(), 1);
    assert_eq!(index.rule_files, 1);
}

// Review finding 8: a fence inside a longer fence, and a fence of the other character.
#[test]
fn nested_code_fences_are_handled() {
    let bad = "### not an identifier\nparam:missing.value\n";
    // The blocks stand in the section "Function": a block in the section
    // "Rules" is an error (`fenced_code_block_in_a_rule_fails`).
    let good = rule_file(&rule("S-TOWER.001"));
    let rules = with_function_text(
        &good,
        &format!("````markdown\n```\n{bad}```\n{bad}````\n\n```text\n~~~\n{bad}~~~\n{bad}```\n\n~~~~\n```\n{bad}~~~\n{bad}~~~~~\n"),
    );
    assert_eq!(errors_of(&rules), vec![]);
    // After the closing fence the text is scanned again.
    let after = with_function_text(&good, "````\n```\n````\n\nparam:missing.value\n");
    assert!(matches!(errors_of(&after).as_slice(), [CheckError::UndefinedParameter { line: 14, .. }]));
}

#[test]
fn empty_specification_gives_empty_index() {
    let index = build_index(&[], "", "").unwrap();
    assert!(index.rules.is_empty());
    assert!(index.text.contains("- Rules: 0\n"));
    assert!(index.text.contains("- Parameters in `params.toml`: 0\n"));
    assert!(index.text.contains("|---|---|---|---|---|---|---|---|\n\n## Parameters\n"));
    assert!(index.text.ends_with("| Parameter | Kind | Rules |\n|---|---|---|\n"));
}

#[test]
fn invalid_params_file_fails() {
    let errors = build_index(&[], "[tower.range.base\nvalue = ", GDD).unwrap_err();
    assert!(matches!(&errors[0], CheckError::InvalidParamsFile { .. }));
}

// Review finding 17: a table that is defined twice.
#[test]
fn entry_defined_twice_fails() {
    let twice = format!("{PARAMS}\n[tower.range.base]\nvalue = \"7\"\n");
    let errors = build_index(&[], &twice, GDD).unwrap_err();
    assert!(matches!(errors.as_slice(), [CheckError::InvalidParamsFile { .. }]), "{errors:?}");
}

/// A directory `<temporary directory>/<name>/spec` with a `GDD.md` beside it.
fn scratch_spec(name: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("spec-index-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("spec")).unwrap();
    fs::write(root.join("GDD.md"), GDD).unwrap();
    root.join("spec")
}

#[test]
fn run_treats_missing_params_file_as_empty_and_writes_index() {
    let dir = scratch_spec("write");
    fs::write(dir.join("README.md"), "# Readme\n").unwrap();
    fs::write(dir.join("F1-numbers-time-jobs.md"), titled(&rule_file(&rule("F-FIX.001")), "F1 Numbers")).unwrap();
    let summary = run(&dir).unwrap();
    assert_eq!(summary, Summary { rules: 1, rule_files: 1, parameters: ParameterCounts::default() });
    let written = fs::read_to_string(dir.join("index.md")).unwrap();
    assert!(written.contains("`F-FIX.001`"));
    fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}

#[test]
fn run_does_not_write_index_when_a_check_fails() {
    let dir = scratch_spec("fail");
    fs::write(dir.join("F1-numbers-time-jobs.md"), titled(&rule_file(&rule("F-FIX.001")), "F1 Numbers")).unwrap();
    fs::write(dir.join("W2-water.md"), titled(&rule_file(&rule("F-FIX.001")), "W2 Water")).unwrap();
    assert!(matches!(run(&dir), Err(RunError::Checks(_))));
    assert!(!dir.join("index.md").exists());
    fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}

#[test]
fn run_without_gdd_file_fails_every_gdd_citation() {
    let dir = scratch_spec("nogdd");
    fs::remove_file(dir.join("../GDD.md")).unwrap();
    fs::write(dir.join("F1-numbers-time-jobs.md"), titled(&rule_file(&rule("F-FIX.001")), "F1 Numbers")).unwrap();
    let Err(RunError::Checks(errors)) = run(&dir) else {
        panic!("the run must fail");
    };
    assert!(errors.iter().all(|e| matches!(e, CheckError::UnknownGddSection { .. })), "{errors:?}");
    fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}
