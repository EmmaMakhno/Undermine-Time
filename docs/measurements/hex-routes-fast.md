# Exact routes within the time of one tick: measured cost

This report measures whether a route search that always returns the fastest route can cost no more than the block search of the second measurement of `docs/measurements/hex-vs-square.md`, with its upkeep after terrain changes inside the share of one tick. Task `HX-25` writes it with the prototype `prototypes/HX-01/`, on hexagonal cells only. It continues `docs/measurements/hex-routes-exact.md` (task `HX-22`), whose overlay search was exact in every search but cost 372 ms per 1,000 searches against 94.4 ms. The owner requires fastest routes (`docs/decisions/2026-12-12-hex-switch.md`, section 6).

Terms used here:

- **Exact search**: Dijkstra's search over single cells, that is `prototypes/HX-01/src/path2.rs` with the estimate weight 0 % and no node limit. Its route time is the time of the fastest route.
- **Block**, **boundary cell**, **overlay**, **overlay search**: as in `docs/measurements/hex-routes-exact.md`. A block is a square of cells in (column, row); a boundary cell is a passable cell of a block with a step to a passable cell of another block; the overlay holds, for each block, the exact time between its boundary cells over steps inside the block.
- **Landmark**: a boundary cell chosen once; the overlay stores, for every boundary cell, a lower bound of the time between it and each landmark. The **landmark estimate** of the remaining time is derived from these values by the triangle inequality (method of Goldberg and Harrelson, 2005, "ALT"; the attribution is unverified until the paper is read).
- **Landmark propagation**: the work, after a terrain change that makes some step faster, that lowers the stored landmark values so that the estimate stays a lower bound of the remaining time.
- **Area numbers**: the number of the connected area of each cell, so that a search between two areas is refused at once.
- **Tick**: one step of the server, 1/20 s (§19.4).

## Thresholds, fixed before any measurement

These thresholds were written and committed before any code of this task ran. They are the thresholds of `HX-22`, unchanged. They are not changed after the numbers are known.

1. **Exactness.** For each of the 1,000 searches of the route scenario (map `hills`, 512 × 512 hexagonal cells, seed 7, the pairs of seed 11 of `routes2`, `hpa` and `routes3`), the new search finds a route if and only if the exact search finds one, and its route time equals the route time of the exact search: 100 % of the searches. The same holds after the terrain changes of point 3: after every tick of that scenario for 25 of the 1,000 pairs (a different 25 in each tick), and after the last tick for all 1,000 pairs, with every stored structure updated only by the per-tick work of point 3. The route returned as cells must be a chain of allowed steps from start to goal whose summed step times equal the returned time. A route slower than the exact route counts as a failure, whatever its speed.
2. **Speed.** The time of the 1,000 searches of the route scenario on the unchanged map, building the cell route of each search included, is at most **94.4 ms**: the mean time of the block search on hex in the second measurement, so that its counting of 8 searches per tick (0.755 ms per tick) still holds. The value compared is the median of at least 5 release runs; the lowest and highest runs are reported as well.
3. **Upkeep per tick.** Scenario: 200 terrain changes at random passable cells (seed 29, as in `HX-22`), each raising or lowering the ground of one cell by one level, applied 5 at a time (one tick at the rate of 100 changes per second of `PP2-02`). The work per tick is the rebuild of the overlay of every block the changes touch, the landmark propagation, and the update of the area numbers. Pass if this work costs at most **0.35 ms per tick** (5 × 0.07 ms), in one job, as the mean over the 40 ticks of the scenario; the value compared is the median of at least 5 release runs. The largest single tick is reported without threshold.
4. **Memory.** The bytes of the overlay, the landmark values, the area numbers and the work arrays of one search are reported. No threshold.
5. **Result.** Pass only if points 1, 2 and 3 pass for the same design (the same block size, the same landmarks, the same search). Each design variant that is measured is reported, also those that fail. If the thresholds fail, the report names the part that costs the time and the next change to measure.

## Reported without threshold

- **Mix of searches per tick**, stated here before any measurement. The GDD states the population of 300 units per player (§9.2), 2,400 units for 8 players, and lets a player select a group of units anywhere on the map (§10.8) and keep control groups (§18.5); it does not state how often orders are given, to how many units, or how far. The second measurement and `PP2-02` take one new order per unit every 15 s on average: 160 orders per second, 8 per tick, of which `PP2-02` sends 70 % less than 40 cells. Two mixes are counted:
  - **Mix A**, one search per order: per tick 5.6 searches between cells at most 40 steps apart (1,000 pairs of seed 31, as `routes3 short`) and 2.4 searches of the route scenario: cost = 5.6 × (time per short search) + 2.4 × (time per search of the route scenario).
  - **Mix B**, one search per command of a group: the same orders given to groups of 10 units (an assumption of this report, not a rule of the GDD), each group sharing one search: 0.8 searches per tick with the same split, cost = mix A / 10.
- **Search after the terrain changes**: the time of the 1,000 searches after the 200 changes of point 3, because the landmark values then are lower bounds and no longer exact times.
- **Tunnels**: whether the walk graph of the prototype holds positions under ground. If it does not, tunnels at two depths are added to a copy of the scenario map, and the exactness of point 1 and the time of point 2 are measured on that map against Dijkstra's search over the same positions.
- **Stored routes**: the memory and time of storing only times in the blocks and rebuilding the cells of a route by a search inside each block, against storing the routes.

## Machine and build

The machine is the shared virtual machine of the earlier measurements (4 cores). Other agents build and measure on it at the same time; every timed run takes the lock `/tmp/hx-measure.lock` (`flock`), so that no two timed runs of the agents overlap, but builds and tests of other agents may still run during a timed run. Build: `cargo build --release` of `prototypes/HX-01`. At least 5 release runs per figure; median, lowest and highest are reported.

## Results

Not yet measured.
