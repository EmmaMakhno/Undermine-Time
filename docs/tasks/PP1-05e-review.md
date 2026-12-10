# `PP1-05e` — Closing review of `N1-protocol-server-bridge.md`

**Reviewed.** `spec/N1-protocol-server-bridge.md`, version 2, status "draft" (commit `b71b621`, task `PP1-05d`): 56 rules, 59 test cases, 537 expected numbers. It was compared with the 25 differences of `docs/tasks/PP1-05b-review.md` and the 41 differences of `docs/tasks/PP1-05c-review.md` and their dispositions; with `GDD.md` §19.2, §19.3, §19.6 and §19.8 completely, §18.10 and §10.6; with the diff of commit `b71b621` for the rule file, for `spec/calc/N1.py`, for `spec/glossary.md`, for `spec/questions.md`, for `spec/params.toml` and for the rows of section 8 of `F1-numbers-time-jobs.md` (version 13) and `F2-state-snapshots.md` (version 9); with the sections 4, 5 and 8 of these two files; with the rules of `F3-parameters-match-setup.md` (version 4) and of `A1-automated-build.md` that a changed rule cites; and with `spec/README.md`, sections 10, 11, 13 and 14. The result section, the conversation and the notes of `PP1-05d` were not read, and `docs/tasks/PP1-05d.md` was not opened.

**Own lists.** The diff of step d changes 37 of the 44 rules of version 1 and adds 12 rules; it changes 33 of the 46 cases and adds 13. Each changed or added rule and case was assigned to at least one difference of the two reports:

| Rules and cases | Differences (b = `PP1-05b`, c = `PP1-05c`) |
|---|---|
| Header, section 2 | b 1, b 2, b 3, c 1 |
| Coverage table | b 3, b 5, and the new rules |
| N-PROTO.001, N-PROTO.009, case 47 | b 7, c 2 |
| N-PROTO.003, N-PROTO.005, cases 6 and 58, `protocol.list.depth_max` | b 10, c 3, c 4, c 29 |
| N-PROTO.004, N-PROTO.010, case 48 | b 9, c 5 |
| N-PROTO.006, N-PROTO.008, N-PROTO.011, N-PROTO.012, N-SERVER.009, cases 8, 18 and 49 | b 22, c 6, c 7, c 30, c 33, c 34 |
| N-PROTO.007, case 9 | c 31 |
| N-SERVER.001 | b 11, c 41 |
| N-SERVER.002, N-SERVER.020, N-SERVER.023, cases 11, 32 and 51 | b 12, c 8, c 9 |
| N-SERVER.003, N-SERVER.005, N-SERVER.008, N-SERVER.014, N-SERVER.021, case 52, `Q-N1-003` | b 13, c 10 |
| N-SERVER.005, N-SERVER.006, N-SERVER.007, case 16 | b 14, c 11, c 32, c 41 |
| N-SERVER.012, cases 21 and 50 | c 12, c 36 |
| N-SERVER.013, N-BRIDGE.006, cases 20, 35 and 59 | b 18, b 23, c 13, c 35 |
| N-SERVER.016, case 26 | b 14, c 9, c 14, c 15 |
| N-SERVER.017, N-SERVER.024, N-FFI.006, cases 28, 43 and 54, `Q-N1-004` | c 16, c 38 |
| N-SERVER.019, case 27 | b 5, b 16, c 16 |
| N-SERVER.022, case 53 | b 6, c 25 |
| Case 17, case 29 | c 37, b 15 |
| N-BRIDGE.001, N-BRIDGE.004, N-BRIDGE.005, N-BRIDGE.009, cases 33, 34 and 55 | b 4, b 8, b 17, c 17, c 39 |
| N-BRIDGE.002, cases 10, 31, 36 and 37 (the local setup) | b 24 |
| N-BRIDGE.003, N-BRIDGE.008, cases 32 and 37 | c 18, c 19 |
| N-FFI.002, N-FFI.010, case 38 | c 20, c 21 |
| N-FFI.003, N-FFI.004, cases 40 and 57 | b 25, c 23, c 24, c 40 |
| N-FFI.008, case 46 | b 20, b 21, c 25 |
| N-FFI.009, section 8, case 45 | b 19, c 26, c 27 |
| N-FFI.011, case 56 | c 22 |
| Section 9, the test clock, the probe events, the probe command `pair` | c 28, c 34, c 17 |

One sentence of the diff belongs to no difference by its words: "The bridge then holds no server and keeps the views that it holds" (N-BRIDGE.003). It states the bridge after a match file, which differences c 18 and c 19 ask for the other ends of a server. It contradicts no rule and is counted with them.

## Differences of the earlier reports

All 66 differences carry `Disposition: corrected`; none carries "not a defect".

`PP1-05b`: 1 closed. 2 closed. 3 closed. 4 closed. 5 closed. 6 closed (the list of N-SERVER.022 is the subject of E 2). 7 closed. 8 closed. 9 closed. 10 closed. 11 closed. 12 closed. 13 closed. 14 closed. 15 closed. 16 closed. 17 closed. 18 closed. 19 closed. 20 closed. 21 closed. 22 closed. 23 closed. 24 closed. 25 closed.

`PP1-05c`: 1 closed. 2 closed. 3 closed. 4 closed (the limit and the bytes of the program itself are the subject of E 4). 5 closed. 6 closed. 7 closed. 8 closed. 9 closed. 10 closed. 11 closed. 12 closed (the command of act (e) in a pause is the subject of E 8). 13 closed (the question that the correction depends on is the subject of E 6). 14 closed. 15 closed. 16 closed. 17 closed. 18 closed. 19 closed. 20 closed (the glossary entry is the subject of E 7). 21 closed. 22 closed (the pointer to the caller table is the subject of E 3). 23 closed. 24 closed. 25 closed. 26 closed. 27 closed. 28 closed. 29 closed. 30 closed. 31 closed. 32 closed. 33 closed. 34 closed. 35 closed. 36 closed. 37 closed. 38 closed. 39 closed. 40 closed. 41 closed.

## Differences

The new differences carry the numbers E 1 to E 8. Each was introduced by a correction of `PP1-05d`.

E 1. **`spec/questions.md`, `Q-N1-003` and `Q-N1-004`, line "GDD says"** — kind: new. Both questions quote §19.6 with the sentence "The server computes the match and sends each client only what its team can see." `GDD.md` holds no such sentence, in §19.6 or in any other section. §19.6 states: "The server is the only authority (§19.1). Each client sends commands and receives a view: the part of the world that its player sees, with fogged cells as last seen and black cells empty (§10.6)." A question states what the GDD says (`CLAUDE.md`, "Where work is recorded"; `spec/README.md`, section 10.7), and the owner reads the line in the form. Proposed correction: replace the quotation in both questions by sentences that §19.6 holds, copied exactly.

Disposition: corrected. `spec/questions.md`: the line "GDD says" of `Q-N1-003` and of `Q-N1-004` quotes the first two sentences of §19.6, copied exactly from `GDD.md`. No option and no recommendation changed.

E 2. **N-SERVER.022** — kind: new (condition 3). The rule states that the server program and the bridge keep the listed values "and no other" from one tick to the next outside `crates/sim`. Other rules of the file require values that the list lacks. (a) The count of commands of the list of a match file that the server rejected: the server forms it before the first tick (A-CI.043) and hands it out after the last (N-SERVER.023, N-BRIDGE.003). (b) The tick count of the match file, which the server compares with `sim.tick` after every tick (A-CI.043). (c) In the bridge: whether the bridge holds a server and in which of the two ways it was started (N-BRIDGE.002, N-BRIDGE.003, N-BRIDGE.004, N-BRIDGE.008), and the byte sequences that the server has sent and that no frame has handled (N-BRIDGE.005). Section 10.3 of `spec/README.md` states for a list of stored values: "A value that is missing from the list may not exist in code." A program that obeys "and no other" cannot obey N-SERVER.023. Proposed correction: add the values to the list, each with its rule; case 53 needs no new number.

Disposition: corrected. N-SERVER.022 lists the count of rejected commands and the tick count of a match file (A-CI.043, N-SERVER.023, N-BRIDGE.003), and in the bridge whether it holds a server and in which way that server was started (N-BRIDGE.002, N-BRIDGE.003, N-BRIDGE.004, N-BRIDGE.008) and the byte sequences that no frame has handled (N-BRIDGE.005). The reading of every rule of `N-SERVER` and `N-BRIDGE` gave five further values, which the list also holds: the way in which the server was started (N-SERVER.002), an order of the removal that waits (N-SERVER.017), whether the match is paused (F-SETUP.028), the reading of the clock of the present frame and the tick duration of the bridge (N-BRIDGE.006). Case 53 has no new number.

E 3. **N-FFI.004, N-FFI.010, N-FFI.011** — kind: new (unhandled state). N-FFI.010 declares `ut_match_create(const ut_caller_table *table, ...)`: the caller table is passed as a pointer. N-FFI.004 returns the null pointer "if a function pointer of the caller table is the null pointer", and N-FFI.011 states the null pointer only for "a pointer to the bytes of a byte sequence" and for a buffer. No rule states the call with the null pointer as `table`. One program reads memory at the address 0, another returns the null pointer. Proposed correction: state in N-FFI.011 that `ut_match_create` returns the null pointer and changes nothing if `table` is the null pointer, with one line in case 56.

Disposition: corrected. N-FFI.011 states that `ut_match_create` returns the null pointer, changes nothing, reads no caller table and calls no function of a caller table if the pointer to the caller table is the null pointer. Case 56 has the call and two new expected numbers.

E 4. **N-PROTO.005, part (i), with N-PROTO.009, N-PROTO.011, N-FFI.007 and N-FFI.009** — kind: new (unhandled state). Part (i) fails the decoding of a list above param:protocol.list.depth_max, also for a byte sequence of a server (case 58), and N-PROTO.009 lets the functions of `crates/sim-ffi` fail in the case of part (i) for the byte sequences of N-FFI.007 and N-FFI.009. No rule keeps the bytes that the program itself forms below the limit. (a) N-FFI.007 writes a collection as a `list` value and an entry of several parts as a `list` value of its parts, to any depth. For a state value whose form has a depth above the limit, `ut_snapshot_restore` rejects, by part (a) of N-FFI.009, the bytes that `ut_snapshot_save` gave for the same match. (b) N-PROTO.011 gives the words `list of` a value type "in the same way" to any depth, and the build checks of N-PROTO.006 and N-PROTO.012 compare value types only. The server encodes an event whose content has a depth above the limit, and every client fails to decode it. With the value 4 no state value and no event of the five rule files that exist reaches the limit; the entry is provisional, and 52 rule files follow. Proposed correction: state that part (i) does not hold for the bytes of N-FFI.007 and N-FFI.009, or that the build fails for a state value whose form is deeper than the limit; and state in N-PROTO.011 that the build fails for a bracket whose words give a list deeper than the limit, with one start in case 49.

Disposition: corrected. (a) N-PROTO.009 and N-FFI.009 state that part (i) of N-PROTO.005 does not hold where `ut_snapshot_restore` decodes its byte sequence, and that it holds for every other byte sequence that `crates/sim-ffi` decodes; the new case 60 saves and restores a probe value whose form has the depth 5. (b) N-PROTO.011 states the depth that the words `list of` give and fails the build for a bracket and for an entry of the command registry or of the event registry, a probe command and a probe event included, that gives a list above param:protocol.list.depth_max; case 49 has four new starts. Section 11 has a row for the choice. The value of the entry stays 4.

E 5. **Section 8, N-SERVER.023** — kind: new (form). The new rule writes "the value of `sim.tick` at the stop" to the standard output. `sim.tick` is a state value of `F1-numbers-time-jobs.md`. Section 8 holds the row `| N-BRIDGE.003 | reads | F-TICK.001 | sim.tick |` for the same reading by the bridge and no row for N-SERVER.023 (`spec/README.md`, section 10.5: one row per interaction, in both files). Proposed correction: add the row, and its counterpart `| F-TICK.001 | is read by | N-SERVER.023 | sim.tick |` to `F1-numbers-time-jobs.md`.

Disposition: corrected. Section 8 holds the row `| N-SERVER.023 | reads | F-TICK.001 | sim.tick |`, and section 8 of `spec/F1-numbers-time-jobs.md` (version 14) holds its counterpart.

E 6. **N-BRIDGE.006, section 10 and section 11** — kind: new (form). The correction of difference c 13 lets the bridge divide by a tick duration that it forms from the base value of its build. The row of section 11 gives as the reason why a player cannot see the difference: "F-PARAM.008 lets no match with a human player change a parameter (`Q-F3-003`)". F-PARAM.008 is written for the recommended option of `Q-F3-003`, which is not answered. Under option 2 of that question a match of people can change `sim.tick.rate`, and the bridge then draws between two views with a wrong ratio, which a player sees. N-BRIDGE.006 therefore depends on `Q-F3-003`. Section 10.7 of `spec/README.md`: section 10 lists "every other question that a rule of the file depends on", and such a rule carries the line `Question:`. Section 10 does not list `Q-F3-003`, and N-BRIDGE.006 carries no such line. Proposed correction: add `Q-F3-003 (written for the recommended option)` to section 10 and the line `Question: Q-F3-003` to N-BRIDGE.006, and name N-BRIDGE.006 in the line "Rules" of the question.

Disposition: corrected. Section 10 lists `Q-F3-003 (written for the recommended option)`, N-BRIDGE.006 carries the line `Question: Q-F3-003`, and the line "Rules" of the question names N-BRIDGE.006. No option and no recommendation changed.

E 7. **`spec/glossary.md`, entry "failure value"** — kind: new (term). The entry defines the failure value as the value that a function of the C interface returns "when it has changed nothing". N-FFI.002 defines it as the value that a function returns "when it does not do what its rule states". The two differ: `ut_tick_number` and `ut_snapshot_save` change nothing when they do what their rules state, and they then return `sim.tick` and the count of bytes, which are no failure values. Proposed correction: the entry takes the words of N-FFI.002.

Disposition: corrected. The glossary entry "failure value" defines the value as the one that a function returns when it does not do what its rule states, in the words of N-FFI.002.

E 8. **N-SERVER.012, act (e), with F-SETUP.030** — kind: new (two programs). The correction of difference c 12 lets the server receive, in act (e), a `command` that reached it after act (b) had ended. Act (d), the reading of F-SETUP.028, lies between. If that reading finds the match paused, the command reached the server before the pause and is received during the pause. F-SETUP.030 rejects "every command that reaches it from the client of a player" from that reading to the end of the pause, and N-SERVER.009 states that F-SETUP.030 rejects "under its own condition". One program stores the command with the stamp of the first tick after the pause, because it reached the server before the reading; another rejects it, because the server receives it while the match is paused. No case holds a command of act (e) together with a pause. Proposed correction: state in N-SERVER.012 which of the two holds, in the words "for F-SETUP.030, a command reaches the server at the moment at which the server receives it" or their opposite, and add a run to case 50 in which the command `pause` was applied in the tick.

Disposition: corrected. N-SERVER.012 states that, for F-SETUP.030, a command reaches the server at the moment at which the server receives it: F-SETUP.030 rejects a `command` of act (e) if the reading of act (d) found the match paused and the pause has not ended, and it does not reject a `command` of act (b) for a pause that this reading finds. Case 50 has a second start with a pause and a third start in which a `resume` ends the pause before the command is received. The choice has a row in section 11 and is no question: the difference arises only in the time in which the server sends the views of one tick, and a command that reaches the server a moment later has the same outcome. `spec/F3-parameters-match-setup.md` is outside the write list; the sentence that F-SETUP.030 needs is a line in `STATUS.md`, "Defects outside tasks".

## No difference found

- **The nine conditions.** Every rule that step d changed or added was read against the nine conditions of `spec/README.md`, section 11. E 2 is the one failure of a condition. Each of the 12 new rules has a case that fails without it (cases 47 to 59, and cases 11, 32, 38, 43 and 45 for the sentences added to existing rules).
- **The file against the GDD.** No coverage row lost its rule: every one of the 56 rules stands in a row, and the tool accepts the 122 rows. The rows of §19.3, §19.6 and §19.8 state what the sentences state. N-PROTO.009 places the encoding in `crates/protocol`, as the table of §19.3 does. N-BRIDGE.002 lets a match of several human players run on the in-process server with further connections that `N3-network-online-services.md` states; this agrees with "Single-player and local matches run the same server inside the game process" (§19.6).
- **Rules of other files.** N-FFI.009 agrees with F-SNAP.023 in the key of a state entry, with F-STATE.002 in the parts of the state registry, and with F-SNAP.010 and F-SNAP.011 in the rewinds that follow a restoring: case 45 was derived by hand (the snapshots of the ticks 3 and 10, the rewind to the tick 12 with 2 replayed ticks, the refused rewind to the tick 2). N-SERVER.024 and N-SERVER.017 agree with F-SETUP.039 and F-SETUP.040: the removal after a rule has ended the match is no order, so the sentence "If no match exists, the order changes nothing" does not hold for it, and case 54 expects the two `match_removed` protocol messages. N-SERVER.016 agrees with F-STATE.003, F-STATE.018, F-SNAP.022 and F-JOBS.004. N-SERVER.020 agrees with A-CI.043. The three new rows of section 8 have their counterparts in `F1` and `F2`.
- **The words of the rule files.** The four lines `Arguments:` and `Content:` of the rule files that exist (`F3-parameters-match-setup.md`, section 7) start each bracket with words that N-PROTO.011 names, or are `none`.
- **Numbers.** `python3 spec/calc/N1.py spec/params.toml` prints 537 lines, and the tool finds each of the 537 expected numbers in them. Derived by hand from the rules: the bytes 61 and 70 of case 33; 90 and 40 of case 46; the tick durations of case 59; the Godot value 2097152 of case 55; the counts of cases 6, 47, 48 and 52; the positions of cases 50 and 54.
- **Questions and parameters.** `Q-N1-003` and `Q-N1-004` have their options, the effect of each in a match and a recommendation, and the rules N-SERVER.003, N-SERVER.021 and N-SERVER.024 carry the line `Question:`. E 1 concerns their quotation. The entry `protocol.list.depth_max` has a value, the status "provisional" and the key `origin`, so that no setup can change it (part (c) of F-PARAM.005).
- **Tool.** `cargo test` in `tools/spec-index` passes. The tool run on `spec` ends without an error and leaves `spec/index.md` unchanged (260 rules, 5 rule files).

**Not read line by line.** Section 9 of `F1-numbers-time-jobs.md` and of `F2-state-snapshots.md` after the definitions before the first case: the sections 1 to 8 of both files were read, and the cases only where a case of this file names one.

**Differences of the earlier reports: 66, of which open: 0**

**New differences: 8**
