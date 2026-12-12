# Hexagonal cells: measurement defaults, the first no-go and the second go

On 2026-12-12 the owner asked for a measured decision whether the world changes from square cells to hexagonal cells, with the rule that the switch happens only if hex costs at most 1.5 times square in every scenario and the server still runs 20 times faster than real time on the largest map. The first measurement gave no-go. After it the owner ordered the methods reworked and the measurement repeated. The second measurement, with thresholds committed before it ran (`ba0bbaf`), gives go for its recorded set and for a route method added after the thresholds only (`docs/hex-switch-plan.md`, `docs/measurements/hex-vs-square.md`). Review `HX-03` (`docs/tasks/HX-03-review.md`) found that water failed the ratio threshold in 3 of its 4 sets, and that the route method fixed in `ba0bbaf` fails the per-tick threshold. The owner ordered the switch on 2026-12-12 (`docs/decisions/2026-12-12-hex-switch.md`, section 1), before these facts were known. The session worked without asking the owner and took the defaults below.

## Defaults the session took

1. **How the 20-times requirement is counted.** The request gave the limit (§19.4) but not the workload. The session fixed it before measuring: water per tick at an update every 4th tick; 1,000 route searches per second; a full sight computation of 2,000 observers in every tick. This counting was chosen to overstate the cost. It turned out to fail on both grids.
2. **Equal area per cell.** Both grids hold 512 × 512 cells, as the request asks. A hex cell width (centre to centre) is then 1.075 times a square cell width. The plan chooses a different cell width for the game: the distance between the centres of two neighbouring cells, equal to today's square width (`docs/hex-switch-plan.md`, section 2, row "Cell width"). The measured costs depend on cell counts only, so this choice does not change them.
3. **Sight radius in cells.** Hex sight uses the same radii in cells as square, measured between cell centres. In the measurement, with equal area per cell, a radius of R cells covers 1.155 times the ground. With the cell width the plan chooses, a radius of R cell widths covers the same ground as today and 1.155 times as many cells. A map of the same cell count then covers 13.4 % less ground, so each radius covers 1.155 times the share of the map. A radius reaches R columns along a row but 1.155 R rows across rows, while a unit crosses one row per step. Question `Q-GEN-073` asks the owner about this.
4. **One correction of the prototype after the first run.** The first hex line divided three times per step; it was rewritten without division before the reported runs, because the square line used additions only. Both versions mark the same cells. The first-version numbers are in the report.
5. **No further optimisation after a failure.** The session did not tune the hex code further after the sight ratio failed. Tuning after a failure would select a favourable result.
6. **Pushing to `main`** (past). A push to `main` from the session of the first measurement was refused by its permission settings, so the work stood for a time on the branch `claude/nifty-cray-9nvews`. The work is now on `main`.

7. **Counting of the second measurement.** Routes: 8 full searches per tick, from the order rate of `PP2-02` (each of 2,400 units a new order every 15 s). Sight: 300 of 2,000 observers recomputed per tick, because a unit changes cell at most once in 10 ticks. Written before the second run.
8. **Methods of the second measurement.** Sight with one comparison per cell and hierarchical route search, the same code for both grids. The rebuild of route blocks after terrain changes was left out of the counting, because it was not foreseen; the report states it (at least 0.36 ms per tick on hex, counting one block per change).
9. **Breach balance recommendation.** Wall hit points per level are set against the table for two brutes, rather than lowering the tower protection, because the latter would also lengthen a ladder's life by half.
10. **Route method after a failed result (deviation).** Commit `ba0bbaf` fixed a flat route search before any code ran (`src/path2.rs`). That search fails the per-tick threshold on both grids (5.3 – 6.0 ms per tick on hex, 7.7 – 8.3 ms on square). The hierarchical search (`src/hpa.rs`) on which the go rests is not named in `ba0bbaf`. It was written after the times of `path2.rs` had been seen and had failed threshold 2. The reason given for it is the owner's order of the second measurement: "research how other RTS and 4X games solve it and solve it properly". Default 5 states that a change after a failure selects a favourable result; this change is one, and the go does not follow from `ba0bbaf` alone.

## Questions for the owner

**Start the change of the GDD and the specification now?** Answered: on 2026-12-12 the owner ordered the switch performed (`docs/decisions/2026-12-12-hex-switch.md`, section 1). The order stands. It was given before review `HX-03` found the facts below, which section 5 of that file records and which are reported to the owner with the result of the work:

1. The go by the thresholds of `ba0bbaf` holds only for the recorded set and the route method added later. Water on hex measured 1.23 to 1.65 times water on square across 9 sets of 5 runs: the 5 sets of `HX-01` passed (1.23 in the first measurement, 1.46 recorded, 1.36 for three extra sets together), and 3 of the 4 sets of the review failed the threshold of 1.5 (1.526, 1.510, 1.653; the fourth gave 1.439). The thresholds fix no rule for repeated sets. Water costs about 0.19 ms per tick on hex at 512 cells, 8 % of the 2.5 ms limit; the water task `PR1-02` must meet `RT-01`, 1.0 ms on 256 cells.
2. The route method fixed in `ba0bbaf` fails the per-tick threshold on both grids; the method that passes was written after that failure was seen (default 10). Its routes take on average 1.064 times, and at worst 1.327 times, the time of the fastest route (`Q-GEN-075`).
3. Rebuilding route blocks after terrain changes adds at least 0.36 ms per tick on hex: the hex total is at least 2.60 ms and the square total at least 3.24 ms, against 2.5 ms.
4. With 2,400 units the sight term is 340 of 2,000 observers per tick, not 300: the hex total is then 2.42 ms (recorded set) or 2.58 ms (review run).
5. The sight method differs from the exact line in 5 % of visible marks (`Q-GEN-074`).

Square cells measured a larger per-tick total than hex cells in both sets for which the total was computed: 2.564 ms against 2.241 ms (recorded set) and 2.827 ms against 2.409 ms (review run).

The game-rule questions of the plan (tower footprint, breach balance, sight radius, sight method, route quality) are `Q-GEN-071` to `Q-GEN-076` in `spec/questions.md`, written by task `HX-04`. The correction of review `HX-03` added `Q-GEN-077` (map height and symmetry).

## Earlier question, now answered

The owner answered on 2026-12-12 by ordering the rework and a second measurement (option 2 below).

**Should a second measurement be made with new thresholds?**

- Facts: hex costs 1.23 times square for water, 0.93 times for routes and 2.24 times for sight, and the same in memory. The speed limit failed on both grids because of the workload chosen. No game rule blocks a switch. A switch would rewrite about 63 rules and 330 test numbers in nine rule files and the drawing of smoothed ground. It would also change four balance numbers: 2 attackers per side of a wall cell instead of 3, breachable wall hit points at 2/3, a 14-column support zone instead of 16, and one pile slope limit.
- Option 1, recommended: no second measurement; keep square cells. The specification and code continue unchanged.
- Option 2: a second measurement with the workload of task `PP2-02`, line tables for both grids, and thresholds fixed before it runs. It costs one session. If it passes, the switch costs many sessions of rule and drawing work.
