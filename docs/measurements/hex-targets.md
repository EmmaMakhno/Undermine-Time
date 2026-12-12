# Target finding within its share of the tick, on hexagonal cells

This report measures methods that find the target of every unit in every tick within 0.15 ms per tick on the largest map, and checks for each method that claims it whether it gives the same targets as the rule that `docs/measurements/hex-speed-gaps.md` (task `HX-19`) measured. It also measures the cost of a changed rule, under which a unit keeps its target, for a question to the owner. Task `HX-24` writes it with the prototype `prototypes/HX-01/`.

Terms used here, as in `docs/measurements/hex-speed-gaps.md`:

- A **cell** is a hexagonal column of the map (§3.2). A **cell width** is the distance between the centres of two neighbouring cells (`Q-GEN-073`).
- A **tick** is one step of the simulation, 1/20 s of game time (§19.4).
- A **block** is a square of cells of the map in offset coordinates (column, row): 16 × 16 cells where this report writes "16-block", 8 × 8 cells where it writes "8-block".
- The **rule** is the target rule of scenario 1 of `HX-19`: in every tick, each unit finds the nearest unit of another player whose centre lies within its range (§10.2), measured between centres in cell widths; of equally near units the one with the lowest identifier (`spec/README.md`, condition 5); none if no such unit exists. All 7 other players count as enemies.
- The **target** of a unit in a tick is the identifier of the unit that a method finds for it in that tick, or none.
- The **search rectangle** of a unit is the rectangle of cells around its range circle that the 16-block method of `HX-19` reads (`Blocks::around` in `src/targets.rs`).
- **Per tick** is a mean over the 200 ticks of one run, in milliseconds. A run's per-tick figure is reported as the median of 5 runs with the lowest and the highest run beside it.

## Thresholds, fixed before any measurement

These thresholds and the counting below were written and committed before any code of this task ran. They are not changed after the numbers are known.

1. **Same targets.** Each method of group 1 below gives, in every tick of every run, for every unit, the same target as the rule. The timing binary compares each method's targets with those of the direct method of the rule in every tick, and a test compares them in every tick of the whole scenario. One differing target in one tick fails the method, whatever its time. Method KA gives the same targets as method K in every tick, under the same check.
2. **Time.** A method passes on time if the median of its 5 runs is at most 0.15 ms per tick (the target row of the thresholds of `docs/measurements/hex-speed-gaps.md`).
3. **Verdict of a method.** A method of group 1 passes if points 1 and 2 pass. A method of group 2 passes if point 2 passes (and, for KA, point 1).
4. **Result of the task.**
   - "Fits" if at least one method of group 1 that runs on one thread (A, B, AB, C) passes.
   - "Fits only with parallel jobs" if no such method passes but method D passes on 2 or on 4 threads; the thread count is stated.
   - "Does not fit" otherwise.
   - Group 2 does not enter the result. Its time and its effect on the targets go into the question to the owner.

## Counting, fixed before any measurement

The scenario is scenario 1 of `HX-19` without the blast query: the hilly map of 512 × 512 hex cells with walls and tunnels (seed 7, the level count of `spec/params.toml`), the 2,400 units of 8 players in 120 groups of 20 in 30 battle areas (population seed 21), every unit walking at 2 cells per second (one step every 10 ticks, the units taking turns by identifier), 200 ticks, release build, 5 runs. Each unit's range is \(4.6+0.4\,n\) cell widths for its \(n\) soldiers (§10.2), 5 to 7 cell widths.

Timed: in each tick, the upkeep of the method's structures for the steps of that tick and the target finding of all 2,400 units. Not timed: the walking, the direct method of the rule (computed only for the comparison), the comparison and the hashes. The methods run one after another in the same tick, in the order of the table below.

**Hash.** FNV-1a, 64 bits, per tick, per unit, of the target identifier (none written as 2^32 − 1), as in `HX-19`; the rule gave `374cb498941a6e92` there.

**Group 1: same targets as the rule.**

| Code | Method |
|---|---|
| R | The direct method of the rule (`targets::direct`): each unit against all 2,400 units. Not timed; the reference of the comparison. |
| B16 | The 16-block method of `HX-19` (`targets::fast`): lists of the units of each 16-block; a search reads the blocks that its search rectangle touches. Timed again as the baseline (0.354 ms in `HX-19`). |
| A | Searching again only on change, on 16-blocks. Each 16-block keeps, besides its list, the set of players with a unit that stepped out of, into, or within the block in this tick. A unit searches again, by B16, if it stepped in this tick or if a block that its search rectangle touches holds in that set a player other than its own; otherwise it keeps its target of the previous tick. In the first tick every unit searches. The task names only an enemy that entered or left a block; a step within a block also changes the distance to the units of the search, so it counts as well. |
| B | 8-blocks with lists sorted by cell index. A search visits the 8-blocks that can hold a centre within its range in ascending order of the lower bound of the distance from the unit's centre to the block (equal lower bounds by block number). In each list it reads only the entries whose row lies within the rows of its range. It ends once the lower bound of the next block exceeds the distance of the best unit found. A step moves the unit to its new place in the sorted list of its block. |
| AB | Method A with its sets of players kept on 8-blocks and its searches made by B. |
| C | Per 8-block and per player, the list of the units of the other players whose centre lies within 7 cell widths (the largest range) of some point of the block. A search reads only the list of the unit's block and player. A step adds the unit to, or removes it from, the lists of only those blocks for which that condition changed. |
| D | Parallel jobs over unit ranges: the 2,400 units are split by identifier into k ranges of equal length, k = 1, 2 and 4, each range searched by its own thread. The threads are started once per run and wait at a barrier between ticks. The upkeep of the lists runs on the main thread before the searches and is timed. D is measured with the searches of B16 (D-B16) and of B (D-B). The time per tick is the elapsed time on the clock. The speed-up of k threads is the time of the same method on one thread without parallel jobs divided by the time of D on k threads. |

**Group 2: a changed rule, for the question to the owner.**

| Code | Method |
|---|---|
| K | Keeping the target. A unit keeps its target of the previous tick while that target's centre lies within the unit's range; otherwise it searches the nearest enemy within range by B, with the tie rule above. The changed rule also ends a target when it dies or stops being visible. No unit dies in this scenario, and sight is not computed in it, so both ends are left out; units see 1 cell beyond their range (§10.6), so a target within range stops being visible only when terrain between them hides it. |
| KA | K, with a unit that has no target searching only when the sets of players of AB require it. Claimed to give the same targets as K. |

**Counted besides the time** (from the same runs): unit-ticks with a target under R and under K; unit-ticks in which K's target differs from R's; switches, that is unit-ticks in which a unit's target changes from one unit to another unit, under R and under K; for A, AB and KA the count of searches made; for D the speed-up on 2 and on 4 threads.

## Machine and build

The same machine and compiler as `docs/measurements/hex-speed-gaps.md`: a shared virtual machine with 4 cores; rustc pinned by `rust-toolchain.toml`; `cargo build --release` of `prototypes/HX-01` (optimisation level 3, abort on panic). The reference machine of the game is not known, so the speed-up of D holds only for this machine.

## Results

Not yet measured.
