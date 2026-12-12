# Plan of the switch from square cells to hexagonal cells

This file holds the decision whether Undermine Time changes its world from square cells to hexagonal cells. Tasks `HX-01` and `HX-02` of `STATUS.md` write it. The decision is **no-go**, so the file holds the report and no task list of a change.

## Rollback point

The commit of `main` before the first change of this work is `3a014ab` ("Revert \"Add Godot development guide for Undermine Time\""). The no-go leaves `GDD.md`, `spec/`, `crates/`, `tools/` and `godot/` as they were at that commit; this work added only `prototypes/HX-01/`, two files in `docs/measurements/`, one file in `docs/decisions/`, this file and lines of `STATUS.md`.

## 1. Decision: no-go

The thresholds were committed in `docs/measurements/hex-vs-square.md` (commit `e506530`) before the prototype ran:

1. hex divided by square at most 1.5 in each of five scenarios;
2. on the largest map (512 × 512 cells, §3.2), the hex grid's per-tick cost of water, routes and sight together at most 2.5 ms, which is 20 times real time at 20 ticks per second (§19.4), counted as: water per tick with an update every 4th tick; 1,000 route searches divided by 20; one full sight computation of 2,000 observers in every tick.

Measured on a 4-core shared virtual machine, release build, 5 runs per scenario and grid:

| Scenario | Square | Hex | Ratio | Threshold |
|---|---|---|---|---|
| Water, ms per tick | 0.101 | 0.125 | 1.23 | pass |
| Routes, ms for 1,000 searches | 1,361.8 | 1,263.6 | 0.93 | pass |
| Sight, ms for 2,000 observers | 18.15 | 40.68 | 2.24 | **fail** |
| Memory per map, bytes | 38,010,880 | 38,010,880 | 1.00 | pass |
| Snapshot entry per changed cell, bytes | 9 | 9 | 1.00 | pass |
| Determinism (one state hash in 5 runs) | yes | yes | — | pass |
| Per-tick total at 512 cells, ms | 86.3 | 104.0 | — | **fail** (limit 2.5) |

Threshold 1 fails for sight and threshold 2 fails, so the result is no-go. No change is made to `GDD.md`, the specification or the code. Phases C and D of the request are not performed.

**Blockers.** The rule review (`docs/measurements/hex-switch-research.md`, section A4) found no rule that cannot be restated for hex. The no-go rests on the measurement alone:

- Sight costs 2.24 times as much on hex. One part follows from the rules: with the same number of cells, a radius stated in cells covers 1.155 times the ground on hex. The other part is the cost of the hex line in this implementation: longer lines in steps and three running coordinates per step instead of two.
- The 2.5 ms limit fails on the square grid as well (86.3 ms). The counting of 1,000 route searches per second is heavier than any workload the GDD states. The threshold therefore cannot separate the grids. Still, it was fixed before the measurement and may not change afterwards.

## 2. What a new attempt would need

A switch can be reconsidered only through a new measurement whose thresholds are fixed before it runs. A future session can use these findings:

- **Workload.** Count routes and sight by the workload of task `PP2-02` (2,400 units, 100 terrain changes per second), which the square grid already passes (`docs/measurements/PP2-02.md`), so that the speed limit tests the grid and not the counting.
- **Sight at equal ground.** Decide first whether hex radii keep their number of cells (more ground) or their ground distance (radius divided by 1.075). This is a rule question, because the player sees how far a unit sees.
- **Equal line cost.** Use precomputed line tables for both grids, so that the line algorithm costs the same on both.
- **Design decisions** already worked out in section A2 of the research file: pointy-top hexes, offset (column, row) storage and protocol, hex distance, a 4-hex tower and a 9-hex farm, a 14-column support zone, 2 units per side of a wall cell with the breach table at 2/3, one pile limit, cell width as the centre distance with 31.7° kept.

The largest cost of a switch outside the server is the drawing of smoothed ground (V-TERRAIN.006 to .008 rest on a cubic lattice) and the rewrite of about 63 rules and about 330 expected numbers in nine rule files. A switch is cheapest before the files `W3`, `W4`, `S1`, `S2`, `U4`, `X1`, `E2`, `W7` and `V5` are written, because they will hold most of the footprint, wall, pile and support-zone rules.

## 3. Defaults taken and questions for the owner

The defaults are listed in `docs/decisions/2026-12-12-hex-switch-measurement.md`. One question for the owner is recorded there with its recommended option: whether to order a second measurement with new thresholds fixed in advance (recommended: no, keep the square grid). It is not a game rule, so it is not in `spec/questions.md`.

## 4. Reviews

A review of this decision by a session that reads no conversation of this one (`CLAUDE.md`, rule 8) is task `HX-03` of `STATUS.md`: it reruns `prototypes/HX-01/measure.sh`, checks the numbers above against the thresholds committed in `e506530`, and writes `docs/tasks/HX-03-review.md`.
