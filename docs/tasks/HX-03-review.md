# `HX-03` review: hex measurement (`HX-01`) and plan (`HX-02`)

This file lists the differences that the review session of task `HX-03` found between the work of `HX-01` and `HX-02` and what the task file `docs/tasks/HX-03.md` requires: a "go" that follows from the thresholds of commit `ba0bbaf` and from reproduced numbers, a correct hex geometry, a correct rule review (research file, section A4), and a GDD wording proposal that covers every sentence that depends on square cells. The session read no conversation of `HX-01` or `HX-02`. It corrects nothing; a separate session corrects the differences (`CLAUDE.md` rule 8).

## What the review did

1. `cd prototypes/HX-01 && cargo test --release && sh measure2.sh > review2.txt && python3 summarize2.py review2.txt` on the same kind of shared virtual machine (4 cores, x86-64). `review2.txt` was kept outside the repository. All 4 tests pass; the `aarch64-unknown-none` build passes; every state hash and every work count of the review run equals the one in `prototypes/HX-01/results2.txt`.
2. Three further sets of 5 water runs per grid, for information (`hx-01 water square|hex 512 5`).
3. The hex geometry of `src/grid.rs` against Red Blob Games, "Hexagonal Grids" (https://www.redblobgames.com/grids/hexagons/) and its implementation page (https://www.redblobgames.com/grids/hexagons/implementation.html), both read 2026-12-12. The main page did not render its code for the fetch; the implementation page did.
4. In a scratch copy of the prototype, outside the repository, the hex line was run with the two nudges and the two scales named in the report, against the test `hex_line_predecessor_is_one_step_nearer`.
5. Each row of section A4 against the GDD sentence it cites; the breach table recomputed.
6. `GDD.md` searched for "square", "diagonal", "2 × 2", "3 × 3", "4 × 4", "8 cells", "corner", "touch", "next to", "around", "ring", "rectangle", "grid", "neighbo", and each hit compared with the proposal `docs/decisions/2026-12-12-hex-gdd-change-proposal.md` and with section 4 of `docs/hex-switch-plan.md`.

## Reproduced numbers

Times in ms, mean (lowest – highest) of 5 runs, 512 × 512 cells.

| Scenario | Square | Hex | Hex / square | Recorded by `HX-01` | Threshold 1 (≤ 1.5) |
|---|---|---|---|---|---|
| Water, mean per tick | 0.1262 (0.1116 – 0.1372) | 0.1926 (0.1436 – 0.2735) | **1.526** | 1.461 | **fail** |
| Routes, 1,000 hierarchical searches | 175.76 (153.78 – 191.24) | 120.32 (105.05 – 141.34) | 0.685 | 0.640 | pass |
| Sight, 2,000 observers | 8.628 (8.330 – 9.350) | 8.359 (8.029 – 8.803) | 0.969 | 1.042 | pass |
| Memory per map, snapshot entry | 187 bytes per cell; 9 bytes | 187 bytes per cell; 9 bytes | 1.00 | 1.00 | pass |
| Determinism | 1 hash per scenario | 1 hash per scenario | — | — | pass |

Water, three further sets of 5 runs each: ratio 1.510, 1.653 and 1.439 (square runs 0.105 – 0.144 ms, hex runs 0.147 – 0.247 ms).

Threshold 2 by the counting of `ba0bbaf`: hex 0.193 + 0.963 + 1.254 = **2.409 ms**, pass; square 2.827 ms.

## Differences

### D1. The water ratio of threshold 1 is not reproducible

- **Place:** `docs/measurements/hex-vs-square.md`, sections "Second measurement: results", "Water spread" and "Second measurement: result"; `docs/hex-switch-plan.md` section 1 (table and "Limits of the go"); `docs/decisions/2026-12-12-hex-switch-measurement.md`, question "Start the change …"; `STATUS.md` line `HX-01`.
- **What is wrong:** The go states that every ratio is at most 1.5. The water ratio passed in the recorded set (1.461) and in the extra sets of `HX-01` (1.36), but failed in the review run (1.526) and in 2 of the 3 further review sets (1.510, 1.653; the third gave 1.439). The plan and the decision file give the range as "1.2 to 1.5".
- **Evidence:** the table above. The water code did not change between the first measurement (ratio 1.23) and the second (`git diff 93df420 ab84564 -- prototypes/HX-01/src/water.rs` is empty), so the spread from 1.23 to 1.65 comes from the shared machine, not from the code. Single hex runs reach 0.2735 ms against a mean of 0.19 ms.
- **Correction:** State in the report, the plan and the decision file that water on hex measured 1.23 to 1.65 times water on square across 9 sets of 5 runs: the 5 sets of `HX-01` passed (1.23 in the first measurement, 1.46 recorded, 1.36 for its three extra sets together), and 3 of the 4 sets of this review failed threshold 1 (1.526, 1.510, 1.653; the fourth gave 1.439). The "go" by `ba0bbaf` then holds for the recorded set only. The thresholds fix no rule for repeated sets, and a rule written now would be written after the numbers are known; so the question to the owner must give these facts and leave the decision to the owner. (Background for the owner: water costs 0.19 ms per tick on hex at 512 cells, about 8 % of the 2.5 ms limit; the threshold that the water task `PR1-02` must meet is `RT-01`, 1.0 ms on 256 cells.)
- Disposition: corrected — the 9 sets (1.23 to 1.65; 3 of the 4 review sets fail) and the statement that the go holds for the recorded set only are in the report ("Water spread", results note, result), the plan (section 1, limits, risks) and the decision file (answered question, fact 1); `STATUS.md` line `HX-01` restated; the owner's order of 2026-12-12 to perform the switch stands and is cited.

### D2. The route method of the go is not the method fixed in `ba0bbaf`

- **Place:** `docs/measurements/hex-vs-square.md`, "Second measurement: what was built"; `docs/decisions/2026-12-12-hex-switch-measurement.md`, defaults 5 and 8; `docs/hex-switch-plan.md` section 1.
- **What is wrong:** `ba0bbaf` ("What changes in the prototype", item 2) fixed, before any code ran, a flat route search with area numbers, precomputed neighbour offsets, a closed border and 64-bit open-list keys. That method is `src/path2.rs`; it took 657 – 746 ms on hex for 1,000 searches, which is 5.3 – 6.0 ms per tick by the counting of `ba0bbaf` and fails threshold 2. The go rests on a hierarchical search (HPA*, `src/hpa.rs`) that `ba0bbaf` does not name. Nowhere is this recorded as a deviation, nor whether HPA* was chosen before or after the times of `path2.rs` were seen. Default 5 of the decision file states the principle that tuning after a failure selects a favourable result.
- **Evidence:** `git show ba0bbaf`; the report's own sentence on `path2.rs`; the code of both searches was committed together in `ab84564`, 9 minutes after `ba0bbaf`.
- **Correction:** Add a deviation paragraph to the report and a default to the decision file: the method fixed in `ba0bbaf` fails threshold 2 on both grids; the go uses a method added after the thresholds were committed; state when it was chosen relative to the `path2.rs` result. Put this fact into the owner's question beside D1. The owner's order (rework with the methods strategy games use) may cover HPA*, but the report must say so rather than present the go as following from `ba0bbaf` alone.
- Disposition: corrected — deviation paragraph added to the report ("Deviation from the thresholds of `ba0bbaf`"), default 10 added to the decision file, plan section 1 and section 2 row "Route search" restated: `hpa.rs` was written after the times of `path2.rs` had been seen and had failed threshold 2, by the owner's order to research how other strategy games solve route search; the fact stands beside D1 in the decision file.

### D3. The cost of rebuilding route blocks is a lower bound, not an estimate

- **Place:** `docs/measurements/hex-vs-square.md`, "Second measurement: result", fact 1; `docs/hex-switch-plan.md`, section 1 "Limits of the go" and section 5, first risk; decision file, question.
- **What is wrong:** "Five changes per tick, each in another block, would add about 0.36 ms on hex" counts one block per terrain change. A change in a cell at a block's edge changes the crossing nodes that the block shares with its neighbour, so the neighbour's stored routes must be rebuilt as well (`src/hpa.rs` line 11: "A terrain change rebuilds the edges of the blocks it touches"). The per-block time is also taken from the lowest-to-highest of one set; the review run gave 0.072 – 0.103 ms per block on hex (0.063 – 0.078 in the report).
- **Evidence:** review run, lines "hpa nodes 6248, build 74.0 – 105.7 ms"; `src/hpa.rs`.
- **Correction:** Write "at least 0.36 ms (one block per change); up to about 0.5 ms with the review's block times; more where a change also rebuilds a neighbouring block", and give the hex total as "at least 2.60 ms". The plan's risk row then reads "at least 2.60 ms".
- Disposition: corrected — report fact 1, plan limits and first risk, decision file default 8 and fact 3 now say "at least 0.36 ms", "up to about 0.5 ms" with the review's block times, more with neighbouring blocks, and "at least 2.60 ms".

### D4. The sight counting does not overstate the load of 2,400 units

- **Place:** `docs/measurements/hex-vs-square.md`, "Thresholds of the second measurement" (the sentence "and still overstates them") and "Second measurement: result", fact 2.
- **What is wrong:** The route line of the same counting uses 2,400 units (8 players at the population target of 300, §9.2); the sight line counts 2,000 observers. With 2,400 moving units, at most 240 change cell per tick (§10.5: at most 0.1 cell per tick), plus the 100 counted for terrain changes: 340 observers, not 300. Towers and buildings also observe (§10.6). The claim that the counting overstates sight is therefore not shown.
- **Evidence:** 340/2,000 of the hex sight time gives 1.51 ms per tick (recorded set; total 2.42 ms) or 1.42 ms (review run; total 2.58 ms, above 2.5 ms).
- **Correction:** The threshold stays as committed. Remove "still overstates" for sight, and add under the limits of the go: "with 2,400 units the sight term is 340/2,000, which gives 2.42 ms (recorded) and 2.58 ms (review run) on hex".
- Disposition: corrected — "still overstates" withdrawn for sight by a dated note under the committed threshold (the counting itself unchanged); report fact 2, plan limits and decision fact 4 give 340/2,000: 2.42 ms recorded, 2.58 ms review run.

### D5. The memory ratio is 0.97, not 0.98

- **Place:** `docs/measurements/hex-vs-square.md` results table, row 4; `docs/hex-switch-plan.md` section 1 table; research file A3; `STATUS.md` line `HX-01`.
- **What is wrong:** 50.1 MB / 51.6 MB = 0.971; with the stored route cells at 4 bytes each, (49,020,928 + 1,105,416) / (49,020,928 + 2,525,776) = 0.972.
- **Evidence:** the report's own byte counts; `src/hpa.rs` stores route cells as `u32`.
- **Correction:** 0.97 in each place. The threshold still passes.
- Disposition: corrected — 0.97 in the report table (with the 0.972 derivation), plan section 1 table, research A3 and `STATUS.md` line `HX-01`.

### D6. The cause given for the hex line defect is wrong, and so is its source

- **Place:** `docs/measurements/hex-vs-square.md`, "A defect of the first measurement found here"; `prototypes/HX-01/src/grid.rs` comment above `const M`; `docs/hex-switch-plan.md` section 2, row "Straight line" (rejected option "Nudge with equal parts: leaves ties").
- **What is wrong:** The report says the nudge (+1, +1, −2) was equal on q and r and therefore left ties, and that Red Blob Games uses distinct values. Red Blob Games' implementation page uses `a.q + 1e-6, a.r + 1e-6, a.s - 2e-6`: equal parts on q and r. The real cause is the size of the nudge against the scale. At scale 3 n the nudge of s is 2/(3 n) cell, larger than half a step of the interpolation (1/(2 n)) whenever n is odd, so it moves a value that is not a tie across a rounding boundary.
- **Evidence:** scratch copy of the prototype, test `hex_line_predecessor_is_one_step_nearer`: nudge (+1, +1, −2) at scale 1,024 n passes; nudge (+1, +1, −2) at scale 3 n fails; nudge (+1, +2, −3) at scale 3 n fails. The implementation page, section 3.2 (hex_linedraw), read 2026-12-12.
- **Correction:** State the cause as above in the report and the code comment; in the plan, replace the rejected option with "a nudge of 1/(2 n) cell or more on any coordinate: moves cells that are not ties". The rule file that states the line (U2 or the sight file) must state the condition that each nudge is smaller than 1/(2 n) of a cell. The chosen nudge (+1, +2, −3) at 1,024 n meets it and may stay. The geometry is otherwise correct: neighbour offsets, odd-r to axial conversion, hex distance, the rounding of `cube_round` and the Euclidean test (2 dq + dr)² + 3 dr² ≤ 4 R² (from the pointy layout x = √3 q + √3/2 r, y = 3/2 r) agree with the source.
- Disposition: corrected — cause restated (a nudge part of 2/(3 n) exceeds 1/(2 n) when n is odd; Red Blob Games uses equal parts on q and r) in the report and in the comment above `const M`; plan row "Straight line" now rejects a nudge of 1/(2 n) cell or more and requires the rule file to state the condition.

### D7. Stale text after the second measurement

- **Place and correction:**
  - `docs/measurements/hex-switch-research.md` A2, row "Distance, line, range, sight": still says "a fixed nudge (+1, +1, −2) breaks ties identically in every run". Replace it with the nudge and the condition of D6.
  - `prototypes/HX-01/src/grid.rs`, doc comment of `Grid::line`: still says "scaled by 3 n and a fixed nudge of (+1, +1, -2)". Replace it with "scaled by 1,024 n, nudge (+1, +2, −3)".
  - `docs/decisions/2026-12-12-hex-switch-measurement.md`, default 6: says the work is on branch `claude/nifty-cray-9nvews` until the owner allows a push; the work is on `main`. Delete or mark it as past.
  - `prototypes/HX-01/measure2.sh` line 7: `grep "test result" | tail -1` prints the doc-test line ("0 passed"), so `results2.txt` does not show that the 4 geometry tests passed. Print every "test result" line.
- Disposition: corrected — research A2 row restated with the nudge (+1, +2, −3) at 1,024 n and its condition; doc comment of `Grid::line` restated; default 6 marked past; `measure2.sh` prints every "test result" line (`results2.txt` of the recorded set is not rerun).

### D8. The measured cell size differs from the chosen cell width, and the sight effect is stated for the wrong one

- **Place:** `docs/decisions/2026-12-12-hex-switch-measurement.md`, defaults 2 and 3; `docs/measurements/hex-switch-research.md` A4, row "§10.6 sight radius"; the `HX-04` question "sight radius meaning" (`docs/hex-switch-plan.md` section 3).
- **What is wrong:** The measurement used equal area per cell (hex centre distance 1.075 square widths), where a radius of R cells covers 1.155 times the ground. The plan chooses the cell width as the centre distance (section 2, row "Cell width"), where a hex covers 0.866 of a square's ground. Under that choice a radius of R cell widths covers the same ground as today and 1.155 times as many cells; a map of the same cell count covers 13.4 % less ground, so each radius covers 1.155 times the share of the map. In steps, a radius reaches R columns along a row but 1.155 R rows across rows, while a unit crosses one row per step. The A4 row and default 3 give "1.155 times the ground", which holds only for equal area.
- **Evidence:** A2 row "Ramp slope" and plan section 2 row "Cell width"; area of a hexagon of flat-to-flat width d is (√3/2) d².
- **Correction:** Restate the A4 row and default 3 for the chosen cell width as above; the `HX-04` question states both effects (more cells per radius, larger share of the map, different reach in rows and columns). The cost measurement is not affected, because the prototype's costs depend on cell counts only.
- Disposition: corrected — research A4 row "§10.6", decision defaults 2 and 3, plan task row `HX-04` and question `Q-GEN-073` restated for the chosen cell width (same ground, 1.155 times the cells and the share of the map, 1.155 R rows across rows).

### D9. Map symmetries depend on the parity of the row count

- **Place:** research file A2, row "Map generation"; `docs/hex-switch-plan.md` section 2, row "Map symmetry"; proposal, §3.2 added sentence.
- **What is wrong:** On an odd-r map, a half turn about the centre maps the map onto itself only if the number of rows is even (with full rows); a mirror across the middle row only if the number of rows is odd; with every odd row one cell shorter, all three symmetries hold for an odd number of rows, and only the column mirror for an even number. §3.2 sets the height "in steps of one cell", so a symmetric map limits the height a player may choose, and a 4-player map with both mirrors needs an odd number of rows (for example 511, not 512).
- **Evidence:** enumeration of cell centres (x in half widths) for maps of 8 and 9 columns by 8 and 9 rows, with and without shortened odd rows: half turn true only for (8 rows, full) and (9 rows, short); row mirror true only for 9 rows; column mirror true only with short odd rows.
- **Correction:** State these conditions in A2, in the plan and in the proposal's §3.2 sentence, and record for `HX-04` the question how match setup treats a height that the chosen symmetry does not allow.
- Disposition: corrected — parity conditions stated in research A2 row "Map generation" and A4, plan row "Map symmetry" and the proposal's §3.2 sentence; question `Q-GEN-077` added in `spec/questions.md` and in section 3 of `docs/decisions/2026-12-12-hex-switch.md`.

### D10. Breach table: five values off by 1 to 3 hit points; rounding of the proposal differs from the GDD

- **Place:** research file A4, "Breach table recomputed"; proposal §5.7.
- **What is wrong:** For the 2 Melee · 2 Magic · 2 Ranged brute (T_s = 600 / (2 × 0.1 × 10 g × 0.67²) = 668.30, 222.77, 111.38 s): 3 brutes exact 120,294, 40,098, 20,049 (file: 120,297, 40,099, 20,050); 2 brutes 80,196 and 26,732 (file: 80,198 and 26,733). The other values are correct. The proposal rounds the 2-brute column to 13,400; 4,500; 2,200; 80,000; 26,700; 13,400, while the GDD rounds the 3-brute column to two significant figures (20,000; 6,700; 3,400; 120,000; 40,000; 20,000).
- **Correction:** Use the exact values above in A4. In the proposal, round as the GDD does: 13,000; 4,500; 2,200; 80,000; 27,000; 13,000.
- Disposition: corrected — research A4 table now gives 120,294, 40,098, 20,049, 80,196, 26,732 with the rounded 2-brute column; proposal §5.7 and `Q-GEN-072` give 13,000; 4,500; 2,200; 80,000; 27,000; 13,000.

### D11. GDD sentences that depend on square cells and are covered by neither the proposal nor plan section 4

- **Place:** proposal; plan section 4; research file A1 (the inventory from which both were made).
- **What is wrong:** These sentences are missing:
  - GDD:2237 (§16 catalog): "Field of 3 × 3 cells worked by one worker".
  - GDD:2930 (Playtesting values): "Soil pile slope, 1 level per cell along the grid and 2 per diagonal cell (§6.3)".
  - GDD:2933 (Playtesting values): "tower footprint (2 × 2 cells)".
  - GDD:166 (§3.2): "A player's share is the cells closer to its entry point than to any other player's": the distance measure (hex distance or distance between centres) must be named on hex; A1 lists the place, the proposal has no entry.
  - GDD:164 and GDD:3018 (§3.2, §23 row "Smallest map"): "128 cells on each side", "512 cells on each side": on hex the height counts rows, as the proposal's own "Map size" sentence says.
- **Correction:** Add the five places to A1, to plan section 4 and to the proposal, with wording that follows the proposal's §8.2, §6.3, §5.1 and §3.2 entries.
- Disposition: corrected — GDD:164 and GDD:166 (§3.2), GDD:2237 (§16), GDD:2930 and GDD:2933 (Playtesting values), GDD:3018 and GDD:3019 (§23 smallest and largest map) added to research A1, plan section 4 and the proposal; line numbers checked against `GDD.md` at `e16f404`.

### D12. Plan section 4 and the proposal disagree

- **Place:** `docs/hex-switch-plan.md` section 4, "GDD sections"; proposal, first paragraph ("every GDD sentence that the switch … changes (plan, section 4)").
- **What is wrong:** Plan section 4 lists §3.3, §4.4, §19.4 and §19.7 for change, and "§23 rows of … attack from touching cells"; the proposal has no entry for any of them, and §23 has no row for attack from touching cells (its rows that depend on the grid are GDD:3021, 3037, 3056, 3086 and the charge-shape row).
- **Evidence:** GDD:192 (§3.3, "elevation of each terrain cell beneath the building footprint"), GDD:292 (§4.4, "a cell of the tower's footprint or next to it"), GDD:2652 (§19.4, "1/65,536 of a cell"), GDD:2700 (§19.7, hill speed 22.36 cells): each still holds on hex, because "next to" can be defined as sharing a side and the hill-speed test runs along a row.
- **Correction:** Either give each listed section a proposal entry, or remove it from plan section 4 with the reason "wording holds; meaning set by the glossary term neighbouring cell". Remove the §23 row that does not exist; the parameter `structure.attack.units_per_side` stays in the parameter list.
- Disposition: corrected — plan section 4 lists only sections with a proposal entry; §3.3, §4.4, §19.4 and §19.7 (hill speed is at GDD:2695, not 2700) moved to a list of sections whose wording holds, each with its reason; the non-existent §23 attack row removed; the proposal's first paragraph points to both lists.

### D13. Route quality of the hierarchical search is neither a limit nor a question

- **Place:** `docs/hex-switch-plan.md` section 1 "Limits of the go", section 2 row "Route search", section 3 task `HX-04`, section 5.
- **What is wrong:** The hierarchical search returns routes that take 1.064 times (hex) and 1.043 times (square) the time of the fastest route on average, and up to 1.327 times in the worst measured case. The plan adopts it as the route search of U2 without naming this effect, while it does name the sight approximation (5 % of marks) as a limit and a question. Units that walk routes up to a third longer than needed are visible to the player.
- **Evidence:** report, table "Work done and quality", row "Route time against the fastest route"; review run gives the same values (1.0425 / 1.3244 square, 1.0637 / 1.3269 hex).
- **Correction:** Add the route-quality numbers to the limits of the go and to the risks, and add a `Q-GEN` question to `HX-04` (accept the hierarchical search with these route lengths, or require a refinement step and measure its cost).
- Disposition: corrected — route-quality numbers (1.064 / 1.327 hex, 1.043 / 1.324 square) added to the plan's limits, row "Route search" and risks, citing `Q-GEN-075`; option 3 (refinement step, cost to be measured) added to `Q-GEN-075`; decision file fact 2 cites it.

### D14. "One limit keeps piles round" is not exact

- **Place:** proposal, §6.3; research A4 row "§6.3".
- **What is wrong:** With a limit of 1 level against each of the 6 side neighbours, the height of a pile falls by 1 level per hex step, so its outline is a hexagon with 6 corners, not a circle.
- **Correction:** "Because all 6 neighbours lie at the same distance, one limit gives a pile the same slope in all 6 directions; its outline is a hexagon."
- Disposition: corrected — proposal §6.3 and research A4 row "§6.3" now say that one limit gives the same slope in all 6 directions and the outline is a hexagon.

## Checked without difference

- Threshold 2 arithmetic of the recorded set: 0.154 + 94.4 × 8/1,000 + 8.88 × 300/2,000 = 2.241 ms; square 2.564 ms.
- Recorded means, ranges and ratios of `results2.txt` (water 1.461, routes 0.640, sight 1.042) agree with the report and the plan.
- Memory per cell: 5 (terrain) + 124 (water, 15 levels) + 26 (bordered walk map) + 32 (per-cell arrays of `Hpa`) = 187 bytes, as reported.
- A4 rows against the GDD: §5.7 and §9.1 (2 per side on an on-axis wall, 3 and 1 on a stepped wall), §6.5 (rhombus 4 + 10 = 14; wall cell 7; 12.5 % fewer than 16), §10.5 (2/√3 = 1.155 against 1.082 for octile), §10.5 hill-speed test 22.36, §5.6 ladder numbers (224 s, 4.0 s, 55 units), the ladder of the rejected option (336 s, 83 units), and t = 0.1 × 2/3 = 6.7 %.
- Plan section 2 footprint figures: triangle 3 (25 % less ground), flower 7 (75 % more than 4; 22 % less than 9).
- Proposal §10.5: "up to 15.5 % longer" equals 2/√3.

## Result

14 differences: D1 to D4 concern the go itself; D5 to D14 concern numbers, wording and coverage.

**Conclusion: the "go" does not stand as stated.** Threshold 2 passes in the review run (hex 2.409 ms), but threshold 1 fails for water in the review run (1.526) and in 2 of 3 further sets. In addition, the route method that passes threshold 2 is not the one fixed in `ba0bbaf`, and the method fixed there fails threshold 2. The go holds only for the recorded set and the method added later. Whether to start the switch on these facts is for the owner to decide; the owner's question in `docs/decisions/2026-12-12-hex-switch-measurement.md` must be restated with D1 to D4 before task `HX-04` records a decision.
