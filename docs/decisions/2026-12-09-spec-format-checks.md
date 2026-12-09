# Defaults taken for the format of specification files and its checks, 2026-12-09

Task `PP1-18` brought `spec/README.md` and the tool `tools/spec-index` to the file format of `PLAN.md` Part 5.2 and the checks of Part 5.9. The owner was not available (`2026-12-09-pipeline.md`). None of the points below is a game rule or something the owner sees or hears in the game, so the session took a default for each and records it here (`CLAUDE.md`, "What the owner is asked"). `PLAN.md` was not changed.

## 1. A reviewed file may list an unanswered question, if it is written for the recommended option

**The two texts.** `PLAN.md` Part 5.9, check 10: "A file with status "reviewed" or "accepted" has no open question." `2026-12-09-pipeline.md`, items 3 and 4: a question is recorded with its recommended option, "the rule is written for that option and marked with the question, and the pipeline continues"; "A file ends with the status "reviewed". A later task may start on files with the status "reviewed"."

**The difference.** Under check 10 as written, a file with one unanswered question never reaches the status "reviewed" while the owner is away, and every task that needs the file waits. The pipeline decision says that such a file reaches "reviewed" and later tasks start. The pipeline decision is the owner's own and is later than the text of Part 5.9 (commit `9b9b306` after commit `d533bd2`).

**Default taken.** The tool fails for a file with the status "accepted" that lists a question that is not answered, without exception (`PLAN.md` Part 5.2, section 10). It fails for a file with the status "reviewed" that lists such a question, unless the line of the question in section 10 of the file carries the text `(written for the recommended option)`. That text states that every rule that depends on the question is written for the recommended option and carries the line `Question:`. `spec/README.md` sections 7 (case 25) and 10.7 state this. Two tests of the tool prove both halves.

**If the owner wants check 10 as written.** One condition of `tools/spec-index/src/forms.rs` (function `check_questions`) and one paragraph of `spec/README.md` section 10.7 change, and every reviewed file with an unanswered question goes back to "draft".

**Recorded as a defect outside the task** in `STATUS.md`: the text of `PLAN.md` Part 5.9, check 10, does not name the exception.

## 2. Other defaults, all without cost

1. **Calculation scripts are Python programs that use the standard library only.** `PLAN.md` Part 5.1 and 5.4 name `spec/calc/<file code>.py`. The tool runs `python3`, which the session machine and the machine of the automated build both have, so no download and no network is needed. The workflow `.github/workflows/spec.yml` prints the version of Python and is otherwise unchanged.
2. **Numbers that may stand in a rule outside a parameter reference: `0` and `1`.** Part 5.9, check 8, leaves the list to `spec/README.md`. Task `PP1-19` corrects the list after file `F1`, if the first file shows that it is too short or too long.
3. **The list of words that leave a reading open** holds the eleven words of Part 5.8 and thirteen more with the same defect. The tool rejects "may" in every rule, not only "for an action of the simulation", because it cannot tell the two uses apart; a permission of a player is written with "can" or "is allowed to". This is stricter than Part 5.8, not weaker.
4. **Two replaced words are not checked by the tool:** "combining (as a verb for units)" and "defeated (of a player)". The glossary gives each with a condition that a program cannot decide. The review of step b checks them (`spec/README.md` section 9).
5. **The checks of rules apply to active rules.** A withdrawn rule needs no row of the coverage table and no test, and its text is not checked for words and numbers. `PLAN.md` Part 5.9 states checks 2 and 3 for "every rule identifier of section 5", and Part 5.3, rule 3, keeps a withdrawn rule in section 5, so the tool is narrower than the text of Part 5.9 for such a rule. The reason (added by task `PP1-18s` for difference R 3 of `docs/tasks/PP1-18-review.md`): a withdrawn rule is not in force. No program implements it, so no test case can fail when it is removed, and a test case that names it would prove nothing. The sentence of the GDD that it stated is stated by the rule that replaced it, or the decision that withdrew it changed the sentence. Its statement stays as it was when it was withdrawn, so that a reader sees what was withdrawn; a correction of its words and numbers would change that record. If the owner wants check 3 as written, the line `Rules:` of a case of the rule that replaced the withdrawn rule names the withdrawn rule too, and one condition of `tools/spec-index/src/forms.rs` (function `check_tests`) changes.
6. **The section numbers 1 to 9 of `spec/README.md` stay as they were,** because `spec/questions.md`, `spec/params.toml`, the tool and several task files cite them. The new content stands in sections 10 to 15.

## 3. Defaults of task `PP1-18s`, which corrected the review `docs/tasks/PP1-18-review.md`

None of these points is a game rule. Each makes the tool stricter than it was; none weakens a check.

1. **Digits that a letter follows directly are a number**, and the tool reports them with the letters: `30s`, `2x`, `1st`. Such a text is never allowed, also when the digits are `0` or `1`. "The first" is written as a word.
2. **The section "Rules" holds no fenced code block.** The tool does not read such a block, so it fails for one.
3. **A test case holds its four kinds of line and nothing else.** Text that the cases share stands before the first case; the tool does not read it. File `F1` has such text (the definitions of a probe and of a test parameter file), and it stays.
4. **The existence of a decision file is checked when the directory `docs/decisions` stands beside the specification directory.** A test that builds a specification in a temporary directory has no such directory and is not checked. The check covers the lines `Origin:` and `Withdrawn by:`.
5. **The mark "Other file:" names one of the 57 rule files of `PLAN.md` Part 5.5.** The tool holds the list; a test compares it with `PLAN.md`. A session that changes the table of Part 5.5 changes the list `RULE_FILES` in the same commit.
6. **A question of `questions.md` without the line `- Status:` is not reported.** The tool reads it as not answered, so a reviewed or accepted file that lists it fails.
7. **A rule file starts with the title line `# <file code> <title>`,** and only the sections "Rules", "Commands and events" and "Tests" hold headings below their own.
