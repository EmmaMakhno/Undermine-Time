# Hexagonal cells against square cells: measured cost

This report measures whether a world of hexagonal cells costs the server more time and memory than the present world of square cells. Task `HX-01` writes it with the prototype `prototypes/HX-01/`. The decision of `docs/hex-switch-plan.md` rests on it.

## Thresholds, fixed before any measurement

These thresholds were written and committed before the prototype ran. They are not changed after the numbers are known.

1. **Ratio per scenario.** For each of the five scenarios below, the hex grid's result divided by the square grid's result is at most 1.5. Time scenarios compare the mean of the measured runs. The memory scenario compares bytes per map and bytes per cell of a snapshot. The determinism scenario passes only if every run of both grids gives the same final state hash, run to run.
2. **Speed at the largest map.** The server steps at least 20 times faster than real time (§19.4). At 20 ticks per second that is a mean of at most 2.5 ms per tick (`PLAN.md` Part 1.3). On the largest map, which is 512 cells on each side (§3.2, row "Map size" of §23, provisional), the hex grid's per-tick cost of the three time scenarios together must stay at or below 2.5 ms. The per-tick cost of each scenario is counted as follows, fixed before measuring:
   - water: the mean time per tick, with water updated in every 4th tick (`sim.slow_update.interval`, §19.4);
   - routes: the time of 1,000 route searches divided by 20, that is 1,000 searches in every second of play;
   - sight: the time of one full sight computation of 2,000 observers, counted in every tick.
   Each counting is chosen to overstate the per-tick cost: no rule of the GDD asks for 1,000 new routes per second or for sight of every observer in every tick.
3. **Result.** Go only if every ratio of point 1 passes and point 2 passes. Otherwise no-go.

## Scenarios

1. Water flow on a 512 × 512 map for a fixed number of ticks, with one source and a basin.
2. Route search for 1,000 units between random cells on a map with walls and tunnels, with the node limit `unit.route.node_max` of `spec/U2-movement.md`.
3. Sight and line of sight for 2,000 observers.
4. Memory per map, and snapshot size per cell.
5. Determinism: the same recorded run twice per grid, and the build for `aarch64-unknown-none` without the standard library.

Both grids hold the same number of cells, so a cell of each grid covers the same area of ground.
