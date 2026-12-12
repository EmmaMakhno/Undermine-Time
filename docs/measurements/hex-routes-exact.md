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
