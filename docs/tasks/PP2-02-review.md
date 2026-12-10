# `PP2-02` — Review

## Round 1

The review agent of round 1 repeated every command of `docs/measurements/PP2-02.md` on 2026-12-10 on the same machine. It read the goal part of `docs/tasks/PP2-02.md`, the report and the code in `prototypes/PP2-02/`. It did not read the Result section of the task file.

### How the commands were repeated

- `sh prototypes/PP2-02/measure.sh`. The script runs `flock /home/user/measure.lock cargo build --release` and then each command of the report under `flock /home/user/measure.lock`, as the report lists them. The whole script took 3 min 19 s (`time`: real 3m18.901s).
- `python3 summarize.py` in `prototypes/PP2-02/` printed the table "All rows" from the new files.
- The new files of `results/` were compared with the committed files field by field. After the comparison the committed files were restored with `git checkout -- prototypes/PP2-02/results`, so this review changes no file of the prototype.
- `flock /home/user/measure.lock cargo test --release` in `prototypes/PP2-02/`: 12 tests of the library and 11 tests of `tests/rules.rs` pass.
- `lscpu`, `nproc`, `free -h`, `/etc/os-release` and `rustc --version` were run for the machine description.

Rule for a difference: a deterministic value (a count, a share of not-arrived orders, a route ratio, a pass or fail) differs at all; a timing differs by more than 15% from the reported value, or its pass or fail against 0.75 ms changes.

### Machine

| Item | Report | Review | Same or different |
|---|---|---|---|
| Processor | Intel(R) Xeon(R) Processor @ 2.30GHz; L2 8 MiB (4 instances), L3 504 MiB | same (`lscpu`) | same |
| Cores | 4, 1 thread per core | `nproc`: 4; `lscpu`: 1 thread per core | same |
| Memory | 15 GiB | `free -h`: total 15Gi | same |
| Operating system | Ubuntu 24.04.5 LTS, Linux 6.18.44 x86_64 | Ubuntu 24.04.5 LTS | same |
| Rust | rustc 1.97.0 (2d8144b78 2026-07-07) | same | same |

### Values of the table "Values beside their thresholds"

| Value | Reported | Review | Same or different |
|---|---|---|---|
| Mean tick at 2,400 units, `shared`, weight 1.1 | 0.446 ms (0.336 to 0.647), pass | 0.432 ms (0.307 to 0.551), pass | same (−3%) |
| Not arrived at 2,400 units, `shared`, weight 1.1 | 0.43% mean, 1.01% largest run | 0.43% mean, 1.01% largest run | same |
| Units at which the mean tick exceeds 0.75 ms, `shared`, weight 1.1 | first exceeded at 4,800 (0.867 ms); 4,200: 0.734 ms | first exceeded at 4,800 (0.906 ms); 4,200: 0.749 ms | same (4,800: +4.5%; 4,200: +2.0%, still pass) |
| Mean tick at 2,400 units, `astar` admissible | 7.548 ms (7.196 to 7.838), fail | 7.980 ms (7.750 to 8.151), fail | same (+5.7%) |
| Mean tick at 2,400 units, `astar` weight 1.0 | 2.393 ms (2.192 to 2.829), fail | 2.460 ms (2.230 to 2.840), fail | same (+2.8%) |
| Units at which the mean tick exceeds 0.75 ms, `astar` weight 1.0 | first exceeded at 900 (0.874 ms); 600: 0.556 ms | first exceeded at 900 (0.876 ms); 600: 0.575 ms | same |
| Mean tick at 2,400 units, `astar` weight 1.1 | 0.656 ms (0.575 to 0.731), pass | 0.644 ms (0.543 to 0.696), pass | same (−1.8%) |
| Mean tick at 2,400 units, `shared` weight 1.0 | 0.949 ms (0.845 to 1.070), fail | 0.977 ms (0.843 to 1.162), fail | same (+3.0%) |
| Mean tick at 2,400 units, `field` weight 1.1 | 0.817 ms (0.659 to 0.927), fail | 0.804 ms (0.701 to 0.872), fail | same (−1.6%) |
| Timing spread of seed 1 three times, `shared` weight 1.1 | 0.301 ms (0.293 to 0.312) | 0.374 ms (0.341 to 0.406) | different (+24%), difference 1 |
| `--reorder-s 30`: mean tick, not arrived | 0.218 ms, 0.32% | 0.234 ms, 0.32% | same (+7.3%) |
| `--changes 0`: mean tick, not arrived | 0.378 ms, 0.78% | 0.387 ms, 0.78% | same (+2.4%) |

### Table "All rows"

Every deterministic column (runs, counted orders, not arrived mean and largest run, orders unreachable when given) is the same in all 21 rows. Every field of every run line in the CSV files that is not a timing (`ordered`, `arrived`, `superseded`, `stopped_short`, `trapped`, `open_at_end`, `not_arrived`, `not_arrived_pct`, `partial_routes`, `repath_terrain`, `repath_blocked`, `retarget`, `continuations`, `terrain_changes`, `searches`, `expanded`) is the same. No pass or fail of a `# units=` line changed.

| File | Units | Mean tick reported / review (ms) | p99 reported / review (ms) | Largest tick reported / review (ms) | Search share reported / review (%) | Movement-only reported / review (ms) | Same or different |
|---|---|---|---|---|---|---|---|
| astar-exact.csv | 2400 | 7.548 / 7.980 | 122.63 / 130.21 | 194.3 / 195.6 | 99.0 / 99.0 | 0.649 / 0.686 | same |
| astar-w100-sweep.csv | 300 | 0.201 / 0.212 | 7.54 / 7.74 | 43.2 / 44.1 | 98.3 / 97.9 | 0.012 / 0.013 | same |
| astar-w100-sweep.csv | 600 | 0.556 / 0.575 | 21.34 / 21.25 | 98.9 / 100.8 | 98.5 / 98.1 | 0.023 / 0.025 | same |
| astar-w100-sweep.csv | 900 | 0.874 / 0.876 | 30.74 / 33.24 | 106.6 / 108.0 | 98.1 / 97.9 | 0.025 / 0.026 | same |
| astar-w100-sweep.csv | 1200 | 1.040 / 1.070 | 27.91 / 28.15 | 103.8 / 104.7 | 98.1 / 97.7 | 0.034 / 0.036 | same |
| astar-w100-sweep.csv | 1800 | 1.978 / 2.006 | 46.43 / 46.91 | 128.4 / 114.1 | 97.9 / 97.5 | 0.067 / 0.066 | same |
| astar-w100.csv | 2400 | 2.393 / 2.460 | 59.65 / 62.36 | 150.1 / 164.5 | 97.7 / 97.5 | 0.090 / 0.096 | same |
| astar-w110.csv | 2400 | 0.656 / 0.644 | 10.45 / 10.30 | 76.0 / 75.2 | 93.0 / 93.5 | 0.029 / 0.030 | same |
| field-w110.csv | 2400 | 0.817 / 0.804 | 17.18 / 15.67 | 103.6 / 82.2 | 95.1 / 94.3 | 0.028 / 0.029 | different (largest tick −21%), difference 2 |
| shared-w100.csv | 2400 | 0.949 / 0.977 | 20.55 / 24.78 | 91.1 / 94.7 | 95.2 / 94.7 | 0.075 / 0.072 | different (p99 +21%), difference 3 |
| shared-w110-changes0.csv | 2400 | 0.378 / 0.387 | 7.49 / 7.38 | 84.8 / 82.5 | 88.6 / 88.4 | 0.062 / 0.061 | same |
| shared-w110-reorder30.csv | 2400 | 0.218 / 0.234 | 3.74 / 3.81 | 52.0 / 50.7 | 86.7 / 86.5 | 0.028 / 0.032 | same |
| shared-w110-repeat-seed1.csv | 2400 | 0.301 / 0.374 | 4.00 / 4.95 | 20.6 / 31.4 | 88.1 / 87.0 | 0.029 / 0.037 | different (mean +24%, p99 +24%, largest +52%, movement-only +28%), difference 1 |
| shared-w110-sweep.csv | 1200 | 0.177 / 0.186 | 2.85 / 2.90 | 106.0 / 100.1 | 90.5 / 90.1 | 0.015 / 0.015 | same |
| shared-w110-sweep.csv | 1800 | 0.344 / 0.341 | 4.61 / 4.21 | 90.2 / 89.2 | 90.6 / 90.6 | 0.021 / 0.022 | same |
| shared-w110-sweep.csv | 2400 | 0.446 / 0.432 | 8.18 / 6.04 | 85.9 / 86.4 | 89.5 / 89.7 | 0.037 / 0.039 | different (p99 −26%), difference 4 |
| shared-w110-sweep.csv | 3000 | 0.455 / 0.494 | 4.87 / 6.11 | 85.9 / 88.4 | 86.0 / 86.5 | 0.045 / 0.045 | different (p99 +25%), difference 5 |
| shared-w110-sweep.csv | 3600 | 0.581 / 0.652 | 6.33 / 6.23 | 82.7 / 86.5 | 89.1 / 88.5 | 0.058 / 0.061 | same (mean +12%) |
| shared-w110-sweep.csv | 4200 | 0.734 / 0.749 | 7.47 / 7.79 | 91.7 / 116.4 | 89.1 / 89.7 | 0.097 / 0.099 | different (largest tick +27%), difference 6 |
| shared-w110-sweep.csv | 4800 | 0.867 / 0.906 | 22.76 / 18.18 | 112.9 / 105.4 | 87.0 / 87.1 | 0.098 / 0.102 | different (p99 −20%), difference 7 |
| shared-w110-sweep.csv | 6000 | 1.166 / 1.186 | 19.34 / 20.47 | 98.1 / 96.5 | 86.4 / 86.4 | 0.116 / 0.121 | same |

### Table "Route quality of the estimates"

Command: `flock /home/user/measure.lock ./target/release/pp2-02-path quality 200`. The new `results/quality.csv` is byte for byte the same as the committed file: weight 1.00: 1.0598 / 1.5158 / 4,014 / 59,921; weight 1.10: 1.0662 / 1.5169 / 654 / 59,044; weight 1.25: 1.0648 / 1.8229 / 388 / 59,664; weight 1.50: 1.0807 / 1.5999 / 337 / 67,565. Same.

### Other checks

- Integers only: the code that computes a rule (`src/rules.rs`, `src/fixed.rs`, `src/map.rs`, `src/graph.rs`, `src/path.rs`, `src/sim.rs`) uses `i64` raw values of 32 fraction bits (F-FIX.002) and `i128` products. `f64` appears only in `main.rs` (reporting), in `Fx::to_f64` (reports), in tests, and in one debug `eprintln!` of `sim.rs`. `std::time::Instant` is used only for timing. Pass.
- Each reported number has a command: yes. `measure.sh` lists every command; `summarize.py` derives the table. Pass.
- Thresholds: 0.75 ms mean per tick and 1% of ordered units not arrived are the values of `RT-04` in `PLAN.md` Part 3. Pass.
- No number is an estimate: every number of the report is in a file of `results/` and was reproduced. Pass.
- Automated build machine: marked "not measured" with the reason (no change to `.github/` allowed). Pass.
- Owner's PC: marked "waiting for the owner". The command builds with `cargo build --release` in `prototypes\PP2-02`; `rustup` finds `rust-toolchain.toml` in the parent folders; the program name `pp2-02-path.exe` matches the package name; `results\` exists in the repository, so `Out-File` can write there. The command would work. Pass.
- Tests of the prototype: pass (23 tests).
- Rules against the GDD: unit height S(n) = 1 + ⌊n/3⌋, the passing rule and the ducking speed v₀e^(−k) agree with §5.5; flat speed 2 cells/s, uphill 61.8%, downhill 161.8%, a 2-level step is a cliff, one unit per cell and enemy blocking agree with §10.5; water speed 2× agrees with §7.3; the parameter values agree with `spec/params.toml` (`unit.move.water_factor` 2, `unit.move.mud_factor` 0.5, `ladder.climb.up_percent` 90, `ladder.climb.down_percent` 110). Exception: the gate timing, difference 8.

### Notes that are not differences

- At 4,200 units the review's mean tick is 0.7493 ms, 0.1% below the limit of 0.75 ms. The crossing point "4,200 < N ≤ 4,800" was reproduced, but a repetition can place 4,200 above the limit. The report could say that 4,200 units lie at the limit within the noise of the runs.
- `RT-04` names the mitigation "units ordered together share one computed route field". The report calls the `shared` variant (one route of the lead unit, plus short searches onto it) "the mitigation that `RT-04` names". The variant that computes a route field is `field`. The report could state that `shared` is a form of the mitigation and not a route field.

### Differences

1. Timing spread of seed 1 three times (`shared`, weight 1.1). The report says 0.301 ms (runs 0.293 to 0.312), p99 4.00 ms, largest tick 20.6 ms, movement-only 0.029 ms. The review found 0.374 ms (runs 0.341 to 0.406), p99 4.95 ms, largest tick 31.4 ms, movement-only 0.037 ms: +24%, +24%, +52%, +28%. The lower end "20 ms" of the sentence "The largest single tick was 20 to 194 ms" comes from this row; the review's range is 31.4 to 195.6 ms. Command: `flock /home/user/measure.lock ./target/release/pp2-02-path --strategy shared --h-weight 110 --units 2400 --seeds 1,1,1`.
   Disposition: Timing noise. The successor ran `measure.sh` 5 times (`results/r1/` to `results/r5/`), changed `summarize.py` to give the mean of the 5 rounds and the range of the rounds for every timing, and replaced every timing of `docs/measurements/PP2-02.md` and of the Result section by these values; the code change of difference 8 also changed the scenario, so every value is new. Seed 1 three times now gives 0.270 ms (rounds 0.262 to 0.284), largest tick 22.0 ms (rounds 20.8 to 22.6); the sentence on the largest tick now states 20.8 to 285.7 ms over all variants and rounds.
2. Largest tick of `field-w110.csv`. The report says 103.6 ms. The review found 82.2 ms (−21%). Command: `flock /home/user/measure.lock ./target/release/pp2-02-path --strategy field --h-weight 110 --units 2400 --seeds 1,2,3,4,5`.
   Disposition: Timing noise. The successor ran `measure.sh` 5 times (`results/r1/` to `results/r5/`), changed `summarize.py` to give the mean of the 5 rounds and the range of the rounds for every timing, and replaced every timing of `docs/measurements/PP2-02.md` and of the Result section by these values; the code change of difference 8 also changed the scenario, so every value is new. `field-w110.csv`: largest tick 99.7 ms (rounds 97.3 to 102.5).
3. p99 tick of `shared-w100.csv`. The report says 20.55 ms. The review found 24.78 ms (+21%). Command: `flock /home/user/measure.lock ./target/release/pp2-02-path --strategy shared --h-weight 100 --units 2400 --seeds 1,2,3,4,5`.
   Disposition: Timing noise. The successor ran `measure.sh` 5 times (`results/r1/` to `results/r5/`), changed `summarize.py` to give the mean of the 5 rounds and the range of the rounds for every timing, and replaced every timing of `docs/measurements/PP2-02.md` and of the Result section by these values; the code change of difference 8 also changed the scenario, so every value is new. `shared-w100.csv`: p99 tick 29.01 ms (rounds 27.79 to 31.16).
4. p99 tick of the sweep at 2,400 units. The report says 8.18 ms. The review found 6.04 ms (−26%). Command: `flock /home/user/measure.lock ./target/release/pp2-02-path --strategy shared --h-weight 110 --units 1200,1800,2400,3000,3600,4200,4800,6000 --seeds 1,2,3,4,5`.
   Disposition: Timing noise. The successor ran `measure.sh` 5 times (`results/r1/` to `results/r5/`), changed `summarize.py` to give the mean of the 5 rounds and the range of the rounds for every timing, and replaced every timing of `docs/measurements/PP2-02.md` and of the Result section by these values; the code change of difference 8 also changed the scenario, so every value is new. Sweep at 2,400 units: p99 tick 7.09 ms (rounds 6.67 to 7.47).
5. p99 tick of the sweep at 3,000 units. The report says 4.87 ms. The review found 6.11 ms (+25%). Command: as in difference 4.
   Disposition: Timing noise. The successor ran `measure.sh` 5 times (`results/r1/` to `results/r5/`), changed `summarize.py` to give the mean of the 5 rounds and the range of the rounds for every timing, and replaced every timing of `docs/measurements/PP2-02.md` and of the Result section by these values; the code change of difference 8 also changed the scenario, so every value is new. Sweep at 3,000 units: p99 tick 7.94 ms (rounds 7.42 to 9.11).
6. Largest tick of the sweep at 4,200 units. The report says 91.7 ms. The review found 116.4 ms (+27%). Command: as in difference 4.
   Disposition: Timing noise. The successor ran `measure.sh` 5 times (`results/r1/` to `results/r5/`), changed `summarize.py` to give the mean of the 5 rounds and the range of the rounds for every timing, and replaced every timing of `docs/measurements/PP2-02.md` and of the Result section by these values; the code change of difference 8 also changed the scenario, so every value is new. Sweep at 4,200 units: largest tick 102.6 ms (rounds 95.2 to 118.8). The report now states that p99 and largest tick vary by up to 50% between rounds and are not thresholds of `RT-04`.
7. p99 tick of the sweep at 4,800 units. The report says 22.76 ms. The review found 18.18 ms (−20%). Command: as in difference 4.
   Disposition: Timing noise. The successor ran `measure.sh` 5 times (`results/r1/` to `results/r5/`), changed `summarize.py` to give the mean of the 5 rounds and the range of the rounds for every timing, and replaced every timing of `docs/measurements/PP2-02.md` and of the Result section by these values; the code change of difference 8 also changed the scenario, so every value is new. Sweep at 4,800 units: p99 tick 10.56 ms (rounds 9.68 to 12.12). The crossing is now 3,600 < N ≤ 4,200 (4,200 units: 0.792 ms, 3 of 5 rounds above 0.75 ms), and the report states that 4,200 lies at the limit within the spread, as the review's first note suggested.
8. Gate timing against §5.5. §5.5 says a gate closes in T_close = 3 s and opens in T_open = 1 s. In `src/sim.rs` (lines 897 to 911) a gate changes between open and closed in one tick, every 2 s. The report says only "Every 2 s one gate opens or closes" and does not state that the opening and closing times of §5.5 are left out. A gate that closes at once cuts routes sooner than a gate that takes 3 s, so the simplification can raise the share of units that do not arrive. The report should state the simplification and its effect, or the prototype should use the times of §5.5. Found by reading the code; no command.
   Disposition: `src/sim.rs` and `src/map.rs` now give each gate the states open, closing, closed and opening: closing takes 60 ticks (T_close = 3 s) and pauses while a unit stands in the opening, opening takes 20 ticks (T_open = 1 s); a new test `gate_closes_in_3_s_and_opens_in_1_s` in `tests/rules.rs` proves the times. The report states the gate rule; question `PP2-02-Q10` records which gate states units pass. All measurements were rerun.
9. Code comment in `src/rules.rs`, function `CostTable::weighted`: "finds routes at most w/100 times as long as the fastest". This bound holds only for an estimate that never overestimates. The estimate that `weighted` scales is the flat-speed estimate, which overestimates on water (§7.3). The measurement shows it: with weight 1.10 the largest ratio is 1.5169, not at most 1.10 (command `flock /home/user/measure.lock ./target/release/pp2-02-path quality 200`). The report itself states the measured ratios correctly; the comment is wrong.
   Disposition: The comment of `CostTable::weighted` in `src/rules.rs` now says that the bound holds only for an estimate that never overestimates, that the flat-speed estimate overestimates on water (§7.3), and that `pp2-02-path quality` measures the real ratios.

Differences: 9
