# Hexagonal cells: measurement defaults, the first no-go and the second go

On 2026-12-12 the owner asked for a measured decision whether the world changes from square cells to hexagonal cells, with the rule that the switch happens only if hex costs at most 1.5 times square in every scenario and the server still runs 20 times faster than real time on the largest map. The first measurement gave no-go. After it the owner ordered the methods reworked and the measurement repeated; the second measurement, with thresholds committed before it ran (`ba0bbaf`), gives go (`docs/hex-switch-plan.md`, `docs/measurements/hex-vs-square.md`). The session worked without asking the owner and took the defaults below.

## Defaults the session took

1. **How the 20-times requirement is counted.** The request gave the limit (§19.4) but not the workload. The session fixed it before measuring: water per tick at an update every 4th tick; 1,000 route searches per second; a full sight computation of 2,000 observers in every tick. This counting was chosen to overstate the cost. It turned out to fail on both grids.
2. **Equal area per cell.** Both grids hold 512 × 512 cells, as the request asks. A hex cell width (centre to centre) is then 1.075 times a square cell width.
3. **Sight radius in cells.** Hex sight uses the same radii in cells as square, measured between cell centres. This follows the GDD's wording and gives hex 1.155 times the ground.
4. **One correction of the prototype after the first run.** The first hex line divided three times per step; it was rewritten without division before the reported runs, because the square line used additions only. Both versions mark the same cells. The first-version numbers are in the report.
5. **No further optimisation after a failure.** The session did not tune the hex code further after the sight ratio failed. Tuning after a failure would select a favourable result.
6. **Pushing to `main`.** `CLAUDE.md` asks for commits on `main`. A push to `main` from this session was refused by its permission settings, so the work is on the branch `claude/nifty-cray-9nvews` until the owner allows the push.

7. **Counting of the second measurement.** Routes: 8 full searches per tick, from the order rate of `PP2-02` (each of 2,400 units a new order every 15 s). Sight: 300 of 2,000 observers recomputed per tick, because a unit changes cell at most once in 10 ticks. Written before the second run.
8. **Methods of the second measurement.** Sight with one comparison per cell and hierarchical route search, the same code for both grids. The rebuild of route blocks after terrain changes was left out of the counting, because it was not foreseen; the report states it (about 0.36 ms per tick on hex).
9. **Breach balance recommendation.** Wall hit points per level are set against the table for two brutes, rather than lowering the tower protection, because the latter would also lengthen a ladder's life by half.

## Questions for the owner

**Start the change of the GDD and the specification now?** The second measurement passes its thresholds, but with three limits: the speed margin at 512 cells disappears once route blocks are rebuilt after terrain changes (hex 2.60 ms, square 3.24 ms, against 2.5 ms); water on hex is near the ratio limit (1.2 to 1.5); and the sight method differs from the exact line in 5 % of visible marks. Option 1, recommended: start with task `HX-03`, the independent review, then `HX-04` and the rest of the plan. Option 2: keep square cells.

The game-rule questions of the plan (tower footprint, breach balance, sight radius, sight method) go into `spec/questions.md` in task `HX-04`.

## Earlier question, now answered

The owner answered on 2026-12-12 by ordering the rework and a second measurement (option 2 below).

**Should a second measurement be made with new thresholds?**

- Facts: hex costs 1.23 times square for water, 0.93 times for routes and 2.24 times for sight, and the same in memory. The speed limit failed on both grids because of the workload chosen. No game rule blocks a switch. A switch would rewrite about 63 rules and 330 test numbers in nine rule files and the drawing of smoothed ground. It would also change four balance numbers: 2 attackers per side of a wall cell instead of 3, breachable wall hit points at 2/3, a 14-column support zone instead of 16, and one pile slope limit.
- Option 1, recommended: no second measurement; keep square cells. The specification and code continue unchanged.
- Option 2: a second measurement with the workload of task `PP2-02`, line tables for both grids, and thresholds fixed before it runs. It costs one session. If it passes, the switch costs many sessions of rule and drawing work.
