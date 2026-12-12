# Plan of the switch from square cells to hexagonal cells

This file holds the decision whether Undermine Time changes its world from square cells to hexagonal cells, and the ordered tasks that perform the change. Tasks `HX-01` and `HX-02` of `STATUS.md` write it.

## Rollback point

The commit of `main` before the first change of this work is `3a014ab` ("Revert \"Add Godot development guide for Undermine Time\""). Restoring `GDD.md`, `spec/`, `crates/`, `tools/` and `godot/` to that commit undoes every change of the switch. Up to the commit that adds this version of the plan, the work changed none of those paths.

## 1. Decision

**First measurement (thresholds `e506530`): no-go.** Sight on hex cost 2.24 times sight on square, and the per-tick total at 512 cells was 104 ms on hex and 86 ms on square against 2.5 ms. The cause was the prototype's methods, not the grid: sight walked every line in full, and routes ran a flat search with a counting of 1,000 searches per second.

**Second measurement (owner's order of 2026-12-12, thresholds `ba0bbaf`): go.** The prototype was rebuilt with methods used for large maps: sight with one comparison per cell (each cell takes its horizon from its predecessor on the line from the observer) and hierarchical route search (HPA*). Both grids run the same code.

| Scenario | Square | Hex | Ratio | Threshold 1.5 |
|---|---|---|---|---|
| Water, ms per tick | 0.105 | 0.154 | 1.46 | pass |
| Routes, ms for 1,000 searches | 147.6 | 94.4 | 0.64 | pass |
| Sight, ms for 2,000 observers | 8.52 | 8.88 | 1.04 | pass |
| Memory per map | 51.6 MB | 50.1 MB | 0.98 | pass |
| Snapshot entry per changed cell | 9 bytes | 9 bytes | 1.00 | pass |
| Determinism | yes | yes | — | pass |
| Per-tick total at 512 cells, ms | 2.564 | 2.241 | — | hex passes 2.5 |

**Blockers:** none. The rule review (`docs/measurements/hex-switch-research.md`, A4) found every rule restatable.

**Limits of the go**, from `docs/measurements/hex-vs-square.md`:

- Rebuilding route blocks after terrain changes was not in the counted total. It would add about 0.36 ms per tick on hex and 0.68 ms on square, giving 2.60 ms and 3.24 ms. The speed at 512 cells is therefore marginal for both grids with this prototype, and hex is the cheaper of the two.
- Water on hex costs 1.2 to 1.5 times water on square depending on the run; the measured 1.46 is near the threshold.
- The sight method differs from the exact line in 5.0 % of visible marks on hex (3.2 % on square).

## 2. Final design decisions

| Decision | Chosen | Rejected, and why |
|---|---|---|
| Orientation | Pointy-top hexes: rows run left to right | Flat-top: the same lattice turned 90°; it puts the zig-zag on the rows, so map width would no longer count cells along a straight line. |
| Coordinates in state, snapshots, protocol | Offset "odd-r" (column, row): odd rows shifted half a cell right; row-major order | Axial: a rectangular map becomes a parallelogram of indices and changes F-STATE.009, F-SNAP.023 and N-FFI.009. Cube: a redundant third number. |
| Coordinates inside rules | Axial (q, r) computed from (column, row) for distance, lines and rings | Offset arithmetic directly: neighbour offsets differ by row parity in every formula. |
| Neighbours | 6 side neighbours, order east, west, upper right, upper left, lower right, lower left | — |
| Distance | Hex distance (|dq| + |dr| + |dq + dr|) / 2, whole numbers | Euclidean distance for routes: needs square roots. |
| Radii (sight, range, zone, prospecting) | Euclidean distance between centres in whole numbers: (2 dq + dr)² + 3 dr² ≤ 4 R² | Hex distance: a radius would be a hexagon, not a circle. |
| Straight line | Cube-coordinate line with nudge (+1, +2, −3) at scale 1,024 n, division-free | Nudge with equal parts: leaves ties (defect found in the first measurement). |
| Cell width | Distance between the centres of two side neighbours; level height stays 1/φ of it, slope 31.7° | Equal area with today's square: slope would fall to 29.9°. |
| Tower footprint | 4 hexes in a rhombus, in one of 3 orientations | 3-hex triangle: 25 % less ground and support; 7-hex flower: 75 % more ground. (`Q-GEN` question, recommended option.) |
| Farm | 9 hexes in a rhombus (3 by 3 along two axes) | 7-hex flower: 22 % less land, changes food per area. |
| Gate | 1 hex deep, the width of its wall | — |
| Wall | 1 hex thick; a segment fills every cell of the hex line between its nodes | Thicker walls: change cost and support. |
| Attacking and working from touching cells | Side neighbours only: at most 2 units per side of a straight wall cell (3 and 1 on a zig-zag wall); 4 per wall cell instead of 6 | Counting cells at distance 2: they do not touch the cell. |
| Breach balance | Wall hit points per level are set against the breach table for two brutes, which allows 2/3 of today's values; the ladder line (224 s, 55 units) is unchanged | Tower protection t from 10 % to 6.7 %: two brutes would breach today's walls, but a ladder would also stand 1.5 times as long (336 s, 83 units over a 4-level wall). (`Q-GEN` question, recommended option.) |
| Pile rule | One limit: at most 1 level above each of the 6 neighbours | — |
| Support zone | Footprint plus its side neighbours: 14 columns for a tower, 7 for a wall cell | — |
| Water | Connected-body rule over 8 face neighbours (6 side, 2 vertical) | — |
| Sight method | Horizon from the predecessor on the line, one comparison per cell, block minimum ground bound | Walk of every line: 4 to 5 times slower; XDraw two-predecessor horizon: not yet measured. |
| Route search | Hierarchical search over blocks of 16 × 16 cells with stored routes inside blocks, area numbers | Flat A* with node limit: fails 8 searches per tick on both grids. |
| Drawing tools | Excavation and charge boxes select the hexes whose centres lie in a screen rectangle: columns × rows × levels | Axial parallelogram: does not follow the screen. |
| Map symmetry | Point symmetry and row mirror; column mirror with every odd row one cell shorter | 3- and 6-fold rotations: do not keep a rectangle. |
| Drawn ground | A new smoothing rule for hex prisms; chunks stay ranges of columns and rows | Surface nets of V-TERRAIN.006: rests on a cubic lattice. |

## 3. Ordered task list

Task codes continue the `HX` group. Check letters follow `CLAUDE.md` rule 7. Tasks in one wave write different directories or different rule files and may run in parallel (rule 9); every rule-file task follows the claim rule (rule 11) and the shared-file rules (rule 12).

| Wave | Task | Work | Writes | Reads | Check | Depends on |
|---|---|---|---|---|---|---|
| 0 | `HX-03` | Review of `HX-01` and `HX-02` by a session that reads no conversation of them | `docs/tasks/HX-03-review.md` | the two measurement files, this plan, `prototypes/HX-01/` | R | — |
| 1 | `HX-04` | Record the owner's decision and the questions: `docs/decisions/<date>-hex-switch.md`; questions `Q-GEN` on tower footprint, breach balance, sight radius meaning and sight method in `spec/questions.md` (exclusive task) | `docs/decisions/`, `spec/questions.md` | this plan | O | `HX-03` |
| 2 | `HX-05` | Reword the GDD sections of section 4 with the approved wording; §23 rows and `spec/params.toml` in the same commit (exclusive task) | `GDD.md`, `spec/params.toml` | `docs/decisions/2026-12-12-hex-gdd-change-proposal.md` | R by `HX-06` | `HX-04` |
| 2 | `HX-06` | Review of `HX-05` | `docs/tasks/HX-06-review.md` | `GDD.md`, the proposal | R | `HX-05` |
| 3 | `HX-07` | Glossary: the entries of section 4 (exclusive task) | `spec/glossary.md` | `GDD.md` | R | `HX-06` |
| 4 | `HX-08a` / `b` / `d` | `W1-terrain.md` and `W1.py`: map of hex cells, cell outside the map | `spec/W1-terrain.md`, `spec/calc/W1.py` | GDD §3.2 | R | `HX-07` |
| 4 | `HX-09a` / `b` / `d` | `W2-water.md` and `W2.py`: 8 face neighbours, ties, distance | `spec/W2-water.md`, `spec/calc/W2.py` | GDD §7 | R | `HX-07` |
| 4 | `HX-10a` / `b` / `d` | `U2-movement.md` and `U2.py`: 6 neighbours, no diagonal step, hex distance estimate, hierarchical search, centre positions | `spec/U2-movement.md`, `spec/calc/U2.py` | GDD §10.5 | R | `HX-07` |
| 4 | `HX-11a` / `b` / `d` | `V2-terrain-water-drawing.md` and `V2.py`: hex prisms, new smoothing, 6 water faces sideways, 6 flow directions, picking | `spec/V2-terrain-water-drawing.md`, `spec/calc/V2.py` | GDD §3.2, §18 | R | `HX-07` |
| 4 | `HX-12a` / `b` / `d` | `F1-numbers-time-jobs.md` and `F1.py`: regions as ranges of columns and rows, reach of a parallel rule with 6 neighbours | `spec/F1-numbers-time-jobs.md`, `spec/calc/F1.py` | GDD §19.4 | R | `HX-07` |
| 4 | `HX-13` | `F2`, `F3`, `N1`, `E1`, `U1`, `V7`, `A1`: wording of cell and map; recompute the numbers of their scripts | those files and scripts | GDD §3.2 | R | `HX-07` |
| 5 | `HX-14` | `spec/changes.md` lines, version raises, `tools/spec-index` run and tests (exclusive task) | `spec/changes.md`, `spec/index.md` | wave 4 | T | wave 4 |
| 6 | `HX-15` | Tests first: `crates/sim/tests/jobs/` regions and neighbour probe from the corrected F1 | `crates/sim/tests/` | `spec/F1-numbers-time-jobs.md` | T | `HX-14` |
| 6 | `HX-16` | Code: `crates/sim/src/jobs/regions.rs`, `parallel.rs` and the state of the map; no other crate holds geometry today | `crates/sim/src/` | F1, W1 | T | `HX-15` |
| 6 | `HX-17` | Prototype upkeep: mark `prototypes/PP2-01` to `PP2-07` as square-grid measurements in `PP2-08`'s summary; keep `prototypes/HX-01` until `PP2-09` | `STATUS.md` defect line | — | T | `HX-14` |
| 7 | `HX-18` | Build checks: `cargo build/test --workspace --release --locked`, the `aarch64-unknown-none` build, determinism test, spec-index tests | — | — | T | `HX-16` |

The rule files not yet written (`W3`, `W4`, `S1`, `S2`, `U4`, `X1`, `E2`, `W7`, `V5`, `N2`) are written for hex from the start; their task files gain one line citing this plan.

## 4. GDD sections, rules, parameters and glossary terms to change

The new wording is drafted in `docs/decisions/2026-12-12-hex-gdd-change-proposal.md`.

- **GDD sections:** §3.2, §3.3 (wording only), §4.4, §5.1, §5.7, §6.3, §6.5, §8.2, §9.1, §10.5, §10.6, §12.4, §18.5, §18.9, §19.4 (one example), §19.7 (one test), §23 (rows of pile slope, tower footprint, support zone, farm, charge shape, attack from touching cells).
- **Rules:** W-TERRAIN.004, .005, .019; W-WATER.004 to .013; U-MOVE.001 to .004, .006, .016 to .020, .023, .025 to .029; V-TERRAIN.001, .002, .004 to .009, .011, .013, .014, .017, .019, .021; F-JOBS.001 to .004, .007; F-STATE.009, F-SNAP.023; F-SETUP.001, .005; N-FFI.009; E-RES.011. Identifiers are kept.
- **Parameters:** `soil.pile.diagonal_slope_max` withdrawn; `soil.pile.slope_max` note; `tower.footprint.side` becomes `tower.footprint.cells` (4); `farm.field.side` becomes `farm.field.cells` (9); `structure.attack.units_per_side` formula; `undermining.support.ring_width` note (14 columns); the wall hit points per level, which §5.7 sets against the breach table; `unit.route.estimate_weight_percent` note (hex distance); `unit.route.node_max`, `join_step_count`, `join_node_max` re-measured; new `unit.route.block_size` (16).
- **Glossary:** cell, cell outside the map, neighbouring cell, diagonal step (withdrawn), octile distance (replaced by hex distance), estimate, face neighbour, water face, flow direction, group of the shape grid, quad, chunk, region, region number, pile, soil pile slope, support zone, tower, farm, charge shape, attacking from a touching cell, wall thickness, open triangle; new: hex distance, axial coordinates, offset coordinates, predecessor (of a cell in sight), block (of the route search).

## 5. Risks and how each is checked

| Risk | Check |
|---|---|
| Speed at 512 cells is marginal once route blocks are rebuilt after terrain changes (2.60 ms estimated on hex) | Task `PP5-05`'s speed test and `AL3` measure the complete game; if it fails, the largest map shrinks (§3.2 lets measured speed set it) or block rebuilds are spread over ticks. |
| Water near the 1.5 ratio | `PR1` water tasks measure the final rule on hex only; the threshold that matters then is `RT-01` (1.0 ms on 256 cells), which hex passes by a factor of 6. |
| Sight approximation differs from the exact line in 5 % of marks | Question for the owner; the U4 or sight rule file states the method as the rule. |
| Balance numbers move: 4 attackers per wall cell instead of 6, breach table, support zone 14, pile shape | Questions `Q-GEN` with recommendations before `HX-05`; §19.7 tests recomputed by the scripts, never by hand. |
| The unit symbols include a diamond and the combining center is a hexagon (§18.2, §8.7): confusion with the hex grid | `HX-11` states the level-view grid lines in a colour and width distinct from symbols; owner check O on the first picture. |
| Existing tests hold square numbers (about 330 expected numbers, the jobs tests of `crates/sim`) | Change procedure item 4: scripts recompute every number; tests change before code (`HX-15` before `HX-16`). |
| Claims of other sessions on `W2`, `U2` reviews (`PP3-03b`, `PP3-04b`, in work since 2026-12-11) | `HX-09` and `HX-10` start only after those claims close or are released; a defect line records the overlap. |
| The owner's earlier words "standard square grid" (`docs/decisions/2026-12-09-form-answers.md`) | `HX-04` records that the owner's order of 2026-12-12 replaces them. |

## 6. Reviews

Every rule-file task has its step b, a session that reads no conversation of step a (`CLAUDE.md` rule 8). `HX-03` reviews the measurement and this plan; `HX-06` reviews the GDD wording.
