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
