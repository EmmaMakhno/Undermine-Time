# `PP2-01` — Review of the measurement report

## Round 1

**Reviewed.** `docs/measurements/PP2-01.md` and the code in `prototypes/PP2-01/`, against the goal part of `docs/tasks/PP2-01.md` and the lines of `RT-01` and `RT-02` in `PLAN.md` (lines 448 and 449). The review agent did not read the Result section of the task file. Nothing was corrected.

**How the numbers were repeated.** On 2026-12-10, on the same machine, the review agent ran `sh prototypes/PP2-01/measure.sh` from `/home/user/wt-PP2-01` at commit `ea652b6`. The script runs every command of the report, each under `flock /home/user/measure.lock`, in the order of the tables. It ended with exit code 0. The review agent also ran `cd prototypes/PP2-01 && flock /home/user/measure.lock cargo test --release`: 13 tests passed (4 in `src/fixed.rs`, 9 in `tests/rules.rs`), 0 failed.

**Rule of comparison.** A deterministic value (a count, a number of updates, the pass or fail of a scenario) is the same only if it matches exactly. A timing is a difference if it differs from the reported value by more than 15%, or if its pass or fail against its threshold changes. "Highest run" in the report is read as the highest value of the 3 runs.

### Machine

| Property | Report | Review (`lscpu`, `nproc`, `free -m`, `/etc/os-release`, `uname -r`, `rustc --version`) | Same |
|---|---|---|---|
| Processor | Intel(R) Xeon(R) Processor @ 2.30GHz, KVM | Intel(R) Xeon(R) Processor @ 2.30GHz, hypervisor KVM | same |
| Cores | 4, 1 thread per core | 4, 1 thread per core; `nproc` 4 | same |
| Memory | 16,087 MiB, no swap | 16,087 MiB, swap 0 | same |
| Operating system | Ubuntu 24.04.5 LTS, Linux 6.18.44 | Ubuntu 24.04.5 LTS, 6.18.44-fc-v1478 | same |
| Rust | rustc 1.97.0 (2d8144b78 2026-07-07) | rustc 1.97.0 (2d8144b78 2026-07-07) | same |

### `RT-02`: scenarios

Command: `cd prototypes/PP2-01 && flock /home/user/measure.lock cargo run --release -q -- scenarios` (run as the last line of `measure.sh`, with the binary it built).

| Value | Report | Review | Same |
|---|---|---|---|
| A, dam break | fail: 73 of 73 tunnel cubes dry, 1 body not level | FAIL, 73 of 73 dry, 1 body not level | same |
| A, U-shaped tunnel | fail: left +2, right -5 | FAIL, left 2, right -5 | same |
| A, pond | fail: 37 cubes added | FAIL, 37 cubes added | same |
| A, sluice | fail, the flow does not fall | FAIL, first flow 3.592, last flow 3.592 | same |
| B, dam break | pass, at rest after update 140 | PASS, 140 | same |
| C, dam break | pass, at rest after update 57 | PASS, 57 | same |
| B and C, U-shaped tunnel | pass, both at -2, at rest after update 12 | PASS, -2 and -2, 12 (B and C) | same |
| B and C, pond | pass, 576 cubes | PASS, 576 of 576 (B and C) | same |
| B, sluice | pass; 263 of 278 updates; 15 held back by §7.1; 0 by an empty source | PASS; 263; 278 updates; 15; 0 | same |
| C, sluice | pass; 149 of 163 updates; 14 held back; 0 by an empty source | PASS; 149; 163 updates; 14; 0 | same |
| Largest difference to the orifice equation | \(9.7\times10^{-11}\) cubes per update | 9.72e-11 (B and C) | same |
| First and last flow (B, C) | 3.592 and 1.347 cubes per update | 3.592 and 1.347 | same |
| Flow at equal levels | 0 cubes in 100 updates | 0 cubes (`scenarios.rs` line 381 runs 100 updates) | same |
| Held-back updates all at a level difference of 1 | stated | no command prints it | difference 19 |
| Volume conserved in every scenario | true | true in all 12 | same |

### `RT-01`: mean per tick

Command: `cd prototypes/PP2-01 && flock /home/user/measure.lock ./target/release/pp2-01-water-soil bench <rule> <side> 1200 3`.

The map contents (reservoir cubes, tunnel cubes, springs, sluices, pile sites), the water moves and the soil slides matched exactly in all 12 rows. "Volume conserved" was true in all 36 runs.

| Side | Rule | Mean per tick, ms, report (min – max) | Review (min – max) | Change | Same |
|---|---|---|---|---|---|
| 128 | A | 0.0023 (0.0022 – 0.0024) | 0.0023 (0.0023 – 0.0024) | 0% | same |
| 128 | B | 0.160 (0.159 – 0.161) | 0.1669 (0.1620 – 0.1695) | +4% | same |
| 128 | C | 0.024 (0.024 – 0.024) | 0.0267 (0.0254 – 0.0288) | +11% | same |
| 256 | A | 0.0049 (0.0048 – 0.0049) | 0.0055 (0.0050 – 0.0060) | +12% | same |
| 256 | B | 2.433 (2.362 – 2.476) | 2.5545 (2.4411 – 2.6784) | +5% | same, fail in both |
| 256 | C | 0.083 (0.081 – 0.085) | 0.0729 (0.0716 – 0.0748) | -12% | same, pass in both |
| 512 | A | 0.018 (0.018 – 0.018) | 0.0184 (0.0173 – 0.0191) | +2% | same |
| 512 | B | 8.189 (8.004 – 8.348) | 8.1357 (8.0188 – 8.3456) | -1% | same |
| 512 | C | 0.424 (0.398 – 0.455) | 0.4244 (0.4173 – 0.4340) | 0% | same, pass in both |
| 1,024 | A | 0.054 (0.053 – 0.054) | 0.0555 (0.0551 – 0.0558) | +3% | same |
| 1,024 | B | 19.075 (18.848 – 19.301) | 19.1423 (18.6941 – 19.5612) | 0% | same |
| 1,024 | C | 1.639 (1.620 – 1.659) | 2.0161 (1.7335 – 2.2359) | +23% | difference 1; fail in both |

| Side | Rule | First 10 s, ms, highest run: report | Review | Change | Same |
|---|---|---|---|---|---|
| 128 | A | 0.0017 | 0.0016 | -6% | same |
| 128 | B | 0.637 | 0.6954 | +9% | same |
| 128 | C | 0.030 | 0.0501 | +67% | difference 2 |
| 256 | A | 0.0038 | 0.0041 | +8% | same |
| 256 | B | 4.245 | 4.4005 | +4% | same |
| 256 | C | 0.113 | 0.1069 | -5% | same |
| 512 | A | 0.014 | 0.0139 | -1% | same |
| 512 | B | 8.308 | 7.8225 | -6% | same |
| 512 | C | 0.476 | 0.4898 | +3% | same |
| 1,024 | A | 0.051 | 0.0524 | +3% | same |
| 1,024 | B | 21.933 | 22.4354 | +2% | same |
| 1,024 | C | 1.775 | 2.2642 | +28% | difference 3 |

| Side | Rule | Largest single update, ms, highest run: report | Review | Change | Same |
|---|---|---|---|---|---|
| 128 | A | 0.040 | 0.100 | +150% | difference 4 |
| 128 | B | 5.40 | 7.246 | +34% | difference 5 |
| 128 | C | 0.37 | 1.858 | +402% | difference 6 |
| 256 | A | 0.062 | 0.076 | +23% | difference 7 |
| 256 | B | 34.8 | 43.685 | +26% | difference 8 |
| 256 | C | 1.27 | 1.261 | -1% | same; below 4.0 ms in both |
| 512 | A | 0.18 | 1.398 | +677% | difference 9 |
| 512 | B | 101.6 | 81.915 | -19% | difference 10 |
| 512 | C | 4.54 | 4.410 | -3% | same |
| 1,024 | A | 0.53 | 0.549 | +4% | same |
| 1,024 | B | 337.4 | 312.265 | -7% | same |
| 1,024 | C | 17.3 | 22.626 | +31% | difference 11; above 10 ms in both |

Pass and fail against the threshold of 1.0 ms mean per tick: no change. On 256 cells, A is below, B fails, C passes. With candidate C, 128 and 512 cells pass and 1,024 cells fails, in both runs. `RT-01` passes in both runs.

### Soil slides per update

Command: `cd prototypes/PP2-01 && flock /home/user/measure.lock ./target/release/pp2-01-water-soil slides <side> <limit> 1000 3`.

The slides (10,584 on 256 cells; 173,400 on 1,024 cells) and the updates (23, 4, 2; 348, 36, 5) matched exactly. The columns checked were 91,728 and 1,502,800, which is 8.7 per slide; the report says "about 9".

| Side | Limit | ns per slide, report mean (min – max) | Review mean (min – max) | Change | Same |
|---|---|---|---|---|---|
| 256 | 500 | 108.3 (105.0 – 112.7) | 104.7 (102.8 – 107.7) | -3% | same |
| 256 | 5,000 | 109.7 (106.1 – 111.8) | 107.2 (104.2 – 112.9) | -2% | same |
| 256 | 50,000 | 144.9 (111.6 – 204.8) | 111.1 (106.6 – 118.3) | -23% | difference 12 |
| 1,024 | 500 | 113.1 (109.7 – 116.3) | 192.5 (165.0 – 232.2) | +70% | difference 13 |
| 1,024 | 5,000 | 180.0 (153.6 – 199.4) | 129.6 (124.0 – 134.4) | -28% | difference 14 |
| 1,024 | 50,000 | 139.3 (131.6 – 153.4) | 194.1 (139.1 – 222.3) | +39% | difference 15 |

| Side | Limit | Largest update, ms, highest run: report | Review | Change | Same |
|---|---|---|---|---|---|
| 256 | 500 | 0.093 | 0.087 | -6% | same |
| 256 | 5,000 | 0.583 | 0.554 | -5% | same |
| 256 | 50,000 | 2.167 | 1.252 | -42% | difference 16 |
| 1,024 | 500 | 0.930 | 3.615 | +289% | difference 17 |
| 1,024 | 5,000 | 2.477 | 2.123 | -14% | same |
| 1,024 | 50,000 | 8.193 | 10.042 | +23% | difference 18 |

Values the report computes from these tables, recomputed from the review run:

| Value | Report | Review | Change | Same |
|---|---|---|---|---|
| Highest cost per slide | 204.8 ns | 232.2 ns | +13% | same |
| Slides that fit in the time left of one update on 256 cells (mean of C) | 17,871 (from 0.085 ms and 204.8 ns) | 15,938 (from 0.0748 ms and 232.2 ns) | -11% | same |
| The same with the largest update of C | 13,354 (from 1.265 ms) | 11,796 (from 1.261 ms) | -12% | same |
| Cost of 500 slides per update | 0.102 ms | 0.116 ms | +13% | same |
| Updates for a collapse of 173,400 slides at 500 per update | 348 | 348 | 0 | same |

### Other checks

- **Integers only.** The rule code (`world.rs`, `water.rs`, `soil.rs`, `sim.rs`, `fixed.rs`, `params.rs`) has no `f32` or `f64`. Floating point occurs only in `main.rs` and `bench.rs` (printing of times) and in `scenarios.rs` lines 348 to 355 and 396 to 397 (the comparison with the orifice equation and its printed text). The sluice flow uses F-FIX.005 products and the F-FIX.014 square root in `sim.rs` lines 71 to 76.
- **Thresholds.** `RT-01`: "more than 1.0 ms mean per tick (proposed) on a 256-cell map with every candidate water rule" (`PLAN.md` line 448). `RT-02`: "No candidate passes all four within the time of `RT-01`" (line 449). The report uses both as written.
- **Rule values.** `sim.tick.rate` 20, `sim.slow_update.interval` 4, `soil.slide.tick_count_max` 500 (per update tick, as its note in `spec/params.toml` says), `soil.pile.slope_max` and `soil.pile.diagonal_slope_max`, `terrain.level.min` -7 and `terrain.level.max` 7, `water.sluice.discharge_coefficient` and `water.gravity.acceleration` are read from `spec/params.toml` by `src/params.rs`.
- **Agreement with the GDD.** The pile rule in `src/soil.rs` checks all 8 neighbours, slides the top soil cube when the column stands more than 1 level above a grid neighbour or more than 2 levels above a diagonal one, moves it to the lowest such neighbour, and does not move stone (§6.3). The sluice flow is \(Q=C_d A\sqrt{2g\Delta h}\), counted up per update, and stops at equal levels (§7.8). Water is counted in whole cubes and a spring fills only up to its own level (§7.1). The recomputed first flow, 0.6 × 4 × √(2 × 7.0 × 4) × 0.2 s = 3.592 cubes per update, matches the printed value. The prototype has no shored space, so the exception "nothing under shored space slides" of §6.3 is not exercised.
- **No estimates.** Every value of the tables comes from a printed line of `measure.sh`, except the two named in differences 19 and 20.
- **Automated build.** The report marks it "not measured" because this session may not change `.github/`. Correct.

### Differences

1. Mean per tick, candidate C, 1,024 cells. Report: 1.639 ms (1.620 – 1.659). Review: 2.016 ms (1.734 – 2.236), +23%. The result "1,024 cells fails 1.0 ms" is unchanged. Command: `flock /home/user/measure.lock ./target/release/pp2-01-water-soil bench C 1024 1200 3`.
   Disposition: `measure.sh` now runs every `bench` command 5 times (`... bench <rule> <side> 1200 5`), and the summary line prints the mean, lowest and highest run of the mean per tick, the mean per tick in the first 10 s and the largest single update. Rerun: 1.866 ms (1.675 – 2.191) over 5 runs; the report and the Result section give this mean and range. The result "1,024 cells fails 1.0 ms" holds in every run.
2. Mean per tick in the first 10 s, C, 128 cells. Report: 0.030 ms. Review: 0.0501 ms, +67%. Command: `... bench C 128 1200 3`.
   Disposition: `measure.sh` now runs every `bench` command 5 times (`... bench <rule> <side> 1200 5`), and the summary line prints the mean, lowest and highest run of the mean per tick, the mean per tick in the first 10 s and the largest single update. Rerun: 0.0279 ms (0.0270 – 0.0288) over 5 runs; the report gives the mean and range instead of the highest run.
3. Mean per tick in the first 10 s, C, 1,024 cells. Report: 1.775 ms. Review: 2.2642 ms, +28%. Command: `... bench C 1024 1200 3`.
   Disposition: `measure.sh` now runs every `bench` command 5 times (`... bench <rule> <side> 1200 5`), and the summary line prints the mean, lowest and highest run of the mean per tick, the mean per tick in the first 10 s and the largest single update. Rerun: 1.972 ms (1.757 – 2.410) over 5 runs; the report gives the mean and range.
4. Largest single update, A, 128 cells. Report: 0.040 ms. Review: 0.100 ms. Command: `... bench A 128 1200 3`.
   Disposition: `measure.sh` now runs every `bench` command 5 times (`... bench <rule> <side> 1200 5`), and the summary line prints the mean, lowest and highest run of the mean per tick, the mean per tick in the first 10 s and the largest single update. Rerun: 0.032 ms (0.024 – 0.047) over 5 runs; the report gives the mean and range, and a new paragraph states that a single update varies by more than 15% from run to run.
5. Largest single update, B, 128 cells. Report: 5.40 ms. Review: 7.246 ms. Command: `... bench B 128 1200 3`.
   Disposition: `measure.sh` now runs every `bench` command 5 times (`... bench <rule> <side> 1200 5`), and the summary line prints the mean, lowest and highest run of the mean per tick, the mean per tick in the first 10 s and the largest single update. Rerun: 5.25 ms (5.04 – 5.33) over 5 runs; the report gives the mean and range.
6. Largest single update, C, 128 cells. Report: 0.37 ms. Review: 1.858 ms (run 1; runs 2 and 3 gave 0.524 and 0.366 ms). Command: `... bench C 128 1200 3`.
   Disposition: `measure.sh` now runs every `bench` command 5 times (`... bench <rule> <side> 1200 5`), and the summary line prints the mean, lowest and highest run of the mean per tick, the mean per tick in the first 10 s and the largest single update. Rerun: 0.95 ms (0.15 – 3.70) over 5 runs; the report gives the mean and range and names this row as the example of the spread.
7. Largest single update, A, 256 cells. Report: 0.062 ms. Review: 0.076 ms. Command: `... bench A 256 1200 3`.
   Disposition: `measure.sh` now runs every `bench` command 5 times (`... bench <rule> <side> 1200 5`), and the summary line prints the mean, lowest and highest run of the mean per tick, the mean per tick in the first 10 s and the largest single update. Rerun: 0.098 ms (0.042 – 0.172) over 5 runs; the report gives the mean and range.
8. Largest single update, B, 256 cells. Report: 34.8 ms. Review: 43.685 ms. Command: `... bench B 256 1200 3`.
   Disposition: `measure.sh` now runs every `bench` command 5 times (`... bench <rule> <side> 1200 5`), and the summary line prints the mean, lowest and highest run of the mean per tick, the mean per tick in the first 10 s and the largest single update. Rerun: 35.8 ms (33.3 – 42.2) over 5 runs; the report gives the mean and range.
9. Largest single update, A, 512 cells. Report: 0.18 ms. Review: 1.398 ms (run 2; runs 1 and 3 gave 0.396 and 0.160 ms). Command: `... bench A 512 1200 3`.
   Disposition: `measure.sh` now runs every `bench` command 5 times (`... bench <rule> <side> 1200 5`), and the summary line prints the mean, lowest and highest run of the mean per tick, the mean per tick in the first 10 s and the largest single update. Rerun: 0.171 ms (0.159 – 0.189) over 5 runs; the report gives the mean and range.
10. Largest single update, B, 512 cells. Report: 101.6 ms. Review: 81.915 ms. Command: `... bench B 512 1200 3`.
   Disposition: `measure.sh` now runs every `bench` command 5 times (`... bench <rule> <side> 1200 5`), and the summary line prints the mean, lowest and highest run of the mean per tick, the mean per tick in the first 10 s and the largest single update. Rerun: 79.8 ms (60.0 – 98.1) over 5 runs; the report gives the mean and range.
11. Largest single update, C, 1,024 cells. Report: 17.3 ms. Review: 22.626 ms. The statement "exceeds the 10 ms of one update at the server speed factor" holds in both. Command: `... bench C 1024 1200 3`.
   Disposition: `measure.sh` now runs every `bench` command 5 times (`... bench <rule> <side> 1200 5`), and the summary line prints the mean, lowest and highest run of the mean per tick, the mean per tick in the first 10 s and the largest single update. Rerun: 20.0 ms (16.3 – 27.6) over 5 runs; the report gives the mean and range and states that every run exceeds 10 ms.
12. ns per slide, 256 cells, limit 50,000. Report: 144.9 (111.6 – 204.8). Review: 111.1 (106.6 – 118.3). Command: `flock /home/user/measure.lock ./target/release/pp2-01-water-soil slides 256 50000 1000 3`.
   Disposition: `measure.sh` now runs every `slides` command 10 times (`... slides <side> <limit> 1000 10`), and the summary line prints the mean, lowest and highest run of the ns per slide and of the largest update. Rerun: 104.7 ns (100.7 – 116.5) over 10 runs; the report gives the mean and range.
13. ns per slide, 1,024 cells, limit 500. Report: 113.1 (109.7 – 116.3). Review: 192.5 (165.0 – 232.2). The highest value of the review, 232.2 ns, is above the 204.8 ns that the report names as "the highest cost per slide measured"; the derived values change by 11% to 13% (see the table above). Command: `... slides 1024 500 1000 3`.
   Disposition: `measure.sh` now runs every `slides` command 10 times (`... slides <side> <limit> 1000 10`), and the summary line prints the mean, lowest and highest run of the ns per slide and of the largest update. Rerun: 125.1 ns (117.6 – 131.6) over 10 runs. The highest cost per slide of any run is now 320.9 ns (256 cells, limit 5,000). The derived values were recomputed from it and from the highest run of C on 256 cells (0.0916 ms per tick, largest update 2.432 ms): 11,323 slides fit (was 17,871), 4,886 against the largest update (was 13,354), 500 slides cost 0.160 ms per update (was 0.102 ms).
14. ns per slide, 1,024 cells, limit 5,000. Report: 180.0 (153.6 – 199.4). Review: 129.6 (124.0 – 134.4). Command: `... slides 1024 5000 1000 3`.
   Disposition: `measure.sh` now runs every `slides` command 10 times (`... slides <side> <limit> 1000 10`), and the summary line prints the mean, lowest and highest run of the ns per slide and of the largest update. Rerun: 128.9 ns (117.5 – 135.6) over 10 runs; the report gives the mean and range.
15. ns per slide, 1,024 cells, limit 50,000. Report: 139.3 (131.6 – 153.4). Review: 194.1 (139.1 – 222.3). Command: `... slides 1024 50000 1000 3`.
   Disposition: `measure.sh` now runs every `slides` command 10 times (`... slides <side> <limit> 1000 10`), and the summary line prints the mean, lowest and highest run of the ns per slide and of the largest update. Rerun: 131.5 ns (124.1 – 150.6) over 10 runs; the report gives the mean and range.
16. Largest slide update, 256 cells, limit 50,000. Report: 2.167 ms. Review: 1.252 ms. Command: `... slides 256 50000 1000 3`.
   Disposition: `measure.sh` now runs every `slides` command 10 times (`... slides <side> <limit> 1000 10`), and the summary line prints the mean, lowest and highest run of the ns per slide and of the largest update. Rerun: 1.108 ms (1.066 – 1.232) over 10 runs; the report gives the mean and range instead of the highest run.
17. Largest slide update, 1,024 cells, limit 500. Report: 0.930 ms. Review: 3.615 ms (run 1; runs 2 and 3 gave 1.574 and 1.816 ms). Command: `... slides 1024 500 1000 3`.
   Disposition: `measure.sh` now runs every `slides` command 10 times (`... slides <side> <limit> 1000 10`), and the summary line prints the mean, lowest and highest run of the ns per slide and of the largest update. Rerun: 1.141 ms (1.027 – 1.248) over 10 runs; the report gives the mean and range.
18. Largest slide update, 1,024 cells, limit 50,000. Report: 8.193 ms. Review: 10.042 ms. Command: `... slides 1024 50000 1000 3`.
   Disposition: `measure.sh` now runs every `slides` command 10 times (`... slides <side> <limit> 1000 10`), and the summary line prints the mean, lowest and highest run of the ns per slide and of the largest update. Rerun: 6.337 ms (5.735 – 8.833) over 10 runs; the report gives the mean and range.
19. Value without a command. The report says that the cubes held back in the sluice scenario (15 updates for B, 14 for C) all occur "at a level difference of 1". The output of `flock /home/user/measure.lock cargo run --release -q -- scenarios` prints the count of these updates but not their level difference, and no test asserts it. The statement cannot be checked by repeating a command of the report.
   Disposition: The sluice scenario now prints the level differences of the updates with a cube held back by §7.1 ("at level differences [1]" for B and C, from `flock /home/user/measure.lock ./target/release/pp2-01-water-soil scenarios`). The new test `sluice_cubes_held_back_only_at_level_difference_one` in `tests/rules.rs` asserts that B and C hold cubes back and only at a level difference of 1. The report names the printed text and the test.
20. Owner's PC command does not cover the values it names. The report row says "All values of `RT-01` and the slides per update on the owner's PC" are waiting for the owner. The PowerShell command runs `bench C` on 256, 512 and 1,024 cells and `slides 256 500 1000 3` only. `RT-01` is stated "with every candidate water rule", so rules A and B on 256 cells and the size 128 are not covered. The command itself would work on Windows: the binary finds `spec/params.toml` and `proto.toml` through the path compiled into it from `CARGO_MANIFEST_DIR`.
   Disposition: The owner's PowerShell command now runs every command of `measure.sh`: `bench` for rules A, B and C on 128, 256, 512 and 1,024 cells with 5 runs, and `slides` on 256 and 1,024 cells with limits 500, 5,000 and 50,000 with 10 runs. The row of the report names these values.

Notes on differences 1 to 18. All deterministic values matched. No pass or fail changed. The differences are timings of single updates and of short slide runs (1 to 40 ms in total per run). Their spread within one set of 3 runs is itself larger than 15% (for example 165.0 to 232.2 ns per slide in difference 13, and 0.366 to 1.858 ms in difference 6), so a repeat does not reproduce them within 15%. A correction can report the spread of these values, or measure them over more updates, instead of a single highest value.

Differences: 20
