# `PP1-01e` — Closing review of `F1-numbers-time-jobs.md`

**Reviewed.** `spec/F1-numbers-time-jobs.md`, version 2, status "draft" (65 rules, 95 test cases), with `spec/calc/F1.py`. It was compared with the 23 differences of `docs/tasks/PP1-01b-review.md` and the 32 differences of `docs/tasks/PP1-01c-review.md` and their dispositions; with `GDD.md` §19.3 and §19.4 completely, §19.5 and §19.6 where a disposition cites them, and every formula that a search of `GDD.md` for `e^`, `\ln`, `\sqrt` and `\varphi` finds (§3.2, §4.2, §5.3, §5.5, §5.7, §7.8, §8.2, §8.4, §8.7, §8.8, §10.5, §12.1, §12.3, §12.4, §12.5); with `spec/README.md`, the glossary entries of the terms of the file, the 17 entries of `spec/params.toml` that the file cites, and the five questions `Q-F1-001` to `Q-F1-005`. Version 1 of the file and of the script (commit `1601710`) was read for three rules, to see whether a difference existed before the corrections.

**Own lists.** Every difference of the two earlier reports, with the place in version 2 that closes it.

Report `PP1-01b`:

| No. | State | Checked in version 2 |
|---|---|---|
| 1 | closed | The row of "The server applies each command at the start of its tick" cites F-TICK.005, .006, .008, .010, .034 and no step rule. The step rules stand in the row of "The same starting state and the same commands always produce", and the steps are a row of section 11, as condition 8 requires for what a rule adds to its origin |
| 2 | closed | F-FIX.017 states the whole cube root and stands in the row of "Functions such as the exponentials"; cases 80 to 83 hold 1 for 1 and 7 for 343 (§12.4); `Q-F1-004` holds the charge that is no cube, and the rule carries the line `Question:` |
| 3 | closed | Section 4 lists `command.stored`; F-TICK.005 states that a command stays stored and that `F2-state-snapshots.md` states what a rewind removes. §19.5 states both facts |
| 4 | closed | F-TICK.008 names `F3-parameters-match-setup.md` for the count of players and the player numbers, the row of `random.state` names it for the seed, F-JOBS.001 names `W1-terrain.md`, F-TICK.029 names `W4-soil.md` |
| 5 | closed | F-FIX.001 states the format; F-FIX.018 states limiting; F-FIX.012, .013, .014, .017, F-TICK.024 and .025 each say that their values are exact |
| 6 | closed | F-FIX.004 and F-FIX.019 are two rules; the third statement is gone |
| 7 | closed | F-FIX.007 and F-FIX.020 are two rules; cases 73 to 75 hold 2147483646, 2147483647, 2147483648 and their negatives |
| 8 | closed | Case 10 holds −7 by 0 and 0 by 0 |
| 9 | closed | F-FIX.009 (decimal point), F-FIX.021 (whole number, with its exceptions), F-FIX.022 (no value), F-TICK.024 (the three constants); cases 76 to 79 and 87 to 89. The new difference E 4 concerns the wording of F-FIX.009 |
| 10 | closed | F-TICK.003 has the parts (a) and (b); cases 36 to 38 use values that the format holds; case 37 holds the fixed-point number nearest to 0.05 s; section 11 gives the reason for the two roundings |
| 11 | closed | F-TICK.033 states the stamp, `sim.tick` plus 1; cases 84 and 85. §19.6 states "a command takes effect one round trip after the player gives it", which the next tick satisfies, and section 11 holds the row |
| 12 | closed | F-TICK.011 lists a target, a path or a piece of work, and names the under-attack state as a state of each player, as the glossary defines it |
| 13 | closed | F-TICK.017 reads "leave what the rule that removes them states" |
| 14 | closed | Case 48 holds `sim_tick_rise_between_step_sight_and_step_snapshot = 1` and `reversible_state_differences = 0` |
| 15 | closed | The sentence is gone from F-TICK.022. `STATUS.md`, "Defects outside tasks", holds the line for `spec/README.md` |
| 16 | closed | The sentence is gone from F-TICK.026 |
| 17 | closed | Case 94 holds timers of 0 ticks and of 1 tick |
| 18 | closed | Case 63 holds the widths of 2 region sizes minus 1 and plus 1 |
| 19 | closed | The row is gone from section 11; `Q-F1-005` states both readings with their effect; F-JOBS.003 carries the line `Question:`; case 95 tests the recommended option |
| 20 | closed | Section 9 defines the test parameter file; the script names `TEST_INTERVAL` and `TEST_LIMIT`; `Q-F1-002` and `Q-F1-003` record that the cases keep 4 and 500 |
| 21 | closed | Case 18 holds 2.718, 37 percent and 14 percent with the source `GDD §5.5`; §5.5 states all three, and the script prints the same numbers |
| 22 | closed | Section 11 has no row for the limit of soil slides; F-TICK.029 carries `Question: Q-F1-003` |
| 23 | closed | The glossary has "game time", "working value", "soil slide", "terrain settling", "timer", "probe"; "match setup" stands in "Terms used without definition"; the file writes "thread count" and never "count of threads" |

Report `PP1-01c`:

| No. | State | Checked in version 2 |
|---|---|---|
| 1 | closed | As `PP1-01b` 3: the kind (ledger), the staying after application and the file that states the removal by a rewind are all stated |
| 2 | closed | F-FIX.018: "before the next operation uses the result"; case 4, `sum_then_difference` |
| 3 | closed | F-FIX.002 and F-FIX.003 convert the whole number by F-FIX.020 first; case 5 holds both numbers of the report |
| 4 | closed | As `PP1-01b` 9 |
| 5 | closed | F-TICK.004 (a) divides a percentage by one hundred before the one rounding; case 42 holds 21474836 and, for the other program, 21474837; case 58 holds a rate in percent |
| 6 | closed | Cases 22 and 27 state how the reference value is computed and its error |
| 7 | closed | F-TICK.003, F-TICK.004 and F-TICK.028 each state which quantity is formed from the decimal texts and which is a fixed-point number; case 35 holds 0.1 s multiplied by 3 in both forms |
| 8 | closed | F-TICK.004: "A parameter per second squared is not converted by this rule" |
| 9 | closed | F-TICK.033 (the server sets the stamp of a command of a client); F-TICK.007 (a command of a match recording carries its stamp); cases 43 to 45 and 84 |
| 10 | closed | F-TICK.034 (received only between two ticks); F-TICK.022 names the three changes outside a step |
| 11 | closed | F-TICK.006 counts the commands of the clients; the glossary entry "arrival number" states the same |
| 12 | closed | By F-TICK.034 `sim.tick` has one value at the moment of receipt; case 85 |
| 13 | closed | Player number: F-TICK.033 and F-TICK.007 (case 45). Eliminated player: F-TICK.008 names `S5-zone-victory.md`. A stamp far ahead: F-TICK.007 rejects only a stamp that is not above `sim.tick`. The same command twice: F-TICK.005, case 46 |
| 14 | closed | F-TICK.023 does not hold in `step_commands`; case 47 gives the commands kinds whose identifiers would give another order. The new difference E 1 concerns what this correction left open |
| 15 | closed | F-TICK.022: the list of a step decides, "whichever state values the rule changes"; F-TICK.011 to F-TICK.019 assign no rule by what it changes |
| 16 | closed | F-TICK.023 defines a follower, the order of followers with their own followers, the place of a rule whose leader changes nothing, and the build failure for a circle; case 49, runs three and four; case 86 |
| 17 | closed | F-TICK.024: no rule uses the drawn number directly; F-TICK.036 draws a fraction; case 93 |
| 18 | closed | Section 9 defines the test parameter file; F-TICK.035 states the lowest value of both entries; F-FIX.022 and case 79. The new difference E 3 concerns the cases that name no such file |
| 19 | closed | F-TICK.029: soil slides are processed in every tick and are not terrain settling; cases 59 to 61 use a probe |
| 20 | closed | F-TICK.030: every window, starting at every tick; case 62 states when the test in code is written |
| 21 | closed | F-TICK.032, last sentence; case 94 |
| 22 | closed | Marked "not a defect". The reason cites §19.4, which states "reads the state of the previous tick"; the glossary restates the GDD and now names `Q-F1-005` and the reading for which the rule is written, so the reader gets one answer |
| 23 | closed | F-JOBS.004 orders the reports by row number and column number of the cell; case 68 holds two cells for which the order by region number differs |
| 24 | closed | F-JOBS.007 defines a report, who applies it, in which step, and that none is kept; glossary entry "report (of a job)" |
| 25 | closed | Case 10 holds 7 by −2, −7 by −2 and −7 by 0 |
| 26 | closed | Case 33 starts with the whole number 1280 |
| 27 | closed | Cases 43 to 45 expect `commands_stored` and `command.arrival_count` |
| 28 | closed | Case 46 holds no rewind; a probe sets the two reversible values |
| 29 | closed | Case 49 gives the probes in the order F-FIX.012, F-TICK.003, F-FIX.004, F-JOBS.001; the third run has two followers of one rule |
| 30 | closed | Case 53 holds a draw below 1000000000000 |
| 31 | closed | Case 70 expects `programs_built = 0` |
| 32 | closed | Case 72 names the three machines of §19.7 and states when the test in code is completed |

## Differences

New differences, which the corrections of version 2 introduced. Each is open.

E 1. **F-TICK.010 and F-TICK.023** — kind: new (condition 5). In version 1, F-TICK.023 ordered the rules of every step by their identifiers, also in `step_commands`. Version 2 corrected difference 14 of `PP1-01c`: F-TICK.023 now holds "Within one step other than `step_commands`", and ends "In `step_commands` the order of F-TICK.008 and F-TICK.010 holds in place of this order." F-TICK.008 states the order of the commands. F-TICK.010 states: "For each command, the rules that state what the command changes when it is applied, and the rules that reject the command at that moment, are evaluated in this step, before the next command is applied." No rule states the order of the rules of one command. Two programs can differ where two rules hold for the same command and the second reads a state value that the first changes, or where two rules reject the same command and each reports its own rejection. Proposed correction: state in F-TICK.010 that the rules of one command are evaluated in the order that F-TICK.023 states for the rules of a step, rule identifiers and followers; add to case 47, or as a new case, one command with two probes whose identifiers are given in descending order.

Disposition: corrected. F-TICK.010 states that the rules of one command are evaluated in the order that F-TICK.023 states for the rules of a step, and that the build failure for a rule that is a follower of itself holds for them. New case 96: two commands, each with the probes F-TICK.003 and F-FIX.004, given in descending order; a second run with a follower. The row of section 11 on the order within a step cites F-TICK.010.

E 2. **F-TICK.034, case 85** — kind: new (condition 9). The rule ends: "The waiting commands are received after `step_snapshot` of that tick has ended, in the order in which they reached the server." Case 85 is the only case with waiting commands. Its four expected numbers are the two stamps (7 and 7) and the counts of applied commands (0 and 2). A program that receives the waiting commands in the reverse order gives the same four numbers. That program gives the command that reached the server during `step_work` the arrival number 0 (F-TICK.006), so F-TICK.008 applies the two orders of the player in the reverse of the order in which the player gave them. Proposed correction: two lines in case 85, the arrival number of the command that reached the server during `step_commands` (0) and of the command that reached it during `step_work` (1), computed by the script.

Disposition: corrected. Case 85 cites F-TICK.006, states `command.arrival_count` of player 0 = 0 in its start, and expects the arrival numbers 0 (command during `step_commands`) and 1 (command during `step_work`), which the script computes.

E 3. **Section 9, introduction; case 49, fourth run; F-FIX.022** — kind: new (form: `spec/README.md`, section 10.6, the line `Start:`). F-FIX.022, new in version 2, fails the build "if a rule that the program holds cites a parameter whose entry in the parameter file is marked `value_missing`", and case 79 expects that failure for `params.toml` as it is and a program that holds F-TICK.027. The introduction of section 9 states: "A case that names a test parameter file builds the program with that file." Two things follow that the file does not resolve. (a) The fourth run of case 49 holds a probe that "is evaluated in update ticks only and the tick is no update tick". The run needs a value of `sim.slow_update.interval` and a value of `sim.tick`; it names no test parameter file and states neither value. (b) The cases that compute a tick and name no test parameter file (34, 43 to 48, 54, 67 to 72, 84 to 86, 94, 95) run the simulation, whose rules include F-TICK.027 and F-TICK.029. The file does not say whether the program of these cases holds the two rules. If it does, the build with `params.toml` fails by F-FIX.022, and the case cannot run; case 86 expects a build without failure in its second start. Proposed correction: one sentence in the introduction of section 9 that states with which parameter file a case builds the program when it names none, while the two entries have no value (for example: the test parameter file of cases 55 and 59); in the fourth run of case 49, the test parameter file and the value of `sim.tick`.

Disposition: corrected. The introduction of section 9 states that a case that names no parameter file builds the program with the test parameter file in which `sim.slow_update.interval` is 4 ticks and `soil.slide.tick_count_max` is 500 soil slides per tick. The fourth run of case 49 names the test parameter file of case 55 and `sim.tick` = 0, so that the tick has the tick number 1; the script computes from these two values that the probe is skipped. The entries of `spec/params.toml` keep `value_missing`.

E 4. **F-FIX.009 and F-FIX.010** — kind: new (condition 3). Version 1 of F-FIX.009 converted "the exact decimal text of a parameter". Version 2 reads: "The build converts every parameter that has a value and whose decimal text holds a decimal point to a fixed-point number: the exact value of the text is divided exactly by the smallest unit". The entry `unit.move.uphill_percent` has the text "61.8", which holds a decimal point. F-FIX.009 gives it the fixed-point number of the value 61.8; F-FIX.010 gives it the fixed-point number of the value 0.618. F-FIX.021 names its two exceptions, the percentages and the three constants of F-TICK.024; F-FIX.009 names none. Case 15 expects the result of F-FIX.010, so a test decides between the two statements, but the statements of two rules contradict each other, and the specification stands above the tests (`CLAUDE.md`, "Change procedure"). Proposed correction: in F-FIX.009, "every parameter that has a value, whose decimal text holds a decimal point and whose identifier does not end with `_percent`".

Disposition: corrected. F-FIX.009 reads "every parameter that has a value, whose decimal text holds a decimal point and whose identifier does not end with `_percent`".

E 5. **Section 11; F-FIX.017 and F-TICK.024** — kind: new (condition 8). Two details that version 2 added to a rule are stated by no sentence of the GDD and stand in no row of section 11 and in no question. (a) F-FIX.017: "For a whole number that is 0 or below 0, the result is 0." `Q-F1-004` asks only for the rounding. The row of the square root and the natural logarithm holds the same kind of detail for F-FIX.013 and F-FIX.014. (b) F-TICK.024: "The build reads the offset and the two multipliers as numbers from 0 to M minus 1, and it fails and produces no program if one of them lies outside this range." The row of the parameters that stop the build cites F-FIX.009, F-FIX.010, F-FIX.021 and F-FIX.022; the row of the random generator does not name the failure. Proposed correction: add F-FIX.017 with "the whole cube root of a number that is not above 0 is 0" to the row of the square root, with the reason that no charge holds fewer than 1 blast cube (§12.4); add F-TICK.024 to the row of the parameters that stop the build.

Disposition: corrected. Section 11: the row of the square root holds "the whole cube root of a number that is not above 0 is 0", cites F-FIX.017 and gives the reason from §12.4; the row of the parameters that stop the build names the offset and the multipliers of the random generator outside their range and cites F-TICK.024. No player can see or use either detail, so neither is a question.

## No difference found

- **The changed rules against the nine conditions.** F-FIX.001 to F-FIX.010, F-FIX.012 to F-FIX.014, F-FIX.017 to F-FIX.022, F-TICK.003 to F-TICK.008, F-TICK.010 to F-TICK.019, F-TICK.022 to F-TICK.030, F-TICK.032 to F-TICK.036, F-JOBS.001, F-JOBS.003, F-JOBS.004, F-JOBS.006 and F-JOBS.007 were read against all nine. Apart from E 1 to E 5: each rule that acts in a tick names its step or is one of the three exceptions of F-TICK.022; each formula states its order, its rounding and its result at the limit; each new term has a glossary entry ("follower (of a rule)", "limiting", "report (of a job)", "test parameter file", "whole cube root"); each added detail other than the two of E 5 stands in a row of section 11 or in a question.
- **The file against §19.3 and §19.4.** Every sentence, list item and table row of both sections has a row, in the order of the GDD, and every one of the 65 rules stands in a row. No row lost its rule. The lists of sections in F-FIX.012, F-FIX.013, F-FIX.014 and F-FIX.017 agree with the search of `GDD.md`: the exponential in §4.2, §5.3, §5.5, §5.7, §8.2, §8.4, §8.7 (as \(1-1/e\)), §8.8, §12.1, §12.3, §12.5; the natural logarithm in §4.2 and §8.8; the square root of a quantity of the simulation in §7.8; the cube root in §12.4. The square root of 5 in §3.2 and §10.5 defines the golden ratio, which enters the simulation only as the two hill speed entries.
- **Tests and their rules.** Every case names rules whose present statement it tests. The 18 numbers with the source `GDD` stand in the cited sections (§3.2, §5.5, §8.4, §8.5, §8.7, §10.5, §12.1, §12.4, §19.4). The script prints the same number for 16 of them; the other two, 0.1 cell per tick (case 42) and 0.5 s (case 62), follow by hand from `unit.move.speed`, `snapshot.save.interval`, `sim.server.speed_factor` and `sim.tick.rate`.
- **Parameters.** The 17 entries of section 6 are the entries that the rules cite; `spec/params.toml` was not changed by the corrections.
- **Questions.** `Q-F1-001` to `Q-F1-005` each state what the GDD says, the options with their effect in a match, and a recommendation. The five rules that depend on them carry the line `Question:`, and section 10 marks each with "(written for the recommended option)".
- **Own calculation.** 59 numbers of the cases that version 2 added or changed (cases 4, 5, 7, 10, 35 to 42, 53, 58, 73 to 75, 80 to 83, 93) were computed again with a script written for this review, without the functions of `spec/calc/F1.py`. No number differs.
- **The script and the tool.** `python3 spec/calc/F1.py spec/params.toml` ends with exit code 0 and prints 352 lines. `cargo run --manifest-path tools/spec-index/Cargo.toml -- spec` reports no error (65 rules, 1 rule file) and leaves `spec/index.md` unchanged. `cargo test` in `tools/spec-index`: 75 tests pass.

**Not counted.** Case 27 lists the raw values "each of these powers from 2 to the power 1 minus 1", which ends at 2 to the power 62 minus 1. The script also tests 2 to the power 63 minus 1 (`range(1, BITS)`). Version 1 had the same text and the same line, the corrections did not touch them, and the expected number is 0 for both sets; case 23 tests the logarithm of that number. The session of `PP1-01f` can make the two agree.

**Deviation of this review.** The task file forbids the notes of `PP1-01d`. While this session looked for the form of a correction task file, to write `docs/tasks/PP1-01f.md`, one command printed `docs/tasks/PP1-01d.md` with its result section. This happened after the state of all 55 differences and the five new differences had been decided, and nothing in this report was changed afterwards. The result section repeats the dispositions that the task file lists as reading.

**Differences of the earlier reports: 55, of which open: 0**

**New differences: 5**
