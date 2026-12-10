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

## Round 2

**Reviewed.** `docs/measurements/PP2-01.md` as corrected after round 1, and the code in `prototypes/PP2-01/`, against the goal part of `docs/tasks/PP2-01.md`, the lines of `RT-01` and `RT-02` in `PLAN.md` (lines 448 and 449), and GDD §3.2, §6.3, §7.1 and §7.8. The review agent of round 2 did not read the Result section of the task file or the reasoning of an earlier agent. Nothing was corrected.

**How the numbers were repeated.** On 2026-12-10, on the same machine, the review agent ran `sh prototypes/PP2-01/measure.sh` from `/home/user/wt-PP2-01` at commit `82e5de5`. The script runs every command of the report, each under `flock /home/user/measure.lock`, in the order of the tables. It ended with exit code 0 after 3 min 54 s. The review agent also ran `cd prototypes/PP2-01 && flock /home/user/measure.lock cargo run --release -q -- scenarios` and `cd prototypes/PP2-01 && flock /home/user/measure.lock cargo test --release`. The tests: 14 passed (4 in `src/fixed.rs`, 10 in `tests/rules.rs`), 0 failed. The report says 14 tests.

**Rule of comparison.** A deterministic value (a count, a number of updates, the pass or fail of a scenario) is the same only if it matches exactly. A timing is a difference if its mean over the runs differs from the reported mean by more than 15%, or if its pass or fail against its threshold changes. The report states that the largest single update varies by more than 15% from run to run. This review still applies the 15% rule to it, as the task requires, and adds whether the review mean lies inside the reported range of runs.

### Machine

| Property | Report | Review (`lscpu`, `nproc`, `free -m`, `/etc/os-release`, `uname -r`, `rustc --version`) | Same |
|---|---|---|---|
| Processor | Intel(R) Xeon(R) Processor @ 2.30GHz, KVM | Intel(R) Xeon(R) Processor @ 2.30GHz, hypervisor KVM | same |
| Cores | 4, 1 thread per core | 4, 1 thread per core; `nproc` 4 | same |
| Memory | 16,087 MiB, no swap | 16,087 MiB, swap 0 | same |
| Operating system | Ubuntu 24.04.5 LTS, Linux 6.18.44 | Ubuntu 24.04.5 LTS, 6.18.44-fc-v1478 | same |
| Rust | rustc 1.97.0 (2d8144b78 2026-07-07) | rustc 1.97.0 (2d8144b78 2026-07-07) | same |

### `RT-02`: scenarios

Command: `cd prototypes/PP2-01 && flock /home/user/measure.lock cargo run --release -q -- scenarios`, and the same command with the built binary as the last line of `measure.sh`. Both gave the same output.

| Value | Report | Review | Same |
|---|---|---|---|
| A, dam break | fail: 73 tunnel cubes dry, 1 body not level | FAIL, 73 of 73 dry, 1 body not level | same |
| A, U-shaped tunnel | fail: left +2, right -5 | FAIL, left 2, right -5 | same |
| A, pond | fail: 37 cubes added | FAIL, 37 cubes added | same |
| A, sluice | fail, the flow does not fall | FAIL, first flow 3.592, last flow 3.592 | same |
| B, dam break | pass, at rest after update 140 | PASS, 140 | same |
| C, dam break | pass, at rest after update 57 | PASS, 57 | same |
| B and C, U-shaped tunnel | pass, both at -2, at rest after update 12 | PASS, -2 and -2, 12 (B and C) | same |
| B and C, pond | pass, 576 cubes | PASS, 576 of 576 (B and C) | same |
| B, sluice | pass; 263 of 278 updates; 15 held back; 0 by an empty source | PASS; 263; 278; 15; 0 | same |
| C, sluice | pass; 149 of 163 updates; 14 held back; 0 by an empty source | PASS; 149; 163; 14; 0 | same |
| Level differences of held-back updates | [1] for B and C | `at level differences [1]` for B and C | same |
| Largest difference to the orifice equation | \(9.7\times10^{-11}\) cubes per update | 9.72e-11 (B and C) | same |
| First and last flow (B, C) | 3.592 and 1.347 cubes per update | 3.592 and 1.347 | same |
| Flow at equal levels | 0 cubes in 100 updates | 0 cubes | same |
| Volume conserved in every scenario | true | true in all 12 | same |

### `RT-01`: benchmark

Command: `cd prototypes/PP2-01 && flock /home/user/measure.lock ./target/release/pp2-01-water-soil bench <rule> <side> 1200 5`, as run by `measure.sh`. The review values are the "summary" lines of that run.

The map contents (reservoir cubes, tunnel cubes, springs, sluices, pile sites), the water moves and the soil slides matched the report exactly in all 12 rows and in all 5 runs of each row. "Volume conserved" was true in all 60 runs.

| Side | Rule | Mean per tick, ms: report mean (min – max) | Review mean (min – max) | Change | Same |
|---|---|---|---|---|---|
| 128 | A | 0.0022 (0.0021 – 0.0023) | 0.0023 (0.0023 – 0.0023) | +5% | same |
| 128 | B | 0.158 (0.153 – 0.165) | 0.1610 (0.1566 – 0.1701) | +2% | same |
| 128 | C | 0.0235 (0.0227 – 0.0257) | 0.0404 (0.0289 – 0.0453) | +72% | difference 1 |
| 256 | A | 0.0050 (0.0049 – 0.0053) | 0.0050 (0.0050 – 0.0051) | 0% | same |
| 256 | B | 2.474 (2.355 – 2.647) | 2.825 (2.575 – 3.344) | +14% | same; fail in both |
| 256 | C | 0.082 (0.075 – 0.092) | 0.1677 (0.1084 – 0.1927) | +105% | difference 2; pass in both |
| 512 | A | 0.0177 (0.0175 – 0.0180) | 0.0241 (0.0232 – 0.0253) | +36% | difference 3 |
| 512 | B | 8.251 (8.061 – 8.526) | 8.601 (8.205 – 9.392) | +4% | same |
| 512 | C | 0.498 (0.420 – 0.586) | 0.438 (0.418 – 0.460) | -12% | same; pass in both |
| 1,024 | A | 0.069 (0.060 – 0.100) | 0.0622 (0.0550 – 0.0793) | -10% | same |
| 1,024 | B | 19.441 (18.551 – 19.983) | 19.186 (18.346 – 20.030) | -1% | same |
| 1,024 | C | 1.866 (1.675 – 2.191) | 1.961 (1.748 – 2.116) | +5% | same; fail in both |

| Side | Rule | First 10 s, ms: report mean (min – max) | Review mean (min – max) | Change | Same |
|---|---|---|---|---|---|
| 128 | A | 0.0014 (0.0013 – 0.0016) | 0.0014 (0.0014 – 0.0015) | 0% | same |
| 128 | B | 0.630 (0.599 – 0.663) | 0.644 (0.622 – 0.695) | +2% | same |
| 128 | C | 0.0279 (0.0270 – 0.0288) | 0.0526 (0.0507 – 0.0543) | +89% | difference 4 |
| 256 | A | 0.0038 (0.0035 – 0.0046) | 0.0036 (0.0035 – 0.0038) | -5% | same |
| 256 | B | 4.279 (4.111 – 4.466) | 4.673 (4.276 – 5.493) | +9% | same |
| 256 | C | 0.110 (0.106 – 0.114) | 0.191 (0.111 – 0.243) | +74% | difference 5 |
| 512 | A | 0.0130 (0.0127 – 0.0132) | 0.0177 (0.0131 – 0.0203) | +36% | difference 6 |
| 512 | B | 8.065 (7.643 – 8.600) | 8.698 (7.570 – 10.393) | +8% | same |
| 512 | C | 0.527 (0.481 – 0.645) | 0.492 (0.473 – 0.540) | -7% | same |
| 1,024 | A | 0.066 (0.056 – 0.101) | 0.0599 (0.0499 – 0.0735) | -9% | same |
| 1,024 | B | 23.352 (22.451 – 24.866) | 21.502 (20.755 – 22.773) | -8% | same |
| 1,024 | C | 1.972 (1.757 – 2.410) | 2.237 (1.813 – 2.607) | +13% | same |

| Side | Rule | Largest single update, ms: report mean (min – max) | Review mean (min – max) | Change | Review mean inside reported range | Same |
|---|---|---|---|---|---|---|
| 128 | A | 0.032 (0.024 – 0.047) | 0.031 (0.025 – 0.043) | -3% | yes | same |
| 128 | B | 5.25 (5.04 – 5.33) | 6.215 (5.197 – 9.054) | +18% | no | difference 7 |
| 128 | C | 0.95 (0.15 – 3.70) | 0.393 (0.281 – 0.517) | -59% | yes | difference 8 |
| 256 | A | 0.098 (0.042 – 0.172) | 0.082 (0.062 – 0.106) | -16% | yes | difference 9 |
| 256 | B | 35.8 (33.3 – 42.2) | 45.402 (33.915 – 69.147) | +27% | no | difference 10 |
| 256 | C | 1.45 (1.12 – 2.43) | 2.072 (1.569 – 3.167) | +43% | yes | difference 11; below 4.0 ms in every run of both |
| 512 | A | 0.171 (0.159 – 0.189) | 0.293 (0.262 – 0.366) | +71% | no | difference 12 |
| 512 | B | 79.8 (60.0 – 98.1) | 92.284 (71.942 – 108.537) | +16% | yes | difference 13 |
| 512 | C | 5.17 (4.19 – 7.27) | 5.132 (4.124 – 8.398) | -1% | yes | same |
| 1,024 | A | 0.64 (0.56 – 0.80) | 0.566 (0.475 – 0.714) | -12% | yes | same |
| 1,024 | B | 310.9 (253.7 – 404.9) | 311.553 (289.132 – 339.002) | 0% | yes | same |
| 1,024 | C | 20.0 (16.3 – 27.6) | 22.346 (16.514 – 30.097) | +12% | yes | same; above 10 ms in every run of both |

Pass and fail against the threshold of 1.0 ms mean per tick: no change. On 256 cells, A is below, B fails in every run, C passes in every run (highest run 0.1927 ms). With candidate C, 128 and 512 cells pass in every run and 1,024 cells fails in every run. `RT-01` passes in both.

**Check run of the disturbed rows.** The rows of candidate C on 128 and 256 cells (differences 1, 2, 4, 5) were slow in the `measure.sh` run: in 4 of the 5 runs of each row, the mean per tick was 0.0417 to 0.0453 ms (128) and 0.1725 to 0.1927 ms (256); the 5th run gave 0.0289 and 0.1084 ms. `ps aux` showed no other process using the processor after the run. The review agent ran the two commands twice more, each under the lock: `flock /home/user/measure.lock ./target/release/pp2-01-water-soil bench C 128 1200 5` gave a mean per tick of 0.0241 ms (0.0232 – 0.0261) and 0.0247 ms (0.0235 – 0.0287), within 15% of the report; `flock /home/user/measure.lock ./target/release/pp2-01-water-soil bench C 256 1200 5` gave 0.0756 ms (0.0739 – 0.0797) and 0.0985 ms (0.0904 – 0.1122), -8% and +20% from the report. The first 10 s gave 0.0292 and 0.0297 ms (128) and 0.1107 and 0.1267 ms (256). The cause of the slow `measure.sh` run is not known; a load outside the lock on the shared virtual machine is possible. The differences are recorded from the `measure.sh` run, as the task requires.

### Soil slides per update

Command: `cd prototypes/PP2-01 && flock /home/user/measure.lock ./target/release/pp2-01-water-soil slides <side> <limit> 1000 10`, as run by `measure.sh`.

The slides (10,584 on 256 cells; 173,400 on 1,024 cells), the updates (23, 4, 2; 348, 36, 5) and the columns checked (91,728; 1,502,800) matched exactly in all 10 runs of every row.

| Side | Limit | ns per slide: report mean (min – max) | Review mean (min – max) | Change | Same |
|---|---|---|---|---|---|
| 256 | 500 | 118.6 (98.0 – 266.1) | 100.6 (97.7 – 106.2) | -15.2% | difference 14 |
| 256 | 5,000 | 125.3 (99.7 – 320.9) | 102.6 (99.0 – 114.4) | -18% | difference 15 |
| 256 | 50,000 | 104.7 (100.7 – 116.5) | 139.0 (104.8 – 410.1) | +33% | difference 16 |
| 1,024 | 500 | 125.1 (117.6 – 131.6) | 117.2 (113.0 – 121.0) | -6% | same |
| 1,024 | 5,000 | 128.9 (117.5 – 135.6) | 120.5 (114.4 – 125.1) | -7% | same |
| 1,024 | 50,000 | 131.5 (124.1 – 150.6) | 117.2 (110.5 – 120.2) | -11% | same |

| Side | Limit | Largest update, ms: report mean (min – max) | Review mean (min – max) | Change | Same |
|---|---|---|---|---|---|
| 256 | 500 | 0.152 (0.072 – 0.808) | 0.085 (0.072 – 0.129) | -44% | difference 17 |
| 256 | 5,000 | 0.778 (0.502 – 2.806) | 0.532 (0.504 – 0.567) | -32% | difference 18 |
| 256 | 50,000 | 1.108 (1.066 – 1.232) | 1.471 (1.109 – 4.341) | +33% | difference 19 |
| 1,024 | 500 | 1.141 (1.027 – 1.248) | 0.998 (0.898 – 1.096) | -13% | same |
| 1,024 | 5,000 | 1.696 (1.483 – 2.229) | 1.556 (1.440 – 1.648) | -8% | same |
| 1,024 | 50,000 | 6.337 (5.735 – 8.833) | 5.369 (5.076 – 5.722) | -15.3% | difference 20 |

Values the report computes from these tables, recomputed by the review agent from the review run with the formula of the report (time left in 4.0 ms per update, divided by the highest cost per slide of any run):

| Value | Report | Review | Change | Same |
|---|---|---|---|---|
| Highest cost per slide of a single run | 320.9 ns (256 cells, limit 5,000) | 410.1 ns (256 cells, limit 50,000) | +28% | difference 21 |
| Slides that fit in the time left of one update on 256 cells, from the highest run of C | 11,323 (from 0.0916 ms per tick and 320.9 ns) | 7,874 (from 0.1927 ms per tick and 410.1 ns) | -30% | difference 22 |
| The same with the largest update of C in the highest run | 4,886 (from 2.432 ms) | 2,031 (from 3.167 ms) | -58% | difference 23 |
| Cost of 500 slides per update at the highest cost | 0.160 ms | 0.205 ms | +28% | difference 24 |
| Updates for a collapse of 173,400 slides at 500 per update | 348 | 348 | 0 | same |
| Columns checked per slide | 8.7 | 91,728 / 10,584 = 8.67; 1,502,800 / 173,400 = 8.67 | 0 | same |

### Other checks

- **Integers only.** The rule code (`world.rs`, `water.rs`, `soil.rs`, `sim.rs`, `fixed.rs`, `params.rs`) has no `f32` or `f64` (`grep -nE "f32|f64"`). Floating point occurs only in `main.rs` and `bench.rs` (timing and printing) and in `scenarios.rs` lines 348 to 355 and 397 to 398 (the comparison with the orifice equation and its printed text). This agrees with the report.
- **A command for every number.** Every number of the report tables is printed by a command of the report. The derived values (slides that fit, cost of 500 slides) are computed from printed values, and the report gives the formula.
- **Thresholds.** `RT-01`: "Water and soil together take more than 1.0 ms mean per tick (proposed) on a 256-cell map with every candidate water rule" (`PLAN.md` line 448). `RT-02`: "No candidate passes all four within the time of `RT-01`" (line 449). The report uses both as written. The 4.0 ms per update and the 10 ms per update at the server speed factor of 20 follow from 1.0 ms × 4 ticks and 50 ms / 20 × 4 ticks.
- **Rule values.** `src/params.rs` reads `spec/params.toml`. The values there are: `terrain.level.min` -7, `terrain.level.max` 7, `soil.pile.slope_max` 1, `soil.pile.diagonal_slope_max` 2, `soil.slide.tick_count_max` 500, `sim.tick.rate` 20, `sim.slow_update.interval` 4, `water.sluice.discharge_coefficient` 0.6, `water.gravity.acceleration` 7.0. The report states the same values.
- **Agreement with the GDD.** §3.2: a cell has the 15 levels of §3.1; the prototype uses -7 to +7. §6.3: `src/soil.rs` checks all 8 neighbours, lets the top cube slide only if it is soil (stone, ore and crystal never slide), moves it to the lowest neighbour that it stands above by more than 1 level (grid) or 2 levels (diagonal), processes columns in a first-in-first-out order, and stops at the limit per update. §7.1: water is counted in whole cubes, and a spring fills only up to its own level (pond scenario: 576 of 576, 0 cubes above). §7.8: the flow is \(Q=C_d A\sqrt{2g\Delta h}\), counted up per update, falls as the levels approach, and is 0 at equal levels. The prototype has no shored space, so the exception of §6.3 for shored space is not exercised.
- **Machine of the automated build.** Marked "not measured" because this session may not change `.github/`. Correct.
- **Owner's PC.** Marked "waiting for the owner". The PowerShell command runs the same `bench` and `slides` commands as `measure.sh` (rules A, B, C on 128, 256, 512, 1,024 cells, 5 runs; slides on 256 and 1,024 cells with limits 500, 5,000, 50,000, 10 runs). The binary is named `pp2-01-water-soil` (`Cargo.toml`), so `.\target\release\pp2-01-water-soil.exe` is the path Cargo builds on Windows. The command does not run `scenarios`; the scenario results are deterministic and do not depend on the machine, so the command covers every value the row names.
- **Crate.** `Cargo.toml` holds an empty `[workspace]` table; `Cargo.lock` and `.gitignore` (`target/`) are committed.

### Differences

All deterministic values matched. No pass or fail against a threshold changed. Every difference below is a timing.

1. Mean per tick, C, 128 cells. Report: 0.0235 ms (0.0227 – 0.0257). Review: 0.0404 ms (0.0289 – 0.0453), +72%. Two check runs gave 0.0241 and 0.0247 ms. Command: `cd prototypes/PP2-01 && flock /home/user/measure.lock ./target/release/pp2-01-water-soil bench C 128 1200 5`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: Mean per tick, C, 128 cells: 0.0272 ms (sets 0.0238 – 0.0326; runs 0.0234 – 0.0557). The review value 0.0404 ms lies above the new set range; the new highest run 0.0557 ms covers it. Pass in every run.
2. Mean per tick, C, 256 cells. Report: 0.082 ms (0.075 – 0.092). Review: 0.1677 ms (0.1084 – 0.1927), +105%; below 1.0 ms in every run. Two check runs gave 0.0756 and 0.0985 ms. Command: `... bench C 256 1200 5`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: Mean per tick, C, 256 cells: 0.0830 ms (sets 0.0755 – 0.0955; runs 0.0743 – 0.1183). Pass against 1.0 ms in every run.
3. Mean per tick, A, 512 cells. Report: 0.0177 ms (0.0175 – 0.0180). Review: 0.0241 ms (0.0232 – 0.0253), +36%. Command: `... bench A 512 1200 5`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: Mean per tick, A, 512 cells: 0.0236 ms (sets 0.0178 – 0.0316; runs 0.0173 – 0.0324). The review value 0.0241 ms lies inside the set range.
4. Mean per tick in the first 10 s, C, 128 cells. Report: 0.0279 ms (0.0270 – 0.0288). Review: 0.0526 ms (0.0507 – 0.0543), +89%. Check runs: 0.0292 and 0.0297 ms. Command: `... bench C 128 1200 5`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: First 10 s, C, 128 cells: 0.0341 ms (sets 0.0294 – 0.0419; runs 0.0279 – 0.0651).
5. Mean per tick in the first 10 s, C, 256 cells. Report: 0.110 ms (0.106 – 0.114). Review: 0.191 ms (0.111 – 0.243), +74%. Check runs: 0.1107 and 0.1267 ms. Command: `... bench C 256 1200 5`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: First 10 s, C, 256 cells: 0.119 ms (sets 0.107 – 0.140; runs 0.105 – 0.265).
6. Mean per tick in the first 10 s, A, 512 cells. Report: 0.0130 ms (0.0127 – 0.0132). Review: 0.0177 ms (0.0131 – 0.0203), +36%. Command: `... bench A 512 1200 5`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: First 10 s, A, 512 cells: 0.0167 ms (sets 0.0130 – 0.0224; runs 0.0125 – 0.0232). The review value 0.0177 ms lies inside the set range.
7. Largest single update, B, 128 cells. Report: 5.25 ms (5.04 – 5.33). Review: 6.215 ms (5.197 – 9.054), +18%, outside the reported range. Command: `... bench B 128 1200 5`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: Largest single update, B, 128 cells: 5.84 ms (sets 5.40 – 6.34; runs 5.26 – 9.64). The review value 6.215 ms lies inside the set range.
8. Largest single update, C, 128 cells. Report: 0.95 ms (0.15 – 3.70). Review: 0.393 ms (0.281 – 0.517), -59%, inside the reported range. Command: `... bench C 128 1200 5`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: Largest single update, C, 128 cells: 0.42 ms (sets 0.26 – 0.86; runs 0.15 – 2.49). The review value 0.393 ms lies inside the set range.
9. Largest single update, A, 256 cells. Report: 0.098 ms (0.042 – 0.172). Review: 0.082 ms (0.062 – 0.106), -16%, inside the reported range. Command: `... bench A 256 1200 5`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: Largest single update, A, 256 cells: 0.081 ms (sets 0.058 – 0.144; runs 0.043 – 0.281). The review value 0.082 ms lies inside the set range.
10. Largest single update, B, 256 cells. Report: 35.8 ms (33.3 – 42.2). Review: 45.402 ms (33.915 – 69.147), +27%, outside the reported range. Command: `... bench B 256 1200 5`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: Largest single update, B, 256 cells: 39.7 ms (sets 38.0 – 42.0; runs 33.7 – 59.0). The review value 45.4 ms lies above the set range and inside the run range.
11. Largest single update, C, 256 cells. Report: 1.45 ms (1.12 – 2.43). Review: 2.072 ms (1.569 – 3.167), +43%, inside the reported range; the highest run, 3.167 ms, is above the reported highest run, 2.43 ms. The statement "below the 4.0 ms that 4 ticks of 1.0 ms allow" holds in every run. Command: `... bench C 256 1200 5`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: Largest single update, C, 256 cells: 1.43 ms (sets 1.18 – 2.13; runs 1.11 – 3.70). The review value 2.072 ms lies inside the set range. Below 4.0 ms in every run.
12. Largest single update, A, 512 cells. Report: 0.171 ms (0.159 – 0.189). Review: 0.293 ms (0.262 – 0.366), +71%, outside the reported range. Command: `... bench A 512 1200 5`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: Largest single update, A, 512 cells: 0.38 ms (sets 0.17 – 1.01; runs 0.15 – 3.45). The review value 0.293 ms lies inside the set range.
13. Largest single update, B, 512 cells. Report: 79.8 ms (60.0 – 98.1). Review: 92.284 ms (71.942 – 108.537), +16%, inside the reported range. Command: `... bench B 512 1200 5`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: Largest single update, B, 512 cells: 88.5 ms (sets 75.1 – 100.6; runs 62.0 – 145.7). The review value 92.3 ms lies inside the set range.
14. ns per slide, 256 cells, limit 500. Report: 118.6 (98.0 – 266.1). Review: 100.6 (97.7 – 106.2), -15.2%. Command: `cd prototypes/PP2-01 && flock /home/user/measure.lock ./target/release/pp2-01-water-soil slides 256 500 1000 10`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: ns per slide, 256 cells, limit 500: 113.0 (sets 101.1 – 158.0; runs 97.3 – 306.6), from 50 runs. The review value 100.6 lies inside the set range.
15. ns per slide, 256 cells, limit 5,000. Report: 125.3 (99.7 – 320.9). Review: 102.6 (99.0 – 114.4), -18%. Command: `... slides 256 5000 1000 10`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: ns per slide, 256 cells, limit 5,000: 113.8 (sets 99.3 – 134.1; runs 96.3 – 323.8), from 50 runs. The review value 102.6 lies inside the set range.
16. ns per slide, 256 cells, limit 50,000. Report: 104.7 (100.7 – 116.5). Review: 139.0 (104.8 – 410.1), +33%. Command: `... slides 256 50000 1000 10`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: ns per slide, 256 cells, limit 50,000: 135.2 (sets 103.8 – 243.8; runs 100.6 – 585.4), from 50 runs. The review value 139.0 lies inside the set range.
17. Largest slide update, 256 cells, limit 500. Report: 0.152 ms (0.072 – 0.808). Review: 0.085 ms (0.072 – 0.129), -44%. Command: `... slides 256 500 1000 10`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: Largest slide update, 256 cells, limit 500: 0.136 ms (sets 0.080 – 0.341; runs 0.072 – 1.344). The review value 0.085 ms lies inside the set range.
18. Largest slide update, 256 cells, limit 5,000. Report: 0.778 ms (0.502 – 2.806). Review: 0.532 ms (0.504 – 0.567), -32%. Command: `... slides 256 5000 1000 10`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: Largest slide update, 256 cells, limit 5,000: 0.613 ms (sets 0.516 – 0.788; runs 0.489 – 2.734). The review value 0.532 ms lies inside the set range.
19. Largest slide update, 256 cells, limit 50,000. Report: 1.108 ms (1.066 – 1.232). Review: 1.471 ms (1.109 – 4.341), +33%. Command: `... slides 256 50000 1000 10`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: Largest slide update, 256 cells, limit 50,000: 1.431 ms (sets 1.099 – 2.580; runs 1.064 – 6.196). The review value 1.471 ms lies inside the set range.
20. Largest slide update, 1,024 cells, limit 50,000. Report: 6.337 ms (5.735 – 8.833). Review: 5.369 ms (5.076 – 5.722), -15.3%. Command: `... slides 1024 50000 1000 10`.
   Disposition: Noise of a shared virtual machine; no code change was needed. The value was measured again in 5 sets of `measure.sh` (`prototypes/PP2-01/measure-sets.sh`); the report now gives the mean of the 5 set means, the range of the set means and the range of the 25 single runs. New value: Largest slide update, 1,024 cells, limit 50,000: 5.990 ms (sets 5.010 – 8.372; runs 4.817 – 21.219). The review value 5.369 ms lies inside the set range.
21. Highest cost per slide of a single run. Report: 320.9 ns (256 cells, limit 5,000). Review: 410.1 ns (256 cells, limit 50,000), +28%. Commands: the six `slides` commands of `measure.sh`.
   Disposition: The report no longer derives values from one highest single run. It names the highest row mean, 135.2 ns per slide, as the cost per slide, and the highest single run of all 300 slide runs, 585.4 ns (256 cells, limit 50,000), as an observed outlier. `prototypes/PP2-01/aggregate.py` prints both.
22. Slides that fit in the time left of one update on 256 cells. Report: 11,323 (from 0.0916 ms per tick and 320.9 ns). Review: 7,874 (from 0.1927 ms per tick, the highest run of difference 2, and 410.1 ns), -30%. Commands: `... bench C 256 1200 5` and the six `slides` commands. The value depends on the two highest single runs, which a repeat does not reproduce within 15%.
   Disposition: As the review proposed, the slides that fit are now derived from the means: 27,121 slides from 0.0830 ms per tick and 135.2 ns per slide (`aggregate.py`, line "derived"). The highest single runs taken together give a lower bound of 6,024 slides (0.1183 ms per tick, 585.4 ns). Both are stated in the report.
23. The same with the largest update of C in the highest run. Report: 4,886 (from 2.432 ms). Review: 2,031 (from 3.167 ms), -58%. Commands as in difference 22.
   Disposition: Derived from the mean largest single update of C on 256 cells, 1.430 ms: 19,004 slides. Lower bound from the highest largest single update, 3.698 ms, and 585.4 ns: 515 slides, still above the 500 of §19.4.
24. Cost of 500 slides per update at the highest cost per slide. Report: 0.160 ms per update. Review: 0.205 ms per update, +28%. Commands: the six `slides` commands.
   Disposition: The cost of 500 slides is now 0.068 ms per update at the highest row mean of 135.2 ns, and 0.293 ms per update at the highest single run of 585.4 ns. Both are stated in the report.

Notes on the differences. Differences 1, 2, 4 and 5 come from one slow `measure.sh` run of candidate C on 128 and 256 cells; two check runs of each command agree with the report within 15%, except one check run of C on 256 cells at +20%. Differences 7 to 13 and 17 to 20 are single updates, whose spread the report already names. Differences 14 to 16 come from single runs of about 1 ms in total on 256 cells, where one interruption raises the cost per slide (the review run 410.1 ns, the report run 320.9 ns). Differences 21 to 24 follow from the highest single runs. A correction can state the slides that fit as a range over repeated `measure.sh` runs, or derive them from the mean per slide and the mean per tick with the highest runs named as observed outliers, instead of one figure from the highest single run of one set of runs.

Differences: 24
