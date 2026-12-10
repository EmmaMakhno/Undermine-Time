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

## Round 2

The review agent of round 2 repeated every command of `docs/measurements/PP2-02.md` on 2026-12-10 on the same machine, at commit `4c3df71` of the prototype and the report. It read the goal part of `docs/tasks/PP2-02.md`, the report and the code in `prototypes/PP2-02/`. It did not read the Result section of the task file or the reasoning of an earlier agent.

### How the commands were repeated

- The report used `for i in 1 2 3 4 5; do sh measure.sh results/r$i; done`. The review ran the same loop in `prototypes/PP2-02/` with an output directory outside the repository: `for i in 1 2 3 4 5; do sh measure.sh <scratch>/results/r$i; done`. `measure.sh` runs `flock /home/user/measure.lock cargo build --release` and then each command of the report under `flock /home/user/measure.lock`. The 5 rounds took 19 min 44 s (`time`: real 19m44.481s), including the waits for the lock while another agent's runs held it. No file of `prototypes/PP2-02/results/` was changed.
- `python3 summarize.py`, run in the scratch directory, printed the table "All rows" from the 5 new rounds.
- Every field of every run line in the new CSV files that is not a timing (`ordered`, `arrived`, `superseded`, `stopped_short`, `trapped`, `open_at_end`, `not_arrived`, `not_arrived_pct`, `partial_routes`, `repath_terrain`, `repath_blocked`, `retarget`, `continuations`, `terrain_changes`, `searches`, `expanded`) was compared with the committed file of the same round (`results/r1/` to `results/r5/`). All are the same.
- `flock /home/user/measure.lock cargo test --release` in `prototypes/PP2-02/`: 12 tests of the library and 12 tests of `tests/rules.rs` pass.
- `lscpu`, `nproc`, `free -h`, `/etc/os-release`, `uname -r` and `rustc --version` were run for the machine description.

Rule for a difference: a deterministic value (a count, a share of not-arrived orders, a route ratio) differs at all; a timing (mean of the 5 rounds) differs by more than 15% from the reported value; or a pass or fail against 0.75 ms changes, for the mean of the rounds or for a statement of the report about the rounds.

### Machine

| Item | Report | Review | Same or different |
|---|---|---|---|
| Processor | Intel(R) Xeon(R) Processor @ 2.30GHz; L2 8 MiB (4 instances), L3 504 MiB | same (`lscpu`) | same |
| Cores | 4, 1 thread per core | `nproc`: 4; `lscpu`: 1 thread per core | same |
| Memory | 15 GiB | `free -h`: total 15Gi | same |
| Operating system | Ubuntu 24.04.5 LTS, Linux 6.18.44 x86_64 | Ubuntu 24.04.5 LTS, kernel 6.18.44-fc-v1478 | same |
| Rust | rustc 1.97.0 (2d8144b78 2026-07-07) | same | same |

### Values of the table "Values beside their thresholds"

Each timing is the mean of 5 rounds, with the range of the rounds in brackets.

| Value | Reported | Review | Same or different |
|---|---|---|---|
| Mean tick at 2,400 units, `shared`, weight 1.1 | 0.443 ms (0.435 to 0.453), pass in 5 of 5 rounds | 0.456 ms (0.424 to 0.494), pass in 5 of 5 rounds | same (+2.9%) |
| Not arrived at 2,400 units, `shared`, weight 1.1 | 0.26% mean, 0.36% largest run | 0.26% mean, 0.36% largest run | same |
| Units at which the mean tick exceeds 0.75 ms, `shared`, weight 1.1 | first exceeded at 4,200 (0.792 ms, 3 of 5 rounds above); 3,600: 0.662 ms (0 of 5); 4,800: 0.779 ms (5 of 5 above) | first exceeded at 4,200 (0.780 ms, 4 of 5 rounds above); 3,600: 0.674 ms (0 of 5); 4,800: 0.805 ms (4 of 5 above) | crossing 3,600 < N ≤ 4,200 same; 4,800 "5 of 5" different, difference 7 |
| Mean tick at 2,400 units, `astar` admissible | 7.231 ms (7.053 to 7.425), fail | 7.357 ms (7.214 to 7.500), fail | same (+1.7%) |
| Mean tick at 2,400 units, `astar` weight 1.0 | 2.444 ms (2.407 to 2.475), fail | 2.597 ms (2.536 to 2.658), fail | same (+6.3%) |
| Units at which the mean tick exceeds 0.75 ms, `astar` weight 1.0 | first exceeded at 900 (0.877 ms, 5 of 5); 600: 0.503 ms (0 of 5) | first exceeded at 900 (0.887 ms, 5 of 5); 600: 0.517 ms (0 of 5) | same |
| Mean tick at 2,400 units, `astar` weight 1.1 | 0.718 ms (0.685 to 0.739), pass in 5 of 5 rounds | 0.774 ms (0.725 to 0.813), fail; 4 of 5 rounds above 0.75 ms | different (+7.8%, pass changes to fail), difference 4 |
| Mean tick at 2,400 units, `shared` weight 1.0 | 1.234 ms (1.198 to 1.289), fail | 1.274 ms (1.211 to 1.344), fail | same (+3.2%) |
| Mean tick at 2,400 units, `field` weight 1.1; not arrived | 0.889 ms (0.834 to 0.956), fail; 0.60%, largest run 1.44% | 0.931 ms (0.859 to 1.070), fail; 0.60%, largest run 1.44% | same (+4.7%) |
| Timing spread of seed 1 three times, `shared` weight 1.1 | 0.270 ms (0.262 to 0.284); single runs 0.256 to 0.285 | 0.304 ms (0.284 to 0.341); single runs 0.262 to 0.378 | mean same (+12.6%); other columns different, difference 5 |
| `--reorder-s 30`: mean tick, not arrived | 0.260 ms (0.245 to 0.273), 0.54% | 0.262 ms (0.251 to 0.268), 0.54% | same (+0.8%) |
| `--changes 0`: mean tick, not arrived | 0.396 ms (0.392 to 0.403), 0.21% | 0.420 ms (0.404 to 0.435), 0.21% | same (+6.1%) |

### Table "All rows"

Every deterministic column (runs per round, counted orders, not arrived mean and largest run, orders unreachable when given) is the same in all 20 rows. The table gives the mean of the 5 rounds of each timing column, reported / review.

| File | Units | Mean tick (ms) | Fastest run (ms) | Slowest run (ms) | p99 tick (ms) | Largest tick (ms) | Search share (%) | Movement-only (ms) | Rounds over 0.75 ms | Same or different |
|---|---|---|---|---|---|---|---|---|---|---|
| astar-exact.csv | 2400 | 7.231 / 7.357 | 6.847 / 7.126 | 7.742 / 7.646 | 120.73 / 119.88 | 247.4 / 201.2 | 98.9 / 98.9 | 0.579 / 0.580 | 5 / 5 | different (largest tick −19%), difference 1 |
| astar-w100-sweep.csv | 300 | 0.213 / 0.212 | 0.189 / 0.189 | 0.240 / 0.245 | 7.03 / 6.56 | 56.8 / 66.8 | 98.1 / 98.1 | 0.011 / 0.012 | 0 / 0 | different (largest tick +18%), difference 2 |
| astar-w100-sweep.csv | 600 | 0.503 / 0.517 | 0.391 / 0.414 | 0.628 / 0.638 | 19.62 / 19.61 | 58.6 / 63.7 | 98.0 / 97.9 | 0.016 / 0.016 | 0 / 0 | same |
| astar-w100-sweep.csv | 900 | 0.877 / 0.887 | 0.609 / 0.657 | 1.087 / 1.064 | 26.46 / 26.05 | 124.3 / 114.2 | 97.9 / 97.8 | 0.039 / 0.040 | 5 / 5 | same |
| astar-w100-sweep.csv | 1200 | 1.215 / 1.252 | 1.052 / 1.115 | 1.391 / 1.447 | 34.06 / 34.81 | 187.7 / 193.3 | 98.0 / 97.9 | 0.045 / 0.047 | 5 / 5 | same |
| astar-w100-sweep.csv | 1800 | 2.042 / 2.047 | 1.774 / 1.783 | 2.289 / 2.345 | 45.50 / 47.50 | 122.4 / 116.4 | 97.7 / 97.7 | 0.088 / 0.090 | 5 / 5 | same |
| astar-w100.csv | 2400 | 2.444 / 2.597 | 1.877 / 2.012 | 3.011 / 3.187 | 68.67 / 71.78 | 123.5 / 142.3 | 97.6 / 97.2 | 0.087 / 0.090 | 5 / 5 | different (largest tick +15.2%), difference 3 |
| astar-w110.csv | 2400 | 0.718 / 0.774 | 0.631 / 0.638 | 0.838 / 0.952 | 15.41 / 16.57 | 82.2 / 90.3 | 93.5 / 93.3 | 0.035 / 0.035 | 0 / 4 | different (pass changes to fail), difference 4 |
| field-w110.csv | 2400 | 0.889 / 0.931 | 0.730 / 0.790 | 1.083 / 1.115 | 19.00 / 19.55 | 99.7 / 108.5 | 94.8 / 94.6 | 0.038 / 0.040 | 5 / 5 | same |
| shared-w100.csv | 2400 | 1.234 / 1.274 | 1.042 / 1.042 | 1.484 / 1.508 | 29.01 / 29.31 | 130.9 / 143.2 | 95.4 / 95.2 | 0.080 / 0.081 | 5 / 5 | same |
| shared-w110-changes0.csv | 2400 | 0.396 / 0.420 | 0.307 / 0.301 | 0.497 / 0.531 | 5.82 / 5.94 | 92.6 / 93.3 | 88.8 / 88.8 | 0.033 / 0.034 | 0 / 0 | same |
| shared-w110-reorder30.csv | 2400 | 0.260 / 0.262 | 0.199 / 0.207 | 0.322 / 0.319 | 3.38 / 3.39 | 55.7 / 54.2 | 87.3 / 86.8 | 0.028 / 0.029 | 0 / 0 | same |
| shared-w110-repeat-seed1.csv | 2400 | 0.270 / 0.304 | 0.264 / 0.277 | 0.278 / 0.333 | 3.16 / 3.86 | 22.0 / 34.5 | 86.3 / 85.7 | 0.026 / 0.027 | 0 / 0 | different (slowest run +20%, p99 +22%, largest tick +57%), difference 5 |
| shared-w110-sweep.csv | 1200 | 0.208 / 0.212 | 0.136 / 0.153 | 0.276 / 0.279 | 4.14 / 4.13 | 80.5 / 76.5 | 91.1 / 90.8 | 0.013 / 0.014 | 0 / 0 | same |
| shared-w110-sweep.csv | 1800 | 0.349 / 0.350 | 0.233 / 0.228 | 0.450 / 0.461 | 3.65 / 3.75 | 84.6 / 84.0 | 91.1 / 91.4 | 0.021 / 0.022 | 0 / 0 | same |
| shared-w110-sweep.csv | 2400 | 0.443 / 0.456 | 0.275 / 0.281 | 0.579 / 0.651 | 7.09 / 8.34 | 83.6 / 85.5 | 89.9 / 90.0 | 0.031 / 0.031 | 0 / 0 | different (p99 +18%), difference 6 |
| shared-w110-sweep.csv | 3000 | 0.593 / 0.586 | 0.441 / 0.453 | 0.760 / 0.738 | 7.94 / 7.72 | 106.4 / 105.6 | 89.2 / 89.7 | 0.057 / 0.059 | 0 / 0 | same |
| shared-w110-sweep.csv | 3600 | 0.662 / 0.674 | 0.494 / 0.524 | 0.830 / 0.858 | 7.64 / 7.65 | 85.0 / 84.3 | 88.7 / 88.8 | 0.065 / 0.061 | 0 / 0 | same |
| shared-w110-sweep.csv | 4200 | 0.792 / 0.780 | 0.695 / 0.652 | 0.892 / 0.951 | 8.89 / 8.04 | 102.6 / 106.2 | 87.7 / 88.2 | 0.088 / 0.088 | 3 / 4 | same (mean −1.5%, still above 0.75 ms; see note) |
| shared-w110-sweep.csv | 4800 | 0.779 / 0.805 | 0.655 / 0.645 | 0.897 / 0.966 | 10.56 / 12.03 | 109.3 / 126.9 | 85.1 / 85.6 | 0.085 / 0.087 | 5 / 4 | different (largest tick +16%; 4 of 5 rounds above, not 5 of 5), difference 7 |
| shared-w110-sweep.csv | 6000 | 1.190 / 1.219 | 0.936 / 1.011 | 1.360 / 1.471 | 20.97 / 19.80 | 104.0 / 137.8 | 85.9 / 86.0 | 0.140 / 0.138 | 5 / 5 | different (largest tick +33%), difference 8 |

### Table "Route quality of the estimates"

Command: `flock /home/user/measure.lock ./target/release/pp2-02-path quality 200` (inside `measure.sh`). The new `quality.csv` of each of the 5 rounds is byte for byte the same as the committed `results/r1/quality.csv`: weight 1.00: 1.0598 / 1.5158 / 4,014 / 59,921; weight 1.10: 1.0662 / 1.5169 / 654 / 59,044; weight 1.25: 1.0648 / 1.8229 / 388 / 59,664; weight 1.50: 1.0807 / 1.5999 / 337 / 67,565. Same.

### Other checks

- Integers only: the code that computes a rule (`src/rules.rs`, `src/fixed.rs`, `src/map.rs`, `src/graph.rs`, `src/path.rs`, `src/sim.rs`) uses `i64` raw values with 32 fraction bits and `i128` products. This agrees with F-FIX.002 of `spec/F1-numbers-time-jobs.md` and with `sim.number.bit_count` = 64 and `sim.fixed.fraction_bit_count` = 32 in `spec/params.toml`. Outside `main.rs`, `f64` appears only in `Fx::to_f64` (marked "for reports only"), in tests, and in one debug `eprintln!` of `sim.rs`. `std::time::Instant` is used only for timing. Pass.
- Each reported number has a command: yes. `measure.sh` lists every command; `summarize.py` derives the tables. Pass.
- Thresholds: 0.75 ms mean per tick and 1% of ordered units not arrived are the values of `RT-04` in `PLAN.md` Part 3 (line 451). Pass.
- No number is an estimate: every number of the tables is in a file of `results/` and was reproduced by a run. Pass.
- Machine of the automated build: marked "not measured", with the reason that this session may not change `.github/`. Pass.
- Owner's PC: marked "waiting for the owner". The commands record the processor, its cores and the total memory (`PLAN.md` Part 0: "`PP2-02` records the processor and memory of both machines"), build with `cargo build --release` in `prototypes\PP2-02` (`rustup` reads `rust-toolchain.toml` of the repository root), and run `pp2-02-path.exe`, the name of the program of the package. `results\` exists in the repository. The `# units=` lines of the output mark each count `pass` or `FAIL`, as the report says. The commands would work. Pass.
- Tests of the prototype: pass (24 tests, among them `gate_closes_in_3_s_and_opens_in_1_s`).
- Rules against the GDD: unit height S(n) = 1 + ⌊n/3⌋, n_G, the passing table and the ducking speed v₀e^(−k) (table `EXP_NEG`) agree with §5.5. Gate closing time 60 ticks (3 s), opening time 20 ticks (1 s), and the pause of closing while a unit is in the opening (`occ_count` of the gate cell) agree with §5.5. Flat speed, uphill and downhill factors, a 2-level step as a cliff, one unit per cell and enemy blocking agree with §10.5. Pass.

### Notes that are not differences

- At 4,200 units the sweep's mean is above 0.75 ms in the report (0.792 ms) and in the review (0.780 ms), so the crossing count 3,600 < N ≤ 4,200 is reproduced. The number of rounds above the limit is 4 of 5 here and 3 of 5 in the report; the report already states that 4,200 lies at the limit within the spread of the rounds.
- The report states that the largest single tick was 20.8 to 285.7 ms over all variants and rounds. The review's range is 22.7 to 238.8 ms, inside the reported range. The report also states that p99 and largest tick vary by up to 50% between rounds and are not thresholds of `RT-04`. Differences 1, 2, 3, 5, 6 and 8 are of this kind.

### Differences

1. Largest tick of `astar-exact.csv` (2,400 units). The report says 247.4 ms (rounds 185.8 to 285.7). The review found 201.2 ms (rounds 181.5 to 219.0), −19%. Command: `flock /home/user/measure.lock ./target/release/pp2-02-path --strategy astar --heuristic admissible --units 2400 --seeds 1,2,3`.
Disposition: Cause: timing noise; the code was not changed. `measure.sh` was run 5 more times (`results/r6/` to `results/r10/`), and the report and the Result section now give the mean and range of all 10 rounds (`python3 summarize.py`). Largest tick of `astar-exact.csv`: 234.6 ms (rounds 185.7 to 285.7). The report states that p99 and largest tick vary between rounds by a factor of up to 1.8 and that a repetition of 5 rounds can differ by more than 15%.
2. Largest tick of `astar-w100-sweep.csv` at 300 units. The report says 56.8 ms (rounds 55.8 to 59.4). The review found 66.8 ms (rounds 57.0 to 79.0), +18%. Command: `flock /home/user/measure.lock ./target/release/pp2-02-path --strategy astar --h-weight 100 --units 300,600,900,1200,1800 --seeds 1,2,3,4,5`.
Disposition: Cause: timing noise; the code was not changed. `measure.sh` was run 5 more times (`results/r6/` to `results/r10/`), and the report and the Result section now give the mean and range of all 10 rounds (`python3 summarize.py`). Largest tick of `astar-w100-sweep.csv` at 300 units: 56.9 ms (rounds 55.7 to 59.4); the review's 66.8 ms lies above this range, and the report now states the variation of the largest tick.
3. Largest tick of `astar-w100.csv` (2,400 units). The report says 123.5 ms (rounds 112.9 to 135.9). The review found 142.3 ms (rounds 124.6 to 163.9), +15.2%. Command: `flock /home/user/measure.lock ./target/release/pp2-02-path --strategy astar --h-weight 100 --units 2400 --seeds 1,2,3,4,5`.
Disposition: Cause: timing noise; the code was not changed. `measure.sh` was run 5 more times (`results/r6/` to `results/r10/`), and the report and the Result section now give the mean and range of all 10 rounds (`python3 summarize.py`). Largest tick of `astar-w100.csv`: 132.9 ms (rounds 112.9 to 172.8), which holds the review's 142.3 ms.
4. Mean tick of one search per unit with weight 1.1 (`astar-w110.csv`, 2,400 units). The report says 0.718 ms (rounds 0.685 to 0.739), "pass (5 of 5 rounds), 4% below the limit", and 0 of 5 rounds over 0.75 ms. The review found 0.774 ms (rounds 0.725 to 0.813), 4 of 5 rounds over 0.75 ms: the mean fails the threshold of `RT-04`. The timing differs by +7.8% only, but its pass or fail changes. Both results place this variant at the limit; the report's verdict "pass" does not hold in a repetition. Command: `flock /home/user/measure.lock ./target/release/pp2-02-path --strategy astar --h-weight 110 --units 2400 --seeds 1,2,3,4,5`.
Disposition: Cause: timing noise; the code was not changed. `measure.sh` was run 5 more times (`results/r6/` to `results/r10/`), and the report and the Result section now give the mean and range of all 10 rounds (`python3 summarize.py`). `astar-w110.csv`: 0.735 ms (rounds 0.685 to 0.819; 1 of 10 rounds above; rounds 6 to 10 alone 0.751 ms). The verdict "pass, 4% below the limit" was replaced in the report and the Result section by "at the limit, not a reliable pass", with the review's 0.774 ms named. The chosen search (`shared`, weight 1.1) is not affected.
5. Timing spread of seed 1 three times (`shared-w110-repeat-seed1.csv`). The report says mean 0.270 ms, slowest run 0.278 ms, p99 3.16 ms, largest tick 22.0 ms (rounds 20.8 to 22.6), single runs 0.256 to 0.285 ms. The review found mean 0.304 ms (+12.6%), slowest run 0.333 ms (+20%), p99 3.86 ms (+22%), largest tick 34.5 ms (rounds 22.7 to 68.1; +57%), single runs 0.262 to 0.378 ms. Command: `flock /home/user/measure.lock ./target/release/pp2-02-path --strategy shared --h-weight 110 --units 2400 --seeds 1,1,1`.
Disposition: Cause: timing noise; the code was not changed. `measure.sh` was run 5 more times (`results/r6/` to `results/r10/`), and the report and the Result section now give the mean and range of all 10 rounds (`python3 summarize.py`). Seed 1 three times: mean 0.284 ms (rounds 0.255 to 0.357), single runs 0.253 to 0.465 ms, slowest run 0.306 ms, p99 3.53 ms (2.89 to 5.35), largest tick 23.3 ms (20.8 to 36.6). The report adds a sentence that a variant within 0.05 ms of the limit passes in some repetitions and fails in others.
6. p99 tick of the sweep at 2,400 units (`shared-w110-sweep.csv`). The report says 7.09 ms (rounds 6.67 to 7.47). The review found 8.34 ms (rounds 7.14 to 11.34), +18%. The mean tick of the row is the same (0.443 against 0.456 ms). Command: `flock /home/user/measure.lock ./target/release/pp2-02-path --strategy shared --h-weight 110 --units 1200,1800,2400,3000,3600,4200,4800,6000 --seeds 1,2,3,4,5`.
Disposition: Cause: timing noise; the code was not changed. `measure.sh` was run 5 more times (`results/r6/` to `results/r10/`), and the report and the Result section now give the mean and range of all 10 rounds (`python3 summarize.py`). Sweep at 2,400 units: mean 0.440 ms (rounds 0.411 to 0.467), p99 6.94 ms (rounds 6.65 to 7.47).
7. Sweep at 4,800 units (`shared-w110-sweep.csv`). The report says "4,800 units exceed it in every round (0.779 ms)" and 5 of 5 rounds over 0.75 ms, and largest tick 109.3 ms (rounds 98.4 to 133.9). The review found 0.805 ms with 4 of 5 rounds over 0.75 ms (one round 0.743 ms, below the limit), and largest tick 126.9 ms (rounds 104.5 to 160.3), +16%. The mean of the rounds still fails, as in the report. Command: as in difference 6.
Disposition: Cause: timing noise; the code was not changed. `measure.sh` was run 5 more times (`results/r6/` to `results/r10/`), and the report and the Result section now give the mean and range of all 10 rounds (`python3 summarize.py`). Sweep at 4,800 units: 0.782 ms (rounds 0.743 to 0.850), 7 of 10 rounds above 0.75 ms, largest tick 115.5 ms (98.4 to 155.0). The sentence "4,800 units exceed it in every round" was removed; the report now says that 4,200 and 4,800 units both lie at the limit and that 6,000 units exceed it in every round (1.199 ms, 10 of 10).
8. Largest tick of the sweep at 6,000 units (`shared-w110-sweep.csv`). The report says 104.0 ms (rounds 94.4 to 116.1). The review found 137.8 ms (rounds 94.5 to 238.8), +33%. Command: as in difference 6.
Disposition: Cause: timing noise; the code was not changed. `measure.sh` was run 5 more times (`results/r6/` to `results/r10/`), and the report and the Result section now give the mean and range of all 10 rounds (`python3 summarize.py`). Sweep at 6,000 units: largest tick 107.8 ms (rounds 94.4 to 133.5); the review's 137.8 ms lies above the range, and the report now states the variation of the largest tick.

Differences: 8
