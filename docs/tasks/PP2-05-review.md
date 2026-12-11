# `PP2-05` — Review

## Round 1

The review agent of round 1 repeated every command of `docs/measurements/PP2-05.md` on 2026-12-10 and 2026-12-11 on the same machine, at the commit of the prototype and the report on `main` of 2026-12-10 22:40 UTC. It read the goal part of `docs/tasks/PP2-05.md`, the report, the code in `prototypes/PP2-05/`, §3.2, §9.2, §10.6 and §19.6 of the GDD, N-PROTO.002 to N-PROTO.008, N-SERVER.014 to N-SERVER.016 and Cases 23 to 25 of `spec/N1-protocol-server-bridge.md`, and risk `RT-06` of `PLAN.md`. It did not read the Result section of the task file.

### How the commands were repeated

- The report used `for i in 1 2 3 4 5 6 7 8 9 10; do sh measure.sh results/r$i; done`. The review ran the same loop in `prototypes/PP2-05/` with an output directory outside the repository: `for i in 1 2 3 4 5 6 7 8 9 10; do sh measure.sh <scratch>/results/r$i; done`. `measure.sh` runs `flock /home/user/measure.lock cargo build --release --locked` and then each of the 6 commands of the report under `flock /home/user/measure.lock`. The 10 sets took 47 min 51 s (`time`: real 47m51.482s, user 8m54.858s), most of it waiting for the lock while other agents' runs held it; one run of the program took about 9 s of processor time. No file of `prototypes/PP2-05/results/` was changed (`git status` shows the directory clean).
- `python3 summarize.py`, copied into the scratch directory and run there, printed the tables from the 10 new sets. It stopped with no error, so every size is the same in the 10 new sets.
- Every line of every new output file that is not a time (`# run`, the 48 size lines, the 8 entry lines, `counts`) was compared with the committed file of the same set (`results/r1/` to `results/r10/`). All 60 files are the same in these lines. The printed summary is the same as `results/summary.txt` in every line that holds no time.
- `flock /home/user/measure.lock cargo test --release --locked` in `prototypes/PP2-05/`: 4 tests of the library and 10 tests of `tests/rules.rs` pass.
- `lscpu`, `nproc`, `free -h`, `/etc/os-release`, `uname -r` and `rustc --version` were run for the machine description.

Rule for a difference: a deterministic value (a byte count, a kbit/s value of the deterministic script, a count of entries, a pass or fail of a size) differs at all; a time (mean of the 10 sets) differs by more than 15% from the reported value, or its pass or fail against 0.5 ms changes, for the mean of the sets or for a statement of the report about the sets; a statement without a command or source behind it; a rule identifier cited that does not exist; code that does not do what the report says; a game rule decided by the prototype without a question.

### Machine

| Item | Report | Review | Same or different |
|---|---|---|---|
| Processor | Intel(R) Xeon(R) Processor @ 2.30GHz; L2 8 MiB (4 instances), L3 504 MiB | same (`lscpu`) | same |
| Cores | 4 | `nproc`: 4; `lscpu`: 1 thread per core | same |
| Memory | 15 GiB | `free -h`: total 15Gi | same |
| Operating system | Ubuntu 24.04.5 LTS, Linux 6.18.44 x86_64 | Ubuntu 24.04.5 LTS, kernel 6.18.44-fc-v1478 | same |
| Rust | rustc 1.97.0 (2d8144b78 2026-07-07) | same | same |

### Sizes: tables "Values beside their thresholds", "All rows" and "What the views hold"

Every size is deterministic and was reproduced in all 10 sets. The values of the report are the same in every row and column, among them:

| Value | Reported | Review | Same or different |
|---|---|---|---|
| Mean view stream, `n1`, main case | 1,085.7 kbit/s (player 5; players 602.0 to 1,085.7), fail | same | same |
| Same, 2,400 units | 1,736.3 kbit/s (578.2 to 1,736.3), fail | same | same |
| Terrain and water once per second, `n1` | 1,014.7 kbit/s, fail | same | same |
| `n1-zrle`, main case | 573.1 kbit/s, fail | same | same |
| `var-delta`, main case / 2,400 units | 424.0 kbit/s pass / 699.1 kbit/s fail | same | same |
| `--batch 20`, `var-delta` | 402.3 kbit/s, pass | same | same |
| `--motion --batch 20`, `var-delta`, main case / 2,400 units | 165.7 / 272.1 kbit/s, pass | same | same |
| Entries per tick, main case | thing_move 120.72, visible 21.53, terrain 1.54, water 0.90 | same | same |
| First view | 163,940 to 249,161 B | same | same |
| Counts, main case | 10,114 things destroyed, 2,790 cubes dug | same | same |

The derived statements were checked by computation from these values: 86.5% of the bytes of the mean main view are things (5,868 of 6,785 B), 11.4% `visible`, 1.5% terrain and water; `var-delta` is 39% of `n1`; the first view takes 2.6 to 4.0 s at 500 kbit/s. Same.

### Times

Each time is the mean of 10 sets, with the smallest and the largest set in brackets. Reported / review.

| File | Build 8 views, mean (ms) | 95th pct. (ms) | Largest tick (ms) | Sets with mean above 0.5 ms | Sight step (ms) | Same or different |
|---|---|---|---|---|---|---|
| main | 0.366 (0.298 to 0.448) / 0.408 (0.352 to 0.538) | 0.480 / 0.562 | 1.540 / 2.065 | 0 / 1 | 1.933 / 2.150 | different (mean +11%, pass; 1 set above 0.5 ms; p95 +17%; largest +34%), difference 1 |
| single | 0.473 (0.380 to 0.618) / 0.532 (0.462 to 0.662) | 0.596 / 0.731 | 1.283 / 2.401 | 4 / 7 | 3.082 / 3.423 | different (mean +12%, above 0.5 ms; p95 +23%; largest +87%), difference 2 |
| batch20 | 0.234 / 0.222 | 0.570 / 0.601 | 1.229 / 1.725 | 0 / 0 | 1.962 / 2.074 | different (largest +40%), difference 3 |
| motion | 0.404 / 0.381 | 0.519 / 0.497 | 1.541 / 1.928 | 0 / 0 | 1.947 / 2.006 | different (largest +25%), difference 4 |
| motion-batch20 | 0.230 / 0.230 | 0.564 / 0.571 | 1.495 / 1.633 | 0 / 0 | 1.945 / 2.070 | same |
| single-motion-batch20 | 0.351 / 0.396 | 0.635 / 0.743 | 1.776 / 1.985 | 0 / 0 | 3.092 / 3.499 | different (p95 +17%), difference 5 |

Other times per tick, main case (`results/summary.txt`, "other times"), reported / review: `n1-zrle` for 8 views 0.036 / 0.049 ms (+35%); `var-delta` 0.017 / 0.021 ms (+21%); things and fight 0.0985 / 0.1066 ms (+8%); water and soil 0.191 / 0.236 ms (+24%). Difference 6.

### Other checks

- Encoding against N1: the kind byte 6 (N-PROTO.002), the 5 header fields of 8 bytes (N-PROTO.008, param:sim.number.bit_count = 64), the tagged `list` (type 4, count of 8 bytes) and the tagged `whole` values (type 0, 8 bytes) agree with N-PROTO.003 (a), (e), (f) and N-PROTO.004. An empty view has 41 bytes, as Case 23 expects (test `empty_view_has_41_bytes_n_proto_008`). The byte counts of the table of entry kinds (63, 45, 36, 27, 45, 36, 36, 63) follow from 9 + 9 × n. Exception: positions, difference 9.
- Integers only: no `f32`, `f64`, `HashMap` or `HashSet` outside `src/run.rs` (printing); `std::time::Instant` in `src/state.rs` only to time the steps. Pass.
- Rule identifiers cited (N-PROTO.002 to N-PROTO.008, N-SERVER.014, N-SERVER.015, F-FIX.002, F-FIX.004, F-TICK.003, F-TICK.028) exist. The parameters read (`population.player.target` 300, `unit.move.speed` 2, `soldier.hit.interval` 1, `soldier.base.damage_rate` 10, `sim.slow_update.interval` 4, `sim.number.bit_count` 64, `sim.tick.rate` 20, `map.size.side_max`, `match.player.count_max`) exist in `spec/params.toml`. Pass.
- Views without moving targets: `Builder::things` sends another player's thing only while `State::sees` finds its cube visible, and the columns only from the last-seen copy of §10.6; the tests `client_holds_exactly_what_its_player_sees_s10_6_s19_6`, `encoding_with_differences_gives_the_same_client_n_proto_003` and `columns_every_5_ticks_complete_at_each_sending_s19_6` check that the client holds exactly the seen things and the map state. Pass. With motion entries, difference 8.
- Thresholds: 500 kbit/s mean per client and 0.5 ms per tick for 8 views are the values of `RT-06` in `PLAN.md` (line 453). Pass.
- Machine of the automated build: "not measured", with the reason. Owner's PC: "waiting for the owner"; the commands build with `--locked`, the program name `pp2-05-view-size.exe` matches the package, `results\` exists. Pass.
- Questions: the game-rule choices of the prototype (motion entries, the form of whole numbers, what 0.5 ms limits) name the questions `PP2-05-Q1` to `PP2-05-Q3`; the drain, the dig time (`PP2-03-Q2`) and the fight are stated as stand-ins of the script. Pass.

### Notes that are not differences

- All times of this review are higher than the report's except in the modes with `--batch 20` and `motion`. The other agents' programs held the lock between the review's runs, and work outside the lock can have taken processor time. The report says this itself. The main case still passes for the mean of the sets.

### Differences

1. Build time, main case. The report says mean 0.366 ms, "pass for the mean (10 of 10 sets)", p95 0.480 ms, largest tick 1.540 ms (sets 0.78 to 3.02), and in the summary "Single ticks reach 3.0 ms". The review found mean 0.408 ms (+11%, pass), but set 2 has a mean of 0.538 ms, so 9 of 10 sets pass, not 10 of 10; p95 0.562 ms (+17%); largest tick 2.065 ms (+34%, sets 1.15 to 4.16). Command: `flock /home/user/measure.lock ./target/release/pp2-05-view-size` (in `measure.sh`). What must change: the report states that single sets of the main case can lie above 0.5 ms, and gives the spread of p95 and largest tick from more than one series of sets, or states that these values vary by more than 15% between series.
2. Build time, 2,400 units. The report says mean 0.473 ms (below 0.5 ms), 4 of 10 sets above 0.5 ms, "at the limit", p95 0.596 ms, largest tick 1.283 ms. The review found mean 0.532 ms (+12%, above 0.5 ms: fail for the mean), 7 of 10 sets above 0.5 ms, p95 0.731 ms (+23%), largest tick 2.401 ms (+87%). Command: `flock /home/user/measure.lock ./target/release/pp2-05-view-size --unit-sizes 1`. What must change: the report states that with 2,400 units the mean is at or above 0.5 ms depending on the series (0.473 and 0.532 ms), and the summary for the owner and the line of `STATUS.md` say so.
3. Largest tick, `batch20`. The report says 1.229 ms (sets 0.93 to 1.67). The review found 1.725 ms (+40%, sets 0.84 to 3.14). Command: `flock /home/user/measure.lock ./target/release/pp2-05-view-size --batch 20`.
4. Largest tick, `motion`. The report says 1.541 ms. The review found 1.928 ms (+25%; largest single tick 4.39 ms). Command: `flock /home/user/measure.lock ./target/release/pp2-05-view-size --motion`.
5. p95 of the build time, `single-motion-batch20`. The report says 0.635 ms. The review found 0.743 ms (+17%). Command: `flock /home/user/measure.lock ./target/release/pp2-05-view-size --unit-sizes 1 --motion --batch 20`.
6. Other times per tick, main case. The report says the encodings `n1-zrle` and `var-delta` add 0.036 ms and 0.017 ms, and water and soil take 0.19 ms. The review found 0.049 ms (+35%), 0.021 ms (+21%) and 0.236 ms (+24%). Command: as in difference 1 (line `other_ms_per_tick`).
7. Statement "Single ticks reach 3.5 ms in every mode" (section "Times"). The committed `results/summary.txt` gives the largest single tick of all sets per mode: main 3.02, single 2.03, batch20 1.67, motion 3.03, motion-batch20 2.86, single-motion-batch20 3.54 ms. Only one mode reaches 3.5 ms. The review's values are 4.16, 4.02, 3.14, 4.39, 3.02 and 2.79 ms; they do not support the statement either. What must change: the sentence gives the largest single tick of each mode, or the range over the modes, from the data.
8. Motion entries hold more than the player sees. The report says "A view holds only what that player sees (§10.6, §19.6, N-SERVER.015)". With `--motion`, each `thing_motion` entry of another player's thing carries its target x and y (`src/view.rs` lines 435 and 450). The target of a fighting unit is the position of the enemy thing it attacks (`src/state.rs` line 575), found within proto.army.search_radius = 48 cells, while sight reaches 5 to 8 cells (§10.6). So a player's client receives positions of things of a third player that it does not see, and the destination of an enemy unit in fog or black cells. §19.6 says a client never receives the full world and a modified client cannot reveal hidden units. The test `motion_entries_give_the_same_positions_s19_6` checks position and hit points only, not the target. The report and question `PP2-05-Q2` name only the change of the client's drawing rule of §19.6, not this one. What must change: either the motion entry of another player's thing carries a target only where the player sees the target cube (and the test checks it), with the motion rows measured again, or the report and `PP2-05-Q2` state that motion entries reveal targets outside sight and give the effect in play.
9. Fixed-point positions are tagged as `whole`. N-PROTO.003 (b) and (f) give a fixed-point number the value type `fixed`, type number 1. The prototype tags the x, y and target positions (raw values with 32 fraction bits) as `whole`, type number 0 (`encode_n1` in `src/view.rs`). The byte counts are the same. The report says positions are "sent as their raw whole number" but does not say that this differs from N-PROTO.003. What must change: the positions are tagged `fixed`, or the report states the difference from N-PROTO.003 (f) and that it does not change any byte count.

Differences: 9

## Dispositions of round 1

The correction session of 2026-12-11 changed the code for differences 8 and 9, ran `flock /home/user/measure.lock cargo test --release --locked` (16 tests pass, 2 new), and then ran the 10 sets again: `for i in 1 2 3 4 5 6 7 8 9 10; do sh measure.sh results/r$i; done`, 00:19 to 00:42 UTC (series 3). The sets of the report before the correction moved to `prototypes/PP2-05/results/v1/` (series 1). Series 3 gives the values of the report and the Result section; series 1 and the review's series give the spread. Sizes of series 3 are the same in all 10 sets (`summarize.py` stops on a difference).

1. Corrected. Main case, series 3: mean 0.367 ms (sets 0.312 to 0.414, 0 of 10 above 0.5 ms), p95 0.465 ms, largest tick 1.314 ms (0.788 to 2.224). The report gives the three series side by side (mean 0.366 / 0.408 / 0.367 ms; sets above 0.5 ms 0 / 1 / 0; p95 0.480 / 0.562 / 0.465 ms; largest tick 1.540 / 2.065 / 1.314 ms), states that single sets can lie above 0.5 ms (1 of 30 sets, 0.538 ms in the review), and states that p95 and largest tick vary between series by up to 23% and 87% and are not thresholds. "10 of 10 sets" and "Single ticks reach 3.0 ms" were replaced. Result: pass for the mean.
2. Corrected. 2,400 units, series 3: mean 0.535 ms (sets 0.459 to 0.671), 9 of 10 sets above 0.5 ms, p95 0.695 ms, largest tick 1.851 ms. Over the three series: 0.473 / 0.532 / 0.535 ms, 4 / 7 / 9 sets above, 20 of 30 sets above 0.5 ms. The verdict "at the limit" was replaced by **fail** in the report (summary for the owner, table of thresholds, section "Times"), in the Result section, in question `PP2-05-Q3` and in the line of `STATUS.md`.
3. Corrected (timing noise; the code of this mode changed only in the type byte of positions). `batch20` largest tick, series 3: 1.216 ms (sets 0.911 to 1.982); series 1 / review / series 3: 1.229 / 1.725 / 1.216 ms. The report states the spread.
4. Corrected (timing noise; the code of this mode also changed by difference 8). `motion` largest tick, series 3: 2.062 ms (sets 0.807 to 4.101); 1.541 / 1.928 / 2.062 ms over the three series. The report states the spread.
5. Corrected (timing noise; code changed by difference 8). `single-motion-batch20` p95, series 3: 0.688 ms (sets 0.642 to 0.751); 0.635 / 0.743 / 0.688 ms over the three series. The report states the spread.
6. Corrected (timing noise). Other times, main case, series 3: `n1-zrle` 0.047 ms, `var-delta` 0.021 ms, water and soil 0.201 ms, things and fight 0.100 ms. The report gives these values with those of series 1 and of the review.
7. Corrected. The sentence now gives the largest single tick of all sets of series 3 per mode (main 2.22, single 2.97, batch20 1.98, motion 4.10, motion-batch20 3.46, single-motion-batch20 3.42 ms) and the range over the three series (1.67 to 4.39 ms). The summary for the owner says 2.0 to 4.1 ms; question `PP2-05-Q3` says 1.98 to 4.10 ms.
8. Corrected. A `thing_motion` entry now carries the server's target only if the open cube at the target is visible to the receiving player (`seen_target` in `src/view.rs`, `State::sees_pos` in `src/state.rs`); otherwise the farthest point on the line toward the target, sampled once per cell, up to which every sample lies in a visible cube; if the first sample is not visible, the thing's own position (the client holds it still). The server sends the entry again when the client's position differs or the server's target has changed since the last sending. New test `motion_targets_lie_in_sight_s10_6_s19_6`: in a fight of 300 ticks, with columns every tick and every 5 ticks, every position of a `thing_new` or `thing_motion` entry is that of a thing the player sees, every target lies in a visible cube, both encodings carry the same targets, and the fight holds targets outside sight (the test fails if none occur). With the old code the target assertion fails. The motion modes were measured again (`var-delta`, mean kbit/s, old / new): `motion` 196.5 / 204.1; `motion-batch20` 165.7 / 184.9; `single-motion-batch20` 272.1 / 295.7; with `n1` 487.9 / 501.6, 359.7 / 393.9, 561.1 / 603.1. All `var-delta` motion values still pass 500 kbit/s. In the main case 120,689 of 273,929 motion entries (44%) carry a shortened target and 32,891 (12%) the thing's own position. Question `PP2-05-Q2` option B now states the rule, the cost (12% and 9% more bytes) and the effect in play; the report states the rule in the section "The view".
9. Corrected. Positions (x, y, target x, target y, and the position changes of `var-delta`) are tagged `fixed`, type number 1 (`Entry::type_of`, `type_of_kind` in `src/view.rs`); the decoders refuse a value with the wrong type number. New test `positions_are_tagged_fixed_n_proto_003`. Byte effect: none for `n1` and `var-delta` (every size of these encodings is the same as before in the modes without motion entries). The `n1-zrle` sizes grew by 7% in those modes (main case 573.1 to 615.6 kbit/s, 2,400 units 927.1 to 996.1, batch20 545.7 to 588.3), because the type byte 1 ends a run of zero bytes where the byte 0 extended it. The verdict of `n1-zrle` (fail) does not change. The report and question `PP2-05-Q1` give the new values.
