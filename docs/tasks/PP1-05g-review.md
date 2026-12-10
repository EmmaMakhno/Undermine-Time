# `PP1-05g` — Second closing review of `N1-protocol-server-bridge.md`

**Reviewed.** `spec/N1-protocol-server-bridge.md`, version 3, status "draft" (commit `b98a3e1`, task `PP1-05f`): 56 rules, 60 test cases, 558 expected numbers. It was compared with the eight differences E 1 to E 8 of `docs/tasks/PP1-05e-review.md` and their dispositions; with the diff of commit `b98a3e1` for the rule file, for `spec/calc/N1.py`, for `spec/questions.md`, for `spec/glossary.md` and for `spec/F1-numbers-time-jobs.md` (version 14); with `GDD.md` §19.2, §19.3, §19.6 and §19.8 completely, and §5.8; with `spec/README.md`; with the questions `Q-N1-001` to `Q-N1-004`, `Q-F2-003`, `Q-F3-003` and `Q-F3-014`; and with the rules that a changed rule or case cites: F-TICK.033 and F-TICK.034 of `F1-numbers-time-jobs.md`, F-SETUP.027, F-SETUP.028, F-SETUP.029, F-SETUP.030, F-SETUP.032, F-SETUP.033, F-SETUP.036, F-SETUP.037, F-SETUP.039, F-PARAM.004 and F-PARAM.008 and section 4 of `F3-parameters-match-setup.md`, and A-CI.041 and A-CI.043 of `A1-automated-build.md`. The conversation and the notes of `PP1-05f` and the result sections of `docs/tasks/PP1-05f.md` and `docs/tasks/PP1-05d.md` were not read. The result section of `docs/tasks/PP1-05e.md` was printed once by mistake, when the session read that file for the form of a task file; it names the eight differences in one line each, as the report `docs/tasks/PP1-05e-review.md` does, which this task reads.

**Own lists.** Every hunk of the diff of commit `b98a3e1` was assigned to a difference of the report of `PP1-05e`:

| Hunk | Difference |
|---|---|
| Header, version 3; section 12, line of version 3 | E 1 to E 8 |
| N-PROTO.009; N-FFI.009; the paragraph "C cases"; case 60 | E 4, part (a) |
| N-PROTO.011; case 49, the line "Rules", the starts 8 to 11 and four expected numbers | E 4, part (b) |
| Section 11, the row of N-PROTO.009, N-PROTO.011 and N-FFI.009 | E 4 |
| N-SERVER.012; case 50, the second and the third start and nine expected numbers; section 11, the row of N-SERVER.012 | E 8 |
| N-SERVER.022 | E 2 |
| N-BRIDGE.006, the line `Question:`; section 10, `Q-F3-003`; `spec/questions.md`, the line "Rules" of `Q-F3-003` | E 6 |
| N-FFI.011; case 56, one call and two expected numbers | E 3 |
| Section 8, the row of N-SERVER.023; `spec/F1-numbers-time-jobs.md`, one row of section 8, version 14 and its line of the change history | E 5 |
| `spec/questions.md`, the line "GDD says" of `Q-N1-003` and of `Q-N1-004` | E 1 |
| `spec/glossary.md`, the entry "failure value" | E 7 |
| `spec/calc/N1.py`: the functions and the lines of the cases 49, 50, 56 and 60 | E 3, E 4, E 8 |

No hunk belongs to no difference.

## Differences of the earlier report

E 1 closed. The line "GDD says" of `Q-N1-003` and of `Q-N1-004` holds the first two sentences of §19.6, and each word and each sign equals `GDD.md`.

E 2 closed. The list of N-SERVER.022 holds the four values that the report names and five more. Every rule of `N-SERVER` and `N-BRIDGE` was read once more for a value that the server program or the bridge keeps from one tick to the next; each one found stands in the list. The words of one entry of the list are the subject of G 3.

E 3 closed. N-FFI.011 states the call of `ut_match_create` with the null pointer as the pointer to the caller table, and case 56 has the call with two expected numbers. A program that reads the caller table at the address 0 fails the case.

E 4 closed. (a) N-PROTO.009 and N-FFI.009 state that part (i) of N-PROTO.005 does not hold where `ut_snapshot_restore` decodes its byte sequence, and case 60 restores a state value whose form has the depth 5 with the largest depth 4. (b) N-PROTO.011 fails the build for a bracket and for an entry of a registry that gives a list above the largest depth. The cases of the new limit are the subject of G 1 and G 2.

E 5 closed. Section 8 holds the row `| N-SERVER.023 | reads | F-TICK.001 | sim.tick |`, and section 8 of `spec/F1-numbers-time-jobs.md` holds its counterpart.

E 6 closed. Section 10 lists `Q-F3-003 (written for the recommended option)`, N-BRIDGE.006 carries the line `Question: Q-F3-003`, and the line "Rules" of the question names N-BRIDGE.006. A sentence of `spec/questions.md` that lists the questions of other files is the subject of G 4.

E 7 closed. The glossary entry "failure value" has the words of N-FFI.002.

E 8 closed. N-SERVER.012 states that, for F-SETUP.030, a command reaches the server at the moment at which the server receives it. Case 50 has a start with a pause and a start in which a `resume` ends the pause before the command is received. The three results were derived by hand from F-SETUP.027 to F-SETUP.030, F-SETUP.032, F-SETUP.033, F-TICK.033 and N-SERVER.013: the command of act (c) is not stored in the pause and is stored with the stamp 5 after the `resume`; the server waits in act (f) with `sim.tick` 4, and after the `resume` it computes the tick 5 without a wait, because the due time becomes the reading of the clock at the end of the pause. The choice has a row in section 11; the reason of the row holds, because a command that reaches the server during the pause has the same outcome. The sentence that F-SETUP.030 needs is a line in `STATUS.md`, "Defects outside tasks".

No difference carries "not a defect".

## Differences

The new differences carry the numbers G 1 to G 5. G 1 to G 4 were introduced by a correction of `PP1-05f`. G 5 stands in the question since task `PP1-05a`; point 4 of the task file of this review found it.

G 1. **Case 49, N-PROTO.011** — kind: new (limit). The correction of E 4 adds a limit to N-PROTO.011: the build fails "if the words of a bracket give a list of a depth above param:protocol.list.depth_max". Case 49 holds the case at the limit (eighth start, the depth 4, 0 failures) and the case one step above it (ninth start, the depth 5, 1 failure). The case one step below the limit, the depth 3, is missing; the first start holds a list of the depth 1. `spec/README.md`, section 10.6, point 2, requires three cases for each limit that a rule states: at the limit, one step below it and one step above it. Case 58 holds the three cases for the same parameter in N-PROTO.005. Proposed correction: one more start in case 49 whose line holds `parts (list of list of list of whole number)`, with one expected number, 0 failures.

Disposition: corrected. Case 49 has a twelfth start with `parts (list of list of list of whole number)`, a list of the depth 3 with `protocol.list.depth_max` 4, and the expected number `build_failures_with_list_below_depth_limit = 0`, computed by `spec/calc/N1.py`.

G 2. **Case 49, N-PROTO.011** — kind: new (weak test). The correction of E 4 adds a second check: the build fails "if an entry of the command registry or of the event registry holds the value type of a list of such a depth; the second check holds also for a probe command (N-PROTO.006) and for a probe event (N-PROTO.012), which no heading holds". For an entry that a heading holds, the first check and the comparison of N-PROTO.006 and N-PROTO.012 fail the build already, so the second check decides only for a probe command and for a probe event. Case 49 has one start for it: a probe event with a list of the depth 5 (tenth start). The eleventh start is a command that a heading holds, and the build fails for its bracket. Two wrong programs pass the case: a program that makes the second check for the event registry alone, and a program that fails the build for every probe entry with a list of a depth above 1 (the probe command `pair` of a protocol build holds a list of the depth 1). Proposed correction: two more starts in case 49, a probe command whose argument is a list of the depth 5 (1 failure) and a probe event whose content value is a list of the depth 4 (0 failures).

Disposition: corrected. Case 49 has a thirteenth start with the probe command `probe_deep_command`, whose argument `items` is a list of the depth 5, and a fourteenth start with the probe event `probe_limit_event`, whose content value `parts` is a list of the depth 4, with the expected numbers `build_failures_with_probe_command_above_depth_limit = 1` and `build_failures_with_probe_event_at_depth_limit = 0`, computed by `spec/calc/N1.py`.

G 3. **N-SERVER.022** — kind: new (guess). The correction of E 2 adds to the list of the values that the server program keeps outside the library `crates/sim`: "whether the match is paused, and the reading of the clock of the pause (F-SETUP.028, F-SETUP.029)". The rule then states of every value of the list: "None of these values is a state value: no section "State" lists it". Section 4 of `F3-parameters-match-setup.md` lists the state value `match.paused`, "true or false, one for the match", of the ledger. The two are different values: F-SETUP.028 lets the match be paused from the reading that finds `match.paused` true, and F-SETUP.029 states that at the end of the pause "`match.paused` stays true until F-SETUP.027 is evaluated in that tick". N-SERVER.012 (version 3) needs the value of the server: it rejects a command "if the reading of act (d) found the match paused and the pause has not ended". N-SERVER.022 does not say this. A reader who takes "whether the match is paused" for `match.paused` finds the rule in conflict with section 4 of `F3-parameters-match-setup.md` and has to guess which holds; a program that reads `match.paused` in the place of the value of the server rejects the command of the third start of case 50. Proposed correction: write the entry as "whether a pause that the reading of F-SETUP.028 found has not ended (F-SETUP.029)", and state that this value is not the state value `match.paused`, which stays true after the pause has ended.

Disposition: corrected. The entry of the list of N-SERVER.022 reads "whether a pause that the reading of F-SETUP.028 found has not ended, which is true from the reading of F-SETUP.028 that finds the match paused to the end of that pause (F-SETUP.029) and false at every other time". Two sentences at the end of the rule state that this value is not the state value `match.paused`, which stays true after the pause has ended until F-SETUP.027 is evaluated, and that N-SERVER.012 and N-SERVER.014 name the value of the server program. No other entry of the list was changed.

G 4. **`spec/questions.md`, the paragraph below the heading `N1-protocol-server-bridge.md`** — kind: new (form). The paragraph states: "The file `N1-protocol-server-bridge.md` is written for the recommended option of each, and for the recommended options of `Q-F2-003` and `Q-F3-014`". The correction of E 6 made N-BRIDGE.006 a rule that is written for the recommended option of `Q-F3-003`, and section 10 of the rule file lists three questions of other files. The paragraph names two. `spec/README.md`, section 13.4, point 9, lets a correction read every entry of the questions of the file that names the same thing as a changed sentence. Proposed correction: name `Q-F3-003` in the paragraph.

Disposition: corrected. The paragraph below the heading `N1-protocol-server-bridge.md` of `spec/questions.md` names `Q-F2-003`, `Q-F3-003` and `Q-F3-014`.

G 5. **`spec/questions.md`, `Q-N1-002`, line "GDD says"** — kind: form. The line quotes §19.6 as "Single-player and local matches run the same server inside the game process." with the full stop inside the quotation marks. The sentence of `GDD.md` does not end there: "Single-player and local matches run the same server inside the game process, through `godot-bridge`, so there is one code path for every kind of match." Every quoted word stands in the GDD in the same order, and the part that is left out changes nothing that the question asks; the quotation shows as a whole sentence what is the start of one. A question states what the GDD says (`CLAUDE.md`, "Where work is recorded"; `spec/README.md`, section 10.7), and the report of `PP1-05e` asked for quotations "copied exactly" (E 1). Proposed correction: quote the whole sentence. Change no option and no recommendation.

Disposition: corrected. The line "GDD says" of `Q-N1-002` quotes the whole sentence of §19.6, copied from `GDD.md`. No option and no recommendation was changed.

## No difference found

- **The nine conditions.** N-PROTO.009, N-PROTO.011, N-SERVER.012, N-SERVER.022, N-BRIDGE.006, N-FFI.009 and N-FFI.011 and the cases 49, 50, 56 and 60 were read against the nine conditions of `spec/README.md`, section 11. Each detail that a correction adds to its origin has a row in section 11 of the file: the two new rows, and the row of N-FFI.004, N-FFI.010 and N-FFI.011 for the null pointer. G 1 and G 2 concern condition 9 for the new sentences of N-PROTO.011; G 3 concerns condition 6.
- **The sentence "fail for the same bytes" of N-PROTO.009.** The sentence stands after the exception for `ut_snapshot_restore` and does not repeat it. The exception stands in N-PROTO.009 and in N-FFI.009, and case 60 fails for a program without it; case 47 decodes a list of the depth 5 with the function of `crates/sim-ffi` outside `ut_snapshot_restore`, where part (i) holds. Two programs do not differ.
- **The end of a pause during act (e).** F-SETUP.032 places the comparison of the real time of a pause with the pause time after the handling of the waiting direct requests. During act (e) a pause therefore ends only through a `resume`, or at the reading itself where the pause time is not above 0 (F-SETUP.029). The words "the pause has not ended at the moment of the receiving" of N-SERVER.012 name one moment in each case.
- **Rules and entries that name a changed thing.** The entry `protocol.list.depth_max` of `spec/params.toml` and the glossary entry "depth (of a list)" speak of a protocol message, which the bytes of `ut_snapshot_save` are not; neither conflicts with the exception. The glossary entry "status (of a function of the C interface)" agrees with N-FFI.010. The cases 33, 47 and 58, which name the largest depth, expect what the changed rules give. Case 53 expects no entry of the state registry for a value of N-SERVER.022; the nine added values have none (for the value of the pause see G 3). Case 20 lets the client of another player end a pause, as the third start of case 50 does.
- **The file against the GDD.** No coverage row lost its rule: each of the 56 rules stands in a row, and the tool accepts the 122 rows. No sentence of §19.3, §19.6 or §19.8 is stated differently by a changed rule. Each of the six parameters of section 6 is cited by a rule.
- **Quotations.** The quotation of §5.8 in `Q-N1-001` and the quotations of §19.6 in `Q-N1-003` and `Q-N1-004` equal `GDD.md` word by word. G 5 concerns `Q-N1-002`.
- **Numbers.** `python3 spec/calc/N1.py spec/params.toml` prints 558 lines, and the tool finds each of the 558 expected numbers in them. Derived by hand: the 69 bytes of the state entry of case 60 (three whole numbers of the key, and five lists of one type byte and one count each); the depth 5 of its innermost list; the nine numbers of the second and the third start of case 50; the four new numbers of case 49; the two new numbers of case 56.
- **Tool.** `cargo test` in `tools/spec-index` passes (70 and 18 tests). The tool run on `spec` ends without an error and leaves `spec/index.md` unchanged (260 rules, 5 rule files).

**Not reviewed again.** The 66 differences of `PP1-05b` and `PP1-05c`, which the report of `PP1-05e` closed, except where the diff of `PP1-05f` touches the place. The rules and cases that the diff does not touch were read once, against §19.3, §19.6 and §19.8 and against the changed sentences, and not against the nine conditions.

**Differences of the earlier reports: 8, of which open: 0**

**New differences: 5**
