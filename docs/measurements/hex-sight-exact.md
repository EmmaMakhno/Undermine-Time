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
