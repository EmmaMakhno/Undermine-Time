# `PP2-03` — Review

## Round 1

The review agent of round 1 repeated every command of `docs/measurements/PP2-03.md` on 2026-12-10 on this machine, at commit `bf70f72` of the prototype and the report. It read the goal part of `docs/tasks/PP2-03.md`, the report and the code in `prototypes/PP2-03/`. It did not read the Result section of the task file.

### How the commands were repeated

- `flock /home/user/measure.lock cargo test --release --locked` in `prototypes/PP2-03/`: 4 tests of the library and 9 tests of `tests/rules.rs` pass.
- `sh measure.sh 3`, `sh measure.sh 4` and `sh measure.sh 5` in `prototypes/PP2-03/`, one after the other. `measure.sh` takes the lock `/home/user/measure.lock` itself for each of its three steps (`cargo build --release --locked`, the run in mode keep-old, the run in mode no-old), so it was not wrapped in a second `flock`. The three runs took 35 min 35 s, 33 min 19 s and 32 min 56 s (16:45:15 to 18:27:05 UTC).
- `python3 tables.py results 3 4 5` and `python3 summarize.py results 3 4 5` printed the tables from the new files. The aggregates of the report that `tables.py` does not print (restore and replay over all depths, time of one replayed tick, largest restore) were computed from the `probe` and `rewind` lines of the same files.
- The new result files were compared with the committed files line by line, leaving out the lines and fields that are timings or process memory (`*_ms=`, `wall_*`, `rss_MiB`, `peak_rss_MiB`, the line `steps`). All other lines are the same in all 6 files. After the comparison the committed files were restored with `git checkout -- prototypes/PP2-03/results`, so this review changes no file of the prototype.
- `python3 tables.py results 3 4 5` and `python3 tables.py results 1 2` were also run on the committed files: every one of the 92 table rows of the section "Tables of runs 3 to 5" of the report is printed exactly so.
- `lscpu`, `nproc`, `free -h`, `/etc/os-release` and `rustc --version` were run for the machine description.

Rule for a difference: a deterministic value (a count, a size counted by the program, a volume, a hash comparison, a pass or fail) differs at all; a timing or a process memory differs by more than 15% from the reported value, or its pass or fail against the thresholds of `RT-03` changes.

### Machine

| Item | Report (runs 3 to 5) | Review | Same or different |
|---|---|---|---|
| Processor | Intel(R) Xeon(R) Processor @ 2.10GHz; L2 8 MiB (4 instances), L3 260 MiB | Intel(R) Xeon(R) Processor @ 2.30GHz; L2 8 MiB (4 instances), L3 504 MiB (`lscpu`) | different |
| Cores | 4, 1 thread per core | `nproc`: 4; `lscpu`: 1 thread per core | same |
| Memory | 15 GiB | `free -h`: total 15Gi | same |
| Operating system | Ubuntu 24.04.5 LTS, Linux 6.18.44 x86_64 | Ubuntu 24.04.5 LTS, kernel 6.18.44-fc-v1478 | same |
| Rust | rustc 1.97.0 (2d8144b78 2026-07-07) | same | same |

The review ran on another processor than runs 3 to 5: the processor that `docs/measurements/PP2-01.md` and `PP2-02.md` name. Every timing of the review is 35% to 50% below the value of runs 3 to 5; no pass or fail changed. The review's timings lie within 10% of runs 1 and 2 of the report (mean tick, keep-old: review 3.081 ms, runs 1 and 2 3.389 ms; restore and replay of 199 ticks over all depths: review 735 ms, runs 1 and 2 806 ms). This supports the report's statement that runs 1 and 2 ran on a faster processor than runs 3 to 5. Differences 1 to 6 are timing differences under the rule above; their cause is the processor, not an error of the program.

### Values of the table "Values beside their thresholds"

| Value | Reported (runs 3 to 5) | Review (runs 3 to 5) | Same or different |
|---|---|---|---|
| Highest process memory (`VmHWM`), keep-old | 324.7 MiB (323.6 to 325.2), pass | 323.5 MiB (323.5 to 323.5), pass | same (−0.4%) |
| Highest process memory (`VmHWM`), no-old | 292.4 MiB (292.1 to 292.5), pass | 292.0 MiB (291.8 to 292.1), pass | same (−0.1%) |
| Restore, depth 10 s to 600 s, largest single value | 71.0 ms in the probes; 168.4 ms in the scripted rewinds; pass | 54.4 ms in the probes; 85.4 ms in the scripted rewinds; pass | different (−23%, −49%), difference 1 |
| Restore, depth 1,200 s to 4,800 s, largest single value | 71.4 ms, pass | 45.1 ms, pass | different (−37%), difference 2 |
| Restore and replay of 199 ticks, depth 10 s to 600 s | 1,227 ms mean (969 to 1,980; 180 values), fail | 774 ms mean (617 to 1,156; 180 values), fail | different (−37%), difference 3 |
| Restore and replay of 199 ticks, depth 1,200 s to 4,800 s | 1,201 ms mean (767 to 1,830; 180 values), pass | 696 ms mean (542 to 1,112; 180 values), pass | different (−42%), difference 4 |
| One replayed tick (mean over 199 ticks) | 5.93 ms (3.81 to 9.62), pass | 3.56 ms (2.66 to 5.74), pass | different (−40%), difference 5 |
| Restore and replay of 199 ticks, all depths | 1,214 ms (767 to 1,980; 360 values) | 735 ms (542 to 1,156; 360 values) | different (−39%), part of difference 4 |

### Tables of runs 3 to 5

Every value that the program counts is the same in every run of the review and in the report: `state_MiB` 37.1, `of_which_map_states_MiB` 32.0, `full_snapshot_MiB` 37.1, `diffs_new_MiB` 106.2, `diffs_old_MiB` 46.6 (keep-old) and 0.0 (no-old), `shadow_MiB` 37.1, `command_log_MiB` 4.0, `commands` 129,600, `discarded_MiB` 2.5, `sum_MiB` 270.7 and 224.0, 481 snapshots, `computed_ticks` 312,676, the 8 scripted rewinds (player, from tick, to tick, snapshot, 137 or 77 replayed ticks), every `diff_part` line, `diffs_newest_60_new_MiB=13.0`, and the line `volumes` (soil 786,432 at start and end, 239,691 dug, 239,652 put down, 3,423 rock mined, water 32,248 at start and 131,091 at end, 98,843 from the springs, 320 things digging). `probe_state_unchanged=true` in all 6 runs. Same.

| Value (mean of runs 3 to 5) | Reported | Review | Same or different |
|---|---|---|---|
| `rss_MiB` at the end, keep-old / no-old | 324.7 / 258.2 | 323.5 / 258.1 | same |
| `mean_tick_ms`, keep-old / no-old | 5.157 / 5.179 | 3.081 / 3.079 | different (−40%), difference 6 |
| `max_tick_ms`, keep-old / no-old | 38.110 / 40.563 | 35.023 / 30.736 | same (−8%) / different (−24%), difference 6 |
| `mean_save_ms`, keep-old / no-old | 9.657 / 9.432 | 6.338 / 6.150 | different (−34%, −35%), difference 6 |
| step `sight`, keep-old | 4.211 | 2.599 | different (−38%), difference 6 |
| step `water_and_soil`, keep-old | 0.872 | 0.434 | different (−50%), difference 6 |
| `wall_match_s`, keep-old | 1,612.5 s | 963.5 s | different (−40%), difference 6 |
| One run of `measure.sh` | about 56 minutes | 33 to 36 minutes | different, difference 6 |
| Probe restore, depth 10 s backward / 4,800 s forward | 11.0 / 10.9 ms | 8.6 / 8.4 ms | different (−22%, −23%), difference 6 |
| Scripted rewind of player 0, restore keep-old / no-old | 35.2 / 111.3 ms | 21.7 / 59.9 ms | different (−38%, −46%), difference 6 |

### Extra data, not merged

Branch `origin/checkpoint/prototype-tasks-main`, commit `f273cad`, holds result files of runs 3 and 4 that an earlier review agent wrote before it was stopped (`no-old-4.txt` ends after 14 lines). They were read with `git show f273cad:<path>` and are not part of this review's values. Their counted values and volumes are the same as in the report. Mean tick: 4.941 ms (keep-old-3), 4.607 ms (keep-old-4), 5.341 ms (no-old-3); restore and replay of 199 ticks over all depths: 1,140 ms (825 to 1,801; 200 values); highest process memory 323.6 MiB (keep-old) and 292.3 to 292.4 MiB (no-old). These timings lie near runs 3 to 5 of the report, so they were probably measured on the processor of 2.10 GHz; the files do not record the processor.

### Statements without a command

- "The match uses less than one tenth of the limit": 324.7 / 4,096 = 7.9%. Pass.
- 1,400 things: 8 × (150 workers + 25 units); 150 + 25 × 6 = 300 = `population.player.target`. Pass.
- 129,600 commands: per player one dig order every 40 ticks and one move order every 20 ticks over 216,000 ticks, 16,200 × 8. Pass.
- Map states 32.0 MiB: 8 players × 8 tables × 512 × 512 columns × 2 bytes. Pass.
- 312,000 computed ticks: the line `ticks` gives `computed=312000 replayed=676`; the 676 replayed ticks (137 + 7 × 77) come on top. Pass.
- Rewind chain: 150,077 − 7 × 12,000 = 66,077; 84,000 ticks are 70 minutes. Pass.
- Water: 32,248 + 98,843 = 131,091. Soil: 786,432 = 512 × 512 × 3. Pass.
- 199 ticks as the longest replay: §19.5 "A rewind replays at most 10 s of game time", snapshots 200 ticks apart. Pass.
- §19.5 states that the server computes the replayed ticks at the speed of play, one tick in the real time of one tick, and that a server without clients computes them without waiting. The report quotes this correctly. Pass.
- §19.4 speed requirement 20 times real time = 2.5 ms per tick. Pass.
- Thresholds 4 GB, 0.5 s and 3 s are those of `RT-03` in `PLAN.md` Part 3. Pass.
- Parameter values read from `spec/params.toml` (`map.size.side_max` 512, `terrain.level.min` −7 and `terrain.level.max` 7, `match.player.count_max` 8, `population.player.target` 300, `unit.size.soldiers_max` 6, `snapshot.save.interval` 10 s, `snapshot.keep.window_time` 10 minutes, `rewind.player.allowance_time` 10 minutes, `sim.slow_update.interval` 4) agree with the report. `excavation.soil.cube_time` has no value; the report names question `PP2-03-Q2`. Pass.
- The identifiers `PP2-03-Q1` and `PP2-03-Q2` occur in `docs/tasks/PP2-03.md`. Pass.
- Integers only: no `f32`, `f64`, `HashMap` or `HashSet` in the code of the rules; `f64` only in `src/run.rs` for printing. Pass.
- Rule identifiers: the code and the tests cite 35 identifiers (`F-FIX.001`, `.002`, `.004`, `.005`, `.007`, `.009`, `.014`, `.018`, `.019`, `.020`; `F-SNAP.001`, `.002`, `.003`, `.005`, `.006`, `.007`, `.009`, `.010`, `.011`, `.012`, `.013`, `.014`, `.015`, `.016`, `.018`, `.019`, `.023`; `F-STATE.004`, `.010`; `F-TICK.003`, `.005`, `.008`, `.009`, `.025`, `.028`). Every one is in `spec/index.md` with the state "active". Pass. The pruning of `Store::prune` agrees with F-SNAP.007, and the order of a rewind (F-SNAP.010, F-SNAP.018, F-SNAP.011, F-SNAP.012, F-SNAP.013, F-SNAP.019, F-SNAP.014) agrees with F-SNAP.009.
- Automated build machine: marked "not measured" with the reason. Pass.

### Differences

1. Largest restore at depth 10 s to 600 s. The report says 71.0 ms in the probes and 168.4 ms in the scripted rewinds (mode no-old, player 0). The review found 54.4 ms (−23%) and 85.4 ms (−49%; mode no-old, player 1). Pass in both. Command: `sh measure.sh 3`, `sh measure.sh 4`, `sh measure.sh 5`. Cause: another processor (section "Machine"). What must change: the report states that its timings hold for the processor of 2.10 GHz and that the processor of 2.30 GHz gives values 35% to 50% lower, with the review's values or new runs on both processors; or the runs are repeated and the report gives the processor of each run.
2. Largest restore at depth 1,200 s to 4,800 s. The report says 71.4 ms. The review found 45.1 ms (−37%). Pass in both. Command and cause as in difference 1. What must change: as in difference 1.
3. Restore and replay of 199 ticks without waiting, depth 10 s to 600 s. The report says 1,227 ms mean (969 to 1,980 ms). The review found 774 ms mean (617 to 1,156 ms), −37%. Fail against 0.5 s in both. Command and cause as in difference 1. What must change: as in difference 1.
4. Restore and replay of 199 ticks without waiting, depth 1,200 s to 4,800 s. The report says 1,201 ms mean (767 to 1,830 ms); over all depths 1,214 ms (767 to 1,980 ms). The review found 696 ms (542 to 1,112 ms), −42%; over all depths 735 ms (542 to 1,156 ms), −39%. Pass against 3 s in both. Command and cause as in difference 1. What must change: as in difference 1.
5. One replayed tick. The report says 5.93 ms mean (3.81 to 9.62 ms). The review found 3.56 ms (2.66 to 5.74 ms), −40%. Pass against 50 ms in both. Command and cause as in difference 1. What must change: as in difference 1.
6. Timings of the tables of runs 3 to 5 and of the summary. Every timing cell of the tables differs by more than 15%, except `max_tick_ms` of keep-old (−8%); the largest are listed in the table "Tables of runs 3 to 5" above (mean tick 5.157 against 3.081 ms, sight 4.211 against 2.599 ms, `wall_match_s` 1,612.5 against 963.5 s, one run of `measure.sh` about 56 against 33 to 36 minutes). Command and cause as in difference 1. What must change: as in difference 1; the sentences "about 27 minutes" and "about 56 minutes" name the processor.
7. Highest process memory of runs 1 and 2. The table "Runs 1 and 2" says "325.2 MiB and 320.4 MiB in the two runs" (keep-old). Both files `results/keep-old-1.txt` and `results/keep-old-2.txt` give `peak_rss_MiB=325.2` at the end and after the probes; `python3 tables.py results 1 2` prints 325.2 (325.2 to 325.2). 320.4 MiB is the `peak_rss_MiB` of both files at the memory lines written after the chain of rewinds (ticks 72,000 and 144,000 of the second pass), not the highest value of the run. Found by reading the files; command `python3 tables.py results 1 2`. What must change: the cell says 325.2 MiB in both runs.
8. Tick of the first scripted rewind. The report says "At tick 72,137 (40 minutes)". Tick 72,137 is 3,606.85 s of game time: 60 minutes and 7 s (`match_ticks / 3 + 137` in `src/run.rs`). Found by reading the code and the result files. What must change: "(60 minutes)" or "(about 1 hour)".
9. Changed entries of a difference snapshot. The report says "The changes of the terrain (about 300 entries of each of `solid`, `soil`, `water`) and of the "last" tables (about 330 each) are small." The lines `diff_part` of every result file give `terrain.solid` 300, `terrain.soil` 303, `terrain.water` 232; `fog.last_soil` 327, `fog.last_solid` 331, `fog.last_water` 178, `fog.last_ore` 0, `fog.last_crystal` 0, and no line for `fog.last_structure` (no change). Found by reading the result files. What must change: the sentence gives these counts, or says that only `last_soil` and `last_solid` change by about 330 entries.
10. Water of the springs. The report says "Each player has ... one spring that adds 2 cubes of water per second" and "The springs add water for the whole match". At 2 cubes per second, 8 springs over 10,800 s of game time add 172,800 cubes; the files give `spring_water=98843`, 57% of that. In `src/water.rs` a spring adds water only while its body of water has a dry open cube below the level above the spring cube, and `src/state.rs` caps the inflow that waits at one cube (`s.acc.min(one)`), so a spring whose lake has filled up to its level stops. The load of water flow on the server is therefore smaller than the report says. Found by reading the code and the result files. What must change: the report states the inflow that the springs reached (98,843 cubes, 57% of the nominal inflow) and the reason, or the script places the springs so that they flow for the whole match.
11. Sight without blocking. `State::sight` in `src/state.rs` says: "The test of blocking by higher ground between observer and cell is not part of the prototype." §10.6 (Blocking) requires that terrain and structures that rise above the straight line between observer and target block sight; §10.6 also gives an underground observer sight through open space only. The report says "Each tick the server computes what every thing sees" and does not state the simplification. Sight is the largest step of a tick (4.211 of 5.157 ms) and therefore of a replayed tick, and the `visible` tables make 81.9 of the 106.2 MiB of the difference snapshots. A blocking test adds time to every sight step; it also makes fewer cells visible, which can make the `visible` part of the snapshots smaller. Found by reading the code; no command. What must change: the report states the simplification and its probable effect on the time of a tick, the replay and the size of the snapshots; or the prototype adds the blocking test of §10.6.
12. Values of the script typed in the code. The report says "The prototype reads every rule value from `spec/params.toml` and the values of the script from `prototypes/PP2-03/proto.toml`." Many values of the script are typed in the code and are not in `proto.toml`: in `src/server.rs` the dig region (spread 30 cells, width and height 2 to 4, depth 1 to 3), 12 buildings of 3 × 3 cells, 2 levels high, the starting points `BASES`, the move targets (radius 40 around the map centre in one order of 4, 50 around the base otherwise), the spring position (12 cells from the base), three levels of soil, ore in 1 of 50 and crystal in 1 of 400 stone cubes, the noise grids 32 and 8; in `src/run.rs` the ticks of the rewinds (`match_ticks / 3 + 137`, `match_ticks * 25 / 36 + 77`), the probe depths 10 to 4,800 s and the 60 newest snapshots; in `src/state.rs` the two lowest levels that are never dug. Found by reading the code. What must change: the sentence of the report names the values that are typed in the code, or these values move to `proto.toml` (CLAUDE.md rule 5).
13. Encoding of the owner's result files. The section "The owner's PC" gives `.\target\release\pp2-03-rewind.exe > results\keep-old-owner-1.txt` in PowerShell. In Windows PowerShell 5.1, the PowerShell that Windows 10 and 11 install, the operator `>` writes UTF-16 LE (unverified against a primary source in this review; the report of `PP2-02` uses `Out-File -Encoding utf8` for the same purpose). `tables.py` opens the files with the default encoding and keeps only files that contain the text `wall_total_s=`; a UTF-16 file contains it with a zero byte after each character, so `tables.py` leaves the owner's files out and prints empty tables. Found by reading the code; no command on Windows. What must change: the commands write UTF-8 (for example `| Out-File -Encoding utf8 results\keep-old-owner-1.txt`), or `tables.py` and `summarize.py` read UTF-16 files too.
14. Rust on the owner's PC. The report says "`tools/setup.sh` of `PP0-03` has installed Rust". `tools/setup.sh` "prepares a fresh Linux x86_64 session machine" (its header) and does not run on the owner's Windows PC. The commands also record no description of the owner's processor and memory, which the report of `PP2-02` collects with `Get-CimInstance`. Found by reading `tools/setup.sh`. What must change: the section says that the owner installs Rust with `rustup` (the folder's `rust-toolchain.toml` selects 1.97.0) and adds the commands that record the processor and the memory.
15. Tests without a rule identifier. CLAUDE.md rule 4 requires every test to cite the rule identifier. In `tests/rules.rs` the test `probe_leaves_the_match_unchanged` cites no rule and no section; `same_commands_same_state_section_19_4`, `volumes_are_kept_across_rewinds_section_7_1` and `map_state_section_10_6` cite only a GDD section. Found by reading the code. What must change: each test cites the identifier of the rule it checks (for example F-TICK.008 or F-SNAP.016), or its comment states that it checks the measurement only and no rule.

Differences: 15

## Dispositions of round 1

The correction session (`pp2-03-fix1`, 2026-12-10) gave every difference of round 1 a disposition. No measured number was changed and no run was repeated: differences 1 to 6 are timings that differ because the machine ran with another processor, and the other differences need no new data.

1. Not a defect of the measurement; report corrected. The time differs because the review ran with the processor of 2.30 GHz and runs 3 to 5 with the processor of 2.10 GHz. The report now names the processor in its summary, adds the review's machine to the table "Machines", and adds a section "Timings on the processor of 2.30 GHz" that gives the review's values beside runs 3 to 5 (here 54.4 ms and 85.4 ms against 71.0 ms and 168.4 ms) and states that every time is 35% to 50% lower and no pass or fail changes.
2. Not a defect of the measurement; report corrected as in 1: 45.1 ms against 71.4 ms in the new section.
3. Not a defect of the measurement; report corrected as in 1: 774 ms (617 to 1,156) against 1,227 ms (969 to 1,980); the new section states that the value fails 0.5 s on both processors, so the answer of `PP2-03-Q1` does not depend on the processor.
4. Not a defect of the measurement; report corrected as in 1: 696 ms (542 to 1,112) and over all depths 735 ms (542 to 1,156) in the new section.
5. Not a defect of the measurement; report corrected as in 1: 3.56 ms (2.66 to 5.74) against 5.93 ms in the new section.
6. Not a defect of the measurement; report corrected as in 1: the new section lists the mean tick, largest tick, save, steps `sight` and `water_and_soil`, `wall_match_s` and the time of one run of `measure.sh` on both processors. The sentences "about 27 minutes" and "about 56 minutes" and the time of an owner's run now name the processor of 2.10 GHz, and the summary gives 963.5 s and 33 to 36 minutes for the processor of 2.30 GHz. The section "Machines" states that the session does not choose the processor and that runs 1 and 2 probably ran on the processor of 2.30 GHz.
7. Corrected. The table "Runs 1 and 2" says "325.2 MiB in both runs"; `results/keep-old-1.txt` and `keep-old-2.txt` give `peak_rss_MiB=325.2` at the end.
8. Corrected. The report says "At tick 72,137 (60 minutes and 7 s of game time)".
9. Corrected. The sentence gives the counts of the `diff_part` lines: `solid` 300, `soil` 303, `water` 232; `last_soil` 327, `last_solid` 331, `last_water` 178, `last_ore` and `last_crystal` 0, and no line for `last_structure`, which never changes.
10. Corrected in the report. The map item now gives the inflow as the nominal inflow (`proto.spring.inflow`), and the water item states when a spring adds water, the cap of one waiting cube, the inflow reached (98,843 cubes, 57% of the 172,800 cubes of 8 springs at 2 cubes per second over 10,800 s), that the program counts only the sum of all springs, and that the water step therefore carries less inflow than a spring that never stops would give. The script was not changed, because the change would need new runs of about 56 minutes each and the water step takes 0.872 of 5.157 ms.
11. Corrected in the report. A new item "Sight without blocking" of the section "What is measured" states the simplification against §10.6 and its probable effects: more time for each sight step and therefore for a tick and a replayed tick; fewer visible cells and therefore possibly a smaller `visible` part of the snapshots (81.9 of 106.2 MiB); little change to a restore; the margins (memory more than 12 times, one replayed tick more than 5 times under reading A of `PP2-03-Q1`). The amount of the added time is stated as not measured. The observation "Sight takes most of a tick" names the missing test. The prototype did not add the test, because that is a new measurement and not a correction of this one.
12. Corrected in the report. The sentence now names the values that `proto.toml` holds and lists the values typed in `src/server.rs`, `src/run.rs` and `src/state.rs` (the list of the review, and the places and hit points of the things at the start). It states that they are values of the scripted match, not rules of the game. They were not moved to `proto.toml`, because moving them changes no result and would need new runs to show that the results stay the same.
13. Corrected in the report and the code. The owner's commands write with `| Out-File -Encoding utf8`. `tables.py` and `summarize.py` now read every result file through `read_lines`, which decodes UTF-16 (with or without a byte order mark) and UTF-8 (with or without a byte order mark). Checked: both scripts print the same text as before for `results 3 4 5`, and `tables.py` read a copy of `keep-old-3.txt` written as UTF-16 with CR LF line ends and a copy of `no-old-3.txt` written as UTF-8 with a byte order mark and printed their tables.
14. Corrected in the report. The section "The owner's PC" says that `tools/setup.sh` does not run on Windows, that the owner installs Rust with `rustup` and that `rust-toolchain.toml` selects 1.97.0; it adds `git pull`, `cd prototypes\PP2-03` and two `Get-CimInstance` commands that write the processor (name, cores, logical processors, clock) and the memory to `results\owner-pc-machine.txt`.
15. Corrected in the code. In `tests/rules.rs` the test of same commands is `same_commands_same_state_f_tick_031` and cites F-TICK.031; the probe test is `probe_leaves_the_match_unchanged_measurement_only` and its comment says that it checks the measurement only, no rule; the volume test is `volumes_are_kept_across_rewinds_section_7_1_f_snap_016` and the map state test is `map_state_section_10_6_f_state_004`, and their comments state that `spec/` has no rule file that cites §7.1 or §10.6 yet, so they cite the GDD section with F-SNAP.016 or F-STATE.004 (x). `flock /home/user/measure.lock cargo test --release --locked` after the change: 4 tests of the library and 9 tests of `tests/rules.rs` pass.

## Round 2

The review agent of round 2 checked the correction of round 1 on 2026-12-10 on this machine, at commit `ac58d5f` of `main` (the correction is commit `e0bd408`). It read the goal part of `docs/tasks/PP2-03.md`, the report `docs/measurements/PP2-03.md`, round 1 and its dispositions above, the change of `e0bd408` (`git show e0bd408`) and the code in `prototypes/PP2-03/`. It did not read the Result section of the task file or the reasoning of an earlier agent.

### How the commands were repeated

- `flock /home/user/measure.lock cargo test --release --locked` in `prototypes/PP2-03/`: 4 tests of the library and 9 tests of `tests/rules.rs` pass.
- `python3 tables.py results 3 4 5`, `python3 summarize.py results 3 4 5` and `python3 tables.py results 1 2` on the committed result files print the same text as the scripts of the commit before the correction (`git show e0bd408~1:prototypes/PP2-03/tables.py` and `summarize.py`, compared with `diff`). Every one of the 100 table lines that `tables.py results 3 4 5` prints occurs in the report.
- Reading of UTF-16 and of a byte order mark: copies of `keep-old-3.txt` and `no-old-3.txt` written as UTF-16 with a byte order mark and CR LF line ends, as UTF-8 with a byte order mark, and copies of `keep-old-4.txt` and `no-old-4.txt` written as UTF-16 LE without a byte order mark, were read by `tables.py` and `summarize.py` in a scratch directory. Each printed the same tables as the plain UTF-8 copy of the same run; only the file names in the headings differ.
- `sh measure.sh 6` in `prototypes/PP2-03/`, from 22:40:38 to 23:17:17 UTC (36 min 39 s). `measure.sh` takes the lock for each of its three steps. The result files `results/keep-old-6.txt` and `results/no-old-6.txt` were compared and then deleted; `git status` shows no change under `prototypes/`.
- In both files of run 6 every field that is not a timing or a process memory (all fields except `*_ms=`, `wall_*`, `rss_MiB`, `peak_rss_MiB` and the line `steps`) was compared field by field with runs 3, 4 and 5: all 115 lines (keep-old) and 75 lines (no-old) are the same.
- `lscpu`, `nproc` and `free -h` for the machine.

Rule for a difference, as in round 1: a deterministic value differs at all; a timing or a process memory differs by more than 15% from the value of the same processor, or its pass or fail against the thresholds of `RT-03` changes. The values of the same processor are the column "Processor of 2.30 GHz (review round 1)" of the report.

### Machine

| Item | Report, section "Timings on the processor of 2.30 GHz" | Review round 2 | Same or different |
|---|---|---|---|
| Processor | Intel(R) Xeon(R) Processor @ 2.30GHz; L2 8 MiB (4 instances), L3 504 MiB | same (`lscpu`) | same |
| Cores | 4, 1 thread per core | `nproc`: 4 | same |
| Memory | 15 GiB | `free -h`: total 15Gi | same |

### Dispositions of round 1

| Difference | Disposition | Closed by the change of `e0bd408` |
|---|---|---|
| 1 to 6 (timings of another processor) | The report names the processor of every time, adds the review's machine and the section "Timings on the processor of 2.30 GHz" | Yes. Every number of the new section equals the value of round 1 (54.4, 85.4, 45.1, 774 (617 to 1,156), 696 (542 to 1,112), 735 (542 to 1,156), 3.56 (2.66 to 5.74), 3.081 / 3.079, 35.023 / 30.736, 6.338 / 6.150, 2.599, 0.434, 963.5 s, 33 to 36 minutes, 323.5 and 292.0 MiB). The sentence "35% to 50% lower" that came with it is new difference 1. |
| 7 | "325.2 MiB in both runs" | Yes: `tables.py results 1 2` prints 325.2 (325.2 to 325.2). |
| 8 | "60 minutes and 7 s of game time" | Yes: 72,137 ticks × 50 ms = 3,606.85 s. |
| 9 | Counts of the `diff_part` lines | Yes for `solid`, `soil`, `water`, `last_soil`, `last_solid`, `last_water` (300, 303, 232, 327, 331, 178 in the result files). The added words on `last_ore`, `last_crystal` and `last_structure` are new difference 2. |
| 10 | Inflow reached by the springs | Yes: 98,843 / 172,800 = 57.2%; the code (`src/water.rs`, `src/state.rs`) and the line `volumes` agree. |
| 11 | Item "Sight without blocking" | Yes. The margins agree: 4,096 / 324.7 = 12.6; 50 / 9.62 = 5.2; 81.9 of 106.2 MiB is the line `diff_part fog.visible`. |
| 12 | List of the values typed in the code | Yes. Checked in `src/server.rs`: `BASES` (2, 5 or 8 tenths), noise grids 32 and 8 with heights 6 and 2, ore 1 of 50 and crystal 1 of 400, 12 buildings 3 × 3 × 2, hit points 100 per worker and 100 × `soldiers_max` per unit, spring 12 cells from the base, dig spread 30, move radii 40 and 50. |
| 13 | `Out-File -Encoding utf8`; `read_lines` in both scripts | Yes: checked as described above. |
| 14 | `rustup`, `rust-toolchain.toml`, `Get-CimInstance` | Yes. |
| 15 | Rule identifiers of the tests | Yes. F-TICK.031 (`spec/F1-numbers-time-jobs.md`: same state and same commands give the same state after every tick), F-SNAP.016 and F-STATE.004 (x) are in `spec/index.md` with the state "active"; `spec/index.md` lists no rule with the origin §7.1 or §10.6. |

### Run 6 beside the values of the same processor

| Value | Report, processor of 2.30 GHz (review round 1, mean of 3 runs) | Run 6 | Same or different |
|---|---|---|---|
| Highest process memory, keep-old / no-old | 323.5 / 292.0 MiB | 325.1 / 291.9 MiB, pass | same |
| Restore, depth 10 s to 600 s, largest single value | 54.4 ms in the probes; 85.4 ms in the scripted rewinds | 48.9 ms in the probes (−10%); 62.8 ms in the scripted rewinds (−26%; mode no-old, player 1), pass | probes same; scripted rewinds different, difference 4 |
| Restore, depth 1,200 s to 4,800 s, largest single value | 45.1 ms | 43.5 ms (−4%), pass | same |
| Restore and replay of 199 ticks, depth 10 s to 600 s | 774 ms (617 to 1,156) | 792 ms (703 to 1,048; 60 values; +2%), fail | same |
| Restore and replay of 199 ticks, depth 1,200 s to 4,800 s | 696 ms (542 to 1,112) | 723 ms (575 to 941; 60 values; +4%), pass | same |
| Restore and replay of 199 ticks, all depths | 735 ms (542 to 1,156) | 758 ms (575 to 1,048; 120 values; +3%) | same |
| One replayed tick | 3.56 ms (2.66 to 5.74) | 3.67 ms (2.84 to 5.05; +3%), pass | same |
| Mean tick, keep-old / no-old | 3.081 / 3.079 ms | 3.254 / 3.387 ms (+6%, +10%) | same |
| Largest tick, keep-old / no-old | 35.023 / 30.736 ms | 27.268 / 26.371 ms (−22%, −14%) | keep-old different, difference 3; no-old same |
| Mean save, keep-old / no-old | 6.338 / 6.150 ms | 6.585 / 6.574 ms (+4%, +7%) | same |
| Step `sight`, keep-old | 2.599 ms | 2.689 ms (+3%) | same |
| Step `water_and_soil`, keep-old | 0.434 ms | 0.516 ms (+19%) | different, difference 5 |
| `wall_match_s`, keep-old | 963.5 s | 1,017.9 s (+6%) | same |
| One run of `measure.sh` | 33 to 36 minutes | 36 min 39 s (+2% above the largest) | same |
| Probe restore, depth 10 s backward / 4,800 s forward, keep-old | 8.6 / 8.4 ms | 9.1 / 9.6 ms (+6%, +14%) | same |
| Scripted rewind of player 0, restore keep-old / no-old | 21.7 / 59.9 ms | 21.5 / 58.0 ms | same |

No pass or fail changed. Every count, size and volume of run 6 equals runs 3 to 5. Differences 3 to 5 are single largest values or one step, and lie within the spread that runs 1 and 2 of the report show (`python3 tables.py results 1 2`: largest tick keep-old 36.989 to 59.182 ms; step `water_and_soil` keep-old 0.578 to 0.595 ms; largest restore of a scripted rewind, mode no-old, 76.7 ms); the report says that runs 1 and 2 probably ran on the processor of 2.30 GHz.

### Differences

1. "Every time is 35% to 50% lower." The report says in its summary ("on it every time is 35% to 50% lower") and in the section "Timings on the processor of 2.30 GHz" ("The times were 35% to 50% lower"); the line of `PP2-03` in `STATUS.md` repeats it. The table of that section gives the largest tick 38.110 against 35.023 ms (keep-old, 8% lower) and 40.563 against 30.736 ms (no-old, 24% lower), the largest probe restore at 10 s to 600 s 71.0 against 54.4 ms (23% lower), and the mean save 9.657 against 6.338 ms (34% lower); round 1 also gives the probe restores 11.0 against 8.6 ms and 10.9 against 8.4 ms (22% and 23% lower). The statement came from the section "Machine" of round 1, which its own difference 6 contradicts. Found by computing the ratios from the report's table. Proposed disposition: the sentences say "most times are 35% to 50% lower; the largest tick and the largest restore of a probe are 8% to 24% lower", or give the range 8% to 50%; the line of `STATUS.md` is changed the same way.
2. Changed entries of `last_ore`, `last_crystal` and `last_structure`. The report says "0 of `last_ore` and `last_crystal`, and none of `last_structure` (it has no `diff_part` line, because it never changes)". `entries_per_snapshot` is the whole-number quotient of all entries and the 480 snapshots (`entries / n` in `diff_breakdown`, `src/run.rs`), and `Store::save` in `src/snap.rs` stores a table difference only when it holds at least one entry. A `diff_part` line therefore exists only for a table that changed in at least one kept snapshot: `last_ore` and `last_crystal` changed, fewer than 480 entries in all. The missing line of `last_structure` shows that it did not change in the 480 kept snapshots (the last 80 minutes), not that it never changes. Found by reading the code and the result files. Proposed disposition: the sentence says "fewer than one entry per snapshot on average of `last_ore` and `last_crystal`, and none of `last_structure` in the 480 kept snapshots".
3. Largest tick, keep-old. Report (processor of 2.30 GHz): 35.023 ms. Run 6: 27.268 ms, −22%. Command: `sh measure.sh 6`. Cause: spread of a single largest value (runs 1 and 2: 36.989 to 59.182 ms). Proposed disposition: the report states that the largest tick varies between runs on one processor by more than 15% (runs 1 and 2, review round 1 and this run: 27.3 to 59.2 ms on the processor of 2.30 GHz); no new run.
4. Largest restore of the scripted rewinds at 600 s. Report (processor of 2.30 GHz): 85.4 ms. Run 6: 62.8 ms (mode no-old, player 1), −26%. Pass in both. Command: `sh measure.sh 6`. Cause: spread of a single largest value (runs 1 and 2: 76.7 ms). Proposed disposition: as in difference 3; the report states the spread of the largest restore (62.8 to 85.4 ms on the processor of 2.30 GHz).
5. Step `water_and_soil`, keep-old. Report (processor of 2.30 GHz): 0.434 ms. Run 6: 0.516 ms, +19% (mode no-old: 0.590 ms). Command: `sh measure.sh 6`. Cause: spread between runs (runs 1 and 2: 0.578 to 0.595 ms). The time is 0.5 ms of a mean tick of 3.3 ms and changes no pass or fail. Proposed disposition: the report gives the step as a range on the processor of 2.30 GHz (0.434 to 0.595 ms) or states that it varies by about 35% between runs.

This was the last review round allowed. Differences 3 to 5 need no new run and no change of the program; differences 1 and 2 are sentences of the report.

Differences: 5

## Dispositions of round 2

The correction session (`pp2-03-fix2`, 2026-12-11) applied the proposed disposition of every difference of round 2. No measured number of runs 1 to 5 was changed and no run was made. There is no round 3: the owner limits a task to two review rounds.

1. Corrected. The report (summary and section "Timings on the processor of 2.30 GHz"), the Result section of the task file and the line of `STATUS.md` no longer say "every time is 35% to 50% lower". They state the range of each value group from the report's table: mean times 34% to 50% lower (mean save 34% and 35%, the other means 36% to 50%); largest single values 8% to 49% lower (largest tick 8% and 24%, largest restore of a probe 23% and 37%, largest restore of a scripted rewind 49%).
2. Corrected. The sentence of the section "Size of one snapshot and of the store" says that 0 entries per snapshot of `last_ore` and `last_crystal` is the whole-number quotient of all entries and the 480 kept snapshots and means fewer than one changed entry per snapshot on average, not none, and that `last_structure` has no `diff_part` line because it did not change in the 480 kept snapshots of these runs (the last 80 minutes), not because it never changes.
3. Corrected in the report. The new section "Run 6: one more single run on the processor of 2.30 GHz" gives every value of run 6 beside review round 1, including the largest tick of keep-old 27.268 ms against 35.023 ms (−22%), and the table "Spread of single runs" gives the range 27.3 to 59.2 ms over runs 1 and 2, review round 1 and run 6.
4. Corrected in the report as in 3: largest restore of a scripted rewind 62.8 ms in run 6 against 85.4 ms (−26%); range 62.8 to 85.4 ms; pass in every run.
5. Corrected in the report as in 3: step `water_and_soil` of keep-old 0.516 ms in run 6 against 0.434 ms (+19%); range 0.434 to 0.595 ms, the largest 37% above the smallest; no pass or fail depends on it.
