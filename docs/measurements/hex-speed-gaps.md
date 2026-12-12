# Speed rules missing from the specification: measured cost on hexagonal cells

This report measures, on hexagonal cells, four methods that keep the server's work per tick small and that the specification does not yet state: finding targets through lists of units per block, keeping each player's fog memory as changes only, forming again only the bodies of water that changed, and computing an observer's sight again only when something it depends on changed. For each method it compares the cost with the direct method, which computes everything again, and checks that both give the same result. Task `HX-19` writes it with the prototype `prototypes/HX-01/`; task `HX-20` states each method as a rule with the numbers below.

Terms used here:

- A **cell** is a hexagonal column of the map (§3.2); a **prism** is the volume of one cell at one level (`docs/decisions/2026-12-12-hex-switch.md`, section 2).
- A **tick** is one step of the simulation, 1/20 s of game time (§19.4, `sim.tick.rate` of `spec/F1-numbers-time-jobs.md`).
- A **block** is a square of 16 × 16 cells of the map in offset coordinates (column, row), as in the hierarchical route search of the second measurement of `docs/measurements/hex-vs-square.md`.
- The **direct method** of a scenario computes its result again from the whole state in every tick or update. The **fast method** computes again only what a change can have altered.
- A **cell width** is the distance between the centres of two neighbouring cells (`Q-GEN-073`, recommended option).
- **Per tick** is a mean over the ticks of one run, in milliseconds; a run's per-tick figure is reported as the median of 5 runs with the lowest and highest run beside it.

## Thresholds, fixed before any measurement

These thresholds and the counting below were written and committed before any code of this task ran. They are not changed after the numbers are known.

**Budget.** The server must step at least 20 times faster than real time (§19.4): at most 2.5 ms per tick at 20 ticks per second. The second measurement of `docs/measurements/hex-vs-square.md` counted, on hex at 512 × 512 cells: water 0.154 ms, routes 0.755 ms, sight 1.332 ms (300 of 2,000 observers computed in full in every tick), total 2.241 ms. The 0.259 ms left is split among the new parts below; sight on change must fit within the sight part already counted.

1. **Same result.** In every run of every scenario, the fast method gives the same result as the direct method: the same hash (FNV-1a, 64 bits) of the results listed for each scenario. A difference in any run fails that scenario, whatever its time.
2. **Cost per scenario**, fast method:

   | Scenario | Value | Threshold |
   |---|---|---|
   | 1. Targets | per tick: list upkeep and 2,400 target searches | at most 0.15 ms |
   | 1. Blast query | per query | at most 0.01 ms |
   | 2. Fog memory | per tick: upkeep of the memory of 8 players | at most 0.05 ms |
   | 2. Fog memory | bytes at the end of the run | at most 10 % of the direct method's bytes |
   | 3. Still water | per tick, water updated in every 4th tick | at most 0.154 ms (the water part of the second measurement) |
   | 4. Sight on change | per tick | at most 1.332 ms (the sight part of the second measurement) |

3. **Total per tick.** The second measurement's hex total of 2.241 ms, with its sight part replaced by the measured cost of sight on change, its water part replaced by the larger of 0.154 ms and the measured still-water cost, and with the target cost, one blast query and the fog-memory cost added, is at most 2.5 ms.
4. **Result.** Each scenario passes if point 1 and its rows of point 2 pass. The task's result is "fits" only if every scenario passes and point 3 passes; otherwise "does not fit", with the parts that failed named.

## Counting, fixed before any measurement

All scenarios run on the largest map, 512 × 512 hex cells (§3.2, row "Map size" of §23, provisional), in release builds, 5 runs each. Times are taken only around the work of the method; the moving of units, the digging and the hashes lie outside the timed parts.

**Units.** The largest unit count of the GDD: 2,400 units, 8 players at the population target of 300 (§9.2). They stand in 120 groups of 20 units; each group belongs to one player. The groups are placed in 30 battle areas of 4 groups each, the 4 groups of an area belonging to 4 different players, so that many units have enemies within range. Each unit stands on its own cell at the start; the units of a group fill the cells nearest its centre. Every unit walks at 2 cells per second (§10.2, §10.5): it steps to a neighbouring cell once every 10 ticks, the units taking turns by identifier. A group walks in one of the 6 directions, chosen again every 50 ticks; a step into a wall, off the map or across a cliff of 2 levels or more (§10.5) takes the next direction instead. Slope, mud and the rule of one standing unit per cell are left out; they do not change the counted work. Each unit has a size of 1 to 6 soldiers, chosen at random, which gives its range \(R_{\mathrm{attack}}(n)=4.6+0.4\,n\) (§10.2), from 5 to 7 cells. Each unit has a base sight radius of 5, 6, 7, 8 or 10 cells, chosen at random, as in the second measurement. The map is the hilly map of the earlier measurements, with walls and tunnels (seed 7).

**1. Targets.** In every tick each of the 2,400 units finds the nearest unit of another player whose centre lies within its range (§10.2), measured between centres in cell widths; of equally near units the one with the lowest identifier; none if no such unit exists. All 7 other players count as enemies.
- Direct: each unit against all 2,400 units.
- Fast: each block keeps the list of units standing in it; when a unit steps into another block it is moved from one list to the other. A search reads only the blocks that a rectangle around its range circle touches.
- Run: 200 ticks. Per tick: the mean time of one tick's searches, with the list upkeep of the fast method.
- Hash: per tick, per unit, the identifier of its target or none.
- **Blast query.** After the 200 ticks, 1,000 queries at random cells each find every unit, of any player, whose centre lies within 7 cell widths of the cell's centre. A circle of 7 cell widths holds every cell of the largest charge footprint of §12.4, 7 cells along a row and 7 rows deep, placed around its centre. Direct: all units. Fast: the block lists. Per query: the mean of the 1,000. Hash: the sorted identifiers found by each query. Counted once per tick in the total, although charges are set far more rarely.

**2. Fog memory.** 8 players. The memory of a player is, for every cell it has seen, the cell's column (solid prisms, water prisms, wall or building) as it was when the player last saw it (§10.6, state "fog"). The map state black or not black is the same in both methods and is not counted.
- Direct: per player a full copy of the terrain of the map. When a prism changes in a cell the player sees, the copy takes the new column; when a cell comes into the player's sight, the copy takes the current column.
- Fast: per player only the cells that changed after the player last saw them, each with the column as the player last saw it, in an ordered map (§19.4), and one bit per cell that marks whether such an entry exists. When a prism changes in a cell the player has seen but does not see, an entry with the column before the change is added, unless one exists. When a cell comes into sight, its entry is removed. The memory of a cell without an entry is the current column.
- Run: the 200 ticks of scenario 4, with its digging and its sight. Per tick: the mean time of the upkeep of all 8 players. Bytes: allocated bytes of the memory structures of all 8 players at the end of the run, counted by the binary's allocator.
- Hash: at the end of the run, for every player and every cell it has seen, the remembered column.

**3. Still water.** Stone ground with its top at level index 5. Four lakes of 128 × 128 cells, 3 levels deep, full to the brim, that have stopped moving. One spring of 20 prisms per update on the rim of a separate empty basin of 48 × 48 cells, 4 levels deep. The water rule is candidate C of the second measurement (`src/water.rs`).
- Direct: every update forms every body of water again.
- Fast: an update forms only the bodies that contain or touch a prism that changed in the previous update, as `src/water.rs` already does.
- One update of each method before the timing forms every body once. Run: 1,200 ticks, water updated in every 4th tick (`sim.slow_update.interval`, §19.4). Per tick: the mean over the 1,200 ticks.
- Hash: the state of every prism at the end and the count of prisms moved. The same comparison is also made on the moving-water map of the earlier measurements (reservoir, basin and spring), where it is a further check of point 1 and has no time threshold.

**4. Sight on change.** The 2,400 units of the population walk as stated. 5 prisms are dug away in every tick (100 terrain changes per second, the rate of task `PP2-02`), each the top prism of a random cell near one of 40 digging places, each place at the starting centre of a group. Sight is the method of `Q-GEN-074`, option 1 (`src/sight2.rs`). Per player and cell, the count of the player's units that see the cell; the cell is visible to the player while its count is above 0.
- Direct: in every tick, every observer is computed in full and the visible cells of every player are formed again.
- Fast: an observer is computed again only when it steps into another cell or when a prism changes that its last computation read: a cell within its reach, or a cell of a block whose lowest ground changed and that its computation read. Its old visible cells lower the counts, its new ones raise them.
- Run: 200 ticks. Per tick: the mean time of finding the observers to compute, computing them and keeping the counts.
- Hash: per tick, per player and cell, visible or not.

## Machine and build

The same machine and compiler as `docs/measurements/hex-vs-square.md`: Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, a shared virtual machine; 16,087 MiB; rustc 1.97.0 pinned by `rust-toolchain.toml`; `cargo build --release` of `prototypes/HX-01` (optimisation level 3, abort on panic).

## What was built

Commands: `cd prototypes/HX-01 && sh measure3.sh > results3.txt && python3 summarize3.py results3.txt`. The raw output is `prototypes/HX-01/results3.txt`. Code added to the prototype, hex only:

- `src/units.rs`: the 2,400 units, their groups and their walking, as counted above.
- `src/targets.rs`: target search, direct and through block lists, and the blast query.
- `src/fog.rs`: fog memory as full copies and as changes.
- `src/sight3.rs`: sight computed again only on change, with per-player counts per cell. It uses two methods added to `src/sight2.rs`: `observe`, which computes one observer exactly as `compute` does, and `examined`, which tells whether a computation read a given cell. `compute` itself is unchanged.
- `src/water.rs`: `touch_all_water` (the direct method of scenario 3), `still_scenario` (its map), and the switch `sort_lists`, which is off in every measured run (see scenario 3 below).
- `tests/speed_gaps.rs`: the fast methods of scenarios 1 and 4 give the same results as the direct methods on a map of 256 × 256 cells; a copy of the sight test that drops the ground changes fails, so the test detects a missing change. `tests/water_order.rs`: the diagnosis of scenario 3.

`cargo test --release` passes (9 tests) and `cargo build --release --lib --target aarch64-unknown-none` passes.

## Results

Times are "median (lowest run – highest run)" of 5 runs, in ms, on 512 × 512 hex cells.

| Scenario | Direct | Fast | Direct / fast | Threshold, fast | Same result in every run | Verdict |
|---|---|---|---|---|---|---|
| 1. Targets, per tick | 9.885 (9.498 – 10.261) | 0.354 (0.348 – 0.366) | 28 | ≤ 0.15 | yes (hash `374cb498941a6e92`) | **fail** (time) |
| 1. Blast query, per query | 0.00277 (0.00270 – 0.00279) | 0.00008 (0.00008 – 0.00009) | 35 | ≤ 0.01 | yes (hash `3dd45c1f7e692bcd`) | pass |
| 2. Fog memory, per tick | 0.0243 (0.0225 – 0.0247) | 0.0102 (0.0097 – 0.0110) | 2.4 | ≤ 0.05 | yes (hash `cf13bb10b17beab8`) | pass |
| 2. Fog memory, bytes at the end | 10,485,760 | 281,792 (2.69 %) | 37 | ≤ 10 % of direct | yes | pass |
| 3. Still water, per tick | 2.068 (2.036 – 2.273) | 0.0223 (0.0198 – 0.0377) | 93 | ≤ 0.154 | **no**: still map `5b4e0202e6090e85` against `22bc2463214c9925`, moving map `a068a49d5f0e97e5` against `88c6e1f4a6308ce5` | **fail** (result) |
| 4. Sight on change, per tick | 9.378 (8.820 – 10.093) | 2.012 (1.930 – 2.172) | 4.7 | ≤ 1.332 | yes (hash `eb163232042d152a`) | **fail** (time) |

Every run of every scenario gave the same hashes as the other runs of that method, so each method is deterministic run to run.

Work done, from the same runs (equal in all 5 runs):

| Value | Number |
|---|---|
| Targets found in 200 ticks (unit-ticks with a target) | 156,139 of 480,000 |
| Units found by 1,000 blast queries | 1,733 |
| Observers computed per tick by sight on change | 439.2 of 2,400 (up to 240 for steps into another cell, the rest for the 5 dug prisms) |
| Bytes of the state of sight on change: counts (2 bytes per player and cell), visible lists, ground copy, block lists | 9,462,192 |
| (player, cell) pairs entering sight per tick | 381.6 |
| (player, cell) pairs seen at least once at the end | 94,115 |
| Fog memory entries at the end (cells changed after their player last saw them) | 984 |
| Of the fast fog bytes: one bit per player and cell | 262,144 |
| Prisms moved by water in 300 updates, still map: direct / fast | 8,184 / 8,185 |
| Prisms moved by water in 300 updates, moving map: direct / fast | 25,076 / 25,178 |

**Total per tick (threshold 3):**

| Part | ms per tick |
|---|---|
| Second measurement, hex | 2.241 |
| minus its sight part (300 of 2,000 observers in full) | −1.332 |
| plus sight on change | +2.012 |
| plus water above 0.154 (still water 0.022) | +0.000 |
| plus targets | +0.354 |
| plus one blast query | +0.0001 |
| plus fog memory | +0.010 |
| Total | **3.285**, against 2.5: **fail** |

As in the second measurement, the total leaves out the rebuilding of route blocks after terrain changes, which that report estimates at 0.36 ms per tick on hex; with it the total is 3.65 ms.

## Result

**Does not fit**, by the thresholds committed in `be1f559`. Scenarios 2 (fog memory) and the blast query pass. Scenario 1 fails on time (0.354 ms against 0.15), scenario 3 fails because the fast water method does not give the same result as the direct one, scenario 4 fails on time (2.012 ms against 1.332), and the total of 3.285 ms exceeds 2.5 ms.

What the numbers say, so that `HX-20` and the rule files can use them:

1. **Targets.** Block lists make the search 28 times faster than comparing every pair and give the same targets. 0.354 ms per tick is 0.15 µs per search with every one of 2,400 units searching in every tick, in a placement that puts 80 units of 4 players in each of 30 battle areas, so that a third of all unit-ticks have a target. The counting overstates: a unit that has a target and keeps it in range does not need a new search in every tick, and units that stand far from every enemy block find none at once. Neither saving was measured.
2. **Fog memory as changes** passes: 2.69 % of the bytes of full copies, and less time per tick than the copies (0.010 against 0.024 ms). Most of its bytes are the bit per player and cell (262,144 bytes); the 984 entries take the rest. The entries grow with the number of cells that change while their player does not see them. In the worst case, every cell changed after each of 8 players saw it, they would number 8 × 262,144 and take more bytes than the copies; how many a long match reaches was not measured.
3. **Still water.** Forming only the changed bodies costs 0.022 ms per tick against 2.068 ms for forming every body, but the water does not end the same: on the still map the first difference appears in the 18th timed update, in the spring's basin, with the same count of prisms moved up to then (696). Cause, found after the measurement: candidate C pairs the i-th donor with the i-th receiver of each level in the order in which the flood fill met them, and that order depends on the prism from which the body is formed. The direct method forms a body from its prism in the lowest column of the map; the fast method from its prism in the lowest changed column. With donors and receivers sorted by prism index before pairing (`sort_lists`, `tests/water_order.rs`, run after the measurement and not part of the thresholds), both methods give the same water on the still map and on the moving map for 300 updates. The rule file `W2-water.md` (`HX-09`) must therefore state a pairing order that does not depend on where the body is formed, for example ascending prism index, before it can state that only changed bodies are formed again. That the sorted rule gives the same result on every map is not shown; it held on these two maps.
4. **Sight on change** gives the same visible cells as full computation and is 4.7 times faster, but it computes 439 observers per tick, not the 300 that the second measurement counted: every one of the 2,400 units walks without pause (up to 240 steps per tick), and the 5 prisms dug per tick lie near the groups, where each makes about 40 observers compute again. Per computed observer it costs 4.6 µs, against 3.9 µs per observer in the full computation; the difference is the upkeep of the counts.
5. **The total** exceeds 2.5 ms by 0.785 ms. The counting overstates in the ways stated above and in the second measurement (8 full route searches per tick, all units walking and searching in every tick). This report does not change that counting after seeing the numbers; a later task can measure the workload of `PP2-02` instead.

## Values not measured

- Tower target search (§4.3): towers search as units do, with range \(6+h\); their number was not modelled.
- Teams (§5.8): all 7 other players count as enemies, which is the largest number of enemies per search.
- The growth of fog memory entries over a whole match, and their size in snapshots (§15.2, §19.5).
- The order of bodies within one water update: when two bodies touch, the body formed first changes what the second finds. With sorted lists no difference appeared on the two maps; a map built to test this case was not run.
- The owner's PC, the build machine, and a 64-bit ARM processor (only the build for `aarch64-unknown-none` was checked).
