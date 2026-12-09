# `PP1-03e` — Closing review of `A1-automated-build.md`

**Reviewed.** `spec/A1-automated-build.md`, version 2, status "draft" (44 rules, 63 test cases, 340 expected numbers), with `spec/calc/A1.py`. It was compared with the 24 differences of `docs/tasks/PP1-03b-review.md` and the 39 differences of `docs/tasks/PP1-03c-review.md` and their dispositions; with `GDD.md` §19.3, §19.4, §19.7 and §19.8 completely; with the question `Q-A1-001` of `spec/questions.md`; with the glossary entries of the terms that version 2 added; and with version 1 of the file (the parent of commit `a99ec15`). The calculation script ran with the exit code 0 and gave 339 numbers; `tools/spec-index` accepts the directory `spec` (151 rules, 3 rule files) and compares all 339 computed numbers.

**Deviations of this review.** Three things that the task file lists were read in part only, because the session could not hold all of them.

- `spec/README.md`: sections 10, 11, 13, 14 and 15 were read completely. Sections 1 to 9 and the worked example of section 12 were not read.
- `spec/F1-numbers-time-jobs.md` was not read completely. Read: F-TICK.007, F-TICK.030 and cases 34, 35, 71 and 72. Of `spec/F2-state-snapshots.md`: F-SNAP.004, F-SNAP.005, F-SNAP.006, F-SNAP.009, F-SNAP.010, F-SNAP.011, F-SNAP.013, F-SNAP.014, F-SNAP.019, F-SNAP.023, F-SNAP.024 and the paragraphs "Probe commands" and "The base match" of section 9. A conflict with another rule of the two files would not have been found.
- The diff of commit `a99ec15`: section 5 of version 1 was read completely beside section 5 of version 2, and the lines `Expected:` of both versions were compared by a command. The lines `Start:` and `Action:` of version 1 and the diff of `spec/calc/A1.py` were not read line by line. The script was checked by its run, by the comparison of the tool, and by reading how it holds the list of checks and what each check needs.

**Own lists.** Every difference of the two earlier reports, with the place in version 2 that closes it.

Report `PP1-03b`:

| No. | State | Checked in version 2 |
|---|---|---|
| 1 | closed | Section 2 no longer holds the sentence. `STATUS.md` holds the line on `Q-05` and §19.7 |
| 2 | closed | The row of "The repository holds" cites A-CI.004 and A-CI.032; the row of "The same starting state" cites A-CI.016, A-CI.018, A-CI.024 and A-CI.040. A-CI.005 names a decision file. Section 11 holds a row for each default, and `STATUS.md` holds the line for the decision file, which was outside the write list |
| 3 | closed | A-CI.032; case 55 with five starts |
| 4 | closed | A-CI.033; case 54 |
| 5 | closed | A-CI.002 holds the list only; A-CI.034 to A-CI.037 hold one statement each |
| 6 | closed | Case 4 expects the four positions; the checks end in another order than the order of the report |
| 7 | closed | A-CI.004 makes the three readings in every build of `crates/sim`; cases 39 to 41 expect the failure of the build |
| 8 | closed | A-CI.004 builds a static library; case 9 expects it |
| 9 | closed | A-CI.009 leaves out the test functions of determinism cases; case 17 expects 11 of 12 |
| 10 | closed | A-CI.044 and A-CI.012; case 20, starts four and five |
| 11 | closed | A-CI.043; case 56 with the stamps 11, 12 and 13 at the tick count 12 |
| 12 | closed | A-CI.040; case 60 |
| 13 | closed | Case 33 expects the position, the three tick numbers and no line `state entry:` |
| 14 | closed | A-CI.022 states three groups of files; cases 39 and 40 hold a file of an outside library |
| 15 | closed | A-CI.022 states the two exceptions; case 39 holds `pair.0.1` and `0x1f32 + 0x2e3` |
| 16 | closed | Section 11 holds one row for A-CI.025 and one for A-CI.027 |
| 17 | closed | Case 45 holds the tick counts 0, 1 and 2 |
| 18 | closed | A-CI.034, A-CI.036 and A-CI.037; case 53 expects 0 checks, the result and one line |
| 19 | closed | A-CI.031; case 7 holds a check that has not started |
| 20 | closed | Case 53, fourth start |
| 21 | closed | "The small record" lists `probe.thing_value` at position 3 and `probe.value` at 4; case 35 expects 4 |
| 22 | closed | The paragraph "Cases that need a rule file that does not exist yet" exists. The cases that version 2 added to the speed match are E 6 |
| 23 | closed | The file writes "determinism test" only; the glossary holds "determinism case", "speed test" and "test function" |
| 24 | closed | `Q-A1-001` with three options; A-CI.030 and A-CI.042 carry the line `Question:`. The text of the question is E 7 |

Report `PP1-03c`:

| No. | State | Checked in version 2 |
|---|---|---|
| 1 | closed | As difference 1 of `PP1-03b` |
| 2 | closed | A-CI.038, A-CI.039, A-CI.044 |
| 3 | closed | A-CI.037 states the place and the lines; A-CI.005, A-CI.017 and A-CI.019 state their forms. The order of several comparisons is E 4 |
| 4 | closed | A-CI.035 lists what each check needs; cases 4, 44, 46 and 61. What the list leaves out is E 1 |
| 5 | closed | Case 4 |
| 6 | closed | A-CI.003 names the programs, the two files and the result; A-CI.026 writes "not below". The case of the missing version is E 2 |
| 7 | closed | As difference 7 of `PP1-03b` |
| 8 | closed | A-CI.040 |
| 9 | closed | A-CI.006: every test function of `crates/sim` runs against a test build; case 14 |
| 10 | closed | The directory `crates/sim/probes`; A-CI.022 excludes it; case 16 |
| 11 | closed | A-CI.007 for a case without a count; A-CI.020 for a determinism case; case 15, third start; case 37, third start |
| 12 | closed | A-CI.008 holds for every test build |
| 13 | closed | A-CI.044 and A-CI.015 define the terms; the glossary holds them; "match recording" and "match setup" are cited with F-TICK.007 and F-TICK.022 |
| 14 | closed | A-CI.010 names the signs and the four defects; case 18 |
| 15 | closed | A-CI.010 defines the comment block above the attributes; case 19 |
| 16 | closed | A-CI.013 (b) and (c); case 21, starts five and six |
| 17 | closed | A-CI.041; case 61 |
| 18 | closed | A-CI.043; case 25 expects the tick 200 and no failure of A-CI.016 |
| 19 | closed | Cases 56 and 57 |
| 20 | closed | A-CI.015 defines "covered" by the list of applied kinds; cases 26 and 63. One sentence without a case is E 9 |
| 21 | closed | A-CI.016; case 27 expects 0 commands in the first record |
| 22 | closed | A-CI.017 (a) to (f); case 59 |
| 23 | closed | A-CI.019 (d) and A-CI.035 (c); case 34, second start |
| 24 | closed | Case 33 |
| 25 | closed | A-CI.020; cases 29 and 37 use `state_differences`; `STATUS.md` holds the line for case 72 of `F1` |
| 26 | closed | A-CI.022; case 39 holds the build script, a file of another operating system and an outside library |
| 27 | closed | As difference 15 of `PP1-03b` |
| 28 | closed | A-CI.028 states the two arguments, the path and the computing without waiting |
| 29 | closed | A-CI.028 cites A-CI.043 |
| 30 | closed | Case 45, starts four to seven |
| 31 | closed | A-CI.029 states the count file; case 46 expects no failure of A-CI.028 |
| 32 | closed | A-CI.030: the speed mode, no record, the two places of the readings |
| 33 | closed | A-CI.030; case 58 |
| 34 | closed | A-CI.030, last sentence; `Q-A1-001` |
| 35 | closed | A-CI.031; case 7 |
| 36 | closed | A-CI.036 and A-CI.037; case 53 |
| 37 | closed | "Where a test stands, and what is given"; case 1 gives lists of commits |
| 38 | closed | "The values of the test repository for the entries without a value" (8 and 300). Cases 2 and 3 are E 3 |
| 39 | closed | "The small record" names the registry and limits the positions to its names |

**The hunks of the diff.** Each changed or new rule belongs to a difference of the two reports: A-CI.001 and A-CI.038, A-CI.039, A-CI.044 (c 2, c 13); A-CI.002 and A-CI.034 to A-CI.037 (b 5, b 6, b 18, c 3, c 4, c 36); A-CI.003 (c 6); A-CI.040 (b 12, c 8); A-CI.004 (b 7, b 8, c 7); A-CI.032 (b 3); A-CI.033 (b 4); A-CI.005 (b 2, c 3); A-CI.006 to A-CI.008 (b 2, c 9 to c 12); A-CI.009 and A-CI.020 (b 9, c 11, c 25); A-CI.010 to A-CI.013 (b 10, c 14, c 15, c 16); A-CI.014, A-CI.041, A-CI.043 (b 11, c 17, c 18, c 19); A-CI.015 (c 20); A-CI.016 and A-CI.017 (c 21, c 22); A-CI.019 (b 13, c 3, c 23, c 24); A-CI.022 (b 14, b 15, c 26, c 27); A-CI.026 (c 6); A-CI.028 and A-CI.029 (b 17, c 28 to c 31); A-CI.030 and A-CI.042 (b 24, c 32, c 33, c 34); A-CI.031 (b 19, b 20, c 35, c 36). A-CI.018, A-CI.021, A-CI.023, A-CI.024, A-CI.025 and A-CI.027 are unchanged. Nine expected numbers of version 1 changed or lost their name: `checks_evaluated` 21 to 24 in cases 2, 3, 4 and 53 (three new checks: b 3, b 4, c 2); `checks_failed` 1 to 2 in case 7 (b 19); `differing_positions` renamed in cases 29 and 37 (c 25); `shown_name_position` 3 to 4 in case 35 (b 21); one name of case 36 (c 3). The script gives each of them.

## Differences

E 1. **A-CI.035, with A-CI.030 and A-CI.026** — kind: new (condition 2). Version 1 stated in A-CI.002: "A check that needs a program, a library, a record or a file that the run did not produce, because a build or another check failed, fails." A-CI.035 replaces this by a closed list ("these and no others") and ends: "Every other check reads files of the commit or makes a build of its own, whose failure its own statement names." Two checks make a build of their own and name no failure for it. A-CI.030 builds the program `crates/server` and fails only for a window, for the speed factor and, through A-CI.042, for the speed match; it names no failure when that build fails or when the program ends before it has written its readings (A-CI.016 names both for its program). A-CI.026 runs the tool `tools/spec-index`, which the machine builds (A-CI.003), and fails only "if the tool ends with an exit code other than 0". In a run in which the simulation holds the type `f64`, the build of A-CI.030 produces no program (A-CI.004), no window exists, and by the words of the rule the speed test passes; a second program lets it fail. Cases 39 to 41 expect no number for it. Proposed correction: state in A-CI.030 that the check fails if its build fails or if the program ends before it has stopped as A-CI.043 states, and in A-CI.026 that the check fails if the tool could not be built; add `speed_failures` to one of cases 39 to 41 and a start to case 43.

Disposition: corrected. A-CI.030 states that the check fails if its build fails and produces no program, and if the program ends before it has stopped as A-CI.043 states. A-CI.026 states that the check fails if the tool could not be built. Every other check of A-CI.002 was read against the last sentence of A-CI.035: the checks of A-CI.004, A-CI.009, A-CI.016, A-CI.020, A-CI.021, A-CI.025 and A-CI.039 name the failure of their own build; the check of A-CI.028 now names a Godot process that does not start (see E 2); the other checks read files of the commit or stand in the list of A-CI.035. New expected numbers: speed_failures_with_type in case 39, tool_failures_without_build in the new fourth start of case 43, and the new case 64 (the build of the speed test fails; its program ends early). The row of A-CI.034 and A-CI.035 in section 11 names A-CI.026 and A-CI.030. One point of the same kind lies outside the nine differences and has a line in `STATUS.md`, "Defects outside tasks": when the build script generates the files that A-CI.022 reads.

E 2. **A-CI.003 and A-CI.038, with case 8** — kind: new (condition 9). A-CI.003 states for a machine on which a named version cannot be installed: it "makes no build", "and every build of that machine fails". The check program is one of the programs that each machine builds (A-CI.003, A-CI.038). A-CI.038 states: "If the check program cannot be built or started on the Linux machine, the workflow files show the result "failed" for the commit, without a report." In a commit that lacks `rust-toolchain.toml`, no check therefore receives a result. The second start of case 8 is this commit, and it expects `build_check_failures_without_compiler_version = 1`: the result of the check of A-CI.004, formed by a check program that the rules say was not built. The test passes only for a program that departs from A-CI.038. Proposed correction: state in A-CI.003 which program finds the missing version and what the run shows (the result of A-CI.038 for the compiler; the failure of A-CI.028 for a missing version of Godot), and let case 8 expect that: no report for the compiler, and one start in which `tools/setup.sh` names no version of Godot.

Disposition: corrected. The new rule A-CI.045, taken out of the last sentence of A-CI.003, states which program finds a missing version and what the run shows. The workflow files install the compiler and Godot (A-CI.003). Where `rust-toolchain.toml` names no version, the check program is still built, with a compiler that the workflow files name for this case; the check program reads the file at its start and makes no build on that machine, every build of that machine fails, and the report shows the failed checks. This keeps the expected number build_check_failures_without_compiler_version = 1 of case 8 and removes the conflict with A-CI.038, whose result without a report now holds only where the compiler could not be installed (part (c) of A-CI.045). The correction differs from the proposed one (no report for an absent file), because a test function of the check program cannot prove what happens when no check program is built. Where `tools/setup.sh` names no version of Godot, no Godot process starts and the check of A-CI.028 fails; A-CI.028 names this failure. Case 8 has six starts: the first start, the absent file `rust-toolchain.toml`, a file without the key `channel`, a file `tools/setup.sh` without the line of the version, an absent file `tools/setup.sh`, and a Godot process that does not start; the five new starts and the second start have ten expected numbers. Section 11 holds a row for A-CI.045. First point of the paragraph "Not counted": case 46 has a third start in which the script writes the count file and ends the process with an exit code other than 0.

E 3. **Cases 2 and 3, with A-CI.005 and A-CI.037** — kind: new (condition 9). Version 2 added `report_lines = 1` to case 2 and `report_lines = 2` to case 3. The start is "a test repository; every check has the given result "passed"". A-CI.005 is no check; the check program really evaluates it on `params.toml` and on the rule lines of the test repository, which are those of the commit. `params.toml` marks `sim.slow_update.interval` and `soil.slide.tick_count_max` as `value_missing`. From the commit in which F-TICK.027 and F-TICK.029 are implemented, the report of case 2 holds three more lines (A-CI.005, case 12), and the two expected numbers no longer hold, although no rule of this file changed. Cases 9, 10, 14, 22 and 49 state "the two entries have a value" for this reason; cases 2 and 3 do not. Proposed correction: start cases 2 and 3 (and with them cases 4 to 7 and 53) from "a test repository in which the two entries have a value".

Disposition: corrected. Case 2 starts from "a test repository in which the two entries have a value". Cases 3, 4 and 53 start from the test repository of case 2, cases 5, 6 and 7 from the start of case 5, which is that test repository, so all of them start from it. The script computes the lines of A-CI.005 of that test repository as 0.

E 4. **A-CI.037, with A-CI.019 and A-CI.020** — kind: new (condition 5). A-CI.037 fixes the order of the lines `failed:` and of the lines of A-CI.005, and then states "the lines that A-CI.019 states". A-CI.019 states the lines of one comparison. A run makes one comparison for the build match (A-CI.018) and one for each determinism case (A-CI.020), and each that finds a difference adds its lines. No rule states the order of these groups of lines. Two programs write two reports for a run in which the build match and case 72 of `F1-numbers-time-jobs.md` both differ, and a test that reads the lines by their position cannot be written. Proposed correction: state the order in A-CI.037 (the comparison of A-CI.018 first, then the determinism cases in ascending order of the name of the rule file and of the case number), with a case of two comparisons.

Disposition: corrected. A-CI.037 states the order of the groups of lines: the comparison of A-CI.018 first, then the comparisons of A-CI.020 in ascending order of the names of the rule files, by character code, and within one rule file in ascending order of the case numbers, compared as whole numbers; the order in which the comparisons end changes nothing. The new case 65 holds five comparisons that find a difference and end in the reverse order, with two cases of one rule file whose numbers 2 and 10 have another order as text than as whole numbers. The row of A-CI.037 in section 11 and the glossary entry "report (of a run)" state the order.

E 5. **A-CI.042, with case 61** — kind: new (condition 9). The check fails "if its table `setup` names a width, a height or a count of players below the largest". Case 61 holds one start, a width that is 1 cell below the largest. A program that checks the width alone passes every case. Proposed correction: two more starts of case 61, with a height 1 cell below the largest and with a count of players 1 below the largest, each with its expected number.

Disposition: corrected. Case 61 has an eighth start with a height 1 cell below the largest height and a ninth start with a count of players 1 below the largest count, with the expected numbers speed_failures_with_smaller_height and speed_failures_with_fewer_players.

E 6. **Section 9, "Cases that need a rule file that does not exist yet", with cases 49 to 52 and 58** — kind: new (form). `spec/README.md`, section 10.6, requires that a case which needs a rule file that does not exist says so. Since version 2 the check of A-CI.030 reads the speed match and fails if the match cannot be read or names a width, a height or a count of players below the largest (A-CI.042). The check program really evaluates what reads the match files ("Where a test stands, and what is given"). The tests of cases 49 to 52 and 58 therefore need a speed match whose table `setup` holds the names and the largest values of `F3-parameters-match-setup.md`, and the paragraph does not list these cases. Proposed correction: add cases 49 to 52 and 58 to the paragraph, or state that the reading of the speed match is a given result in these cases.

Disposition: corrected. The paragraph "Cases that need a rule file that does not exist yet" names every case whose test reads or computes a match file: cases 22 to 28, 45 to 52, 56 to 58, 61, 63 and 64. It names the cases whose match file is the speed match, and it states that in every other case the check that reads a match file has a given result.

E 7. **`Q-A1-001` in `spec/questions.md`** — kind: new. The line "GDD says" states: "§19.7 names "a recorded match of at least 200 ticks" for the determinism test". §19.7 states: "the same recorded match runs on Windows, macOS and Linux, and the state at every tick compares equal across all three." The words "at least 200 ticks" stand nowhere in `GDD.md`; the 200 ticks are the snapshot interval that A-CI.014 of this file chose. The owner would read a quotation that the GDD does not hold. The other three quotations of the question (§19.4, §3.2, §21) stand in the GDD as quoted. Proposed correction: write what §19.7 states, and name A-CI.014 as the source of the length of the build match.

Disposition: corrected. The line "GDD says" of `Q-A1-001` in `spec/questions.md` quotes the sentence of §19.7 on the determinism test word for word and names A-CI.014 as the source of the length of the build match. No option and no recommendation changed.

E 8. **A-CI.041, with case 61** — kind: new (condition 9). The rule states five conditions under which a match file cannot be read. Two have no expected number of their own. "Three keys and no other": no start holds a fourth key. A command that "holds a key that is no argument of its kind": the fifth start of case 61 holds the key `amount` in place of `content`, so the command also "lacks an argument of its kind", and a program without the condition for an additional key passes. Proposed correction: one start with a fourth key of the file, and one start in which a probe command holds `content` and `amount`.

Disposition: corrected. Case 61 has a tenth start with a fourth key of the build match, an eleventh start in which a probe command holds `content` and one more key, and a twelfth start in which a probe command lacks `content` and holds no key in its place, so that each of the three conditions has an expected number that the other two do not give. Second point of the paragraph "Not counted": A-CI.041 cites the paragraph "Probe commands" of `F2-state-snapshots.md` for the three kinds of a probe command.

E 9. **A-CI.015** — kind: new (condition 9). Version 2 added: "A command that a rule rejects in `step_commands` is applied and covers its kind." In case 26 the list of applied kinds is given, and case 63 holds no command that a rule rejects in `step_commands`. A program that leaves such a command out of the list passes every case. Proposed correction: a start of case 63, or a case with a second rule file as in case 26, in which the only command of a kind is rejected in `step_commands`, with the expected number 1 for its kind.

Disposition: corrected. Case 63 has a second start: a probe in `step_commands` rejects the only command of the match file, of the kind `create`. The expected numbers are 1 for the kind in the list of applied kinds and 0 probe things.

**Not counted.** Two points that the correction session can read while it works on E 2 and E 8; the rules state the behaviour, so neither is a difference. A-CI.029 writes the count file "before the script of A-CI.028 ends the process", which includes the three ends with an exit code other than 0; no case expects the result of A-CI.029 for them. A-CI.041 states the key `kind` as the name of a command of a section "Commands and events"; the three kinds of a probe command are stated by `F2-state-snapshots.md`, section 9, "Probe commands", and A-CI.041 does not cite that paragraph.

## No difference found

- **The 63 differences of the earlier reports.** All are closed. No difference carries "not a defect". The three corrections that needed a file outside the write list of the correction have their lines in `STATUS.md` under "Defects outside tasks".
- **Coverage.** Every sentence of §19.3, §19.4 and §19.7 has a row. Each of the 44 rules stands in a row, except A-CI.005, A-CI.025, A-CI.026 and A-CI.027, whose `Origin:` lines name a decision file. No row lost its rule.
- **Numbers.** The 24 checks of A-CI.002 and the counts of cases 2 to 4, 7, 28, 53 and 61; the 201 and 35 records of cases 27 and 29; the 15 records of both starts of case 57 (with F-SNAP.010, F-SNAP.013 and F-SNAP.014); the one applied kind of case 63 (the snapshot of the tick 0 exists by F-SNAP.005); the 61 positions of case 37; the limits 500000000 and 250000000 nanoseconds and the two sides of 10000000000 divided by 3 in case 58; the raw value 6442450944 of case 59. The number 0.5 s of case 50 stands in §19.4.
- **Cases of the other files that the cases name.** Case 71 of `F1-numbers-time-jobs.md` names F-TICK.003 and F-TICK.032 and holds one number with the source `GDD`; case 35 holds computed numbers only; case 34 names no parameter file, no probe and no row; case 72 holds the words "each machine of the determinism test", as does case 29 of this file, and no other case of the three rule files.
- **Parameters, state, interactions.** The three parameters of section 6 are cited by A-CI.030 and A-CI.031. The file stores no value. The row of `sim.tick` names A-CI.043, which now holds the stop; the tool confirms the rows of the other side.
- **Terms.** The glossary holds an entry for each term that version 2 added: check program, machine file, workflow files, release settings, match file, speed match, record mode, speed mode, count file, case line, comment block, kind of a command, list of applied kinds, checked source text, report of a run, time limit of a run, written form, determinism case, speed test, test function.
- **Choices.** Every default that the corrections added has a row of section 11. The one point that a player can see, the match and the machine of the speed test, is the question `Q-A1-001`.

**Differences of the earlier reports: 63, of which open: 0**

**New differences: 9**
