# `PP1-05i` — Third closing review of `N1-protocol-server-bridge.md`

**Reviewed.** `spec/N1-protocol-server-bridge.md`, version 4, status "draft" (commit `7fbc269`, task `PP1-05h`): 56 rules, 60 test cases, 561 expected numbers. It was compared with the five differences G 1 to G 5 of `docs/tasks/PP1-05g-review.md` and their dispositions; with the diff of commit `7fbc269` for the rule file, for `spec/calc/N1.py` and for `spec/questions.md`; with `GDD.md` §19.2, §19.3, §19.6 and §19.8 completely, and §5.8; with `spec/README.md`, sections 10.5 to 10.10, 11, 13 and 14; with the questions `Q-N1-001` to `Q-N1-004`, `Q-F2-003`, `Q-F3-003` and `Q-F3-014` and the paragraph below the heading `N1-protocol-server-bridge.md` of `spec/questions.md`; and with the rules that the changed rule and the changed case cite: F-SETUP.027, F-SETUP.028, F-SETUP.029, F-SETUP.030, F-SETUP.032 and F-SETUP.033 and section 4 of `F3-parameters-match-setup.md`, and A-CI.041 of `A1-automated-build.md`. The conversation and the notes of `PP1-05h` and the result sections of `docs/tasks/PP1-05h.md`, `docs/tasks/PP1-05g.md`, `docs/tasks/PP1-05f.md`, `docs/tasks/PP1-05e.md` and `docs/tasks/PP1-05d.md` were not read.

**Own lists.** Every hunk of the diff of commit `7fbc269` was assigned to a difference of the report of `PP1-05g`:

| Hunk | Difference |
|---|---|
| Header, version 4; section 12, line of version 4 | G 1 to G 5 |
| N-SERVER.022: the entry of the pause in the list, and the two sentences at the end of the rule | G 3 |
| Case 49: the twelfth start and the line `build_failures_with_list_below_depth_limit` | G 1 |
| Case 49: the thirteenth and the fourteenth start and the lines `build_failures_with_probe_command_above_depth_limit` and `build_failures_with_probe_event_at_depth_limit` | G 2 |
| `spec/calc/N1.py`: three calls of `show` for case 49 | G 1, G 2 |
| `spec/questions.md`, the paragraph below the heading `N1-protocol-server-bridge.md` | G 4 |
| `spec/questions.md`, the line "GDD says" of `Q-N1-002` | G 5 |
| `docs/tasks/PP1-05g-review.md`: five lines `Disposition:`, one below each difference | G 1 to G 5 |

No hunk belongs to no difference. The diff changes no other rule, no other case, no row of a table of the rule file, no entry of `spec/glossary.md` and no entry of `spec/params.toml`.

## Differences of the earlier report

G 1 closed. Case 49 has the twelfth start, the eighth start with `parts (list of list of list of whole number)`: a list of the depth 3 with `protocol.list.depth_max` 4, one step below the limit. Its line expects 0 failures. Together with the eighth start (the depth 4, 0 failures) and the ninth start (the depth 5, 1 failure), the limit of N-PROTO.011 has its three cases (`spec/README.md`, section 10.6, point 2). A program that fails the build for a list of the depth 3 fails the new line.

G 2 closed. Case 49 has the thirteenth start, a probe command `probe_deep_command` whose argument is a list of the depth 5 (1 failure), and the fourteenth start, a probe event `probe_limit_event` whose content value is a list of the depth 4 (0 failures). Neither has a heading, so the comparison of N-PROTO.006 and of N-PROTO.012 leaves both out, and the second check of N-PROTO.011 alone decides. The two wrong programs of the report fail: a program that makes the second check for the event registry alone passes the build of the thirteenth start, which expects 1 failure; a program that fails the build for every probe entry with a list of a depth above 1 fails the build of the fourteenth start, which expects 0 failures.

G 3 closed. The entry of the list of N-SERVER.022 reads "whether a pause that the reading of F-SETUP.028 found has not ended, which is true from the reading of F-SETUP.028 that finds the match paused to the end of that pause (F-SETUP.029) and false at every other time". The rule states that this value is not the state value `match.paused`, that `match.paused` stays true after the pause has ended until F-SETUP.027 is evaluated in the next tick, and that N-SERVER.012 and N-SERVER.014 name the value of the server program where they name a match that is paused or a pause that has not ended. The three statements agree with F-SETUP.028 ("the match is paused from this moment"), with F-SETUP.029 ("`match.paused` stays true until F-SETUP.027 is evaluated in that tick") and with section 4 of `F3-parameters-match-setup.md`, which lists `match.paused` as a value of the ledger. A reader no longer has to guess which of the two values a rule of this file names. A program that reads `match.paused` in the place of the value of the server program fails the line `stored_of_command_that_arrived_in_act_c_after_resume = 1` of case 50.

G 4 closed. The paragraph names `Q-F2-003`, `Q-F3-003` and `Q-F3-014`, the three questions of other files that section 10 of the rule file lists.

G 5 closed. The line "GDD says" of `Q-N1-002` quotes "Single-player and local matches run the same server inside the game process, through `godot-bridge`, so there is one code path for every kind of match." The quotation was compared with `GDD.md` §19.6 word by word and sign by sign, and by a search of the exact text in `GDD.md`: the two are equal. The options and the recommendation of the question are unchanged.

No difference carries "not a defect".

## Differences

The review found no new difference.

## No difference found

- **The nine conditions.** N-SERVER.022 and case 49 were read against the nine conditions of `spec/README.md`, section 11. The changed entry and the two new sentences of N-SERVER.022 state no new behaviour: they name a value that F-SETUP.028 and F-SETUP.029 already define ("the match is paused from this moment", "a pause ... ends") and tell it apart from a state value. They add no detail to the origin that needs a row of section 11 or a question. Every state value and every rule that they name exists. The tool finds no open word in the rule.
- **Check 7 for the changed case.** For each of the three new lines of case 49 a wrong program that obeys every other rule fails the line; G 1 and G 2 above name the programs. The three new starts state the name, the argument or content value, the depth and the value type of the innermost entries, and whether a heading holds the entry, so the test can be written from the file.
- **The largest depth in the tenth, thirteenth and fourteenth start.** These starts are "the first start" with one further entry and do not name `protocol.list.depth_max`. The build of the first start uses the setup test parameter file (section 9, "The protocol build"), which names no entry of the group `protocol`, so the entry has the value 4 of `spec/params.toml`. The depth 5 is then one step above the largest depth and the depth 4 is the largest depth, as the starts say. Other cases of the file take a value of `spec/params.toml` in the same way (the 8 bytes of a whole number in the cases 3 and 16).
- **Probe commands outside A-CI.041.** `probe_deep_command` is a probe command that is none of the three kinds of A-CI.041, as the probe command `pair` of a protocol build is. It stands in no match file. The line of `PP1-05d` in `STATUS.md`, "Defects outside tasks", already asks `A1-automated-build.md` for the probe commands of a protocol build.
- **Rules, cases and entries that name a changed thing.** N-SERVER.012, N-SERVER.013, N-SERVER.014, N-SERVER.016, N-SERVER.024, N-FFI.002 and N-FFI.008 and the cases 20, 26, 50 and 53 were read against the new sentences of N-SERVER.022. Each use of "the match is paused" and of "the pause has not ended" in N-SERVER.012 and N-SERVER.014 and in the cases 20, 26 and 50 holds for the value of the server program. N-FFI.002 states its own reason for a match that is not paused ("no function makes the reading of F-SETUP.028") and agrees. Case 53 expects no entry of the state registry for a value of N-SERVER.022; `match.paused` is no value of that rule. The glossary entries "pause", "resume" and "depth (of a list)" and the entry `protocol.list.depth_max` of `spec/params.toml` agree with the changed sentences. The rows of section 11 for N-PROTO.011 and for N-SERVER.012 hold unchanged.
- **The file against the GDD.** The whole file was read once more against §19.3, §19.6 and §19.8. Each of the 56 rules stands in a row of the coverage table; each of the six parameters of section 6 is cited by a rule (between 2 and 5 times); no sentence of the three sections is stated differently by the changed rule. Section 10 lists the seven questions, and each rule that depends on one carries its line `Question:`.
- **Quotations.** The quoted sentences of the lines "GDD says" of `Q-N1-001` to `Q-N1-004` stand in `GDD.md` character by character.
- **Numbers.** `python3 spec/calc/N1.py spec/params.toml` ends with the exit code 0 and prints 561 lines; the rule file holds 561 lines `Expected:`, and the tool finds each number in the output. The three new numbers of case 49 were derived by hand from N-PROTO.006, N-PROTO.011 and N-PROTO.012 with the largest depth 4: 0, 1 and 0.
- **Tool.** `cargo test` in `tools/spec-index` passes (70 and 18 tests). The tool run on `spec` ends without an error (260 rules, 5 rule files), with the status "draft" and with the status "reviewed" of the header.

**Observed outside the review.** `docs/decisions/2026-12-10-form-answers.md` (commit `4dad068`, after `PP1-05h`) records that the owner chose the recommended option of `Q-F2-003`, of `Q-F3-003` and of `Q-F3-014`. `spec/questions.md` still gives the three questions the status "open", and the rule file still marks them "(written for the recommended option)". The rules need no change, because they are written for the options that the owner chose. The entering of the answers (`spec/README.md`, section 10.7) is outside the write list of this task; a line in `STATUS.md`, "Defects outside tasks", records it. It is no difference of this review: no correction of `PP1-05h` introduced it, and the file states what the owner decided.

**Not reviewed again.** The 66 differences of `PP1-05b` and `PP1-05c` and the eight differences of `PP1-05e`, which the reports of `PP1-05e` and `PP1-05g` closed; the diff of `PP1-05h` touches none of the places that closed them, except N-SERVER.022 (E 2) and case 49 (E 4), which were read as stated above. The rules and cases that the diff does not touch were read once, against §19.3, §19.6 and §19.8 and against the changed sentences, and not against the nine conditions.

**Differences of the earlier reports: 5, of which open: 0**

**New differences: 0**
