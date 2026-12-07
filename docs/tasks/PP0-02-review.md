# `PP0-02` — Review of the index tool and `spec/README.md` against `PLAN.md` Part 5.2 to 5.4

**Reviewed.** `tools/spec-index/src/lib.rs`, `tools/spec-index/src/main.rs`, `tools/spec-index/tests/params_gdd23.rs`, `tools/spec-index/Cargo.toml`, `spec/README.md`, compared with `PLAN.md` lines 1192 to 1234 (Part 5.2, 5.3, 5.4). Nothing was corrected.

**Test run.** `cargo test --manifest-path tools/spec-index/Cargo.toml`: 15 tests of `src/lib.rs` passed, 8 tests of `tests/params_gdd23.rs` passed, 0 failed.

**How the findings were checked.** Findings 4, 5, 6, 7 and 8 were reproduced by running the tool on a scratch directory outside the repository. Finding 15 was reproduced by running the test file on a copy of the repository with changed values. The copies are not part of the repository.

**Classes.** 1 = wrong result. 2 = requirement not met. 3 = wording.

**Count.** Class 1: 3 (findings 4, 8, 15). Class 2: 14 (findings 1, 2, 3, 5, 6, 7, 9, 10, 11, 12, 14, 16, 17, 18). Class 3: 5 (findings 13, 19, 20, 21, 22). Total 22.

## Findings: the tool against Part 5.3

1. **Class 2. The tool reads only the specification.** `tools/spec-index/src/lib.rs` lines 521 to 561 (`run`), line 479.
   Part 5.3 rule 4 (`PLAN.md` line 1212): "`tools/spec-index` reads specification, tests and source, and writes `spec/index.md`: for each rule, where it is stated, which tests prove it, and which source files implement it."
   The tool reads `<dir>/*.md` and `<dir>/params.toml`. The columns "Tests" and "Source files" always hold `-`. `spec/README.md` lines 257, 258 and 288 state this.

2. **Class 2. Four of the five failure cases are absent or half present.** `tools/spec-index/src/lib.rs` lines 98 to 119 (the four kinds of `CheckError`).
   Part 5.3 (`PLAN.md` line 1214): the tool fails for "a duplicate identifier; a citation of an identifier that does not exist; a rule of a built system without a test; a parameter that is used and not defined, or defined and not used; a GDD section cited that no longer exists."
   The tool has: duplicate identifier; parameter used and not defined. The tool lacks: citation of an identifier that does not exist; rule of a built system without a test; parameter defined and not used; GDD section cited that no longer exists. `spec/README.md` line 289 states this. `spec/index.md` at present lists 157 parameters that no rule uses, and the tool ends with exit code 0.

3. **Class 2. The fixed form of the comment that carries a rule identifier is not defined.** `spec/README.md` lines 105 and 288.
   Part 5.3 rule 4: "Every test and every source function that implements a rule carries the identifier in a comment of fixed form."
   The README says "The form of that comment is not fixed yet".

4. **Class 1. A rule under a section heading that is not "Rules" is left out of the index, and the tool reports no error.** `tools/spec-index/src/lib.rs` lines 265 to 268 (`is_rules_heading`) and line 313 (`place != Place::Outside`).
   Part 5.3 rule 4: the index states "for each rule, where it is stated". Part 5.2: "Every file has the same sections."
   Reproduced: a file `W3-channels.md` with the heading `## 4. Rule` (one letter missing), the rule heading `### W-WATER.020` and a second heading `### free text heading`. The tool ended with exit code 0. `index.md` did not contain `W-WATER.020`, and the heading without identifier was not reported. A rule file with no section "Rules" at all gives the same result: 0 rules of that file, no error. The file is still counted in "Rule files".

5. **Class 2. The status and the decision of a withdrawn rule are not checked and the decision is not in the index.** `tools/spec-index/src/lib.rs` lines 345 to 351.
   Part 5.3 rule 3: "A withdrawn rule keeps its identifier with the status "withdrawn" and the decision that withdrew it." `spec/README.md` line 134: "The only other status is "withdrawn"."
   The tool copies any text after `Status:` into the index. Reproduced: `Status: banana` gave the index row `| W-WATER.0014 | banana | ...`. The tool does not read the line `Withdrawn by:`, does not require it for a withdrawn rule, and `index.md` has no column for it.

6. **Class 2. Two spellings of one rule number are accepted as two rules.** `tools/spec-index/src/lib.rs` line 178 (`number.len() >= 3`), lines 400 to 414 (duplicate check compares text), lines 369 to 372 (sort key reads the number as a number).
   Part 5.3 rule 1: "The number is assigned once, in order of creation, and is never reused or renumbered." `spec/README.md` line 98: the number "has at least three digits and is filled with zeros on the left: `001`, `014`, `120`, `1000`".
   Reproduced: `### W-WATER.014` and `### W-WATER.0014` in one file. The tool ended with exit code 0 and listed both. `W-WATER.000` is accepted too. No test covers a number with more zeros than needed.

7. **Class 2. The system identifier is not compared with the systems of Part 5.5.** `tools/spec-index/src/lib.rs` lines 165 to 180.
   Part 5.3: "A rule identifier is the system identifier, a dot and a number". `spec/README.md` line 97: "`PLAN.md` Part 5.5 lists the system identifiers of every rule file."
   Reproduced: `### Z-NOSYSTEM.001` is accepted and listed. A misspelled system identifier therefore creates a new numbering series without an error.

8. **Class 1. A fenced code block inside a longer fence is scanned as rule text.** `tools/spec-index/src/lib.rs` lines 296 to 299.
   `spec/README.md` line 233: "the tool ignores every line inside a fenced code block".
   The tool changes its state at every line that starts with three backticks or three tildes, whatever the length or kind of the fence. Reproduced: a block opened with four backticks that contains a line with three backticks (the form `spec/README.md` itself uses at lines 31 to 85). The tool reported "rule without identifier" and "parameter is not defined" for two lines inside the block and ended with exit code 1. A block opened with backticks is also closed by a line of tildes.

9. **Class 2. The content of a rule is not checked.** `tools/spec-index/src/lib.rs` lines 313 to 351.
   Part 5.2 item 4 (`PLAN.md` line 1197): "Each rule has an identifier (5.3), one statement, and the GDD section or owner decision it comes from."
   A rule with no statement and a rule with no `Origin:` line are accepted (reproduced; the index shows `-` for Origin). `spec/README.md` line 290 states the missing `Origin:` check. A heading of level 4 with the text of an identifier (`#### W-WATER.015`) is read as text of the rule before it and creates no rule and no error.

10. **Class 2. The tool does not reject a rule file that lacks the header or one of the ten sections.** `tools/spec-index/src/lib.rs` lines 283 to 366.
    Goal of `docs/tasks/PP0-02.md`: "a tool builds the rule index and rejects malformed files." Part 5.2: ten sections, header with systems, GDD sections, files needed, status, version.
    The tool checks only the content of the section "Rules" and the `param:` references. Part 5.3 does not name this among the five failure cases, so the difference is against the goal of the task and Part 5.2.

11. **Class 2. `tests.md` and `first-playable.md` are not read.** `tools/spec-index/src/lib.rs` lines 21 to 29 and 532.
    Part 5.1 (`PLAN.md` lines 1185, 1186): `tests.md` holds "the planned test for every number", `first-playable.md` holds "the rule identifiers the first playable version contains". Part 5.3: failure for "a citation of an identifier that does not exist" and "a parameter that is used and not defined".
    Reproduced: `tests.md` with the text `param:not.defined and W-WATER.999` gives no error. Files in a subdirectory of `spec/` are not read either.

12. **Class 2. The tool does not check the entries of `params.toml` against the format of Part 5.4.** `tools/spec-index/src/lib.rs` lines 186 to 230.
    Part 5.4 (`PLAN.md` lines 1221 to 1227): keys `value`, `unit`, `status`, `gdd`, `rules`, `range`; `status` is `decided`, `provisional` or `set`.
    The tool reads only whether a table has `value`, `value_missing = true` or `formula_only = true`. It does not read the key `rules`, so it does not compare the rules an entry names with the rules that cite the entry. It accepts `value = 6` (a number, not text), any status, and a table name with capital letters, which no `param:` reference can cite (line 242 reads small letters only; `spec/README.md` line 158). The test file checks `unit`, `status`, `gdd` and the form of `value`, and only for tables that have `gdd_rows` (finding 16).

13. **Class 3. The index names file and line, Part 5.1 names the specification section.** `tools/spec-index/src/lib.rs` line 479; `spec/README.md` line 254.
    Part 5.1 (`PLAN.md` line 1182): "`index.md` generated: rule identifier -> specification section, tests, source files". Part 5.3: "where it is stated".
    The index holds "`<file>` line `<n>`". Every rule stands in the section "Rules", so the file is the information that matters; the wording differs.

## Findings: `spec/README.md` against Part 5.2 to 5.4

14. **Class 2. The README allows entries without a number.** `spec/README.md` lines 164 to 166, 176, 178, 276.
    Part 5.4 (`PLAN.md` line 1218): "`spec/params.toml` has one entry per number", and every entry of the example has `value` ("exact decimal text").
    The README defines two more kinds of entry: `value_missing = true` (no value) and `formula_only = true` (a formula or a definition, no number). `spec/params.toml` has 50 and 7 of them. Part 5.4 does not provide for either. The README lists the choice in section 8 item 5 as a detail that Part 5 leaves open.

15. **Class 1. The test `every_row_of_gdd_23_has_an_entry_and_the_values_agree` passes when values do not agree.** `tools/spec-index/tests/params_gdd23.rs` lines 298 to 308 and 321 to 335; `spec/README.md` lines 211 and 212 (checks 6 and 7).
    Part 5.4 (`PLAN.md` line 1234): "A test compares every row of §23 with its entry, so the two cannot differ." Check of `docs/tasks/PP0-08.md`: "a test proves that every row of §23 has an entry and that the values agree".
    Check 6 requires only that the value of an entry is one of the numbers written anywhere in the value cell, numbers inside formulas included. Check 7 requires the exact value only for a row with exactly one number outside formulas. Of the 94 rows of §23, 36 have exactly one such number, 23 have several, 14 have none and 21 hold `—`. Reproduced on a copy of the repository: all 8 tests passed after these changes to `spec/params.toml`: `gate.open_time` 3 and `gate.close_time` 1 (exchanged); `unit.move.uphill_factor` 110 and `unit.move.downhill_factor` 90 (exchanged); `flood.unit_grace_time` 10 and `flood.unit_damage_rate` 7 (exchanged); `unit.range_base` 0.4 in place of 4.6; `forest.research.clones` 1.2 in place of 1.4; the unit of `tower.range_base` changed from `cells` to `furlongs`; a new table `[invented.number]` with `value = "42"` and no other key.

16. **Class 2. The comparison does not cover the unit, three status cells, and entries without `gdd_rows`.** `tools/spec-index/tests/params_gdd23.rs` lines 157 (only tables with `gdd_rows` are read), 274 to 278 (a status cell with other text is not compared); `spec/README.md` lines 170, 209.
    Part 5.4: "A test compares every row of §23 with its entry, so the two cannot differ."
    The unit of an entry is compared with nothing. The status is not compared for the rows "Tower cost to reach height \(H\)", "Wall cost" and "Underground wall depth cost". A table without `gdd_rows` is checked by no test, so a number can be added to `params.toml` without unit, status or section (see the last change of finding 15). The README states the first two limits and does not state the third.

17. **Class 2. The test `entry_identifiers_are_unique_and_well_formed` cannot fail on a duplicate.** `tools/spec-index/tests/params_gdd23.rs` lines 362 to 376.
    Name of the test: identifiers are unique.
    The identifiers come from a parsed TOML document. A table defined twice makes the parser fail at line 176 before the assertion at line 367 runs, and two different paths of a parsed document cannot be equal. The assertion at line 367 therefore never fails. The second half of the test (form of the identifier) reads only tables with `gdd_rows`.

18. **Class 2. No key holds the question or the report that an entry must cite.** `spec/README.md` lines 155, 156 and the key table at lines 162 to 174.
    Part 5.4 (`PLAN.md` lines 1231, 1232): provisional: "The entry cites the question that the owner answered." set: "The entry cites the report (`AL2`)."
    The README repeats both sentences and defines no key for the citation. No test requires one. None of the 79 provisional entries of `spec/params.toml` cites a question.

19. **Class 3. The key table omits the condition of `range`.** `spec/README.md` line 173.
    Part 5.4 (`PLAN.md` line 1227): `range` holds "limits for balance searches; absent for decided values".
    The key table says "Limits for balance searches". The condition "absent for decided values" stands only in the comment of the example at line 151. No test checks it.

20. **Class 3. Values in percent.** `spec/README.md` line 164.
    Part 5.4 (`PLAN.md` line 1222): `value` is "exact decimal text; converted to fixed-point at build time", and `unit` is one text (`"cells"`).
    The README stores a value that §23 states in percent as the percent number (`90` for 90%) and says "`unit` says so". The unit is free text (for example "percent of flat speed", "percent of maximum hit points per level"), so the build step of Part 5.4 has no fixed sign that tells it to divide by 100. Part 5.4 does not forbid this; the README does not define how the build reads it.

21. **Class 3. Statements that no longer agree with the tool.**
    - `tools/spec-index/src/lib.rs` line 5: "The program fails in three cases". The program has four kinds of error (line 116, `InvalidParamsFile`), and `spec/README.md` lines 237 to 240 list four.
    - `spec/README.md` line 277: "The tool also accepts `## Rules`." `lib.rs` lines 265 to 268 accept any run of digits, dots and spaces before the word and any letter case, for example `## 9.9 RULES`.
    - `docs/tasks/PP0-02.md` (Result): "12 tests passed" and "A table of `params.toml` is a parameter if it has the key `value`". The library now has 15 tests and reads three kinds of entry. `docs/tasks/PP0-08.md` (Result): "The tool `tools/spec-index` was not changed. It counts only the 100 entries with `value`". `spec/index.md` lists 157. `STATUS.md` lines 14 and 20 state 12 and 20 tests; the run gives 23.

22. **Class 3. Test names and coverage in `src/lib.rs`.**
    - `run_treats_missing_params_file_as_empty_and_writes_index` (lines 782 to 799) also tests that a failed check leaves `index.md` unwritten (lines 794 to 797). The name does not say so.
    - Behaviour that the README states and no test covers: `param:` with no identifier after it (`spec/README.md` line 239); the exit codes 0, 1 and 2 of `main.rs` (line 242); checks 5 (second half), 8 and 9 of `spec/README.md` section 5.3.
    - The other 14 tests of `src/lib.rs` and the tests `numbers_are_read_from_cell_text`, `matching_sample_has_no_difference`, `row_without_entry_is_reported`, `different_value_is_reported`, `different_status_section_and_invented_value_are_reported` and `unknown_row_is_reported` test what their names say: no difference found. The three tests that the check of `docs/tasks/PP0-02.md` requires are present: duplicate identifier (lines 621 to 643), rule without identifier (lines 645 to 668), parameter that `params.toml` lacks (lines 680 to 692).

## No difference found

- The ten sections of the template (`spec/README.md` lines 34 to 84) against Part 5.2 (`PLAN.md` lines 1194 to 1203): same sections, same order, same content. The README adds "name" to the list of what the section "State" gives for each value.
- The definition of a rule identifier and rules 1 to 3 (`spec/README.md` lines 95 to 104) against Part 5.3 (`PLAN.md` lines 1207 to 1211). The README adds two choices and lists them in section 8: at least three digits, and "the highest number that system ever used, plus one".
- The example entry and the three meanings of `status` (`spec/README.md` lines 144 to 156) against Part 5.4 (`PLAN.md` lines 1220 to 1232): same text, except that "the report (`AL2`)" reads "the report of that round".
- The system identifiers of Part 5.5 all fit the form of `spec/README.md` line 97. Part 5.5 has 57 files, as `spec/README.md` line 23 says.
- Duplicate identifier in one file and in two files, rule heading without identifier, text before the first rule heading, and reference to a parameter that `params.toml` lacks: the tool reports each with file and line, as `spec/README.md` section 7 says.
- The tool run on the present `spec/` writes the committed `spec/index.md` (0 rules, 157 parameters).
