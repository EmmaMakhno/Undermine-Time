# Exact routes at the speed of the block search: measured cost

This report measures whether a route search that always returns the fastest route can cost no more than the block search of the second measurement of `docs/measurements/hex-vs-square.md`. Task `HX-22` writes it with the prototype `prototypes/HX-01/`, on hexagonal cells only. The owner's decision on `Q-GEN-075` (2026-12-12) rejected routes longer than the fastest route; this report decides whether `U2-movement.md` can state exact routes at the speed that the per-tick counting of the second measurement assumed.

Terms used here:

- **Exact search**: the search over single cells of `prototypes/HX-01/src/path2.rs` with the estimate weight 0 % and no node limit, that is Dijkstra's search, which closes cells in order of their time from the start. Its route time is the time of the fastest route. (Correction made before any code of this task ran, in a separate commit: the first version named the estimate weight 100 %. With weight 100 % the estimate of `path2.rs` is the hex distance times the time of a flat step, but a step down one level costs 618/1000 of a flat step, so that estimate can exceed the remaining time and the search can return a route slower than the fastest. The thresholds below are unchanged.)
- **Block**: a square of cells in (column, row) of the map; the map is divided into blocks of equal size.
- **Boundary cell**: a passable cell of a block with a step to a passable cell of another block.
- **Overlay**: for each block, the exact time between every two of its boundary cells over steps that stay in the block, together with the steps between boundary cells of neighbouring blocks.
- **Overlay search**: the new search of `prototypes/HX-01/src/crp.rs` (method of Delling, Goldberg, Pajor and Werneck, "Customizable Route Planning", 2011), which searches inside the start block and the goal block over cells and between them over the overlay.

## Thresholds, fixed before any measurement

These thresholds were written and committed before any code of this task ran. They are not changed after the numbers are known.

1. **Exactness.** For each of the 1,000 searches of the route scenario (map `hills`, 512 × 512 hexagonal cells, the pairs of seed 11 of `routes2` and `hpa`), the overlay search finds a route if and only if the exact search finds one, and the route time of the overlay search equals the route time of the exact search: 100 % of the searches. The same holds for every unit of the command scenario (point 4) and for the searches made after the terrain changes of point 3. The route returned as cells must be a chain of allowed steps from start to goal whose summed step times equal the returned time. A route longer than the exact route counts as a failure, whatever its speed.
2. **Speed.** The time of the 1,000 searches of the route scenario, building the cell route of each search included, is at most 94.4 ms: the mean time of the block search on hex in the second measurement, so that its counting of 8 searches per tick (0.755 ms per tick) still holds. The value compared is the median of at least 5 release runs; the mean and the range are reported as well.
3. **Rebuild after terrain changes.** A terrain change rebuilds the overlay of each block that holds a changed cell, and of each neighbouring block whose boundary cells or steps to that block change. Pass if the median time per rebuilt block is at most 0.07 ms (the time per block of the block search). Otherwise pass only if a plan to run rebuilds as parallel jobs is stated and measured: the rebuilds caused by 5 terrain changes (one tick at the rate of 100 changes per second of `PP2-02`) cost at most 5 × 0.07 ms = 0.35 ms per tick of elapsed time on the 4 cores of this machine. The scenario: 200 terrain changes at random passable cells (seed 29), each raising or lowering the ground of one cell by one level, applied 5 at a time.
4. **Command of 50 units.** A command of 50 units with one goal: one search over the overlay backward from the goal serves all 50 units; each unit adds its search inside its start block and the building of its cell route. Scenario: 20 commands (seed 23); for each, a centre cell and a goal cell at random passable cells, and 50 distinct passable cells within the square of 15 × 15 cells around the centre as the starts. Reported: the time per command (median and range of at least 5 runs) against 50 single searches of the same pairs. No speed threshold is fixed for this case; the exactness of point 1 applies.
5. **Memory.** The bytes of the overlay are reported (time tables, boundary cell lists, work arrays). No threshold.
6. **Result.** Pass only if points 1, 2 and 3 pass for the same design. Each design variant that is measured is reported, also those that fail.

## Machine and build

The machine is the shared virtual machine of the earlier measurements (4 cores). Other agents run builds and measurements on it at the same time; every timed run takes the lock `/tmp/hx-measure.lock` (`flock`), so that no two timed runs of the agents overlap, but builds and tests of other agents may still run during a timed run. Build: `cargo build --release` of `prototypes/HX-01`.

## What was built

`prototypes/HX-01/src/crp.rs` (module comment states the method in full), timing binary `prototypes/HX-01/src/bin/routes3.rs`, tests `prototypes/HX-01/tests/routes_exact.rs`. Points of the method of `docs/tasks/HX-22.md`:

1. **Overlay.** Blocks of 8 × 8, 16 × 16 or 32 × 32 cells (64 and 128 for information). For each boundary cell one search inside the block. A pair (u, v) is kept only if no fastest route from u to v inside the block passes another boundary cell; leaving out the other pairs changes no time, because every step costs more than 0. Each kept pair also stores its route: for each search, the direction from every cell back to its predecessor (1 byte per cell).
2. **Query.** One search over one graph: the single cells of the start block and of the goal block, and the boundary cells of every other block, joined by the kept pairs and by the steps between blocks. No separate direct search is needed for neighbouring blocks: a route between them is a route of this graph. Area numbers refuse a search between unconnected cells at once.
3. **Cell route.** Each kept pair is expanded by following the stored directions.
4. **Terrain change.** The block of the changed cell is rebuilt, and a neighbouring block only if a cell next to the change stops or starts being a boundary cell (the steps between blocks are read from the ground at query time and need no rebuild).
5. **Command.** One search backward from the goal over the cells of the goal block and the overlay, until every boundary cell of every start block is closed; then each unit searches its own start block and adds the closed time of the best boundary cell.
6. **Ties.** The open list is ordered by (time plus estimate, node number). Two runs give the same route (test `same_input_gives_same_route`). Deviation from method point 6: the time is not a second key. It changes no time, and the order stays fixed from run to run.

**Estimate.** Hex distance times the time of a flat step, plus a height term: (rise to the goal) × (UP − ONE) for a rise, and (rise) × (ONE − DOWN) for a fall, where UP = 106,037 and DOWN = 40,501 are the times of a step up and down and ONE = 65,536 the time of a flat step. Every step costs at least ONE + A × (its rise) for both factors A, so the estimate never falls by more than the time of a step, and the first time the goal is closed its time is the fastest. The variant the task names, hex distance times the smallest step time (DOWN), was measured as well.

**Rebuild.** A step up costs exactly one flat step more than the same step down (UP − DOWN = 65,536 = ONE). So the time of a route from a to b equals the time of the reversed route plus ONE × (ground of b − ground of a), and the reversed route of a fastest route is a fastest route (test `reversed_time_differs_by_the_rise`). The search of the boundary cell in slot k therefore stops when every boundary cell with a higher slot is closed, and the pairs back to k follow from the formula. The searches use buckets of the width DOWN (Dial's buckets): no cell of the current bucket can lower the time of another, because every step costs at least DOWN.

**Source.** The primary sources (Delling, Goldberg, Pajor, Werneck 2011 and 2017) could not be read from this session: the Microsoft and KIT links answered 404, and the AAAI copy answered with a bot check. The attribution of the method is unverified. The method is stated in the code in full.

## Results

Times are median (lowest – highest) of 5 release runs, 512 × 512 hexagonal cells, recorded set of 2026-12-12 07:07–07:10 UTC. Every timed run held the lock `/tmp/hx-measure.lock`. Other agents built and tested on the same 4 cores during the set (load average 1.65 – 2.09). The block search `hpa` of `src/main.rs`, run in the same set under the same lock: 100.2 ms (93.3 – 119.9).

**Threshold 1, exactness: pass for every design measured.** For blocks of 8, 16 and 32: the 1,000 searches give 968 routes with the time of Dijkstra's search and 32 searches that both refuse (different areas). All 1,000 units of the 20 commands get the time of Dijkstra's search. After the 200 terrain changes the rebuilt overlay equals an overlay built from scratch, and the 1,000 searches again equal Dijkstra's search. Every route is a chain of allowed steps whose step times sum to the returned time. Command: `routes3 check <side> 1`; tests `overlay_time_equals_exact_time_on_route_scenario`, `command_times_equal_exact_times`, `rebuild_after_changes_stays_exact`.

**Threshold 2, speed: fail for every design measured.**

| Blocks | 1,000 searches, ms | Nodes closed per search | Checks per search | Boundary cells | Kept pairs per boundary cell |
|---|---|---|---|---|---|
| 8 × 8 | 1,727 (1,575 – 1,849) | 7,015 | 51,067 | 99,573 | 5.0 |
| 16 × 16 | 808 (754 – 845) | 3,392 | 30,497 | 45,397 | 6.7 |
| 32 × 32 | 372 (340 – 415) | 1,724 | 14,014 | 15,221 | 6.9 |
| 64 × 64 (information) | 612 (592 – 698) | 2,836 | 49,991 | 13,948 | 34.8 |
| 128 × 128 (information) | 796 (710 – 975) | 5,745 | 54,366 | 6,028 | 53.5 |
| Threshold | ≤ 94.4 | | | | |

The best design, blocks of 32 × 32, costs 3.9 times the threshold. By the counting of the second measurement (8 searches per tick) that is 2.98 ms per tick for routes alone, against 0.755 ms for the block search. Blocks of 32 are also favoured by this map: the walls of `hills` stand on columns and rows 32 mod 64, so every second block border at 32 is a wall with gaps. Such a block has 59.5 boundary cells of its 124 edge cells, against 44.3 of 60 for blocks of 16.

**Threshold 3, rebuild: pass for blocks of 8 × 8 only.**

| Blocks | One job: ms per block | One job: ms per tick (5 changes) | 4 jobs: ms per tick | Blocks rebuilt for 200 changes |
|---|---|---|---|---|
| 8 × 8 | 0.058 (0.057 – 0.062) | 0.292 (0.283 – 0.310) | 0.462 (0.442 – 1.158) | 200 |
| 16 × 16 | 0.311 (0.290 – 0.372) | 1.557 (1.449 – 1.859) | 1.615 (1.359 – 1.684) | 200 |
| 32 × 32 | 1.263 (1.146 – 1.546) | 6.284 (5.703 – 7.689) | 4.194 (3.967 – 6.700) | 199 |

The 200 changes rebuilt 200 blocks (8, 16) and 199 blocks (32, where two changes of one tick fell in the same block). The 4 jobs are threads started for each tick. They help only for blocks of 32, where the start-up time of a thread is small against the work. The plan of threshold 3 (at most 0.35 ms per tick with parallel jobs) is met only by blocks of 8, which need no parallel jobs (0.292 ms in one job).

**No design passes points 1, 2 and 3 together (point 6): fail.** Blocks of 8 pass the rebuild and fail the speed by 18 times; blocks of 32 cost 3.9 times the speed threshold and 18 times the rebuild threshold.

**Point 4, command of 50 units (no threshold):**

| Blocks | One command of 50 units, ms | 50 single searches of the same units, ms |
|---|---|---|
| 8 × 8 | 4.83 (4.59 – 5.62) | 75.6 (74.2 – 84.2) |
| 16 × 16 | 3.84 (3.40 – 6.45) | 38.3 (36.4 – 44.6) |
| 32 × 32 | 3.43 (3.36 – 3.77) | 15.0 (14.0 – 17.3) |

With the shared backward search, a command of 50 units costs as much as about 3 single searches of its units (blocks of 8) to 11 (blocks of 32).

**Point 5, memory:**

| Blocks | Stored overlay, bytes | Of which route directions | With work arrays and partition, bytes |
|---|---|---|---|
| 8 × 8 | 16,413,312 | 7,340,032 | 31,019,824 |
| 16 × 16 | 21,177,408 | 15,728,640 | 34,399,472 |
| 32 × 32 | 34,472,864 | 32,505,856 | 46,922,832 |

The block search stores 276,354 route cells (1.1 MB). The work arrays hold 16 bytes for every cell and every boundary slot of the query graph. They are needed once per search job, not once per map.

## Variants measured and where the time goes

1. **Block size** (table of threshold 2). Larger blocks have fewer boundary cells per cell, but beyond 32 the kept pairs per boundary cell rise from 6.9 to 34.8 (64) and 53.5 (128), and the cell searches inside the start and goal blocks grow. The search costs least at 32. The rebuild cost grows with the cube of the side: (boundary cells, about 4 × side) × (cells, side²).
2. **Estimate.** Hex distance times the smallest step time: 2,649 ms (2,542 – 2,938) at 16 and 1,027 ms (996 – 1,038) at 32. The height term cuts the time to a third: 808 and 372 ms.
3. **Open list and node records.** A 64-bit key in place of a 128-bit key, and one 16-byte record per node in place of four arrays, changed the time by less than the spread of the runs (16 × 16, medians of 5 runs: 848 ms before, 847 ms after).
4. **Rebuild.** Buckets of the width DOWN in place of a binary heap: about 10 % less time. Stopping each search at the last boundary cell with a higher slot, by the relation UP − DOWN = ONE: about 20 – 30 % less. Together: 0.080 → 0.058 ms (8), 0.41 → 0.31 ms (16), 2.07 → 1.26 ms (32), medians of 5 runs.
5. **Parallel rebuild jobs** (table of threshold 3): no gain at 8 and 16, a third less at 32, still 12 times over 0.35 ms.
6. **Two levels: not built, because the counts above bound its speed.** A two-level search (small blocks near the start and the goal, large blocks elsewhere) still crosses the large blocks between them over their boundary cells. That work is the boundary-cell part of the single-level search of the large blocks. Measured in the runs above, it is 8,372,666 checks from boundary cells in 1,000 searches with blocks of 32 and 37,341,511 with blocks of 64. At the time per check of the same runs (372.3 ms / 14,013,816 checks = 26.6 ns at 32; 612 ms / 49,990,536 = 12.2 ns at 64), that is about 222 ms and 457 ms: above 94.4 ms before any work at the lower level. This is an estimate from counts, not a measurement of a built two-level search. The upper level would also need its own rebuild, with searches over the lower overlay inside each large block.

**Where the time goes.** With blocks of 32, a search closes 1,724 nodes and makes 14,014 checks, 3,265 of which add an entry to the open list. A node costs 216 ns (26.6 ns per check). The cost per node is already low; the search region is large. The estimate falls short of the fastest time by the extra cost of hills (a step up and a step down cost 2.236 flat steps together, against 2 on flat ground) and by detours around walls. So A* closes every node whose time plus estimate is below the fastest time: a band around the straight line, not the route alone. Larger blocks make the band cheaper only up to 32, because the kept pairs per boundary cell then rise steeply.

**Next measured change.** (a) An estimate that includes hills and walls: lower bounds from a few landmark cells over the overlay (time to and from each landmark, "ALT"). This needs a rule that keeps the bounds valid after a terrain change, which can shorten routes anywhere; neither the gain nor the cost of that rule was measured. (b) A search from both ends at once, with the averaged estimate. (c) A counting of searches per tick from the real order mix, outside this task's thresholds: 1,000 searches between cells at most 40 steps apart (`PP2-02`: 70 % of orders) cost 30.6 ms (30.2 – 31.3) at 32, 44.2 ms (41.2 – 49.1) at 16 and 80.9 ms (72.6 – 86.8) at 8 (`routes3 short`). A command of 50 units costs 3.4 – 4.8 ms. Whether the real mix fits the budget depends on a counting that the specification does not yet fix.

## Facts found outside the thresholds

1. **The reference "fastest route" of the second measurement was not exact.** `docs/measurements/hex-vs-square.md` compares route times with `path2.rs` at the estimate weight 100 %. That estimate (hex distance times a flat step) can exceed the remaining time, because a step down costs 0.618 of a flat step. Against Dijkstra's search, `path2.rs` at 100 % is slower in 460 of the 968 searches, by 0.12 % in the mean and 0.99 % at most. The block search against Dijkstra's search: mean 1.0649, worst 1.3269, slower in 960 of 968 searches. These are the figures reported to the owner before `Q-GEN-075` (1.064 / 1.327), within 0.1 %. Command: `routes3 hpa_exact 16 1`.
2. **Area numbers after terrain changes cost more than the whole budget.** Labelling the areas again over the whole map after the 5 changes of a tick takes 3.52 ms (3.34 – 3.72), more than the 2.5 ms of a tick. Any search that refuses by area numbers needs them, the block search included. Neither measurement counted this cost. Without area numbers, an exact search toward an unreachable goal closes the whole area of its start.

## Commands

From `prototypes/HX-01`, after `cargo build --release`: `flock /tmp/hx-measure.lock target/release/routes3 search <side> 5` (sides 8, 16, 32, 64, 128), `search_plain <side> 5` (16, 32), `rebuild <side> 5 <jobs>` (8, 16, 32; jobs 1 and 4), `command <side> 5` and `short <side> 5` (8, 16, 32), `flock /tmp/hx-measure.lock target/release/hx-01 hpa hex 512 5`; untimed: `routes3 check <side> 1` (8, 16, 32), `routes3 hpa_exact 16 1`. Tests: `cargo test --release`; build for the server target: `cargo build --release --lib --target aarch64-unknown-none`.
