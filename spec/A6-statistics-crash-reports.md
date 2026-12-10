# A6 Statistics and crash reports

## 1. Header

- Systems: `A-TELEM`
- GDD sections: none
- Needs: `F1-numbers-time-jobs.md`, `F2-state-snapshots.md`, `F3-parameters-match-setup.md`, `A1-automated-build.md`, `N1-protocol-server-bridge.md`
- Status: draft
- Version: 1

## 2. Function

The system counts, for each player, six numbers of a match: the cubes that the player's workers excavated, the structures that collapsed by undermining, and the time that the workers waited to excavate, carried dug soil, stood idle while a job was open, and worked in all. A rewind sets the counts back with the world. When a match ends, every player sees the counts of all players and the length of the match on an end screen, and the game writes them into a statistics file on the player's computer for balance work. When the Rust code of the game or of the headless server program fails, the program writes a short crash report, and the game shows a notice at its next start. Nothing is sent over a network: a player who wants to help sends the files by hand.

## 3. Coverage of the GDD

This file covers no sentence of the GDD.

## 4. State

| Name | Type | Unit | Range | Start | Kind |
|---|---|---|---|---|---|
| `statistics.cubes_excavated` | whole number (F-FIX.001), one for each player: the count of cubes that the excavation of workers of the player removed, as the rules of `X1-digging-tunnels.md` report them (A-TELEM.002) | cubes | 0 to the largest whole number | 0, set by A-TELEM.001 | reversible |
| `statistics.structures_collapsed` | whole number (F-FIX.001), one for each player: the count of structures that collapsed by undermining and that the rules of `W6-structural-support.md` report for the player (A-TELEM.002) | none | 0 to the largest whole number | 0, set by A-TELEM.001 | reversible |
| `statistics.excavation_wait_ticks` | whole number (F-FIX.001), one for each player: the count of worker ticks in which a worker of the player waited to excavate, as the rules of `X1-digging-tunnels.md` report them (A-TELEM.002) | ticks | 0 to the largest whole number | 0, set by A-TELEM.001 | reversible |
| `statistics.soil_carry_ticks` | whole number (F-FIX.001), one for each player: the count of worker ticks in which a worker of the player carried dug soil, as the rules of `X2-spoil-underground-buildings.md` report them (A-TELEM.002) | ticks | 0 to the largest whole number | 0, set by A-TELEM.001 | reversible |
| `statistics.idle_ticks` | whole number (F-FIX.001), one for each player: the count of worker ticks in which a worker of the player was idle while a job of the player was open, as the rules of `U3-workers-unit-behaviour.md` report them (A-TELEM.002) | ticks | 0 to the largest whole number | 0, set by A-TELEM.001 | reversible |
| `statistics.worker_ticks` | whole number (F-FIX.001), one for each player: the count of worker ticks of all workers of the player, as the rules of `U3-workers-unit-behaviour.md` report them (A-TELEM.002) | ticks | 0 to the largest whole number | 0, set by A-TELEM.001 | reversible |

## 5. Rules

### A-TELEM.001

A-TELEM.001 is evaluated in match setup, in act (h) of F-SETUP.002. It gives each of the six statistics values `statistics.cubes_excavated`, `statistics.structures_collapsed`, `statistics.excavation_wait_ticks`, `statistics.soil_carry_ticks`, `statistics.idle_ticks` and `statistics.worker_ticks` the value 0, once for each player number from 0 to the setup value `player_count` that it receives minus 1, with the player of that player number as the owner of the state entry (F-SNAP.001).

Origin: docs/decisions/2026-12-10-statistics-crash-reports.md

### A-TELEM.002

In `step_control`, A-TELEM.002 receives every event `statistic_counted` that was reported to A-TELEM (F-STATE.018). The content of the event is three values in this order: statistic, a name; player, a player number; and amount, a whole number. For each event that A-TELEM.003 does not leave out, in the order of the event list, A-TELEM.002 raises the statistics value whose name is `statistics.` followed by the value of statistic, of the player whose player number is the value of player, by the value of amount. The sum is limited (F-FIX.018). An event `statistic_counted` that a rule reports after A-TELEM.002 has been evaluated in a tick raises no statistics value, because the event list is emptied at the end of that tick (F-STATE.018).

Origin: docs/decisions/2026-12-10-statistics-crash-reports.md

### A-TELEM.003

A-TELEM.002 leaves out an event `statistic_counted`, and changes no state value for it, if one of three conditions holds: (a) its statistic is none of the six names `cubes_excavated`, `structures_collapsed`, `excavation_wait_ticks`, `soil_carry_ticks`, `idle_ticks` and `worker_ticks`; (b) its player is a player number to which A-TELEM.001 gave no statistics value, which holds for every player number below 0 and for every player number from the count of players of the match upward; (c) its amount is below 0. A-TELEM.002 handles the events of the list before and after a left-out event as it states.

Origin: docs/decisions/2026-12-10-statistics-crash-reports.md

### A-TELEM.004

In `step_snapshot`, A-TELEM.004 receives every event `statistics_requested` that was reported to A-TELEM (F-STATE.018); the event has no content. If it receives one or more, it reports exactly one event `match_statistics` to the view with no player named (N-SERVER.016). The content of `match_statistics` is seven values in this order: tick_rate, the number that the parameter set of the match holds for param:sim.tick.rate (F-PARAM.004), read as a whole number (F-FIX.021); then one list for each of the six statistics values, in the order of A-TELEM.001, named as the statistics value without `statistics.`, that holds the value of each player in ascending order of the player numbers. If it receives none, it reports nothing.

Origin: docs/decisions/2026-12-10-statistics-crash-reports.md
Question: Q-A6-001

### A-TELEM.005

When a node `MatchBridge` emits the signal `match_removed` (N-BRIDGE.005, N-BRIDGE.008) and its method `latest_view` returns a view, a script of the Godot project writes one statistics file (A-TELEM.007) into the folder `user://statistics/`, which it creates first if it does not exist. The name of the file has the prefix `statistics-` and the extension `.toml` (A-TELEM.006). If `latest_view` returns nothing, the script writes no statistics file. If the script cannot create the folder or cannot write the whole file, it deletes the part of the file that it wrote, so that the removal of the match leaves no statistics file.

Origin: docs/decisions/2026-12-10-statistics-crash-reports.md

### A-TELEM.006

The name of a file that A-TELEM.005 or A-TELEM.010 writes is its prefix, its date stamp and its extension, in this order. The date stamp is the date and the time that the clock of the operating system gives in coordinated universal time at the moment of the writing: the year with four digits, the month and the day with two digits each, a hyphen, and the hour, the minute and the second with two digits each, every part in decimal digits. If the folder already holds a file of that name, a hyphen and the smallest whole number from 1 upward, in decimal digits, for which the folder holds no file of the name stand between the date stamp and the extension.

Origin: docs/decisions/2026-12-10-statistics-crash-reports.md

### A-TELEM.007

A statistics file is text in the form of TOML with one key and its value on each line, each whole number in decimal digits and each truth value as `true` or `false`, in this order: (a) `player_number`, `tick_number` and `rewind_count`, the values of these names of the latest view (N-BRIDGE.001); (b) `statistics_received`, which is true if the value `events` of the latest view holds an event `match_statistics` (N-BRIDGE.009) and false otherwise; (c) only if `statistics_received` is true, the seven content values of the first event `match_statistics` of the latest view, in the order of A-TELEM.004 and under their names: `tick_rate` as a whole number and each list as an array of TOML with its entries in their order.

Origin: docs/decisions/2026-12-10-statistics-crash-reports.md

### A-TELEM.008

When a node `MatchBridge` emits the signal `match_removed` and the value `events` of the view that its method `latest_view` returns holds an event `match_statistics` (N-BRIDGE.009), a script of the Godot project shows the end screen (A-TELEM.009) and keeps it on screen until the player presses its one button. In every other case the script shows no end screen at the signal, also when A-TELEM.005 could write no statistics file.

Origin: docs/decisions/2026-12-10-statistics-crash-reports.md
Question: Q-A6-001

### A-TELEM.009

The end screen shows the match length and one row for each entry of the lists of the first event `match_statistics` of the latest view (A-TELEM.008), in the order of the entries, which is the ascending order of the player numbers. A row shows six numbers: the entry of `cubes_excavated`, the entry of `structures_collapsed`, and the entries of `excavation_wait_ticks`, `soil_carry_ticks`, `idle_ticks` and `worker_ticks`, each converted to whole seconds. The match length is the value `tick_number` of the latest view converted to whole seconds, and it is shown as whole minutes and the whole seconds that remain. A count of ticks is converted to whole seconds as the whole quotient (F-FIX.008) of the count and the value `tick_rate` of the event.

Origin: docs/decisions/2026-12-10-statistics-crash-reports.md
Question: Q-A6-001

### A-TELEM.010

The bridge, when Godot loads it, and the headless server program, when it starts, set a panic hook. When a thread of the program panics, the panic hook writes one crash report (A-TELEM.011) before the program ends: a file with the prefix `crash-` and the extension `.txt` (A-TELEM.006), in the folder `user://crash/` for the game process, and in the folder `crash` of the current folder of the process for the headless server program. The hook creates the folder first if it does not exist. The bridge takes the path of the folder `user://crash/` in the file system from Godot when Godot loads it.

Origin: docs/decisions/2026-12-10-statistics-crash-reports.md

### A-TELEM.011

A crash report is text in the form of TOML with five keys, one on each line, in this order: `version`, the base value of param:protocol.version.number (F-PARAM.004) in decimal digits; `system`, the text of the constant `std::env::consts::OS` of the Rust standard library; `thread`, the name of the thread that panicked; `place`, the source file, the line and the column of the panic, separated by colons; and `message`, the text that the panic carries. The name of a thread without a name, the place of a panic that names no place and the message of a panic that carries no text are the empty text. Each text is written as a basic string of TOML.

Origin: docs/decisions/2026-12-10-statistics-crash-reports.md

### A-TELEM.012

If the panic hook cannot create the folder or write the file that A-TELEM.010 names, it writes the text of the crash report (A-TELEM.011) to the standard error output of the process and writes no file.

Origin: docs/decisions/2026-12-10-statistics-crash-reports.md

### A-TELEM.013

When the first scene of the Godot project is ready after the game process has started, a script lists the files of the folder `user://crash/` whose names start with `crash-` and end with `.txt`. If it lists one or more, it shows the crash notice: a notice that states the count of these files and the path of the folder in the file system, with one button. If it lists none, or the folder does not exist, it shows no crash notice.

Origin: docs/decisions/2026-12-10-statistics-crash-reports.md
Question: Q-A6-002

### A-TELEM.014

When the player presses the button of the crash notice, the script removes the notice and moves each file that the notice counted into the folder `user://crash/shown/`, which it creates first if it does not exist, one file after another in ascending order of their names, compared character by character by character code. A moved file keeps its name; if that folder already holds a file of that name, a hyphen and the smallest whole number from 1 upward, in decimal digits, for which the folder holds no file of the name stand before the extension. A file that the script cannot move stays where it is, and the crash notice of the next start counts it again (A-TELEM.013).

Origin: docs/decisions/2026-12-10-statistics-crash-reports.md
Question: Q-A6-002

## 6. Parameters

- param:sim.tick.rate
- param:protocol.version.number

## 7. Commands and events

### Event: `match_statistics`

- Reported to: the view
- Content: tick_rate (whole number: ticks per second of the match), cubes_excavated (list of whole numbers, one for each player in ascending order of the player numbers), structures_collapsed (list of whole numbers, in the same order), excavation_wait_ticks (list of whole numbers, in the same order), soil_carry_ticks (list of whole numbers, in the same order), idle_ticks (list of whole numbers, in the same order), worker_ticks (list of whole numbers, in the same order)
- Reported by: A-TELEM.004

## 8. Interactions

This file has no interaction.

## 9. Tests

A probe, a test parameter file and a test build are those that section 9 of `F1-numbers-time-jobs.md` and of `F2-state-snapshots.md` define, and the probe command of the kind `order` and the counts rewinds_carried_out and replayed_ticks are those of section 9 of `F2-state-snapshots.md`. The setup test parameter file, the base setup and the computer setup are those of section 9 of `F3-parameters-match-setup.md`; the setup test parameter file has the snapshot interval of 10 ticks of the small test parameter file. The protocol build, the test transport, the two-client match, the bridge cases, the local setup and the local match are those of section 9 of `N1-protocol-server-bridge.md`.

**The statistics build.** A statistics build is a protocol build that also holds the rules of this file. Every case is built as a statistics build with the setup test parameter file. A case whose server is started without clients is started as F-SETUP.036 states.

**Probe events of this file.** No rule of a rule file reports the events `statistic_counted` and `statistics_requested` yet: the rules of `X1-digging-tunnels.md`, `W6-structural-support.md`, `X2-spoil-underground-buildings.md`, `U3-workers-unit-behaviour.md` and `S5-zone-victory.md` will. In a statistics build they are probe events (N-PROTO.012), and the event registry holds both. A counting probe reports `statistic_counted` to A-TELEM in `step_work` of the ticks that the case names, unless the case names another step; a case writes the content of one event as (statistic, player, amount), and a probe reports the events of one tick in the order of the case. A request probe reports `statistics_requested` to A-TELEM in `step_work` of the ticks that the case names. In a case that names several probes of one step, the probes are evaluated in the order that the case states, and a probe that the case places after A-TELEM.002 is evaluated after that rule.

**Godot cases.** The cases 8 to 11, 13, 15 and 16 run in Godot with no window, as the bridge cases of `N1-protocol-server-bridge.md`, with the scripts of the Godot project that A-TELEM.005 and A-TELEM.007 to A-TELEM.009 and A-TELEM.013 and A-TELEM.014 name. The user data folder of Godot, which the path `user://` names, is an empty folder that the test makes for the case, unless the case states files in it. The script reads the date and the time of A-TELEM.006 through one function, which the test replaces by a function that returns the date and the time that the case states. To end the local match, the script of the test calls `end_match` (N-BRIDGE.008). The tests in code of these cases are written when the Godot project holds the scripts of this file.

**Crash cases.** A panic probe is a probe that panics with the text `probe panic` in `step_work` of the tick that the case names. In the cases 12 and 14, the headless server program is built as a statistics build with a panic probe and is started with the path of a match file (A-CI.041) that holds the base setup, the `tick_count` 5 and no command. The current folder of the program is an empty folder that the test makes for the case, unless the case states a file in it.

**What a test counts.** A value that is true or false is written as 1 or 0. A name of the form `<statistic>_of_player_<p>` is the statistics value `statistics.<statistic>` of the player p at the end of the action, and the same name followed by `after_tick_<n>` is its value directly after `step_snapshot` of the tick n. statistics_entries is the count of state entries of the reversible state whose names start with `statistics.`, and statistics_entries_in_snapshot_of_tick_0 the same count for the full snapshot of the tick 0 (F-SNAP.005). A name that ends with `with_three_players` is the count for the second match of case 1. A name that starts with statistics_events_in_view_of_tick is the count of events `match_statistics` that the view of that tick holds for the named client. content_values is the count of content values of that event, tick_rate is its content value of that name, a name that starts with position_of is the position of the named content value, counted from 1, and a name that starts with first_entry_of or second_entry_of is that entry of the named list. statistics_files is the count of files of the folder `user://statistics/`, and a name that starts with files_named is the count of files of that name, in which each underscore after files_named stands for a hyphen or for the dot of the extension as the name of A-TELEM.006 has them. A name that starts with file_ is the value of the named key of the statistics file that the action wrote, file_lines is its count of lines that are not empty, and file_line_of_cubes_excavated is the position of the line of that key, counted from 1. end_screens_shown is the count of end screens on screen at the end of the action before the test presses a button, and shown_rows the count of rows of the end screen. A name that ends with `after_button` is the count after the test has pressed the button. statistics_events_in_latest_view is the count of events `match_statistics` of the view that `latest_view` returns at the end of the action, and tick_rate_in_latest_view the content value tick_rate of that event. A name that starts with shown_ is the number that the end screen shows: shown_match_minutes and shown_match_seconds the two parts of the match length, and a name that ends with `seconds_of_player_<p>` the number in seconds of the statistics value of that name in the row of the player p. crash_reports is the count of files of the folder `crash` of the current folder whose names start with `crash-` and end with `.txt`, and crash_reports_in_crash_folder the same count for the folder `user://crash/`. A name that starts with report_ concerns the crash report that the action wrote: report_lines is its count of lines that are not empty, report_version the value of the key `version`, report_message_is_probe_text is 1 if the key `message` holds the text `probe panic`, report_system_is_os_constant is 1 if the key `system` holds the text of `std::env::consts::OS` of the build, and report_place_names_probe_file is 1 if the key `place` starts with the source file of the panic probe. output_lines is the count of lines that the program wrote to its standard output, and report_keys_in_error_output the count of the five keys of A-TELEM.011 that its standard error output holds. notices_shown is the count of crash notices on screen, and shown_report_count the count that the notice states. reports_in_crash_folder and files_in_crash_folder are the counts of files of the folder `user://crash/` whose names start with `crash-` and end with `.txt`, and of all its files, without its folders; files_in_shown_folder is the count of files of `user://crash/shown/`. A name that ends with `second_start`, `third_start` or `fourth_start` is the count for that start of the case and its action, and a name that ends with `at_restart_of_fourth_start` is the count for the start of Godot that ends the fourth action.

### Case 1: the statistics values at the start of a match

- Rules: A-TELEM.001
- Start: a statistics build. First match: the base setup. Second match, of a second program: the base setup with `player_count` 3, the `player_kinds` human, human, human and the `teams` 0, 1, 2
- Action: match setup of each setup; no tick is computed
- Expected: statistics_entries = 12; computed A6.py
- Expected: cubes_excavated_of_player_1 = 0; computed A6.py
- Expected: worker_ticks_of_player_0 = 0; computed A6.py
- Expected: statistics_entries_in_snapshot_of_tick_0 = 12; computed A6.py
- Expected: statistics_entries_with_three_players = 18; computed A6.py
- Expected: idle_ticks_of_player_2_with_three_players = 0; computed A6.py

### Case 2: each of the six statistics values counts its events

- Rules: A-TELEM.002
- Start: a statistics build of the base setup on a server started without clients. A counting probe reports in the tick 1: (cubes_excavated, 0, 12), (structures_collapsed, 1, 2), (excavation_wait_ticks, 0, 39), (soil_carry_ticks, 1, 130), (idle_ticks, 0, 61), (worker_ticks, 1, 880), (cubes_excavated, 0, 5); and in the tick 2: (cubes_excavated, 1, 7), (worker_ticks, 0, 900)
- Action: the server computes the ticks 1 and 2
- Expected: cubes_excavated_of_player_0_after_tick_1 = 17; computed A6.py
- Expected: cubes_excavated_of_player_1_after_tick_1 = 0; computed A6.py
- Expected: cubes_excavated_of_player_0 = 17; computed A6.py
- Expected: cubes_excavated_of_player_1 = 7; computed A6.py
- Expected: structures_collapsed_of_player_0 = 0; computed A6.py
- Expected: structures_collapsed_of_player_1 = 2; computed A6.py
- Expected: excavation_wait_ticks_of_player_0 = 39; computed A6.py
- Expected: soil_carry_ticks_of_player_1 = 130; computed A6.py
- Expected: idle_ticks_of_player_0 = 61; computed A6.py
- Expected: idle_ticks_of_player_1 = 0; computed A6.py
- Expected: worker_ticks_of_player_0 = 900; computed A6.py
- Expected: worker_ticks_of_player_1 = 880; computed A6.py

### Case 3: events that are reported after A-TELEM.002

- Rules: A-TELEM.002
- Start: the start of case 2 without its counting probe. In the tick 1, four counting probes report, each one event: (cubes_excavated, 0, 3) in `step_combat`; (cubes_excavated, 1, 6) in `step_control` before A-TELEM.002; (cubes_excavated, 0, 9) in `step_control` after A-TELEM.002; and (cubes_excavated, 0, 4) in `step_sight`
- Action: the server computes the ticks 1 and 2
- Expected: cubes_excavated_of_player_0_after_tick_1 = 3; computed A6.py
- Expected: cubes_excavated_of_player_1_after_tick_1 = 6; computed A6.py
- Expected: cubes_excavated_of_player_0_after_tick_2 = 3; computed A6.py
- Expected: cubes_excavated_of_player_1_after_tick_2 = 6; computed A6.py

### Case 4: events that A-TELEM.003 leaves out

- Rules: A-TELEM.003, A-TELEM.002
- Start: the start of case 2 without its counting probe. A counting probe reports in the tick 1: (cubes_excavated, 0, 10), (cubes_excavated, 2, 5), (cubes_excavated, -1, 5), (cubes_excavated, 1, 1), (cubes_excavated, 0, -1), (cubes_excavated, 1, 0), (cubes_dug, 0, 5), (statistics.cubes_excavated, 0, 5), (worker_ticks, 0, 2)
- Action: the server computes the tick 1
- Expected: cubes_excavated_of_player_0 = 10; computed A6.py
- Expected: cubes_excavated_of_player_1 = 1; computed A6.py
- Expected: worker_ticks_of_player_0 = 2; computed A6.py
- Expected: statistics_entries = 12; computed A6.py

### Case 5: a sum at the largest whole number

- Rules: A-TELEM.002
- Start: the start of case 2 without its counting probe. A counting probe reports in the tick 1: (worker_ticks, 0, the largest whole number minus 5), (worker_ticks, 0, 5), (worker_ticks, 1, the largest whole number minus 6), (worker_ticks, 1, 5), (idle_ticks, 0, the largest whole number minus 4), (idle_ticks, 0, 5), (idle_ticks, 0, 1)
- Action: the server computes the tick 1
- Expected: worker_ticks_of_player_0 = 9223372036854775807; computed A6.py
- Expected: worker_ticks_of_player_1 = 9223372036854775806; computed A6.py
- Expected: idle_ticks_of_player_0 = 9223372036854775807; computed A6.py

### Case 6: a rewind sets the statistics values back

- Rules: A-TELEM.002, A-TELEM.001
- Start: a statistics build of the base setup on a server started without clients. A counting probe reports (cubes_excavated, 0, 1) in every tick. Before the first tick the server receives one probe command of a match recording: stamp 27, player 0, arrival number 0, kind `order`, content 17
- Action: the server computes the ticks 1 to 27 and carries out the rewind that the command orders (F-SNAP.009), which restores the snapshot of the tick 10 and replays the ticks 11 to 17
- Expected: cubes_excavated_of_player_0_after_tick_26 = 26; computed A6.py
- Expected: cubes_excavated_of_player_0_after_tick_27 = 27; computed A6.py
- Expected: rewinds_carried_out = 1; computed A6.py
- Expected: replayed_ticks = 7; computed A6.py
- Expected: cubes_excavated_of_player_0 = 17; computed A6.py

### Case 7: the end report reaches the view of every player once

- Rules: A-TELEM.004
- Start: a statistics build; the two-client match. A counting probe reports in the tick 1: (cubes_excavated, 0, 12), (cubes_excavated, 1, 7), (soil_carry_ticks, 1, 130). A request probe reports `statistics_requested` twice in the tick 2
- Action: the server computes the ticks 1 to 3 and sends their views
- Expected: statistics_events_in_view_of_tick_1_of_client_0 = 0; computed A6.py
- Expected: statistics_events_in_view_of_tick_2_of_client_0 = 1; computed A6.py
- Expected: statistics_events_in_view_of_tick_2_of_client_1 = 1; computed A6.py
- Expected: statistics_events_in_view_of_tick_3_of_client_1 = 0; computed A6.py
- Expected: content_values = 7; computed A6.py
- Expected: tick_rate = 20; computed A6.py
- Expected: position_of_cubes_excavated = 2; computed A6.py
- Expected: position_of_worker_ticks = 7; computed A6.py
- Expected: first_entry_of_cubes_excavated = 12; computed A6.py
- Expected: second_entry_of_cubes_excavated = 7; computed A6.py
- Expected: second_entry_of_soil_carry_ticks = 130; computed A6.py
- Expected: first_entry_of_structures_collapsed = 0; computed A6.py

### Case 8: the statistics file of a match that ended with statistics

- Rules: A-TELEM.005, A-TELEM.006, A-TELEM.007
- Start: a Godot case with the local match; the date and the time are 2027-01-05 14:03:09. A counting probe reports in the tick 1: (cubes_excavated, 0, 12), (cubes_excavated, 1, 7), (excavation_wait_ticks, 0, 39), (soil_carry_ticks, 1, 130), (idle_ticks, 0, 61), (worker_ticks, 0, 900), (worker_ticks, 1, 880). A request probe reports `statistics_requested` in the tick 3
- Action: the server computes the ticks 1 to 3, a frame handles the byte sequences after each tick, and the script of the test calls `end_match`
- Expected: statistics_files = 1; computed A6.py
- Expected: files_named_statistics_20270105_140309_toml = 1; computed A6.py
- Expected: file_lines = 11; computed A6.py
- Expected: file_player_number = 0; computed A6.py
- Expected: file_tick_number = 3; computed A6.py
- Expected: file_rewind_count = 0; computed A6.py
- Expected: file_statistics_received = 1; computed A6.py
- Expected: file_tick_rate = 20; computed A6.py
- Expected: file_line_of_cubes_excavated = 6; computed A6.py
- Expected: file_first_entry_of_excavation_wait_ticks = 39; computed A6.py
- Expected: file_second_entry_of_cubes_excavated = 7; computed A6.py
- Expected: file_second_entry_of_worker_ticks = 880; computed A6.py

### Case 9: the statistics file of a match whose latest view holds no statistics

- Rules: A-TELEM.005, A-TELEM.007, A-TELEM.008
- Start: the start of case 8, with the request probe in the tick 2 in place of the tick 3. Second start: a Godot case with an empty user data folder and a node `MatchBridge` that holds no server and no view
- Action: the action of case 8. Second action: the script of the test emits the signal `match_removed` of the node of the second start
- Expected: statistics_files = 1; computed A6.py
- Expected: file_lines = 4; computed A6.py
- Expected: file_tick_number = 3; computed A6.py
- Expected: file_statistics_received = 0; computed A6.py
- Expected: end_screens_shown = 0; computed A6.py
- Expected: statistics_files_of_second_start = 0; computed A6.py

### Case 10: a statistics file whose name the folder already holds

- Rules: A-TELEM.006
- Start: the start of case 8, with the request probe in the tick 1 in place of the tick 3. Before the start the folder `user://statistics/` holds the files `statistics-20270105-140309.toml`, `statistics-20270105-140309-1.toml` and `statistics-20270105-140309-3.toml`
- Action: the server computes the tick 1, a frame handles the byte sequences, and the script of the test calls `end_match`
- Expected: statistics_files = 4; computed A6.py
- Expected: files_named_statistics_20270105_140309_2_toml = 1; computed A6.py

### Case 11: the end screen

- Rules: A-TELEM.008, A-TELEM.009
- Start: the start of case 8, with the request probe in the tick 1257 in place of the tick 3. Second start: the same, with a file named `statistics` in the user data folder, so that the folder `user://statistics/` cannot be created
- Action: the server computes the ticks 1 to 1257, a frame handles the byte sequences after the tick 1257, and the script of the test calls `end_match`. Then the test presses the button of the end screen. Second action: the same up to the call of `end_match`
- Expected: end_screens_shown = 1; computed A6.py
- Expected: shown_rows = 2; computed A6.py
- Expected: shown_match_minutes = 1; computed A6.py
- Expected: shown_match_seconds = 2; computed A6.py
- Expected: shown_cubes_excavated_of_player_0 = 12; computed A6.py
- Expected: shown_structures_collapsed_of_player_1 = 0; computed A6.py
- Expected: shown_excavation_wait_seconds_of_player_0 = 1; computed A6.py
- Expected: shown_soil_carry_seconds_of_player_1 = 6; computed A6.py
- Expected: shown_idle_seconds_of_player_0 = 3; computed A6.py
- Expected: shown_worker_seconds_of_player_0 = 45; computed A6.py
- Expected: shown_worker_seconds_of_player_1 = 44; computed A6.py
- Expected: end_screens_shown_after_button = 0; computed A6.py
- Expected: statistics_files_of_second_start = 0; computed A6.py
- Expected: end_screens_shown_of_second_start = 1; computed A6.py

### Case 12: the crash report of the headless server program

- Rules: A-TELEM.010, A-TELEM.011
- Start: the headless server program of the crash cases, with the panic probe in the tick 2
- Action: the test starts the program with the path of the match file and waits until the program has ended
- Expected: crash_reports = 1; computed A6.py
- Expected: report_lines = 5; computed A6.py
- Expected: report_version = 1; computed A6.py
- Expected: report_message_is_probe_text = 1; computed A6.py
- Expected: report_system_is_os_constant = 1; computed A6.py
- Expected: report_place_names_probe_file = 1; computed A6.py
- Expected: output_lines = 0; computed A6.py

### Case 13: the crash report of the game process

- Rules: A-TELEM.010
- Start: a Godot case with the local match, whose bridge is built as a statistics build with a panic probe in the tick 2
- Action: the server computes the ticks 1 and 2, and the test waits until the game process has ended
- Expected: crash_reports_in_crash_folder = 1; computed A6.py
- Expected: report_lines = 5; computed A6.py
- Expected: statistics_files = 0; computed A6.py

### Case 14: the crash report on the standard error output

- Rules: A-TELEM.012
- Start: the start of case 12, with a file named `crash` in the current folder, so that the folder `crash` cannot be created
- Action: the action of case 12
- Expected: crash_reports = 0; computed A6.py
- Expected: report_keys_in_error_output = 5; computed A6.py

### Case 15: the crash notice

- Rules: A-TELEM.013, A-TELEM.014
- Start: a Godot case whose user data folder holds the files `crash/crash-20270105-140309.txt`, `crash/crash-20270106-090000.txt`, `crash/notes.txt` and `crash/shown/crash-20270105-140309.txt`. Second start: Godot starts again on the user data folder as the first action left it. Third start: Godot starts with an empty user data folder. Fourth start: the user data folder holds the file `crash/crash-20270105-140309.txt` and a file named `crash/shown`, so that the folder `user://crash/shown/` cannot be created
- Action: Godot starts on the Godot project with no window and the first scene is ready; the test then presses the button of the crash notice. Second and third action: Godot starts and the first scene is ready. Fourth action: Godot starts, the first scene is ready, the test presses the button, and Godot starts again
- Expected: notices_shown = 1; computed A6.py
- Expected: shown_report_count = 2; computed A6.py
- Expected: notices_shown_after_button = 0; computed A6.py
- Expected: reports_in_crash_folder = 0; computed A6.py
- Expected: files_in_crash_folder = 1; computed A6.py
- Expected: files_in_shown_folder = 3; computed A6.py
- Expected: files_named_crash_20270105_140309_1_txt_in_shown_folder = 1; computed A6.py
- Expected: notices_shown_at_second_start = 0; computed A6.py
- Expected: notices_shown_at_third_start = 0; computed A6.py
- Expected: reports_in_crash_folder_of_fourth_start = 1; computed A6.py
- Expected: shown_report_count_at_restart_of_fourth_start = 1; computed A6.py

### Case 16: the tick rate of a match whose setup changes it

- Rules: A-TELEM.004
- Start: a Godot case. A match file (A-CI.041) holds the computer setup with the `parameter_changes` (`sim.tick.rate`, `25`), the `tick_count` 2 and no command. A request probe reports `statistics_requested` in the tick 2
- Action: the script of the test calls `start_match_file` with the path of the match file (N-BRIDGE.003) and waits for the signal `match_file_finished`
- Expected: statistics_events_in_latest_view = 1; computed A6.py
- Expected: tick_rate_in_latest_view = 25; computed A6.py

## 10. Questions for the owner

- Q-A6-001 (written for the recommended option)
- Q-A6-002 (written for the recommended option)

## 11. Choices of the specification

| Choice | Rule | Why a player cannot see or use the difference |
|---|---|---|
| The statistics values are counted in `step_control`, from the events that the steps before it and the rules of `step_control` before A-TELEM.002 report | A-TELEM.002 | No rule reports `statistic_counted` yet, and the files that will report it report it before A-TELEM.002 (`docs/decisions/2026-12-10-statistics-crash-reports.md`, section 2). Every count then reaches its statistics value in the tick of its report, and a player sees a statistics value only in the end report, after the counting of the same tick |
| An event `statistic_counted` with a statistic, a player or an amount outside its range changes nothing and stops nothing | A-TELEM.003 | Only rules of the simulation report the event; no command of a player reaches it |
| A sum above the largest whole number is limited | A-TELEM.002 | A statistics value of worker ticks reaches the largest whole number only after more worker ticks than all workers of any match can count; no match lasts long enough |
| The end report is made in `step_snapshot`, the last step of a tick, once in a tick, whatever count of requests the tick holds | A-TELEM.004 | A player sees the statistics only after the tick has ended; the step decides only that every count of the tick is in the report |
| The statistics file is written for every match that the bridge removes, also without statistics, and it holds the values of the latest view; a file that cannot be written is left out | A-TELEM.005, A-TELEM.007 | The game shows nothing of the file, and the end screen does not depend on it (A-TELEM.008); the file serves the balance work of the developer. The latest view at the removal is the view of the tick in which the match ended (N-SERVER.024) |
| The form of the files: TOML, the order of the keys, a name from the date stamp in coordinated universal time and the number after a hyphen for a name that the folder already holds | A-TELEM.006, A-TELEM.007, A-TELEM.011 | The game shows nothing of the files; a person or a program of the developer reads them outside the game |
| The bridge and the headless server program write a crash report from the panic hook, into the folder `crash` of the user data folder or of the current folder, with five keys, and to the standard error output when no file can be written | A-TELEM.010, A-TELEM.011, A-TELEM.012 | The game shows no part of a crash report; the crash notice shows only the count of reports and the folder (Q-A6-002) |
| A file that the crash notice counted moves into a folder of its own, in the order of the names, under its name, or with a number after a hyphen where that folder holds the name | A-TELEM.014 | The game shows nothing of the folder `user://crash/shown/`; the notice of the next start counts only the files that it did not show |

## 12. Change history

- Version 1, 2026-12-10: first version, task `PP4-02a`.
