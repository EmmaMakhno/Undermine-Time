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

## What was built

Commands, from `prototypes/HX-01`: `cargo build --release`, then `flock /tmp/hx-measure.lock ./target/release/targets2 5`. Code added to the prototype:

- `src/targets2.rs`: the methods of group 1 (B16 per unit range, the sets of players of A and AB, the 8-block lists of B, the lists of C).
- `src/targets_keep.rs`: methods K and KA of group 2.
- `src/bin/targets2.rs`: the timing binary, with the threads of method D. It computes the targets of the rule first, untimed, keeps those of every tick, and then replays the same walk for each method and compares in every tick.
- `tests/targets2.rs`: on the whole scenario (512 × 512 cells, 200 ticks), B16, A, B, AB, C, and the searches of B16 and B split into 2 and 4 ranges on as many threads, give in every tick the same targets as `targets::direct`; KA gives the same targets as K; under K every target is an enemy within range and K has a target in exactly the unit-ticks in which the rule has one; the hash of the rule is the hash of `HX-19`. A second test shows that a variant of A that counts only steps into or out of a block, as the task words it, gives other targets than the rule in this scenario.

`cargo test --release` passes and `cargo build --release --lib --target aarch64-unknown-none` passes.

## Results

Times are "median (lowest run – highest run)" of 5 runs, in ms per tick, on 512 × 512 hex cells. During the runs, the load average of the machine was 3.5 to 4.0 (processes waiting for or using one of the 4 cores, mean over one minute): other sessions were compiling at the same time. The lock serialises only the timed runs of the sessions, not their compilations.

| Code | Per tick | Threshold | Same targets in every tick of every run | Searches in 200 ticks | Verdict |
|---|---|---|---|---|---|
| B16 (baseline) | 0.333 (0.322 – 0.373) | ≤ 0.15 | yes (hash `374cb498941a6e92`) | 480,000 | fail (time) |
| A | 0.353 (0.352 – 0.446) | ≤ 0.15 | yes | 419,366 | **fail** (time) |
| B | 0.454 (0.440 – 0.485) | ≤ 0.15 | yes | 480,000 | **fail** (time) |
| AB | 0.412 (0.400 – 0.461) | ≤ 0.15 | yes | 338,240 | **fail** (time) |
| C | 0.184 (0.177 – 0.205) | ≤ 0.15 | yes | 480,000 | **fail** (time) |
| D-B16, 1 thread | 0.324 (0.321 – 0.478) | ≤ 0.15 | yes | 480,000 | fail (time) |
| D-B16, 2 threads | 0.245 (0.183 – 0.265) | ≤ 0.15 | yes | 480,000 | **fail** (time) |
| D-B16, 4 threads | 0.514 (0.427 – 0.822) | ≤ 0.15 | yes | 480,000 | **fail** (time) |
| D-B, 1 thread | 0.445 (0.413 – 0.493) | ≤ 0.15 | yes | 480,000 | fail (time) |
| D-B, 2 threads | 0.274 (0.264 – 0.316) | ≤ 0.15 | yes | 480,000 | **fail** (time) |
| D-B, 4 threads | 0.535 (0.461 – 0.753) | ≤ 0.15 | yes | 480,000 | **fail** (time) |
| K (changed rule) | 0.291 (0.280 – 0.318) | ≤ 0.15 | not required: differs from the rule in 199 of 200 ticks (hash `92265512d52bda6d`) | 328,744 | fail (time) |
| KA (changed rule) | 0.237 (0.230 – 0.252) | ≤ 0.15 | yes, against K (hash `92265512d52bda6d`) | 189,441 | fail (time) |

Every method gave the same hash in all 5 runs. Every method of group 1 gave the hash of the rule, which is also the hash that `HX-19` measured for the same scenario.

**Speed-up of parallel jobs** (time of the method on one thread without parallel jobs divided by the time of D, medians): D-B16 1.36 on 2 threads and 0.65 on 4; D-B 1.66 on 2 threads and 0.85 on 4. Four threads were slower than one because the other sessions kept 3 to 4 cores busy during the runs; on 4 threads the main thread waited for workers that the system had not yet given a core. These speed-ups hold only for this shared machine under this load. The reference machine of the game is not known, and a server that runs other systems' jobs on the same cores in the same tick gives the target search fewer free cores than it has.

**Repeat.** A second set of 5 runs, made at once after the first with the load average at 3.5 to 4.0, gave medians of B16 0.371, A 0.408, B 0.508, AB 0.449, C 0.233, K 0.325, KA 0.258, D-B16 0.332 / 0.285 / 0.750 and D-B 0.465 / 0.392 / 0.869 ms on 1 / 2 / 4 threads, with the same hashes. It changes no verdict. The first set is the measurement.

**Counts**, the same in every run:

| Value | Rule | K (keeping the target) |
|---|---|---|
| Unit-ticks with a target, of 480,000 | 156,139 | 156,139 |
| Switches (target changes from one unit to another) | 21,818 | 1,830 |
| Unit-ticks whose target differs from the rule's | — | 80,719 (51.7 % of the unit-ticks with a target) |
| Searches per tick, mean | 2,400 | 1,644 (K), 947 (KA) |

## Result

**Does not fit**, by the thresholds committed in `58b5567`. Every method of group 1 gives the same targets as the rule in every tick of every run, but none costs at most 0.15 ms per tick: the fastest, C, costs 0.184 ms. Parallel jobs did not bring B16 or B below 0.15 ms on 2 or on 4 threads of this machine. The changed rule of group 2 costs 0.291 ms (K) and 0.237 ms (KA).

What the numbers say:

1. **C** is 1.8 times faster than B16 (0.184 against 0.333 ms): a search reads one list that holds only enemies of the unit's player near its block, instead of the up to 4 blocks of B16, which also hold the units of the unit's own player. Its time includes its upkeep; the upkeep was not timed apart.
2. **A** saves only 12.6 % of the searches. In the battle areas of the scenario, almost every unit has an enemy that stepped in a block of its search rectangle in every tick: 80 units of 4 players stand in each area, and 8 of them step in every tick. The checks of the sets cost about as much as the searches saved. **AB** saves 29.5 % of the searches, but its searches are those of B.
3. **B** is slower than B16. The 2,400 units stand on 4,096 8-blocks, 0.59 units per block on average, so the lists are short. The likely cause, not measured apart, is that ordering up to 12 blocks by their lower bound and finding the rows in each list costs more than the early end saves.
4. **Keeping the target** halves the searches (KA: 947 per tick instead of 2,400) and switches targets 12 times less often (1,830 against 21,818 switches in 10 s of game time). Under the rule, a unit changes its target whenever another enemy becomes nearer, and a change during a strike breaks the strike off, so that its hit does not land (§10.2). The targets differ from the rule's in half of the unit-ticks with a target. K and KA search with B, the slowest search here; with the search of C they were not measured.
5. The question of keeping the target is `Q-GEN-082` of `spec/questions.md`, with option 2 (keeping the target) recommended.
6. Neither method of the target choice was measured with the order of §10.11 (the enemy that the unit beats one-on-one with the most hit points kept, then the closest), which ranks enemies by more than distance. By reasoning, not measured: that order cannot end a search early by distance, so it costs at least as much as reading every enemy within range, as C does.

## Values not measured

- K and KA with the search of C, and C split into parallel jobs.
- The order of §10.11 instead of the nearest enemy.
- Deaths and sight in the changed rule: no unit dies in the scenario, and sight is not computed.
- Towers (§4.3) and teams (§5.8), as in `HX-19`.
- Parallel jobs by map region, as `F-JOBS.001` of `spec/F1-numbers-time-jobs.md` divides parallel work (regions of param:sim.job.region_size cells), instead of by unit range. Each unit's target depends only on the state read, so the targets are the same for any division.
- A machine without other load, the owner's PC, and a 64-bit ARM processor (only the build for `aarch64-unknown-none` was checked).
