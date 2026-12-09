# `PP1-18` — Review of `spec/README.md` and `tools/spec-index` against `PLAN.md` Part 5.2, 5.3, 5.7, 5.8 and 5.9

**Reviewed.** `spec/README.md` (1202 lines), `tools/spec-index/src/forms.rs`, `tools/spec-index/src/lib.rs`, `tools/spec-index/src/forms_tests.rs`, `tools/spec-index/src/tests.rs`, `docs/decisions/2026-12-09-spec-format-checks.md`, all in the state of commit `0b50278`. They were compared with `PLAN.md` Part 5.2, 5.3, 5.7, 5.8 and 5.9, with `docs/tasks/PP1-18.md` down to the heading "Result", and with `docs/decisions/2026-12-09-pipeline.md`. `spec/README.md` holds the changes of task `PP1-19` in sections 10.6, 11 and 13; they were read as part of the file. The result section of `docs/tasks/PP1-18.md` was not read. Nothing was corrected.

**Test run.** `cargo test --manifest-path tools/spec-index/Cargo.toml`: 57 tests of the library and 18 tests of `tests/params_gdd23.rs` passed, 0 failed. `cargo run --manifest-path tools/spec-index/Cargo.toml -- spec`: exit code 0.

**How the findings were checked.** Every finding of the tool was reproduced with the built program. A trial file is the rule file of `spec/README.md` section 12.1 with one change, beside the file of section 12.3, the script of section 12.2, and copies of `GDD.md`, `spec/params.toml`, `spec/glossary.md` and `spec/questions.md` with the question `Q-S2-001` added. The example without a change ends with exit code 0. 154 trial directories were written in a scratch directory outside the repository; they are not part of the repository. "Accepted" below means: the tool ended with exit code 0 and wrote `index.md`.

**Classes.** 1 = wrong result. 2 = requirement not met. 3 = wording or form.

**Count.** Class 1: 0. Class 2: 10 (T 1 to T 8, T 10, R 3). Class 3: 4 (T 9, T 11, R 1, R 2). Total 14.

## The ten checks of Part 5.9: does the tool fail, and does a test prove it

| Check | Defect tried by this review | Tool | Test that proves the check | Form of the defect that the tool accepts |
|---|---|---|---|---|
| 1 | A section missing; sections 7 and 8 exchanged; a heading with other text, in small letters, of level 3, or inside a fenced code block | fails | `sections_and_header_are_checked`, `rule_file_without_rules_section_fails` (`tests.rs`) | none against Part 5.9; T 11 (form) |
| 2 | A rule in no row; a row with free text, with an empty cell, with a rule that does not exist, with a mark in small letters, with `Question:` and no question | fails | `rule_missing_from_the_coverage_table_fails`, `coverage_row_without_rule_or_mark_fails` | T 8, T 9 |
| 3 | A rule named in no line `Rules:`; a rule named only in a line `Start:` | fails | `rule_without_test_case_fails` | none |
| 4 | A parameter cited and not listed; listed and not cited; cited in an `Origin:` line; cited inside backticks | fails | `parameters_cited_and_listed_must_agree` | T 2 |
| 5 | The cell "Kind" empty, `Ledger`, `reversible or ledger`; the column missing; the values as a list | fails | `state_value_without_reversible_or_ledger_fails` | T 10 |
| 6 | The other rule does not exist; the other file lacks the row; the kinds of the two rows do not fit; the state value is not listed; the rule of the own file does not exist | fails | `interaction_with_a_rule_that_does_not_exist_fails`, `interaction_that_the_other_file_does_not_list_fails`, `malformed_interaction_rows_fail` | none against Part 5.9; T 10 (form) |
| 7 | Seven words of the list, each in one line of a statement; 14 replaced words of the glossary, some with capital letters or with "s" | fails | `every_open_word_in_a_rule_fails`, `the_readme_holds_the_list_of_open_words`, `replaced_word_of_the_glossary_in_a_rule_fails`, `replaced_words_are_read_from_the_glossary` | T 2, T 3, T 4 |
| 8 | `6`, `50%`, `1.5`, `1,400`, `-3`, `10`, `01`, `1.0`, `1/3`, `1 000`, a numbered list, a number in a table row | fails | `number_in_a_rule_outside_a_parameter_reference_fails` | T 1, T 2, T 3 |
| 9 | A computed number that differs; no script; a script that ends with exit code 1; `11.0` against `11`; the source `Computed`; another script name; no source | fails | `computed_number_that_differs_from_the_script_fails`, `run_executes_the_calculation_script`, `run_fails_when_the_calculation_script_fails` | T 5 |
| 10 | Status "reviewed" and an unanswered question without the mark; status "accepted" with the mark; the question statuses `decided`, `Answered`, `answered (pending owner)`; no line `- Status:` | fails | `open_question_in_a_reviewed_or_accepted_file_fails`, `questions_of_the_file_must_be_listed` | T 6, T 7 |

Every check fails on its plain defect, and every check has a test on a file with exactly that defect. The differences below are forms of a defect that the tool accepts and that neither `spec/README.md` section 9 ("What the tool does not do yet") nor `docs/decisions/2026-12-09-spec-format-checks.md` records. Task `PP1-18` states: "If a check of Part 5.9 cannot be made mechanical, say so in section 'What the tool does not do yet' and leave it to the review of step b; do not weaken it silently."

## Differences: the tool against Part 5.9

T 1. **Class 2. Check 8. A number that touches a letter is not reported.** `tools/spec-index/src/forms.rs` lines 448 to 452 (`part_of_name`).
   Part 5.9, check 8: "No number stands in a rule outside a parameter reference, except the numbers that `spec/README.md` allows".
   The tool leaves out every run of digits that has a letter or an underscore directly before or after it, so that `F1` and `step_3` are not numbers. Reproduced: a statement with the added sentence "It lasts 30s." is accepted; so are "It adds 5cells.", "It adds 2x the range.", "It adds 3rd.", "It adds 1e6." and "It adds 0x10.". "30s" is a quantity of the game with its unit. `spec/README.md` section 9, check 8, names only numbers written as words as the limit of the tool.
   Proposed correction: report a run of digits that is followed by letters and has no letter or underscore before it; or state the limit in section 9 and in the checklist of step b.

T 2. **Class 2. Checks 4, 7 and 8. A fenced code block inside a rule is not read and is not reported.** `tools/spec-index/src/lib.rs` line 1172 (`fence_step` in `scan_rule_file`).
   `spec/README.md` section 4, point 3 (line 201): "A formula is written as text inside the statement, not in a fenced code block, because the tool does not read a fenced code block and would not see the parameters of the formula."
   The tool does not fail for a fenced code block that stands inside a rule. Reproduced, each accepted: rule `S-TOWER.002` with a block that holds `cost = param:tower.build.cost * 3`, where the section "Parameters" does not list `tower.build.cost`; with a block that holds `range = base + 6`; with a block that holds "the tower should usually attack about 7 units". A parameter, a number and three words of the list therefore stand in a rule without an error.
   Proposed correction: report a fenced code block between a rule heading and the next heading of level 2 or 3 inside the section "Rules" as an error.

T 3. **Class 2. Checks 7 and 8. A heading of level 4 inside a rule is not checked.** `tools/spec-index/src/lib.rs` lines 1257 and 1276: only a line that is no heading enters the statement.
   `spec/README.md` section 4 (line 205) allows headings of level 4 and deeper inside a rule; line 197 defines the statement as "every line between the rule heading and the next rule heading" that is not one of the four named lines.
   Reproduced, each accepted: `#### Usually nearby` and `#### Table of 6 values` below the statement of `S-TOWER.002`.
   Proposed correction: read the text of a heading of level 4 or deeper inside a rule as a line of the statement.

T 4. **Class 2. Check 7. A phrase of several words that is broken over two lines is not found.** `tools/spec-index/src/forms.rs` lines 694 to 732: each line of a statement is searched alone.
   Reproduced, each accepted: "It attacks and so" / "on.", "It attacks for" / "example a unit.", "a unit close" / "to it.", and the replaced word "reference" / "surface". Seven entries of `OPEN_WORDS` and 29 of the 39 replaced words that the tool reads from the glossary have more than one word. `spec/README.md` section 9, check 7, does not name this limit.
   Proposed correction: join the lines of a statement with one space before the search, and report the line on which the phrase starts.

T 5. **Class 2. Check 9. A line of a test case that is not exactly `- Expected:` is ignored, so a wrong number in it is accepted.** `tools/spec-index/src/forms.rs` lines 473 to 492 (`blocks`) and 1004 to 1038.
   Part 5.9, check 9: "Every expected number of section 9 marked "computed" equals the output of the file's calculation script." `spec/README.md` section 10.6: "A case has a heading of level 3 and four kinds of line."
   The tool reads only lines that start with `- ` in the first column and whose key is `Rules`, `Start`, `Action` or `Expected`. Every other line of a case is skipped without an error. Reproduced with case 1 of the example, which keeps its other line `- Expected:`; each of these lines with the wrong number 12 is accepted: `  - Expected: tower_range = 12 cells; computed S2.py` (two spaces before it), `* Expected: tower_range = 12 cells; computed S2.py`, `- expected: tower_range = 12 cells; computed S2.py`, and the sentence "The tower range is 12 cells (computed)." A second number on one line is not read either: `- Expected: tower_range = 11 cells, other = 99; computed S2.py` is accepted.
   Proposed correction: report every line of a case that is not empty and is not one of the four kinds of line; report text between the number with its unit and the semicolon that holds `=`.

T 6. **Class 2. Check 10. An accepted file whose coverage table cites an open question is accepted.** `tools/spec-index/src/forms.rs` lines 791 to 796 and 1158 to 1180.
   Part 5.9, check 10: "A file with status "reviewed" or "accepted" has no open question." Part 5.2, section 3: the mark "Question" means "the sentence is unclear or contradicts another, and the row cites the question".
   Check 10 reads the questions that section 10 of the file lists, and the questions with the file code. A row of the coverage table with the mark `Question:` only needs a question that exists. Reproduced: the example with the status `accepted`, the row `| Question: Q-GEN-901 |`, the section 10 `This file has no question.`, and `Q-GEN-901` with `- Status: open` in `questions.md`. Accepted. `spec/README.md` section 9, check 10, states that the tool does not find a question under another file code "unless the file lists it"; here the file itself cites the question, so the check is mechanical.
   Proposed correction: require that every question that a row of the coverage table cites is listed in section 10 of the file, as the tool already requires for a `Question:` line of a rule.

T 7. **Class 2. Check 10. A question that `questions.md` holds twice, or with two lines `- Status:`, takes the last status without an error.** `tools/spec-index/src/lib.rs` lines 635 to 658 (`question_statuses`).
   Reproduced: `questions.md` with `### Q-S2-001: ...` and `- Status: open`, followed by a second heading `### Q-S2-001: again` with `- Status: answered`; the example with the status `accepted` and without its marks. Accepted. The same holds for one heading with the lines `- Status: open` and `- Status: answered`. A status text other than `open` and `answered` is read as not answered, which is the strict side, and is not reported, although `spec/README.md` section 6 states that the line holds `open` or `answered`.
   Proposed correction: report a question identifier that stands twice, a second line `- Status:` of one question, and a status that is neither `open` nor `answered`.

T 8. **Class 2. Check 2. The exception for an owner decision needs only the text `docs/decisions/` somewhere in the line `Origin:`.** `tools/spec-index/src/forms.rs` line 820 and `tools/spec-index/src/lib.rs` line 1122.
   Part 5.9, check 2: "Every rule identifier of section 5 appears in the coverage table or cites an owner decision".
   Reproduced, each accepted, with `S-TOWER.001` taken out of the coverage table: `Origin: docs/decisions/` (no file name) and `Origin: GDD §4.3, not docs/decisions/`. The tool does not check that the named file exists in `docs/decisions/`. `spec/README.md` section 9 does not name this limit. The worked example cites `docs/decisions/2027-01-15-tower-commands.md`, which does not exist, and section 12 says so.
   Proposed correction: require a path `docs/decisions/<name>.md` in the line; check that the file exists when the tool is run on the repository, or state in section 9 that the existence is not checked.

T 9. **Class 3. Check 2. The mark `Other file:` accepts any word that ends with `.md`.** `tools/spec-index/src/forms.rs` line 788.
   `spec/README.md` section 10.2: the mark is followed by "the name of that file, for example `W2-water.md`".
   Reproduced, each accepted: `Other file: `S2-towers.md` states ...` in the file `S2-towers.md` itself, and `Other file: `nothing.md` states ...`. Part 5.9 requires only that the row "carries one of the three marks", so the check is not weaker than Part 5.9.
   Proposed correction: accept only the name of one of the 57 rule files of Part 5.5 other than the file itself, or state the limit in section 9.

T 10. **Class 2. Checks 5 and 6, and case 10 of `spec/README.md` section 7. A section that holds its sentence of section 10.10 and further text is accepted.** `tools/spec-index/src/forms.rs` lines 307 to 329 (`check_empty_sentence`): "content" is a table row, a block or a listed line, never other text.
   `spec/README.md` section 10.10 (line 674): "A section that has nothing to state holds one fixed sentence and nothing else. The tool fails if such a section holds neither content nor its sentence, or both". Section 7, case 10: "holds the sentence beside content".
   Reproduced, accepted: section 4 with "This file stores no value." followed by the paragraph "The tower keeps tower.height and tower.foundation_level." The two state values carry no mark "reversible" or "ledger" (check 5). The same form in section 8, "This file has no interaction." followed by a sentence that describes an interaction, gives no error for that file. The test `citation_of_nonexistent_rule_fails` of `tests.rs` itself uses a section 8 with the sentence and a list line.
   Proposed correction: in a section that holds its sentence, report every other line that is not empty.

T 11. **Class 3. Check 1. Text outside the twelve sections and headings of level 3 in other sections are accepted.** `tools/spec-index/src/lib.rs` lines 1146 to 1300.
   `spec/README.md` section 2 gives the template: a title line, then the twelve sections.
   Reproduced, each accepted: the example without its line `# S2 Towers`; a paragraph before `## 1. Header`; a heading `### 2.1 Extra subsection` with text inside section 2. Part 5.9, check 1, requires the twelve sections in their order, which the tool checks, so the check is not weaker than Part 5.9.
   Proposed correction: report text before the first section and a missing title line, or state in section 9 that the tool does not check them.

## Differences: `spec/README.md` and the decision file

R 1. **Class 3. The worked example lacks the three cases of the limit of `S-TOWER.001`.** `spec/README.md` section 12.1, lines 800 to 804 and 845 to 859; the list after the example, line 902.
   Part 5.2, section 9: "For each limit a rule states, three cases: at the limit, one step below it and one step above it." `spec/README.md` section 10.6, point 2, states the same.
   `S-TOWER.001` states the limit "A result below 0 is replaced by 0", and line 902 presents it as "A rule with a limit". The cases give the sums 5 (case 1) and -3 (case 2). No case gives the sum 0, the sum -1 or the sum 1. Section 12 (line 758) lists three ways in which the example is shorter than a real file; this is not one of them. A writing session that copies the example leaves the same cases out.
   Proposed correction: add three cases to the example and to the script of section 12.2, or one more entry to the list of line 758.

R 2. **Class 3. Two of the three rules of the worked example name no step of the tick.** `spec/README.md` section 12.1, lines 806 to 817.
   Part 5.8, condition 2: "The rule states when it applies: the state that must hold, and the step of the tick in which the rule is evaluated."
   Line 758 says "the tick step is named in words". `S-TOWER.001` names it ("In the tick step in which towers attack"). `S-TOWER.002` and `S-TOWER.003` name none; `S-TOWER.003` does not state when a command is received. Section 11 gives a rule without a step as the rule that fails condition 2.
   Proposed correction: name the step in both rules, in words.

R 3. **Class 2. The decision file records that checks 2 and 3 do not apply to a withdrawn rule, and gives no reason.** `docs/decisions/2026-12-09-spec-format-checks.md`, section 2, item 5; `spec/README.md` section 8, choice 17 (line 468).
   Part 5.9, check 3: "Every rule identifier of section 5 appears in a test of section 9." Check 2: "Every rule identifier of section 5 appears in the coverage table or cites an owner decision". Part 5.3, rule 3: a withdrawn rule keeps its identifier and stays in section 5.
   The tool is weaker than the text of Part 5.9 for a withdrawn rule (`forms.rs` lines 820 and 1041; test `withdrawn_rule_is_not_checked_for_words_numbers_coverage_and_tests`). Item 5 states what was done and not why, and `docs/decisions/2026-12-09-pipeline.md` holds nothing on withdrawn rules. `spec/README.md` section 9 does not list the point among the parts of the checks that the tool does not make. A reason exists and is not written: a withdrawn rule is not in force, so no test case can fail when it is removed, and the sentence of the GDD it stated is stated by another rule or was changed by the decision that withdrew it.
   Proposed correction: write the reason into item 5 of the decision file and into choice 17. If the owner wants check 3 as written, the line `Rules:` of a case of the rule that replaced the withdrawn rule can name it.

## The exception of check 10, judged against the pipeline decision

`PLAN.md` Part 5.9, check 10, allows no open question in a file with the status "reviewed". The tool accepts such a file if the line of the question in section 10 carries the text `(written for the recommended option)` (`forms.rs` line 1177; `spec/README.md` section 10.7; decision file, section 1).

- `docs/decisions/2026-12-09-pipeline.md`, item 3: a question is recorded, "the rule is written for that option and marked with the question, and the pipeline continues". Item 4: "A file ends with the status "reviewed". A later task may start on files with the status "reviewed"." Without the exception no file with a question reaches "reviewed" while the owner is away, which item 4 excludes. The exception follows from the decision.
- The exception is as narrow as a program can make it: the status "accepted" has none (reproduced: accepted with the mark fails); an unmarked question fails; a mark on an answered question fails; a `Question:` line of a rule must cite an unanswered question that section 10 lists.
- The tool does not require that a rule carries the line `Question:` when the mark stands in section 10 (reproduced: accepted). `spec/README.md` section 10.7 states why: the recommended option can need no rule. Whether the rules are written for the recommended option is checked by the reviews of steps b and e.
- The text of Part 5.9 still differs from the tool. `STATUS.md` holds this under "Defects outside tasks" (line of `PP1-18`).

No difference is counted for the exception. The other items of the decision file: items 1, 2, 3 and 6 of section 2 are not weaker than Part 5.9 (item 3 is stricter). Item 4 (two replaced words with a condition) is stated in `spec/README.md` section 9, as the task requires. Item 5 is difference R 3.

## No difference found

- **Part 5.2.** The template of `spec/README.md` section 2 has the twelve sections in the order and with the content of Part 5.2. Sections 2, 4, 5.2 and 10 give a form for each: the five header lines and three statuses; the columns of the coverage table and its three marks; the six columns of the state table; the rule with its identifier, statement and origin; the command with giver, arguments and rejecting rule; the interaction listed by both files; the test case with the source "GDD" or "computed"; the questions; the columns of the table of choices; the change history.
- **Part 5.3.** The four rules of identifiers stand in section 3. The 88 system identifiers of the tool (`SYSTEMS`) equal those of Part 5.5; compared by program. The fixed form of the comment stands in section 15. The parts of Part 5.3 that the tool lacks (it does not read tests and source code; no failure for a parameter that is defined and not used) are stated in section 9 and were findings 1 and 2 of `docs/tasks/PP0-02-review.md`; task `PP1-18` was told to keep the fifteen present checks.
- **Part 5.7.** Section 13 has the table of the five steps and a numbered checklist for each step. Every point of step a to e of Part 5.7 has a point in the checklists. Two places differ and state their reason: no form is built for the owner while the pipeline decision is in force (`STATUS.md` holds this as a defect outside tasks, line of `PP1-19`), and the second script of step b is written outside the repository where Part 5.7 says it is deleted after the comparison; the effect is the same.
- **Part 5.8.** Section 11 has the nine conditions in the words of Part 5.8, each with a rule that meets it and a rule that fails it. The list of words holds the eleven words of Part 5.8; a test compares it with the list of the tool.
- **Part 5.9.** Section 7 lists the cases 16 to 25 and names the cases of each of the ten checks. Section 9 lists, check by check, the parts that are not mechanical. Section 14 states how expected numbers are computed and compared.
- **The form of a review report** (section 13.6) has numbered differences with the rule or line, the kind, the proposed correction and a count.
- **Check 7 without the glossary.** Without `glossary.md`, or without the heading "Chosen words", the tool knows no replaced word and reports nothing. Section 7 states the first case. In the automated build the test `replaced_words_are_read_from_the_glossary` fails if the tool reads fewer than 35 replaced words from `spec/glossary.md`, so the second case is found there.
- **Earlier tests.** The expectations of `tools/spec-index/src/tests.rs` that commit `71e3769` changed are section numbers and the count of missing sections (10 to 12). None was changed to accept a defect.

**Differences: 14**
