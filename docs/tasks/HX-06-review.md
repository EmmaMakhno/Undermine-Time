# `HX-06` review: GDD change for hexagonal cells (`HX-05`, commit `ac19ed4`)

This file lists the differences that the review session of task `HX-06` found in the change of task `HX-05`: `GDD.md`, `spec/params.toml` and `tools/spec-index/src/lib.rs` in commit `ac19ed4`. The session read no conversation of `HX-05`. It corrects nothing; task `HX-07` corrects the differences (`CLAUDE.md` rule 8; `docs/decisions/2026-12-12-hex-switch.md`, section 1, item 2).

## What the review did

1. Read `git show ac19ed4 -- GDD.md spec/params.toml tools/` in full (word diff for `GDD.md`), `docs/decisions/2026-12-12-hex-switch.md`, `docs/decisions/2026-12-12-hex-gdd-change-proposal.md`, `docs/tasks/HX-03-review.md`, `docs/hex-switch-plan.md` section 2, the result section of `docs/tasks/HX-05.md`, and questions `Q-GEN-021` and `Q-GEN-071` to `Q-GEN-077` in `spec/questions.md`.
2. Searched the whole `GDD.md` on `main` (commit `7465c07`, which holds `ac19ed4` and no later change to `GDD.md` or `spec/params.toml`) for square, diagonal, cube, "2 × 2", "3 × 3", "4 × 4", "8 cells", eight, grid, "each side", and further for corner, adjacent, neighbo, touch, "next to", rectangle, ring, column, footprint, radius, within, "× ", wide, side. Each hit was compared with the rules of hexagonal cells in §3.2.
3. Checked the geometry with two scripts kept outside the repository: footprint and support-zone counts on axial coordinates; map symmetries by enumerating cell centres of maps of 8 and 9 cells by 8 and 9 rows, with full rows and with every odd row one cell shorter; slopes; the breach table and rule 1 of §5.7.
4. Compared each changed number with its §23 row and its entry in `spec/params.toml`.
5. Searched `spec/`, `crates/`, `tools/` and `prototypes/` for the withdrawn and renamed parameter identifiers.
6. Ran `tools/spec-index` (494 rules, 288 parameters, no error) and `cargo test --release` in `tools/spec-index` (88 passed).

## Differences

### D1. §13.3: the length of a glider segment compares a width in cells with a height in rows

- **Place:** `GDD.md` §13.3, "where \(D_{\mathrm{map}}\) is the larger of the map's width and height (§3.2)" and "50 s on a map whose longer side is 200 cells".
- **What is wrong:** Since `HX-05`, §3.2 counts the map's width in cells along a row and its height in rows, and rows lie 0.866 cell widths apart. \(D_{\mathrm{map}}\) takes the larger of two numbers in different units, and a glider flies in a straight line at \(v_g\) = 4 cells per second, measured in cell widths. A map 128 cells wide and 512 rows high gives \(D_{\mathrm{map}}\) = 512, while its straight height is 443 cell widths, so a segment lasts 15.5 % longer than the edge-to-edge flight the section calibrates. The sentence is still written for square cells and is not in the proposal, the plan section 4 or the result of `HX-05`.
- **Evidence:** §3.2, "Map size" (rows 0.866 cell widths apart); §13.3, "\(T\) is the edge-to-edge flight duration"; 512 × 0.866 = 443.4.
- **Correction:** State \(D_{\mathrm{map}}\) in cell widths: "the larger of the map's width in cells and its height in cell widths, 0.866 times its number of rows (§3.2)", and "a map whose longer side is 200 cell widths". If the corrector reads this as a change of a rule rather than of wording, record it as a `Q-GEN` question with this as the recommended option.

### D2. §18.9: a rectangle does not hold the same number of cell centres on every row

- **Place:** `GDD.md` §18.9, "Excavation volumes": "The volume holds every cell whose centre lies in the rectangle: \(x\) cells along each row and \(y\) rows. The ghost is labelled with its size and volume, for example 8 × 5 × 3 = 120 prisms"; §12.4 places a charge box "as an excavation volume is drawn (§18.9)".
- **What is wrong:** Every odd row is shifted half a cell (§3.2). A rectangle whose left and right sides lie at arbitrary places holds, on even and odd rows, numbers of centres that differ by one. Example: a rectangle 7.5 cell widths wide whose left side lies just left of a centre of an even row holds 8 centres on each even row and 7 on each odd row. Then "\(x\) cells along each row" is false and the label \(x \times y \times z\) does not give the volume. The sentence holds only if the sides of the rectangle snap to whole cell widths, which the GDD does not state.
- **Evidence:** §3.2 (odd rows shifted half a cell); the count of centres of one row in an interval of length \(w\) is \(\lfloor w\rfloor\) or \(\lceil w\rceil\), depending on where the interval starts.
- **Correction:** Add the snapping rule, for example: "The sides of the rectangle snap to whole cell widths, so that every row holds \(x\) centres." Otherwise state how \(x\) is counted and that the label shows the true number of prisms.

### D3. §10.5: the route block size 16 has no §23 row

- **Place:** `GDD.md` §10.5, "A unit's route is found by a search over groups of 16 cells along a row by 16 rows … (provisional, `Q-GEN-075`)"; §23 (no row); `spec/params.toml` entry `unit.route.block_size`, which has `origin` in place of `gdd_rows`.
- **What is wrong:** The GDD text now states a provisional number that §23 ("Every number the rules use, in one place") does not list. `spec/README.md` section 5.1 allows `origin` in place of `gdd_rows` only for "a constant that a formula of the GDD uses and that §23 does not list"; 16 is a number of the prose, not a formula constant. The entry also stands under the heading "Numbers of the route search that no row of GDD §23 states (file U2)", which no longer holds for it. The list "Playtesting values" of §21 does not name it either.
- **Evidence:** `grep -n -i "route\|block" GDD.md` finds no row of §23; `spec/README.md` section 5.1 (text after the field table).
- **Correction:** Add a §23 row, for example "Route search group | 16 cells along a row by 16 rows | provisional | §10.5", give `unit.route.block_size` `gdd_rows` and `gdd_text` in place of `origin`, move it out of the section of numbers that no row states, and add it to the playtesting list of §21.

### D4. §10.6: the bound "one cell earlier or later" is not measured, and the blocking paragraph states two rules

- **Place:** `GDD.md` §10.6, "Blocking": "At the edge of a shadow behind a hill or a wall, a cell can therefore be seen or hidden one cell earlier or later than the exact straight line gives (`Q-GEN-074`)."
- **What is wrong:** (a) The measurement found that 5.0 % of the visible marks on hexagonal cells differ from the walk of every line; it states no bound in cells and no check that every difference lies at a shadow edge (`docs/measurements/hex-vs-square.md`, results table, row "Sight: marks that differ from the exact walk", and result item 3). The sentence states a claim the evidence does not support (`CLAUDE.md`, Writing: check a claim or mark it unverified). With the horizon taken from the predecessor, whose own line differs from the line to the cell, the error is not shown to stay within one cell on long lines. (b) The paragraph first states that terrain above the straight line blocks sight, then that the simulation decides by another method whose result differs; a programmer reading the first sentence alone builds the exact rule.
- **Evidence:** `docs/measurements/hex-vs-square.md` lines on the sight method ("A cell's result can differ from the exact walk … where the line to its predecessor differs from the line to the cell") and the 5.0 % row.
- **Correction:** Replace the bound with the measured effect: "In the measurement, 5.0 % of the cells seen differed from the exact straight line (`docs/measurements/hex-vs-square.md`)", or mark the bound unverified. Reword the first sentence so that it states the aim and the second the rule, for example: "Sight is blocked by terrain and structures that rise above the line between observer and target. The simulation decides this with one comparison per cell: …".

### D5. §5.1 and §8.2: the number of orientations of the tower and the farm is unclear

- **Place:** `GDD.md` §5.1, "A tower stands on 4 cells in the shape of a rhombus, two cells along a row and two along one of the slanted directions, turned in any of 3 directions (`Q-GEN-071`)"; §8.2, "A farm is a fixed field of 9 cells in the shape of a rhombus, three cells along a row and three along one of the slanted directions".
- **What is wrong:** A rhombus on hexagonal cells has its sides along two of the 3 directions, so it has exactly 3 orientations: row and first slant, row and second slant, the two slants. The tower sentence first describes 2 shapes ("one of the slanted directions") and then turns them "in any of 3 directions", which a reader can count as 3 or as 6. The farm sentence allows only the 2 shapes with a side along a row; the plan, section 2, row "Farm", says "3 by 3 along two axes", which allows all 3. Whether a farm can be placed in the third orientation is a rule a programmer needs.
- **Evidence:** enumeration on axial coordinates: the rhombi spanned by (E, SE), (E, NE) and (NE, NW) are the only 3 shapes of 4 cells with sides along two directions; each has a support ring of 10 cells.
- **Correction:** Tower: "4 cells in the shape of a rhombus: two cells along one of the 3 directions and two along another, in any of the 3 orientations". Farm: the same wording with three cells, so that both allow the same 3 orientations, as the plan states. The proposal and `Q-GEN-071` option 1 carry the tower wording; `HX-07` records the change in its result.

### D6. §3.2: "Each symmetry allows only some heights" is false for the mirror across the middle column, and the width of a map with shorter odd rows is not defined

- **Place:** `GDD.md` §3.2, "Map generation", and "Map size" ("The map's width in cells along a row").
- **What is wrong:** (a) With every odd row one cell shorter, the mirror across the middle column holds for every number of rows; only the half turn and the row mirror restrict the height. The paragraph states that each symmetry allows only some heights and lists the conditions of the half turn and the row mirror only. (b) On a map with shorter odd rows, "the map's width in cells along a row" can mean the even rows or the odd rows; §13.3, the smallest and largest map, and the generator use the width.
- **Evidence:** enumeration of cell centres (x in half cell widths) for 8 and 9 cells by 8 and 9 rows: column mirror true for every row count with shorter odd rows and false with full rows; half turn true for (even rows, full) and (odd rows, shorter); row mirror true for odd rows only. These agree with the other sentences of the paragraph.
- **Correction:** "The half turn and the mirror across the middle row allow only some heights: …; the mirror across the middle column allows every height." Add: "On such a map, the width is the number of cells of an even row."

### D7. §6.3 and §3.2: one limit gives the same slope along the 6 directions only

- **Place:** `GDD.md` §6.3, "one limit gives a pile the same slope in all 6 directions; its outline is a hexagon"; §3.2, "A slope of 1 level per cell, which piles and ramps have (§6.3), therefore rises at \(\arctan(1/\varphi)\approx31.7°\), close to the 32° at which dry sand comes to rest."
- **What is wrong:** With 1 level per step, the outline at each height is the hexagon of the cells at one hex distance. Its corners lie along the 6 directions, where the slope is 1 level per cell width, 31.7°. Its sides lie between those directions, at 0.866 of a cell width per step from the centre, so the faces of the pile rise at 1.155 levels per cell width, about 35.5°. The §3.2 sentence holds for the 6 directions only. (On square cells the same sentence was also exact only along the grid.)
- **Evidence:** \(\arctan(1.155 \times 0.618) = 35.5°\); \(\arctan(0.618) = 31.7°\).
- **Correction:** §6.3: "… the same slope along each of the 6 directions; its outline is a hexagon, whose faces between those directions rise at about 35.5°." §3.2: "rises at 31.7° along a row or a slanted direction".

### D8. Prototypes stop working with the renamed and withdrawn parameters, and no defect line records it

- **Place:** `prototypes/PP2-01/src/params.rs`, `prototypes/PP2-03/src/params.rs`, `prototypes/PP2-05/src/params.rs` (read `soil.pile.diagonal_slope_max`), `prototypes/PP2-07/scripts/structures.gd` (reads `tower.footprint.side`); result of `docs/tasks/HX-05.md` ("No file under `crates/` uses a renamed identifier").
- **What is wrong:** These prototypes read `spec/params.toml`. Since `ac19ed4` the Rust prototypes stop at start with "parameter soil.pile.diagonal_slope_max has no value", and the Godot prototype reads a tower side of 0 with an error message. `HX-05` searched `spec/`, `crates/` and `tools/` only, as its write list allowed, but recorded no defect line, so the measurements `PP2-01`, `PP2-03`, `PP2-05` and `PP2-07` can no longer be repeated on `main` and nothing says so. Defect line `HX-17` covers their validity, not their running.
- **Evidence:** `grep -rn "diagonal_slope_max\|tower.footprint.side" prototypes/`; `fn get` in `prototypes/PP2-01/src/params.rs` panics on a missing key; `Params.rule` in `prototypes/PP2-07/scripts/params.gd` returns 0.0.
- **Correction:** A defect line in `STATUS.md` (class 3): the prototypes `PP2-01`, `PP2-03`, `PP2-05` and `PP2-07` run only with `spec/params.toml` of commit `77e0464`, the parent of `ac19ed4`; task `PP2-08` states this beside the note of defect line `HX-17`.

### D9. Parameter names and origins still written for square cells

- **Place:** `spec/params.toml`: identifiers `map.size.side_min`, `map.size.side_max`, `spy.charge.side_max` (their notes now say "cells along a row … and rows"); `origin` of `sim.job.region_size` ("the side of the square map region that one parallel job writes") and of `terrain.chunk.side` ("the side of the square of cells whose drawn ground Godot builds again"), whose note `HX-05` changed.
- **What is wrong:** On hexagonal cells a map, a charge box, a job region and a chunk have no side shared by both measures: they count cells along a row and rows, and a range of 32 cells by 32 rows is not a square (it is 32 by 27.7 cell widths). The identifiers and texts use "side" and "square" for a thing that §3.2 now measures in two ways (`CLAUDE.md`, Writing: one term per concept). `HX-05` was not asked to rename these, so this is not a fault of its work, but the change leaves them.
- **Evidence:** `grep -n -i "square\|side_m" spec/params.toml`; plan section 2, row "Drawn ground" ("chunks stay ranges of columns and rows").
- **Correction:** Record a defect line for the next exclusive task: rename `map.size.side_min`, `map.size.side_max` and `spy.charge.side_max` (for example to `….cells_min`, `….cells_max`, `….extent_max`) in every file that cites them, and reword the two origins as "cells along a row and rows of …" in the tasks that rewrite `F1` and `V2` for hexagonal cells (shared-file rule 12.5).

## Checked without difference

- Hex geometry of §3.2: corner up and corner down, odd rows shifted half a cell to the right (odd-r), 6 neighbours at one distance, 3 straight directions, rows \(\sqrt3/2 \approx 0.866\) cell widths apart, a prism with 8 face neighbours, a level 1.4 m and a cell about 2.27 m wide (1.4 / 0.618 = 2.27).
- §3.2 crossing time: 200 rows are 200 steps of one cell width, 100 s at 2 cells per second; 200 / 173.2 = 1.155, the same ratio as the 15.5 % of §10.5 (\(2/\sqrt3 = 1.1547\)).
- §5.1: a hex line joins cells that share a side, and three cells meet at every corner, so a wall has no gap in any direction.
- §5.7 and §9.1: 6 neighbours less 2 wall cells is 4; 2 per side on a straight wall; 3 and 1 where the wall turns by 60°; the consequence line "2 attackers on each side".
- §5.7 breach table for two brutes: exact 13,433; 4,478; 2,239; 80,196; 26,732; 13,366, rounded to two significant figures as 13,000; 4,500; 2,200; 80,000; 27,000; 13,000. Rule 1: 930 per level (2/3 × 1,400 = 933, rounded as `HX-05` deviation 1 states); 4 × 930 = 3,720 hit points in 3,720 / 60 = 62 s; 7 × 930 = 6,510 in 6,510 / 120 = 54.25 s. The tallest climbable wall, 13 levels, holds 12,090 hit points, below 13,000, as 18,200 was below 20,000 before.
- §6.3: a pile 3 levels high reaches 2 cells out; the outline is a hexagon (HX-03 D14). §6.4: a ramp to height \(H\) reaches \(H\) cells.
- §6.5: a rhombus of 4 cells has 10 neighbouring cells, support zone 14, in each of its 3 orientations; a wall cell 7; "the most that any of its four cells sank" holds.
- §8.2: 9 cells; \(F\) the average of 9 cells.
- §10.6: a radius of \(R\) cell widths reaches \(R\) cells along a row and \(R / 0.866 = 1.155\,R\) rows.
- §3.2 map symmetries: every stated condition agrees with the enumeration (see D6 for the omission).
- "cube": 94 occurrences before `ac19ed4`, none after; 98 occurrences of "prism" (94 replacements and 4 in the new definition of §3.2). No use of "cube" for a third power stood in `GDD.md`. The label of §18.9 reads "8 × 5 × 3 = 120 prisms".
- Questions marked as the GDD marks open questions: `Q-GEN-071` (§5.1, §21), `Q-GEN-072` (§5.7 target 1 and rule 1), `Q-GEN-073` (§3.2, §10.6), `Q-GEN-074` (§10.6), `Q-GEN-075` (§10.5), `Q-GEN-076` (§3.2), `Q-GEN-077` (§3.2).
- §23 rows against `spec/params.toml`: Prism (`terrain.prism.volume`), Smallest map 128 (`map.size.side_min`), Largest map 512 (`map.size.side_max`), Soil pile slope 1 (`soil.pile.slope_max`; `soil.pile.diagonal_slope_max` withdrawn, no row or rule cites it), Tower footprint 4 (`tower.footprint.cells`), Wall hit points 930 (`structure.wall.level_hit_points`), Attackers 2 (`structure.attack.units_per_side`, formula 6 − 2 divided by 2), Time to dig and mine a prism (four `….prism_time`), Load 1 prism (`worker.carry.prisms_max`), Shoring, Farm 9 (`farm.field.cells`), Deposit size (`deposit.size.surface_amount`, unit prisms), Spy explosive 343 (`spy.explosive.volume`), Charge shape 7 and 7 (`spy.charge.side_max`, `spy.charge.height_max`). §21 lists 930, 128, 4 cells and 2 attackers in agreement.
- Renamed identifiers: no file of `spec/`, `crates/` or `tools/` still uses an old name (`spec/calc/V2.py` line 358 `self.terrain.cube` is a variable of the script, not a parameter).
- Deviations from the proposal: the four deviations of the result of `HX-05` have reasons; the other wording differences (§5.1 "two slanted directions", §5.7 sentence order, §18.5 "outlines of the unit symbols", §23 "each neighbouring cell", "as many rows" in §3.2 prose) keep the meaning of the proposal, and the terms they use are defined in §3.2.
- §3.3, §4.4, §19.4 and §19.7: the wording holds once §3.2 defines "next to" as sharing a side; the hill-speed test (10/1.236 + 10/3.236) × 2 = 22.36 cells does not depend on the grid.
- `tools/spec-index/src/lib.rs`: the unit `cubes` replaced by `prisms`; the defect line on `spec/README.md` section 5.4 records the remaining list.

## Result

9 differences. D1 (glider segment length), D2 (rectangle of the excavation tool) and D5 (orientations of tower and farm) leave a rule that a programmer cannot build exactly as written; D3, D4, D6 and D7 concern a missing §23 row, an unmeasured claim and incomplete geometry statements; D8 and D9 concern files outside `GDD.md` that the change left behind. Every changed number agrees with §23, `spec/params.toml` and the recomputed geometry and breach table. No "cube" for the volume of a cell remains in `GDD.md`.
