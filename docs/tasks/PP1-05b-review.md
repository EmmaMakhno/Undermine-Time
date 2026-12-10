# `PP1-05b` — Review of `N1-protocol-server-bridge.md` against the GDD

**Reviewed.** `spec/N1-protocol-server-bridge.md`, version 1, status "draft" (commit `19c5f76`), compared with `GDD.md` §19.3, §19.6 and §19.8 (the sections of its header), with §19.2, §18.10 and §10.6 as far as the task file names them, with the rules of `F1-numbers-time-jobs.md` (version 12), `F2-state-snapshots.md` (version 8) and `F3-parameters-match-setup.md` (version 4), with the rules of `A1-automated-build.md` that the file cites, with `spec/glossary.md` and with the five parameter entries that the file cites. The expected numbers were computed with a script of this session, written before `spec/calc/N1.py` was read: `/tmp/claude-0/s/574049559915/scratchpad/PP1-05b/calc.py`. The script is not part of the repository.

**Own lists.**

Rules that the GDD sections require, written before the file was opened:

| No. | Expected rule | Sentence it comes from |
|---|---|---|
| E1 | `crates/sim` and `crates/protocol` are built without the standard library; `crates/protocol` depends on `crates/sim` only | §19.3, table, rows `crates/sim` and `crates/protocol` |
| E2 | `crates/protocol` holds the command message types, the view message types and their encoding | §19.3, table, row `crates/protocol` |
| E3 | `crates/server` is the headless match server: it runs `sim`, receives commands, sends each player its view and keeps the snapshots | §19.3, table, row `crates/server` |
| E4 | `crates/godot-bridge` holds Godot classes that connect to a server, send commands and hand each received view to Godot scripts | §19.3, table, row `crates/godot-bridge` |
| E5 | `crates/godot-bridge` runs an in-process server for single-player matches and for local matches | §19.3, table, row `crates/godot-bridge`; §19.6, "Single-player and local matches run the same server" |
| E6 | `crates/sim-ffi` has C functions over `sim`: create a match, apply a command, step a tick, save a snapshot, restore a snapshot, read a view of a player. It is built in every build and is part of no PC program | §19.3, table, row `crates/sim-ffi` |
| E7 | The Godot project depends on `godot-bridge` alone | §19.3, table, row `godot/` |
| E8 | The embedding program supplies the allocator and runs the jobs of a tick | §19.3, "Memory:", "Parallel work:" |
| E9 | The state of the random generator is part of the world state | §19.3, "Randomness:" |
| E10 | No Godot script holds a number that decides an outcome; such a number reaches Godot only as part of a view | §19.3, "Godot scripts hold no rules.", "Any number that decides an outcome" |
| E11 | The server alone changes the world | §19.6, "The server is the only authority" |
| E12 | A client sends commands and receives a view; the view holds what the player sees, fogged cells as last seen and black cells empty | §19.6, "Each client sends commands and receives a view" |
| E13 | No protocol message to a client holds a part of the world that its player does not see | §19.6, "A client never receives the full world." |
| E14 | A client computes no outcome ahead of the server | §19.6, "The client does not predict outcomes" |
| E15 | A client holds the last two views and draws between them | §19.6, "It draws the last two views it received" |
| E16 | A command takes effect in the first tick after the server received it | §19.6, "a command takes effect one round trip after the player gives it" |
| E17 | The headless server and the in-process server are the same program text and give the same result | §19.6, "so there is one code path for every kind of match" |
| E18 | The bridge is built for Windows, macOS and Linux | §19.8, table, first row |
| E19 | `crates/sim` and `crates/sim-ffi` are built for a 64-bit ARM processor with no operating system | §19.8, "It needs only Rust's compiler to produce code" |
| E20 | Only the network part of `crates/server` uses the networking of the standard library | §19.8, "The networking in `crates/server` does use the standard library" |
| E21 | `crates/sim-ffi` is built as a static library with C functions | §19.8, "The answer is `crates/sim-ffi`" |
| E22 | Every order of the list of §18.10 reaches the server as a command | §18.10 (not a section of the header; the task file names it) |
| E23 | Godot turns the input of a player into commands and draws the state that it receives | §19.2 (not a section of the header; the task file names it) |

The file states E1 to E3, E5 for a match of one person, E6 to E21. Differences 4 and 7 concern E4 and E2. E22 and E23 belong to sections that the header does not name; `PLAN.md` Part 1.1 gives §18.10 to the system `V-ORDERS`, and the file states the mechanism by which a later rule file adds a command (N-PROTO.006).

Numbers that the GDD sections state as a result of a rule: none. §19.3 states "about ten C functions", §19.6 states "about 0.1 s", and §19.2 states version numbers; none of them is the result of a rule of this file, so no case with the source `GDD` is expected, and the file has none.

## Differences

1. **Section 1, line "Needs:"** — kind: form. The line names `F1`, `F2` and `F3`. The rules cite rules of `A1-automated-build.md`: A-CI.021 and A-CI.032 (N-PROTO.001), A-CI.041 (N-PROTO.006, N-BRIDGE.003), A-CI.043 (N-SERVER.002, N-SERVER.013, N-BRIDGE.003), A-CI.028 (section 9). A session that programs the file cannot do so without `A1`. Proposed correction: add `A1-automated-build.md` to the line "Needs:".

    Disposition: corrected. The line "Needs:" names `A1-automated-build.md`.

2. **Section 2, "Function"** — kind: form. The section has seven sentences. Section 10.1 of `spec/README.md` allows two to six. Proposed correction: join or remove one sentence.

    Disposition: corrected. Section 2 has six sentences.

3. **Coverage table, line 21** — kind: coverage. The row of the sentence "`crates/protocol` Rust library, no standard library" cites N-PROTO.007. That rule states the length of a text message, and its line "Origin:" names §5.8, which is no section of the header. The sentence of §19.3 does not state the rule. Proposed correction: remove N-PROTO.007 from the row, add §5.8 to the header with one row for the sentence "Players can send text messages to all players or to their teammates.", and cite N-PROTO.007 there.

    Disposition: corrected. The header names §5.8, and the coverage table holds its 74 rows. The row "Players can send text messages to all players or to their teammates." cites N-PROTO.007 and N-SERVER.011; the rows whose rules stand in `F3-parameters-match-setup.md` carry the mark `Other file:`. The row of "`crates/protocol`" no longer cites N-PROTO.007.

4. **Coverage table, line 23, and N-BRIDGE.001** — kind: missing rule. §19.3: "Godot classes that connect to a server, send commands, and hand each received view to Godot scripts." N-BRIDGE.001 gives `MatchBridge` "exactly these methods", and none of them connects the bridge to a server that runs outside the game process: `start_local` and `start_match_file` start the in-process server. N-SERVER.002 hands the network transport to `N3-network-online-services.md`, but the word "exactly" of N-BRIDGE.001 excludes a method that a later file adds. Proposed correction: N-BRIDGE.001 states that `N3-network-online-services.md` adds the methods and the signals for a server on the network transport, and that the list holds the methods of this file.

    Disposition: corrected. N-BRIDGE.001 states that the list holds the methods and the signals for a match on the in-process server and that `N3-network-online-services.md` adds those for a server on the network transport.

5. **Coverage table, line 34** — kind: coverage. The row of "Randomness: a seeded random generator whose state is part of the world state, so a replay from a snapshot draws the same numbers" cites N-SERVER.007 and N-SERVER.019. N-SERVER.007 forms the seed from the random source of the operating system, and N-SERVER.019 keeps the seed from the clients; neither states the sentence. F-TICK.024 and F-SNAP.011 state it. Proposed correction: mark the row "Other file: `F1-numbers-time-jobs.md`" with F-TICK.024, and give N-SERVER.007 and N-SERVER.019 an origin that the tool accepts without a row, or a row of §5.8 or §19.6 whose sentence they state.

    Disposition: corrected. The row carries the mark `Other file: F1-numbers-time-jobs.md` with F-TICK.024. N-SERVER.007 keeps the origin §19.3 and stands in the row "`crates/server` Rust program"; N-SERVER.019 has the origin §19.6 and stands in the row "A client never receives the full world."

6. **Section 4, "State"** — kind: state. The section holds "This file stores no value." The rules name values that the server program and the bridge keep from one tick to the next: the welcomed connections with their connection numbers (N-SERVER.003), the seat table (N-SERVER.008), the waiting byte sequences (N-SERVER.012), the due time (N-SERVER.013), the view event lists (N-SERVER.016), the two views and the stored reading of the clock (N-BRIDGE.006). Section 10.3 of `spec/README.md`: "The section lists every value that the system stores from one tick to the next. A value that is missing from the list may not exist in code." Each rule says that its value is "no state value", as F-SETUP.029 and F-SETUP.032 do in `F3`, but neither this file nor `spec/README.md` states that such a value is left out of section 4. Proposed correction: one sentence before the rules, or in `spec/README.md` section 10.3 by the change of that file, that a value of the server program or of the bridge outside `crates/sim` is not listed in section 4, with the list of these values and the rule of each.

    Disposition: corrected. The new rule N-SERVER.022 lists every value that the server program, the bridge and `crates/sim-ffi` keep outside `crates/sim`, with the rule of each, and states that none is a state value and that no section "State" lists it; case 53 tests it. The sentence in `spec/README.md`, section 10.3, is not written: that file is outside the write list (a line of `PP1-05d` in `STATUS.md`, "Defects outside tasks").

7. **N-PROTO.001** — kind: unsupported rule. The rule places the functions that encode and decode a value in `crates/sim`. §19.3 places them in `crates/protocol`: "The command and view message types that pass between server and client, and their encoding." The first row of section 11 says so itself: "§19.3 places the encoding in `crates/protocol`". A choice of the specification is a detail that the GDD does not state (section 10.8 of `spec/README.md`); this one departs from a sentence of the GDD. §19.8 also relies on the placing: "only `crates/sim` would need translating to C++; the tests, the protocol and the Godot project stay." Proposed correction: either `crates/sim-ffi` holds its own functions for the bytes of N-FFI.005, N-FFI.007 and N-FFI.008, and `crates/protocol` holds the encoding as §19.3 states; or the departure is recorded in `docs/decisions/` as a default that a session took on a question about tools (`CLAUDE.md`, "What the owner is asked"), and the rule cites that decision. The rule also states four behaviours (no standard library, the dependency, the content of `crates/protocol`, the place of the functions), which fails condition 1.

    Disposition: corrected. `crates/protocol` holds the encoding, as §19.3 states; `crates/sim` encodes nothing and hands out values; `crates/sim-ffi` holds functions of its own for the bytes of the C interface (new rule N-PROTO.009, case 47, first row of section 11). N-PROTO.001 now states the build without the standard library and the dependency alone. No decision file was needed.

8. **N-PROTO.002, N-PROTO.003, N-BRIDGE.005 and other rules** — kind: term. The glossary lacks five terms that rules use: "byte sequence" (N-PROTO.002 and 9 further rules), "type number" (N-PROTO.003, N-PROTO.005), "in-process transport" and "network transport" (N-SERVER.002; the entry "transport" names both and defines neither), and "frame" (N-BRIDGE.003, N-BRIDGE.005, N-BRIDGE.006, N-BRIDGE.008). Proposed correction: one glossary entry for each.

    Disposition: corrected. `spec/glossary.md` has the entries "byte sequence", "type number", "in-process transport", "network transport" and "frame (of the bridge)"; N-BRIDGE.005 defines the frame as one call of `_process`.

9. **N-PROTO.004** — kind: condition 3. F-SETUP.001 hands the form of a setup to this file: "`N1-protocol-server-bridge.md` states who sends a setup to the server and in which form." N-PROTO.004 states "the setup values, a row of named values" and does not state the value type of each setup value. Only the paragraph "The client setup" of section 9 states them, and no text states how one pair of `parameter_changes` ("a list of pairs, each of two texts", F-SETUP.001) is encoded. Two programs can encode a pair in two ways, and match setup then rejects the setup of one of them. Proposed correction: a rule that names, for each setup value of F-SETUP.001, its value type, and for a pair a `list` value of two `text` values.

    Disposition: corrected. The new rule N-PROTO.010 names the value type of each setup value and the form of a pair (a `list` value of exactly two `text` values) and states that every other value type is a value that F-SETUP.001 does not allow; case 48 tests it.

10. **N-PROTO.005** — kind: limit. Part (c) states a limit: the bits of the number 1 below the smallest whole number fail. Case 6 holds the case below the limit alone. The cases at the limit (a `hello` whose whole number is the smallest whole number is decoded) and one step above it are missing. Proposed correction: two more byte sequences in case 6, with two expected numbers.

    Disposition: corrected. Case 6 has decoded_smallest_whole_number = 1 and decoded_one_above_smallest_whole_number = 1 beside the failure of the number 1 below.

11. **N-SERVER.001** — kind: term. "The match server is the library `crates/server`." The glossary entry reads "`crates/server` — The Rust program that is the headless match server", §19.3 writes "Rust program", and A-CI.004 writes "the program `crates/server`". Proposed correction: "the part `crates/server`, which holds a library and the headless server program built from it", and the same wording in the glossary entry.

    Disposition: corrected. N-SERVER.001 states "the part `crates/server` of the repository: a library, and the headless server program, which is built from that library"; the glossary entries "`crates/server`", "headless server program" and "match server" use the same words.

12. **N-SERVER.002** — kind: condition 2. The last sentence lets the in-process server that is started without clients send views of the player 0 "at the moments and with the fields that N-SERVER.014 states for a seat". The first moment of N-SERVER.014 is "directly after the seat table is set (N-SERVER.008)", and N-SERVER.008 sets a seat table only for a setup of N-SERVER.007, which a match file is not. The rule therefore does not state when the first view of a match file is sent. Case 11 and case 32 expect 21 views for 20 ticks, which includes a view of the tick number 0. Proposed correction: state the first moment directly: after act (i) of F-SETUP.002 has ended and the commands of the list have been received. The sentence is a behaviour of its own beside the transports and the ways to start a server, and belongs in a rule of its own with case 11 as its test.

    Disposition: corrected. The new rule N-SERVER.020 states the first view (when match setup has ended and every command of the list has been received or rejected, before the first tick), the view after each tick and the view before the stop; case 11 and case 32 are its tests. N-SERVER.002 no longer holds the sentence.

13. **N-SERVER.003** — kind: choice. Part (b) refuses every `hello` while a match exists. Row 6 of section 11 lists this as a choice. A player can see the difference: a player whose connection ended during a match cannot come back to it. §19.6 does not state this. The row itself names the gaps `GW-05` and `GW-06` of `PLAN.md`. Proposed correction: remove the row, and mark the rule as a rule that stands until `A3-saving-recordings-spectators.md` exists, with a question in `spec/questions.md` on whether a player who lost the connection can come back, or with a reference to the question that `A3` will record.

    Disposition: corrected. The row of section 11 is removed. The question `Q-N1-003` asks whether a player whose connection ended can come back; N-SERVER.003 and the new rule N-SERVER.021 are written for the recommended option (the seat is kept, and `A3-saving-recordings-spectators.md` states the return) and N-SERVER.021 carries the line `Question:`.

14. **N-SERVER.005, N-SERVER.006, N-SERVER.007** — kind: conflict. Each of the three rules "reports the event `setup_rejected`". Section 7 of `F3-parameters-match-setup.md` lists for this event "Reported by: F-SETUP.003" and no rule of this file, and section 7 of this file holds "This file has no command and no event". Section 10.4 of `spec/README.md`: the line "Reported by:" cites the rule or rules that report the event. Proposed correction: add the three rules to the line "Reported by:" of the event in `F3` (a new citation, as section 10.5 treats a new row of interactions), or word the three rules as "the setup is rejected with the effects that F-SETUP.003 states".

    Disposition: corrected. N-SERVER.005, N-SERVER.006 and N-SERVER.007 state "the setup is rejected with the effects that F-SETUP.003 states for a setup that match setup rejects" and report no event themselves. `F3-parameters-match-setup.md` is not changed.

15. **N-SERVER.018** — kind: limit. The rule states a limit: one thread "if the operating system reports no count or a count below 1". Case 29 holds the counts 4, 1 and none. The count 0, one step below the limit, and the count 2, one step above it, are missing. Proposed correction: two more runs in case 29.

    Disposition: corrected. Case 29 has the counts 4, 2, 1, 0 and none.

16. **N-SERVER.019** — kind: condition 3. "No protocol message that the server sends holds the setup value `seed`, ... the value of `random.state` or a number that a draw of F-TICK.024 gave." The rule does not state what "holds" means. A view of the tick number 0 holds eight bytes 0, which are the bytes of the seed 0 that the test random source gives by default, and a draw below 1000 can give the number of a tick. Case 27 passes only because its seed was chosen so that its bytes stand in no field. Proposed correction: "no field of a protocol message is formed from the setup value `seed`, from `setup.seed`, from `random.state` or from a drawn number", and in case 27 the statement that the test compares the bytes of two matches that differ in the seed alone: every protocol message of one match equals the message of the other.

    Disposition: corrected. N-SERVER.019 states that the server sends the three values in no field and that no field is a drawn number, and that two matches that differ in the seed alone receive the same bytes; case 27 compares the 24 protocol messages of two such matches (protocol_message_byte_differences = 0).

17. **N-BRIDGE.004** — kind: limit. The conversion fails "if an integer is no whole number (F-FIX.001)". Case 33 holds the integer 1 below the smallest whole number. The case at the limit, the smallest whole number, is missing. Proposed correction: one more call in case 33, which returns true.

    Disposition: corrected. Case 33 has returned_for_smallest_whole_number = 1.

18. **N-BRIDGE.006** — kind: limit. `draw_fraction` returns 1 "if the tick number of the latest view is not the tick number of the previous view plus 1". Case 35 holds the difference 1 (first start) and the difference 0 (third start). The second start has the difference −10 together with two different rewind counts, so it passes also in a program without this condition. The difference 2 with equal rewind counts is missing. Proposed correction: a fourth start with the tick numbers 2 and 4 and equal rewind counts.

    Disposition: corrected. Case 35 has a start with the tick numbers 2 and 4 and equal rewind counts (fraction_with_tick_number_2_above = 1).

19. **N-FFI.009** — kind: conflict. The function sets the reversible state to saved bytes and "changes no value of the ledger". `snapshot.stored` and `command.stored` are values of the ledger. After a restore to an earlier tick, `snapshot.stored` holds snapshots whose tick numbers are above `sim.tick`. Example: bytes saved after the tick 3, ticks computed to the tick 25 with the small test parameter file, restore, ticks computed to the tick 10. F-SNAP.006 then adds a snapshot with the tick number 10 behind the snapshot with the tick number 20, and forms it as a difference to that snapshot. Section 4 of `F2` states `snapshot.stored` as a "list of snapshots in ascending order of their tick numbers", and F-SNAP.011 and F-SNAP.007 read the list in that order. A later rewind then restores a wrong state. F-SNAP.012 and F-SNAP.013 remove the later snapshots and commands in a rewind for this reason. Proposed correction: N-FFI.009 states what the restore does with `snapshot.stored`, with `command.stored` and with `snapshot.rewinds`, for bytes of an earlier and of a later tick, with rows in section 8 and one case; or it rejects bytes whose tick number differs from `sim.tick`.

    Disposition: corrected. N-FFI.009 states the three values of the ledger that a restore changes: `snapshot.stored` becomes one full snapshot of the restored state, `command.stored` loses the commands with a later stamp, `snapshot.rewind_pending` becomes false; `snapshot.rewinds` stays. Section 8 has the three rows, mirrored in `F1-numbers-time-jobs.md` (version 13) and `F2-state-snapshots.md` (version 9); case 45 computes ticks and two rewind orders after the restore.

20. **N-FFI.008** — kind: conflict. The rule lets the library `crates/sim` hold a view event list "for each player of a match of the C interface", and the list keeps its events until a call of `ut_view_read` with enough capacity, which can be several ticks later. F-STATE.003: "The simulation keeps a value from one tick to the next only as a state value that has an entry in the state registry", and a changeable value that is no state value "lives only within one span". No section "State" lists the list. Part (a) of N-SERVER.016 places the same list in the server program, outside the world state. Proposed correction: `crates/sim-ffi` holds the list, as the server program holds it in N-SERVER.016, and the rule says so.

    Disposition: corrected. N-FFI.008 states that `crates/sim-ffi` holds the view event lists outside `crates/sim`, fed through the event function of N-SERVER.016; N-SERVER.022 lists them.

21. **N-FFI.008** — kind: limit. The function writes "if the capacity is not below that count". Case 46 holds the capacity 0 and the capacity 90, which is the count. The capacities 89 and 91, one step below and above the limit, are missing; case 44 holds all three for `ut_snapshot_save`. Proposed correction: two more calls in case 46.

    Disposition: corrected. Case 46 has the capacities 89 (bytes_written_with_capacity_below_needed = 0), 90 and 91 (bytes_written_with_capacity_above_needed = 90).

22. **Section 9, case 18** — kind: form. The line "Start:" says "Client 0 sends eight `command` protocol messages" and lists seven; client 2 sends the eighth. Proposed correction: "seven".

    Disposition: corrected. Case 18 is rewritten: its line "Start:" lists eleven `command` protocol messages of client 0 and one of client 2, and each has its own expected number.

23. **Section 9, case 20** — kind: number. `ticks_after_resume_of_client_1`: the file has 5, the own derivation gives 6. Derivation: when the server handles the `resume` of client 1, the pause ends, and N-SERVER.013 sets the due time to the reading of the clock, "so that act (g) does not wait". The server therefore computes the tick 5 at once, before the test changes the clock, and the due time rises by one tick duration. The test then sets the clock forward by one tick duration, the reading is not below the due time, and the server computes the tick 6. The name is defined as `sim.tick` after the step of the clock. `spec/calc/N1.py` holds the number 5 as a constant (line 630). Proposed correction: read `sim.tick` before the step of the clock, where it is 5, or expect 6; the script computes the number from a model of N-SERVER.013.

    Disposition: corrected. Case 20 reads `sim.tick` directly after the `resume` of client 1 (5) and after the second step of the clock (6). `spec/calc/N1.py` computes both from the model of N-SERVER.013 (`Pace`, with the pause and its end); no number of the case that follows from the due time is typed.

24. **Section 9, case 31** — kind: number. `views_handed`: the file has 1, the own derivation gives 0. Derivation: `start_local` sends the `setup` "with exactly one seat, the connection number 0" (N-BRIDGE.002). The base setup has the `player_kinds` human, human (section 9 of `F3`), so the count of human entries is 2. N-SERVER.006: "The check fails if the count of seats differs from the count of human entries". The server rejects the setup and reports `setup_rejected`; no match starts and no view is sent. `tick_number_of_first_view` and `player_number_of_first_view` then have no value, and `setup_rejected_events` is 1 for another reason than the case intends. The same start is the start of the second start of case 10 and of the cases 33, 34, 36 and 37 ("the local match of case 31"). `spec/calc/N1.py` holds the number 1 as a constant (line 724). The rules also leave no way to start, through the bridge, a match of two human players at one game, which §19.6 calls a local match; if such a match needs the network transport, the file does not say so. Proposed correction: the bridge cases use a setup with the `player_kinds` human, computer; case 10 compares two servers on a setup that both can start; and N-BRIDGE.002 states that a match of several human players is started as `N3-network-online-services.md` states.

    Disposition: corrected. The bridge cases use the local setup with the `player_kinds` human, computer (section 9, "Bridge cases"); case 10 compares the two servers on that setup; N-BRIDGE.002 states that the server starts a match from `start_local` only with exactly one entry `human` and that a match of several human players is started on the network transport; case 31 has the start with two human entries (views_handed_for_two_human_players = 0). The script computes views_handed from the seats.

25. **Section 9, case 40** — kind: number. `jobs_run_by_caller`: the file has 4. The action computes one tick twice with the same caller table, and the paragraph "C cases" says that the caller table counts "the calls of the job function". A map of 64 by 64 cells with `sim.job.region_size` 32 has 4 regions, so each run makes 4 calls and the action makes 8. The own derivation gives 8 for the name as it is defined and 4 for one run. Proposed correction: name the number `jobs_run_by_caller_in_each_run`, and state how the C program computes the tick a second time from the same start (a second match, or `ut_snapshot_restore`).

    Disposition: corrected. Case 40 creates two matches from the same setup and computes one tick in each; the number is jobs_run_by_caller_in_each_tick = 2, computed from a map of one row of 2 regions.

## No difference found

- **Coverage.** Every sentence, list item and table row of §19.3, §19.6 and §19.8 has a row. No sentence marked "Explanation:" states a rule that a program would need. The row of "Each client sends commands and receives a view" cites rules that hand the fogged and the black cells to `N2-player-views.md` (N-PROTO.008), which the form of the table allows in no other way.
- **Numbers.** The own script computed 167 of the 331 expected numbers independently: every count of bytes and every byte of the cases 3, 4, 5, 12, 23, 25, 26, 33, 42, 44 and 46 (among them `bytes_of_setup` = 382), the decoding of every byte sequence of the cases 6 and 7 with a decoder written from N-PROTO.005, the argument names of case 8, the seeds of case 16, the seats of case 15, the pace of case 22 with a model of N-SERVER.013, and the draw fraction of case 35. 163 agree, 2 differ (differences 23 and 24), and 2 have no line of the same name (difference 25 and a note of the script). The other 164 numbers are counts that follow from the rules without arithmetic (0 or 1 for a rejection, a count of views, a position). They were read against the rules case by case, without a script; no further number was found to differ.
- **Limits with three cases.** param:protocol.message.client_byte_count_max (case 7), the truth byte (case 6), param:message.text.character_count_max (case 9), the protocol version (case 12), the count of seats (case 15), the rewind count (case 19), the due time and the lateness of one tick duration (case 22), the tick duration in `draw_fraction` (case 35), the capacity of `ut_snapshot_save` (case 44).
- **Files that the file needs.** N-SERVER.012 agrees with F-TICK.034, F-SNAP.009, F-SNAP.020, F-SNAP.021, F-SETUP.028 and F-SETUP.032 in the order of the acts between two ticks. N-SERVER.007 and N-SERVER.019 agree with F-SETUP.001, F-SETUP.005, F-SETUP.011 and F-SETUP.012. N-SERVER.009 and N-SERVER.010 agree with F-TICK.005, F-TICK.006, F-TICK.033, F-SETUP.030 and F-SETUP.040. The eleven rows of section 8 have their counterparts in `F1` and `F2`.
- **Questions.** The four rules that state more than the GDD and that a player can see or use carry a question: N-PROTO.007 (`Q-N1-001`), N-SERVER.005 (`Q-N1-002`), N-SERVER.010 (`Q-F2-003`), N-SERVER.007 and N-SERVER.019 (`Q-F3-014`). Each question in `spec/questions.md` has its options, their effects and a recommendation.
- **Parameters.** The five entries of section 6 exist in `spec/params.toml` with a value; the three new entries carry the key `origin`.
- **Tool.** `tools/spec-index` ends without an error on the repository and changes no file.

**Count by kind.** form 3 (1, 2, 22); coverage 2 (3, 5); missing rule 1 (4); state 1 (6); unsupported rule 1 (7); term 2 (8, 11); condition 2: 1 (12); condition 3: 2 (9, 16); limit 5 (10, 15, 17, 18, 21); choice 1 (13); conflict 3 (14, 19, 20); number 3 (23, 24, 25).

**Differences: 25**
