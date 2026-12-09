# `PP1-02e` — Closing review of `F2-state-snapshots.md`

**Reviewed.** `spec/F2-state-snapshots.md`, version 2, status "draft" (40 rules, 53 test cases), with `spec/calc/F2.py`. It was compared with the 20 differences of `docs/tasks/PP1-02b-review.md` and the 22 differences of `docs/tasks/PP1-02c-review.md` and their dispositions; with `GDD.md` §15.2, §15.3, §15.6, §19.4 and §19.5 completely, and §15.4 and §15.8 for the content of the ledger; with `spec/README.md`, sections 10, 11 and 13; with `spec/F1-numbers-time-jobs.md`, version 7, status "reviewed", completely; with the glossary entries that task `PP1-02d` added or changed; with the entries `snapshot.save.interval`, `snapshot.keep.window_time` and `rewind.player.allowance_time` of `spec/params.toml`; and with the questions `Q-F2-001` to `Q-F2-004` and `Q-GEN-037`. The commit of `PP1-02d` (`cc6d7cb`) was read as a diff of the rule file and of the script against version 1. `docs/tasks/PP1-02d.md` was not opened.

**Own lists.** Every difference of the two earlier reports, with the place in version 2 that closes it.

Report `PP1-02b`:

| No. | State | Checked in version 2 |
|---|---|---|
| 1 | closed | The two coverage rows of §19.4 name Q-F1-002 with F-TICK.027 and F-TICK.028, and Q-F1-003 with F-TICK.029 |
| 2 | closed | F-STATE.004 and F-STATE.005 name kinds and no rule file. `STATUS.md`, "Defects outside tasks", holds the list of files of version 1 |
| 3 | closed | F-STATE.001: the mark decides the part "and nothing else decides it". Part (z) of F-STATE.004 is "every other state value that carries the mark reversible". `probe.ledger_value` is part of the ledger by F-STATE.001 |
| 4 | closed | F-STATE.005 (g) names four values. `snapshot.rewinds` is stated by F-SNAP.018 and `snapshot.discarded_commands` by F-SNAP.019; F-SNAP.017, F-SNAP.018 and F-SNAP.019 carry the line `Question: Q-F2-001`, and the line "Rules:" of the question names the three |
| 5 | closed | The row of F-STATE.006 in section 11 promises no path and names what is missing. `STATUS.md` holds two lines for the sessions of `T1-crystals-rewind.md` and `T2-time-worms.md` with what the path has to state. The path needs a change of `F1-numbers-time-jobs.md`, which task `PP1-02d` was not allowed to write (`spec/README.md`, section 13.4, last paragraph). F-STATE.006 itself is needed for F-SNAP.016. The page for the owner has to state the open point in ordinary words; the task file `PP1-02g` says so |
| 6 | closed | F-STATE.014 states the order of players; case 12 has one run for each of the two rules |
| 7 | closed | F-SNAP.009 states the moment of the reading and the order of the rules of a rewind. The waiting commands are F-SNAP.021; the sentence about `T1-crystals-rewind.md` stands in the cell "Type" of `snapshot.rewind_pending` |
| 8 | closed | `Q-F2-003` holds both options with their effect in a match. F-SNAP.021 is written for option 1 and carries the line `Question:`; cases 32 and 51 expect the rejection |
| 9 | closed | F-SNAP.020: no command is received from the reading of `snapshot.rewind_pending` as true to the end of the rewind, and the rule states that it holds in place of the sentence of F-TICK.034. Case 51 fails for a server that receives a command during the rewind (the command with the stamp 15, and the command of the client of player 1). The change of F-TICK.034 is a line of `STATUS.md` |
| 10 | closed | F-SNAP.013 removes; F-SNAP.019 adds and carries the line `Question: Q-F2-001` |
| 11 | closed | `Q-F2-004`, F-SNAP.022 and case 52. The new difference E 2 concerns the means by which case 52 holds its event |
| 12 | closed | F-SNAP.006 has no condition "that is not a replayed tick" and cites F-SNAP.015 |
| 13 | closed | Section 8 of both files: F-SNAP.006 and F-SNAP.011 name F-TICK.001 and F-TICK.024; the rows of F-SNAP.014 and F-SNAP.019 are new in both files |
| 14 | closed | Case 45 holds a command with the stamp 18 for the target 17; case 49 holds the targets 19, 20 and 21 with the count of snapshots; cases 31 and 40 read the count |
| 15 | closed | Case 43: replayed_game_time = 9.95 s, game_time_of_snapshot_interval = 10 s with the source GDD §19.5, replay_shorter_than_snapshot_interval = 1 |
| 16 | closed | Case 50: rewinds of 11999 and 12000 ticks are carried out, one of 12001 ticks is not; longest_rewind = 10 minutes with the source GDD §19.5 |
| 17 | closed | Case 40 holds two probes and compares the reversible state with the copy of the end of match setup |
| 18 | closed | With difference 5 |
| 19 | closed | The glossary holds "owner (of a state entry)", "state (of a snapshot)", "list", "hash map" and "collection", and "walk", "declaration (of a rule)", "key (of a state entry)", "event" and "test build" |
| 20 | closed | F-SNAP.001 names four owners. F-STATE.005 states that the sentence "only moves forward" holds for the kinds (a) to (e); the glossary entry "ledger" states the same |

Report `PP1-02c`:

| No. | State | Checked in version 2 |
|---|---|---|
| 1 | closed | F-STATE.002 states that a row without an entry does not stop the build; case 1 has the fourth registry |
| 2 | closed | F-STATE.002 names the tables, the directory and the two cells; section 9 defines a test build |
| 3 | closed | F-STATE.003 states the means, and case 2 names the place of the variable. The new difference E 2 concerns the width of the stated means |
| 4 | closed | As difference 3 of `PP1-02b` |
| 5 | closed | No kind names a file |
| 6 | closed | The sentence of the build failure of F-STATE.006 repeats the limit to a rule of a step; case 5 states that F-SNAP.011 does not stop the build |
| 7 | closed | F-STATE.015 and case 46; F-SNAP.015 states that the program leaves out the change and that the rule does not read `snapshot.replaying` |
| 8 | closed | F-STATE.016 and case 47. The new difference E 4 concerns what case 47 does not test |
| 9 | closed | F-STATE.008 states the check on the source text and names `A1-automated-build.md` for the list; case 7 states that its test in code is written when that file exists (`spec/README.md`, section 10.6) |
| 10 | closed | F-STATE.010: the creating changes no state value and every other part of the rule is evaluated; case 11 expects probe.value = 5 |
| 11 | closed | F-STATE.011 and F-STATE.014 state that their order holds also where a collection names the things or the players |
| 12 | closed | F-STATE.017 and case 48; F-STATE.010 (every thing has a state entry of the reversible state); F-STATE.013 (an identifier read from the ledger) |
| 13 | closed | F-STATE.013 holds for an argument of a command; F-SNAP.021 rejects the command of the report |
| 14 | closed | F-SNAP.023 states the key, the order and the equality of collections; cases 15 and 53. The new difference E 3 concerns the count of behaviours of the rule |
| 15 | closed | As difference 11 of `PP1-02b` |
| 16 | closed | Section 9 lists the four probe collections and "The walk of a probe"; case 8 names the two values of `W1-terrain.md` |
| 17 | closed | Case 6 holds −4 and four rows; F-STATE.007 states the comparison of signed numbers |
| 18 | closed | Case 13: thing_value_of_thing_3 = 2 |
| 19 | closed | Case 20 reads after the tick 69, case 22 after the tick 71 |
| 20 | closed | Cases 31, 40 and 49 |
| 21 | closed | As difference 15 of `PP1-02b` |
| 22 | open | See E 1 |

Every disposition is "corrected"; none is "not a defect".

**Hunks of the diff.** Every hunk of the rule file and of the script belongs to a difference of the two reports. The cases 1 to 8, 10 to 13, 15, 20, 22, 30 to 32, 40, 43 and 45 changed, and the cases 46 to 53 are new, as the change history states. Three expected numbers of version 1 have another value in version 2: the positions of case 6 (a fourth key, difference 17 of `PP1-02c`), commands_stored and commands_applied_in_next_tick of case 32 (the rule changed for `Q-F2-003`), and commands_discarded of case 45 (a sixth command, difference 14 of `PP1-02b`). Each follows from a changed start or a changed rule, and the script computes it.

**Numbers.** `python3 spec/calc/F2.py spec/params.toml` gives 341 lines, and each equals the line `Expected:` of the file at the same place (339 with the source `computed`, 2 with the source `GDD`). The numbers that version 2 added or changed were followed by hand from the rules: cases 1, 3 to 8, 10 to 13, 15, 20, 22, 31, 32, 40, 43 and 45 to 53. None differs.

## Differences

E 1. **Cases 3 and 4; F-STATE.004, F-STATE.005** — kind: not closed (difference 22 of `PP1-02c`). The correction added to each rule a sentence of the build ("The build fails and produces no program if the state registry places `sim.tick`, `random.state` or `state.next_identifier` in the ledger", and the same for the named values of F-STATE.005 in the reversible state) and to each case a second start with such a registry. In both second starts the rows that the build reads are the rows of section 4 of `F1-numbers-time-jobs.md` and of this file: `sim.tick` has the mark "reversible" and `command.stored` the mark "ledger". The registry of the second start therefore has "a part that differs from the mark of the row of that name", and F-STATE.002 fails the build. Wrong program: it holds the check of F-STATE.002 and no check of F-STATE.004 or F-STATE.005. It passes build_failures_with_sim_tick_in_ledger = 1 and build_failures_with_stored_commands_in_reversible_state = 1, and it passes named_values_in_reversible_state = 3 and named_values_in_ledger = 6, because its registry follows the rows. The sentence of the report still holds: a program that obeys the marks passes both cases whether or not F-STATE.004 and F-STATE.005 exist. Proposed correction: in each second start, a test build whose row gives the named value the other mark and whose registry agrees with that row, so that F-STATE.002 does not fail and only the check of F-STATE.004 or of F-STATE.005 fails the build; state in section 9, "A test build", that a case can state another mark for a row; or state the two checks on the mark of the row, as the report proposed ("a value of the named kind with the other mark fails the build").

Disposition: corrected. Cases 3 and 4: the second start is now one test build for each named value (three in case 3, six in case 4), in which the case states the other mark for the row of that value and the state registry agrees with every row, so that the check of F-STATE.002 does not fail and only the check of F-STATE.004 or of F-STATE.005 fails; each build has its own line `Expected:`, computed by `spec/calc/F2.py`, which stops if the check of F-STATE.002 fails for such a build. Section 9, "A test build", states that a case can state another mark for a row. F-STATE.004 and F-STATE.005 state that their checks read the state registry and no row; section 11 has a row for it.

E 2. **F-STATE.003; F-SNAP.022; case 52** — kind: new (condition 3; the test cannot be written from the file). F-STATE.003, as corrected for difference 3 of `PP1-02c`, fails the build "if the source text of the simulation declares, outside the world state, a changeable value that lives longer than one evaluation of a rule", and states that a rule receives its declared state values, the parameters "and nothing else that outlives the evaluation". F-SNAP.022 and case 52, added for difference 11 of `PP1-02b`, hold a value that lives longer than one evaluation of a rule and is no state value: the event `probe_system_event` is reported by a probe in `step_work` and received by a second probe in `step_combat` of the same tick. No rule of this file or of `F1-numbers-time-jobs.md` states where a reported event is held until the receiving rule is evaluated, and no probe value of section 9 holds it. Three programs follow. Program A holds the events of the tick in a variable outside the world state: its build fails by F-STATE.003 as written. Program B holds them in a state value: no section "State" lists the value, and a test build with it holds five state entries where case 14 expects entries_held = 4. Program C evaluates the receiving rule at the moment of the report: the second probe of case 52 then needs a count of its own from `step_work` to `step_combat`, which is the same value. The same holds, with less weight, for "each command that F-SNAP.013 removed", which F-SNAP.019 adds one rule later, if the rules of a rewind are part of the source text of the simulation; no rule states whether they are. Proposed correction: state in F-STATE.003 the lifetime that the build rejects so that it agrees with the first sentence of the rule (a value kept from one tick to the next, or longer than the computing of one tick and of one rewind), or name each value that the program holds between two evaluations within one tick; state in F-SNAP.022 or in section 9, "Probe events", where a reported event is held until it is received and that none is kept after `step_snapshot` of its tick; record a line in `STATUS.md` if the delivery of an event between systems needs a rule of `F1-numbers-time-jobs.md`.

Disposition: corrected. F-STATE.003 states the time within which a changeable value that is no state value lives (one span: a tick that is not a replayed tick, the rewind after it, and the taking of the waiting commands), what a rule receives, and the check of the build: a changeable value declared outside the world state and outside every function. The new rule F-STATE.018 states the event list of the tick, in which an event to another system is held until the end of `step_snapshot`; F-SNAP.022 cites it. Section 9, "Probe events", states the means of case 52; the new case 54 tests F-STATE.018. Case 2 keeps its probe and its number. Section 11 has a row; the glossary has the entries "event list (of a tick)" and "span". `spec/F1-numbers-time-jobs.md` was not written: `STATUS.md`, "Defects outside tasks", holds a line for the delivery of events between systems.

E 3. **F-SNAP.023** — kind: new (condition 1). The rule, added for difference 14 of `PP1-02c`, states two behaviours: the key of a state entry with the order in which a snapshot holds its entries, and when two values and two collections are equal, which decides whether a difference snapshot holds an entry (F-SNAP.002). Case 53 tests them with two sets of lines (six positions; probe_list_held_by_snapshot_20 and probe_list_held_by_snapshot_30), and a program can have one right and the other wrong. Difference 6 of `PP1-02b` reported the same form for F-STATE.011 and was corrected by a rule of its own. Proposed correction: F-SNAP.023 keeps the key and the order; a new rule states the equality, F-SNAP.002 cites it, and the coverage table, case 53, the row of section 11 and the glossary entry name it.

Disposition: corrected. F-SNAP.023 keeps the key and the order. The new rule F-SNAP.024 states when two values, two lists and two ordered maps are equal. F-SNAP.002, the coverage row of §19.5, case 53, the row of section 11 and the glossary entry "equal (of two values of a state entry)" name it; the new case 55 tests the equality of ordered maps.

E 4. **F-STATE.016; case 47** — kind: new (condition 9). The rule, added for difference 8 of `PP1-02c`, states the walk "of a list, of an ordered map, of the cells, of things or of players". Case 47 creates and removes things during a walk of things and tests nothing else. Wrong program: it walks things as the rule states, and it walks a list and an ordered map as they are at each moment, so that a walk of a list reaches the entries that the rule adds during the walk. It passes every case. Difference 17 of `PP1-02c` reported the same form for case 6. Proposed correction: a second and a third run of case 47 with `probe.list` and `probe.map`, in which the probe adds one entry for each entry that it reaches and removes one entry before the walk reaches it, with the count of entries reached.

Disposition: corrected. Case 47 has a second run with `probe.list` and a third run with `probe.map`, with four new lines `Expected:` that `spec/calc/F2.py` computes; the case cites F-STATE.007 beside F-STATE.016 and F-STATE.011. Section 9, "The walk of a probe", names the walk of the two collections.

E 5. **`spec/params.toml`, entry `snapshot.keep.window_time`** — kind: form. `Q-F2-002` names the entry in its line "Parameters:". `spec/README.md`, section 5.1, and rule 5 of `spec/questions.md` require the key `question` for every entry that a question concerns; the entry has none. The key `note` of the entry states "Older snapshots are not kept: no rewind goes further back than the rewind allowance", and F-SNAP.007, written for the recommended option of `Q-F2-002`, keeps the snapshots of the window multiplied by the count of players. The entry has had this form since task `PP1-02a`; no earlier report holds the difference, and it is counted here with the new ones. Proposed correction: add `question = "Q-F2-002"`, and bring the note to what F-SNAP.007 states, with the question.

Disposition: corrected. The entry `snapshot.keep.window_time` has the key `question = "Q-F2-002"`, and its key `note` states what F-SNAP.010 and F-SNAP.007 state. No value changed.

## No difference found

- **Changed and new rules against the nine conditions.** F-STATE.001, .002, .006, .007, .008, .010 to .015 and .017, and F-SNAP.001 to .003, .006, .009 to .022 were read with one question each: could two sessions program this rule differently? Beyond E 1 to E 4 none was found. F-SNAP.021 states one behaviour, the taking of the waiting commands, with one outcome for each kind of command; part (c) adds no detail to F-TICK.007 and F-SNAP.020 and needs no row of section 11.
- **The order of a rewind.** F-SNAP.009 and F-SNAP.010 name the same seven rules in the same order. F-SNAP.017 lists every value of the ledger that F-SNAP.009, .012, .013, .014, .018 and .019 change, and its last sentence ends "at the moment at which the rewind has ended", so that the receiving of part (c) of F-SNAP.021 does not contradict it.
- **F-SNAP.016 after the corrections.** No command is received during a rewind (F-SNAP.020), a waiting command of a match recording with a stamp that is not above the target is rejected by F-TICK.007 (case 51), no replayed tick changes the ledger, and no rule of a step that changes the reversible state reads the ledger. The replay computes each tick as it was computed.
- **Questions.** Section 10 lists `Q-GEN-037` and `Q-F2-001` to `Q-F2-004`; each rule that depends on one carries the line `Question:`, and the line "Rules:" of each question names exactly these rules. Each question states both options with their effect in a match and a recommendation.
- **Coverage table.** Every new rule stands in a row whose sentence it states. No row lost its rule. The rows of §19.4 that `F1-numbers-time-jobs.md` states name rules that exist in version 7 of that file.
- **Section 8.** The nine rows stand in both files.
- **Section 11.** Every detail that a new rule adds to its origin has a row or a question: the declaration (F-STATE.015), the walk (F-STATE.016), the ledger and things (F-STATE.013, F-STATE.017), the key and the order of the entries (F-SNAP.023), the wait of the commands (F-SNAP.020), `Q-F2-003` and `Q-F2-004`.
- **Glossary.** The ten new and five changed entries state what the rules state.
- **Tool and script.** `cargo test` in `tools/spec-index`: 88 tests pass. `cargo run -- ../../spec` in `tools/spec-index`: no error, 105 rules in 2 rule files, `spec/index.md` unchanged.

**Not counted.** F-SNAP.009 keeps the words "of a tick that is not a replayed tick". No case can reach the condition, for the reason of difference 12 of `PP1-02b`: `snapshot.rewind_pending` is false during a replay, and F-SNAP.015 leaves out its setting. A program without the condition gives the same match. The words existed in version 1 and tell the reader that a rewind starts no second rewind; the session of `PP1-02f` leaves them or cites F-SNAP.015 beside them.

**Differences of the earlier reports: 42, of which open: 1**

**New differences: 4**
