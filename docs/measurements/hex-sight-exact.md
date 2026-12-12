# Exact sight on hexagonal cells at the speed of the approximate method

This report measures a sight computation whose result equals the exact rule of the first measurement in every cell, and compares its cost with the approximate method of the second measurement. It also compares the exact rule with a sight line that is continuous over the terrain, and counts how often the exact rule lets one unit see another that cannot see it back. Task `HX-23` writes it with the prototype `prototypes/HX-01/`.

Terms used here:

- A **cell** is a hexagonal column of the map (§3.2). A **cell width** is the distance between the centres of two neighbouring cells (`Q-GEN-073`, recommended option).
- An **observer** is a unit that sees; its **eye** stands 1 level above the ground of its cell. A **mark** is one pair (player, cell) set to "visible".
- The **exact rule** is the method of `prototypes/HX-01/src/sight.rs`: a cell is visible to an observer if its centre lies within \(R_0+h\) cell widths (§10.6) and no cell on the hex line `Grid::line` between them has ground above the straight sight line from the eye to the target cell's ground at that cell's step.
- The **approximate method** is `prototypes/HX-01/src/sight2.rs`: each cell takes its horizon from one predecessor on its line. It differs from the exact rule in 5.0 % of marks on hex (`docs/measurements/hex-vs-square.md`, second measurement).
- The **line tree** of an observer is the set of the hex lines from the observer to every cell within the largest radius, stored so that lines with the same first cells share those cells (a trie of the cell sequences). A **node** is one entry of the tree: one cell at one place of the shared sequence.

## Thresholds, fixed before any measurement

These thresholds and the counting below were written and committed before any code of this task ran. They are not changed after the numbers are known.

1. **Same result.** The line-tree method sets exactly the marks the exact rule sets: equal in 100 % of the (player, cell) pairs of the scenario, in every run. A run with any difference fails, whatever its time. A test of the prototype checks this.
2. **Cost.** The full computation for the 2,000 observers of the scenario takes at most **8.88 ms**, the median of the approximate method's time in the second measurement of `docs/measurements/hex-vs-square.md`. With this cost the sight part of that measurement's count per tick holds unchanged. The figure compared is the median of at least 5 release runs.
3. **Memory.** The bytes of the stored line trees (both row parities) are reported. No threshold.
4. **Result.** Pass only if points 1 and 2 pass.

If the first design fails point 2, the task's order of work asks for the part that costs the time to be found and for further variants that keep the exact result to be measured. Every variant tried is reported below with its times, including those that fail; a variant whose result differs from the exact rule in any mark is never counted as a pass.

## Counting, fixed before any measurement

- **Scenario.** The sight scenario of both earlier measurements: 512 × 512 hex cells, the hilly map with walls and tunnels (seed 7), 2,000 observers on random cells (seed 13), 8 players, base radius 5, 6, 7, 8 or 10 cells chosen at random.
- **Timed part.** As for the approximate method: the lowest ground of each block of 16 × 16 cells, the ground of each cell in one byte, the index offsets for the map width, and the marks of all 2,000 observers. The building of the line trees happens once per game and lies outside the timed part; its time is reported.
- **Runs.** Release builds. Every timed run is wrapped in `flock /tmp/hx-measure.lock`, because other tasks take timings on the same machine. At least 5 runs; the median is reported with the lowest and highest run beside it. The approximate method is timed again in the same session for comparison; that time does not replace the threshold of 8.88 ms.
- **Reported without threshold.** The node count of the line tree against the count of cells within the radius; the count of marks in which a sight line continuous over the terrain differs from the exact rule; the count of observer pairs in which one sees the other and is not seen back, and, if that count is not zero, a symmetric rule with its count and cost.

## What was built

All code lies in `prototypes/HX-01/`: the module `src/sight_tree.rs` (the line tree), the module `src/sight_line.rs` (line-by-line references of the exact rule, of a continuous line and of an eye-to-eye line), the binary `src/bin/sight_exact.rs` (the scenarios of this report) and the tests `tests/sight_exact.rs`.

- **One comparison per node.** The exact rule hides a target cell at step n if a cell at step i of `Grid::line` has ground g with g·n > eye·(n − i) + tg·i. Divided by i·n this reads (g − eye)/i > (tg − eye)/n: the target is visible if its slope from the eye, in levels per step, is not below the **horizon** of its line, the largest slope of the line's cells before it. In the line tree each node's horizon is the larger of its parent's horizon and its own cell's slope, so each line is followed cell by cell and the result is exact.
- **Tables made once.** The lines depend only on the offset from the observer and the parity of its row, so the tree is built once per parity for radii up to 26 cell widths (base radius 10 plus an eye 16 levels above ground 0). Nodes are stored in arrays, ordered by the smallest radius of any cell their subtree leads to and then by depth, so a parent comes before its children and the nodes needed for a reach R are a leading part of the arrays. Building both trees takes 13 to 21 ms, once per game.
- **Slopes as ranks.** A slope is a fraction d/i with d from −16 to 16 and i from 1 to 30. Each fraction is replaced by its rank among all of them, equal fractions sharing a rank; ranks compare as the fractions do, so a slope is one lookup in a table of 2,046 bytes.
- **Three passes per observer.** All nodes of a cell have the same depth (the cell's hex distance from the observer), so the slope is taken once per cell. Pass 1 reads the ground of every cell and looks up its slope; pass 2 sets the horizon of every node (two lookups, one comparison, one store); pass 3 tests every cell against the horizon of its line and against its radius R0 + h, and marks it.
- **Reach.** As in the approximate method, an observer visits only the cells within R0 plus its eye minus the lowest ground of the blocks of 16 × 16 cells around it. In the measured version this reach is shrunk again from the blocks within the new reach until it stays (§10.6: h is never larger than the eye minus the lowest ground looked at).
- **Map edge.** A cell outside the map hides every cell behind it, as `Grid::line` does when a line leaves the map.

**Size of the tree** (one parity; both are equal in size):

| Reach R (cell widths) | 5 | 10 | 15 | 20 | 26 |
|---|---|---|---|---|---|
| Cells within R | 90 | 366 | 822 | 1,458 | 2,454 |
| Nodes needed | 120 | 768 | 2,364 | 5,340 | 11,388 |
| Nodes per cell | 1.33 | 2.10 | 2.88 | 3.66 | 4.64 |

On the scenario the measured version processes 2,460,870 nodes for the 2,000 observers; the approximate method examines 1,087,000 cells.

## Results

| Threshold | Value | Verdict |
|---|---|---|
| 1. Same result | 0 of 4,194,304 (player, cell) pairs differ from `sight.rs`, in every run of every version; hash `6b2514457a02e74b`, the hash of the exact rule in `docs/measurements/hex-vs-square.md` | **pass** |
| 2. Cost, 2,000 observers | median **8.56 ms** (6.13 – 9.55), 11 runs | **pass** (≤ 8.88 ms) |
| 3. Memory | 465,434 bytes: 137,754 bytes of trees and tables for both parities, plus 327,680 bytes of work arrays | reported |

**Result: pass.**

The 11 runs of threshold 2 were taken in turns with the approximate method in one process (`sight_exact final 512 11`), so that both met the same load of the shared machine:

| Method | Median | Lowest | Highest | Runs (ms) |
|---|---|---|---|---|
| Approximate method (`sight2.rs`) | 10.57 | 8.20 | 12.08 | 12.08, 10.51, 10.63, 10.80, 10.71, 10.70, 10.57, 8.38, 8.50, 8.20, 8.71 |
| Line tree (`sight_tree.rs`, `compute`) | 8.56 | 6.13 | 9.55 | 9.55, 8.56, 8.79, 8.72, 8.72, 8.56, 6.38, 6.13, 6.47, 6.50, 6.64 |

What these numbers say:

- The pass is narrow and depends on the load of the machine. The approximate method took 10.57 ms in the same runs, against 8.88 ms in the second measurement, so the machine was slower than then by about a fifth; the highest run of the line tree, 9.55 ms, is above 8.88 ms.
- Against the approximate method in the same runs the line tree takes 0.81 of its time. In the three sets of turns of the section below it took 0.69 to 0.97 of its time, depending on the version.
- The memory is small against the map's 49,020,928 bytes. The work arrays are allocated at 65,536 entries each, so that a 16-bit index needs no bounds check; an observer uses at most 11,389 of them.
- The number of runs (11) and the running in turns were chosen after the sets of the section below had been seen; the threshold itself did not change.

## Versions tried

Each version gives the marks of the exact rule (checked in every timed run and by `tests/sight_exact.rs`). Times are medians in ms of runs taken in turns in one process (`sight_exact rounds`), each set under `flock`; the approximate method ran in the same turns.

| Version | What changes | Set A (9 runs) | Set B (7 runs) | Set C (7 runs) |
|---|---|---|---|---|
| Approximate method | — | 10.83 | 8.59 | 8.95 |
| 1. Per node | ground, slope and target test taken at every node | 20.14 | 17.70 | 17.97 |
| 2. Per cell | slope taken once per cell; three passes | 9.62 | 7.12 | 7.06 |
| 3. Cut-off | version 2 with the nodes in depth-first order; a subtree is skipped when no target in it can be visible (slope bound from the highest ground of the blocks and from R0) | 27.37 | 22.41 | 21.16 |
| 4. Layout | version 2 with cell and parent of a node in one word, 16-bit indices without checks, the radius test as a lookup by ground | 8.76 | 6.86 | 6.64 |
| 5. Joined chains | version 4 where a node that is not a target node and has one child gives its cell to that child (up to 3 cells per node): 6,372 nodes per parity instead of 11,388 | 10.53 | 8.23 | 8.27 |
| 6. Ground pass | version 4 with ground and block lows made row by row, without a division per cell | — | 6.72 | 6.61 |
| 7. Reach again | version 6 with the reach shrunk until it stays | — | 6.51 | 6.48 |
| 8. No branch | version 7 with the mark written without a branch (the measured version, `compute`) | — | 5.91 | 7.19; again in the same set: 6.61 |
| 5 to 8 together | versions 5 and 6 to 8 combined | — | 7.40 | 8.39 |

Findings from the versions:

- **Where the time goes** (version 4, instruction counts of one run with Cachegrind): the node pass 25 million instructions (about 10 per node), the cell pass about 11 million, the target pass about 8 million, and about 10 million in other lines (the ground and block lows of the whole map, the clearing of the marks, and code that Cachegrind did not assign to a line).
- **Fewer nodes did not pay.** The cut-off processed 1,663,215 nodes instead of 2,511,102, but its branch per node depends on the terrain and is hard to predict, which made it 2.5 to 3 times slower. Joined chains took 25 % fewer nodes, but three lookups per node made them slower than version 4.
- **Version 3 at first used a wrong bound.** It applied the bound from R0 also to subtrees whose targets lie within R0, where a target may stand higher than the eye; 1,454 marks differed from the exact rule. The check found this before any time was taken; the corrected bound applies only when every target of the subtree lies beyond R0.

**All other timed runs**, separate processes of 5 runs each under `flock` unless stated: version 1: 19.52, 18.25, 20.73, 22.19, 21.79, and before them 25.49 and 25.11 in one run without `flock` (a slip of this task). Version 2: 8.18, 8.19, 7.23, 8.83, 10.32; 9.97, 9.71, 10.16, 8.65, 9.56; 7.30, 6.93, 6.63, 6.53, 6.45. Version 3: 22.97, 22.68, 21.56, 21.17, 27.58. Version 4: 10.50, 10.69, 10.45, 10.35, 10.51; 10.70, 10.54, 7.16, 6.66, 6.57; 7.47, 6.94, 7.45, 6.36, 6.42; 11.21, 10.82, 9.50, 7.55, 7.87. Version 5: 9.07, 8.69, 8.79, 8.02, 8.30; 8.83, 8.48, 8.61, 8.17, 8.09. Approximate method: 11.24, 9.65, 8.77, 10.77, 9.60; 9.89, 10.10, 11.88, 11.45, 9.74. Four more sets of versions 4 and 5 ran before these two; their times were lost because the print command selected the wrong column. Within one set, runs of the same code differ by up to 60 % (version 4: 10.70 and 6.57), which is the load of the shared machine.

## Continuous line (method 2 of the task)

The **continuous line** tests the straight segment from the eye to the target's ground against every cell whose hexagon it crosses, each cell a prism with a flat top at its ground; a cell hides the target if the segment passes below its top over a stretch of positive length inside its hexagon (`sight_line::continuous_clear`, whole numbers in cube coordinates). The exact rule tests only the cells of `Grid::line`, each at the point of the line at its step. This is the line of radial-sweep viewshed methods such as van Kreveld (1996); that paper was not read from this session, so whether its terrain model is exactly this one is unverified.

| Line | Marks | Differ from the exact rule |
|---|---|---|
| Exact rule (`sight.rs`) | 348,126 | — |
| Continuous line | 324,219 | 23,907 (6.87 %), all of them cells the exact rule shows and the continuous line hides |
| Approximate method (`sight2.rs`), for comparison | 346,563 | 17,243 (5.0 %) |

The continuous line never shows a cell that the exact rule hides (it tests every line cell over its whole stretch, which includes the point the exact rule tests; `tests/sight_exact.rs` checks this on rough ground). The two definitions differ, so the radial sweep cannot meet threshold 1 whatever its speed, and it was not built. A player would see the difference at the edges of shadows: with the continuous line a unit behind a ridge stays hidden for about one cell more.

## Seeing without being seen (method 3 of the task)

For each observer A of the scenario and each cell B that A sees, an observer was placed at B with the same base radius and an eye 1 level above B's ground, and it was checked whether it sees A's cell. The same was counted for the pairs of observers of different players.

| Line | A sees cell B | B does not see A | of these: A lies beyond B's radius | of these: B's line is blocked | Enemy pairs: A sees B / B does not see A (radius, line) |
|---|---|---|---|---|---|
| Exact rule | 382,203 | 91,241 (23.9 %) | 57,087 | 34,154 (8.9 %) | 2,523 / 773 (595, 178) |
| Continuous line | 353,465 | 87,609 (24.8 %) | 44,890 | 42,719 (12.1 %) | 2,352 / 732 (506, 226) |
| Eye to eye (proposed) | 511,878 | 109,800 (21.5 %) | 109,800 | 0 | 3,387 / 1,037 (1,037, 0) |

Two causes:

1. **Radius.** §10.6 gives a higher observer a larger radius toward lower ground (\(R_0+h\)), so a unit on a hill sees a unit below it from farther than it is seen. This follows from the rule as written ("height buys sight") and is not a defect.
2. **Line.** The exact rule's line starts at the observer's eye, 1 level above its ground, and ends on the target's ground. Seen from B, the line runs between other heights, so it can pass a ridge that the line from A does not. In 178 of 2,523 enemy pairs (7.1 %) A sees B and B's line to A is blocked: an enemy sees the player's unit while the player cannot see it. The hex line itself is the same in both directions: the cells of `Grid::line` from B to A are the cells from A to B in reverse order, because the tie nudge is a fixed shift of the whole line (`tests/sight_exact.rs`, every offset within 26 cell widths, both row parities).

**Proposed symmetric rule: eye to eye.** A unit sees another unit if the line from its eye to the other unit's eye, 1 level above that unit's ground, is clear; the radius stays \(R_0+h\). The line part is then symmetric (0 one-way pairs by the line in the table above; `tests/sight_exact.rs` checks every pair of cells within 26 cell widths on rough ground). Its effects:

- Used for every cell, it would show 105,960 more marks (30.4 % more than the exact rule), because a point 1 level above the ground is seen over ridges that hide the ground itself. It is therefore proposed only for seeing units; the ground of a cell (terrain in the fog of war, §10.6 map states) would keep the line to the ground.
- The line tree computes it with one more lookup per cell (`compute_with` with option `EYE`; equal to its line-by-line reference in `tests/sight_exact.rs`). Set C measured 8.41 ms for this rule alone, against 6.61 to 7.19 ms for the line to the ground in the same turns. With both lines (units and ground), the third pass runs twice over the same horizons.
- The radius part stays one-sided, as §10.6 states.

This proposal is a question about a game rule for the owner. This task may not write `spec/`; the question belongs in the `Q-GEN` section of `spec/questions.md`, which only an exclusive task changes, and is recorded in the result of `docs/tasks/HX-23.md` for that task.

## Defect found in the reference

`sight.rs` visits rows up to R0 + eye from the observer, but a radius of R cell widths spans up to 1.155 R rows. On low ground it therefore misses cells: an observer at ground index 14 above a plain at ground index 1 with R0 = 10 marks 2,029 cells where the rule gives 2,083. `sight2.rs` builds its tables on 2 r_max + 5 rows (row offsets up to 28), so it misses cells of reaches above 24. Neither affects the hilly scenario, whose ground lies between indices 5 and 13 (both methods equal the line-by-line reference there; `tests/sight_exact.rs`). The line tree is built on 2 (6/5 r_max + 3) + 1 rows and follows the rule on rough ground (`tests/sight_exact.rs`). The defect is recorded in `STATUS.md`.
