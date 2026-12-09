# F1 Numbers, time and parallel jobs

## 1. Header

- Systems: `F-FIX`, `F-TICK`, `F-JOBS`
- GDD sections: §19.3, §19.4
- Needs: none
- Status: draft
- Version: 1

## 2. Function

The simulation computes every number of a match with whole numbers and fixed-point numbers, so that the same commands give the same match on every computer. It advances in ticks, applies the commands of the players at the start of the tick they are stamped with, and evaluates the rules of all systems in one fixed order of steps. It draws every random number from one generator whose state a rewind restores. It divides the work of a step among parallel jobs in a way that gives the same result for every count of threads. A player sees none of this directly: the player sees that a rewind and a match recording repeat the match exactly.

## 3. Coverage of the GDD

| GDD section | Sentence | Stated by |
|---|---|---|
| §19.3 | The repository holds one Rust workspace and one Godot project: | Other file: `A1-automated-build.md` states the parts of the repository that the automated build builds |
| §19.3 | `crates/sim` Rust library, no standard library | Other file: `A1-automated-build.md` states the build without the standard library |
| §19.3 | `crates/protocol` Rust library, no standard library | Other file: `N1-protocol-server-bridge.md` states the messages and their encoding |
| §19.3 | `crates/server` Rust program | Other file: `N1-protocol-server-bridge.md` states the match server |
| §19.3 | `crates/godot-bridge` Rust library loaded by Godot | Other file: `N1-protocol-server-bridge.md` states the bridge |
| §19.3 | `crates/sim-ffi` Rust library with a C interface | Other file: `N1-protocol-server-bridge.md` states the C interface |
| §19.3 | `godot/` Godot project | Other file: `N1-protocol-server-bridge.md` states what the bridge hands to the Godot project |
| §19.3 | The simulation needs no standard library. | Other file: `A1-automated-build.md` states the build without the standard library |
| §19.3 | Rust's standard library is the part of Rust that calls | Explanation: defines a term of the language Rust; no rule of the simulation follows from it |
| §19.3 | `crates/sim` is written without it. | Other file: `A1-automated-build.md` states the build without the standard library |
| §19.3 | Rust calls such code `no_std`: it uses only the core | Explanation: names the kind of code; the rule is the sentence before it |
| §19.3 | This costs little, because a deterministic simulation must not read | F-TICK.031 |
| §19.3 | The library gets each of the four things it would otherwise | Explanation: introduces the list of four items that follows |
| §19.3 | Memory: the program that embeds the library supplies the allocator. | Other file: `N1-protocol-server-bridge.md` states what the embedding program supplies |
| §19.3 | Time: the simulation counts ticks (§19.4) and never reads a clock. | F-TICK.001, F-TICK.002 |
| §19.3 | Randomness: a seeded random generator whose state is part of | F-TICK.024, F-TICK.025, F-TICK.026 |
| §19.3 | Parallel work: the simulation splits a tick's work into independent jobs | F-JOBS.001, F-JOBS.005 |
| §19.3 | Consequence: `crates/sim` compiles for any processor that Rust's compiler supports | Explanation: follows from the build without the standard library, which `A1-automated-build.md` states |
| §19.3 | Godot scripts hold no rules. | Other file: `N2-player-views.md` states that a number reaches Godot only as part of a view |
| §19.3 | GDScript, Godot's own scripting language, is used for scene logic: | Explanation: describes what the scripts of the Godot project do; they hold no rule |
| §19.3 | Any number that decides an outcome — a range, a cost, | Other file: `N2-player-views.md` states that a number reaches Godot only as part of a view |
| §19.3 | Consequence: a balance change is a change to Rust code and | Explanation: follows from the sentence before it |
| §19.4 | The simulation advances in fixed steps called ticks, 20 per second | F-TICK.001, F-TICK.002 |
| §19.4 | Every timer, speed and rate in this document converts to whole | F-TICK.003, F-TICK.004, F-TICK.032 |
| §19.4 | Godot draws at the display's frame rate and places each object | Other file: `V3-units-buildings-look.md` states how a unit is drawn between two ticks |
| §19.4 | The same starting state and the same commands always produce the | F-TICK.031 |
| §19.4 | Determinism is required for three things: a rewind restores a snapshot | Explanation: gives the reason for F-TICK.031 |
| §19.4 | The simulation achieves determinism with four rules: | Explanation: introduces the list of four items that follows |
| §19.4 | No floating-point numbers in the rules. | F-FIX.001 |
| §19.4 | Floating-point results can differ between processors and compiler settings. | Explanation: gives the reason for F-FIX.001 |
| §19.4 | The simulation uses fixed-point numbers: integers that count fixed fractions | F-FIX.001, F-FIX.002, F-FIX.003, F-FIX.004, F-FIX.005, F-FIX.006, F-FIX.007, F-FIX.008, F-FIX.009, F-FIX.010 |
| §19.4 | Functions such as the exponentials in tower cost (§4.2), market prices | F-FIX.011, F-FIX.012, F-FIX.013, F-FIX.014, F-FIX.015, F-FIX.016 |
| §19.4 | Godot converts positions to floating point only for drawing, and applies | Other file: `V2-terrain-water-drawing.md` states the ratio of level height to cell width in drawing |
| §19.4 | Ordered collections only. | Other file: `F2-state-snapshots.md` states the ordered collections of the world state |
| §19.4 | The rules iterate over lists and ordered maps, never over hash | Other file: `F2-state-snapshots.md` states the ordered collections of the world state |
| §19.4 | Commands are stamped with a tick. | F-TICK.005, F-TICK.007 |
| §19.4 | The server applies each command at the start of its tick, | F-TICK.005, F-TICK.006, F-TICK.008, F-TICK.009, F-TICK.010, F-TICK.011, F-TICK.012, F-TICK.013, F-TICK.014, F-TICK.015, F-TICK.016, F-TICK.017, F-TICK.018, F-TICK.019, F-TICK.020, F-TICK.021, F-TICK.022, F-TICK.023 |
| §19.4 | Simultaneous rewind requests (§15.4) follow from this rule. | Other file: `T1-crystals-rewind.md` states how rewind requests of one tick resolve |
| §19.4 | Parallel jobs write separate data. | F-JOBS.003 |
| §19.4 | A job — for example the water flow of one map region | F-JOBS.001, F-JOBS.002, F-JOBS.003, F-JOBS.006 |
| §19.4 | The results merge in a fixed order. | F-JOBS.004 |
| §19.4 | The outcome is therefore the same with 1 thread or 16, | F-JOBS.005 |
| §19.4 | The server must step the simulation at least 20 times faster | F-TICK.030 |
| §19.4 | A rewind replays up to 10 s of recorded game time | F-TICK.030 |
| §19.4 | Water flow and terrain settling may update every few ticks instead | F-TICK.027, F-TICK.028 |
| §19.4 | The interval is set by measurement in Phase 4 (§20). | Question: Q-F1-002 |
| §19.4 | Soil sliding (§6.3) processes at most a fixed number of slides | F-TICK.029 |
| §19.4 | The number is set by measurement (§21); the owner's answer of | Question: Q-F1-003 |

## 4. State

| Name | Type | Unit | Range | Start | Kind |
|---|---|---|---|---|---|
| `sim.tick` | whole number (F-FIX.001) | ticks | 0 to the largest whole number | 0 | reversible |
| `random.state` | whole number without sign, as F-TICK.024 states | none | 0 to two to the power param:sim.number.bit_count, minus 1 | the seed of the match, which match setup sets (`F3-parameters-match-setup.md`) | reversible |
| `command.arrival_count` | whole number (F-FIX.001), one for each player | none | 0 to the largest whole number | 0 | ledger |

## 5. Rules

### F-FIX.001

The simulation holds every quantity as a whole number or as a fixed-point number (F-FIX.002) and uses no floating-point number. A whole number is a signed integer of param:sim.number.bit_count bits. The largest whole number is two to the power (param:sim.number.bit_count minus 1), minus 1, and the smallest whole number is the negative of the largest. A sum, a difference or a product of whole numbers is formed exactly; a result above the largest whole number is then replaced by the largest whole number, and a result below the smallest whole number by the smallest whole number. This replacing is called limiting. The values inside one evaluation of F-FIX.005, F-FIX.006, F-FIX.012, F-FIX.013, F-FIX.014, F-TICK.024 and F-TICK.025 are exact whole numbers that are not limited, and `random.state` has the range that F-TICK.024 states.

Origin: GDD §19.4

### F-FIX.002

A fixed-point number is a whole number, called its raw value, that counts smallest units. The smallest unit is 1 divided by two to the power param:sim.fixed.fraction_bit_count. The value of a fixed-point number is its raw value multiplied by the smallest unit. The largest and the smallest fixed-point number have the largest and the smallest whole number as raw values. Two fixed-point numbers are compared by their raw values.

Origin: GDD §19.4

### F-FIX.003

The sum, the difference and the negative of fixed-point numbers are fixed-point numbers whose raw values are the sum, the difference and the negative of the raw values, limited as F-FIX.001 states.

Origin: GDD §19.4

### F-FIX.004

The default rounding turns an exact value into a whole number: the whole number with the smallest distance from the exact value, and, where two whole numbers have the same distance, the one of the two that is farther from 0. Rounding an exact value to a fixed-point number gives the raw value in this way: the exact value is divided exactly by the smallest unit, the quotient is rounded by the default rounding, and the result is limited as F-FIX.001 states. Every multiplication, division and conversion that gives a fixed-point number uses the default rounding, unless the rule that multiplies, divides or converts names another rounding of F-FIX.007.

Origin: GDD §19.4

### F-FIX.005

The product of two fixed-point numbers, or of a fixed-point number and a whole number, is the exact product of their values, rounded to a fixed-point number by F-FIX.004.

Origin: GDD §19.4

### F-FIX.006

The quotient of two numbers of which at least one is a fixed-point number, and the quotient of two whole numbers that a rule uses as a fixed-point number, is the exact quotient of their values, rounded to a fixed-point number by F-FIX.004. Where the divisor is 0, the quotient is the largest fixed-point number if the dividend is above 0, the smallest fixed-point number if the dividend is below 0, and 0 if the dividend is 0.

Origin: GDD §19.4

### F-FIX.007

A whole number is converted to the fixed-point number of the same value, limited as F-FIX.001 states. A fixed-point number is converted to a whole number by one of four roundings of its value, and the rule that converts names the rounding: down, to the largest whole number that is not above the value; up, to the smallest whole number that is not below the value; toward 0, which is down for a value above 0 and up for a value below 0; or the default rounding of F-FIX.004. A rule that names no rounding uses the default rounding.

Origin: GDD §19.4

### F-FIX.008

The whole quotient of two whole numbers is their exact quotient rounded down (F-FIX.007), and the remainder is the dividend minus the product of the divisor and the whole quotient. Where the divisor is 0, the whole quotient is the largest whole number if the dividend is above 0, the smallest whole number if the dividend is below 0, and 0 if the dividend is 0, and the remainder is 0.

Origin: GDD §19.4

### F-FIX.009

The build converts the exact decimal text of a parameter to a fixed-point number: the exact value of the text is divided exactly by the smallest unit, and the quotient is rounded by the default rounding of F-FIX.004 to the raw value. The raw value is not limited: if it lies above the largest whole number or below the smallest whole number, the build fails and produces no program.

Origin: GDD §19.4

### F-FIX.010

The build converts a parameter whose identifier ends with `_percent` as a ratio: the exact value of its decimal text is divided exactly by one hundred, and the exact quotient is converted as F-FIX.009 states.

Origin: GDD §19.4

### F-FIX.011

The working unit is 1 divided by two to the power param:sim.function.work_bit_count. The working value of the natural logarithm of two is the whole number that the default rounding of F-FIX.004 gives for the exact natural logarithm of two divided by the working unit. It is a constant of the program.

Origin: GDD §19.4

### F-FIX.012

The exponential of a fixed-point number x is computed in these parts. In them every value is an exact whole number that counts working units (F-FIX.011), L is the working value of the natural logarithm of two, and W is two to the power param:sim.function.work_bit_count. (a) The value s is the raw value of x multiplied by two to the power (param:sim.function.work_bit_count minus param:sim.fixed.fraction_bit_count). (b) The value k is s divided by L, rounded down, and the value r is s minus the product of k and L. (c) The sum and the term both start as W. For i from 1 to param:sim.function.term_count, in ascending order: the term becomes the term multiplied by r, divided by W, rounded down; the term then becomes the term divided by i, rounded down; the sum then rises by the term. (d) The result is the exact value of the sum multiplied by two to the power k and by the working unit, rounded to a fixed-point number by F-FIX.004. The formulas of §4.2, §5.3, §5.5, §5.7, §8.2, §8.4, §8.7, §8.8, §12.1, §12.3 and §12.5 use the exponential.

Origin: GDD §19.4

### F-FIX.013

The natural logarithm of a fixed-point number x whose raw value is above 0 is computed in these parts, with the working values, L and W of F-FIX.012. (a) The value n is the largest whole number for which two to the power n is not above the raw value of x. (b) The value m is the raw value of x multiplied by two to the power (param:sim.function.work_bit_count minus n). (c) The value s is (m minus W) multiplied by W, divided by (m plus W), rounded down. (d) The value q is s multiplied by s, divided by W, rounded down. (e) The sum and the term both start as s. For j from 1 to param:sim.function.term_count, in ascending order: the term becomes the term multiplied by q, divided by W, rounded down; the sum then rises by the term divided by (j plus j plus 1), rounded down. (f) The result is the exact value of ((n minus param:sim.fixed.fraction_bit_count) multiplied by L, plus the sum, plus the sum) multiplied by the working unit, rounded to a fixed-point number by F-FIX.004. For a fixed-point number whose raw value is 0 or below 0, the result is the smallest fixed-point number. The formulas of §4.2 and §8.8 use the natural logarithm.

Origin: GDD §19.4

### F-FIX.014

The square root of a fixed-point number x whose raw value is above 0 is the fixed-point number whose raw value is the largest whole number whose square is not above the product of the raw value of x and two to the power param:sim.fixed.fraction_bit_count. For a fixed-point number whose raw value is 0 or below 0, the result is 0. The formula of §7.8 uses the square root.

Origin: GDD §19.4

### F-FIX.015

For every fixed-point number x for which the result of F-FIX.012 is below the largest fixed-point number, that result differs from the exact exponential of the value of x by at most the smallest unit plus the exact exponential divided by two to the power param:sim.function.error_bit_count.

Origin: GDD §19.4

### F-FIX.016

For every fixed-point number x whose raw value is above 0, the result of F-FIX.013 differs from the exact natural logarithm of the value of x by at most the smallest unit.

Origin: GDD §19.4

### F-TICK.001

`sim.tick` is the count of ticks that the simulation has computed. The tick that is computed while `sim.tick` has the value n minus 1 has the tick number n. In `step_count` of every tick (F-TICK.020), `sim.tick` rises by 1.

Origin: GDD §19.4

### F-TICK.002

The game time of the simulation, in seconds, is `sim.tick` divided exactly by param:sim.tick.rate. A rule that needs the time reads `sim.tick`; no rule reads a clock.

Origin: GDD §19.4

### F-TICK.003

A duration is converted to a whole count of ticks: the duration in seconds is multiplied exactly by param:sim.tick.rate, and the product is rounded up to a whole number (F-FIX.007). A duration that is a parameter is multiplied as the exact value of its decimal text; a duration that a rule computed is multiplied as the value of its fixed-point number. A duration in minutes is first multiplied exactly by sixty. A duration below 0 gives 0 ticks.

Origin: GDD §19.4

### F-TICK.004

A rate per second is converted to an amount per tick: the rate is divided exactly by param:sim.tick.rate, and the exact quotient is rounded to a fixed-point number by F-FIX.004. A rate that is a parameter is divided as the exact value of its decimal text; a rate that a rule computed is divided as the value of its fixed-point number. A rate per minute is divided exactly by the product of sixty and param:sim.tick.rate before the one rounding. A speed is a rate in cells per second.

Origin: GDD §19.4

### F-TICK.005

Every command carries three whole numbers, which the server sets when it receives the command: the stamp, which is the tick number of the tick in which the command is applied; the player number of the player who gave the command; and the arrival number of F-TICK.006. The server stores the three numbers with the command, and a replay applies the command with the stored numbers.

Origin: GDD §19.4

### F-TICK.006

When the server receives a command of a player and F-TICK.007 does not reject it, the arrival number of the command is the value of `command.arrival_count` of that player, and `command.arrival_count` of that player then rises by 1.

Origin: GDD §19.4

### F-TICK.007

A command whose stamp is not above the value of `sim.tick` at the moment at which the server receives it is rejected: the server does not store it, the simulation does not apply it, and no state value changes.

Origin: GDD §19.4

### F-TICK.008

In `step_commands` of the tick with the tick number n, the commands whose stamp equals n are applied one after another, each completely before the next, in this order. First by player: the first player is the player whose player number equals the remainder of n divided by the count of players (F-FIX.008); the other players follow in ascending player number, and the player with the player number 0 follows the player with the highest player number. Then, for the commands of one player, in ascending arrival number. The player numbers are the whole numbers from 0 to the count of players minus 1, which match setup gives; the count of players is the count at the start of the match and includes eliminated players.

Origin: GDD §19.4
Question: Q-F1-001

### F-TICK.009

Computing one tick evaluates these steps in this order, each step completely before the next: `step_commands`, `step_behaviour`, `step_movement`, `step_work`, `step_combat`, `step_terrain`, `step_water`, `step_removal`, `step_control`, `step_sight`, `step_count`, `step_snapshot`.

Origin: GDD §19.4

### F-TICK.010

`step_commands` is the step in which the commands of the players are applied (F-TICK.008). A rule that states what a command changes when it is applied, or that rejects a command at that moment, is evaluated in this step.

Origin: GDD §19.4

### F-TICK.011

`step_behaviour` is the step in which units, workers, spies and buildings choose what they do without a new command: a target, a path, a piece of work, a state such as the under-attack state. A rule that makes such a choice and moves nothing, damages nothing and produces nothing is evaluated in this step.

Origin: GDD §19.4

### F-TICK.012

`step_movement` is the step in which positions change: the positions of units, gliders, trade carriers, mutants and time worms. A rule that changes a position, or that stops a movement at a gate, a wall, a cliff or another unit, is evaluated in this step.

Origin: GDD §19.4

### F-TICK.013

`step_work` is the step in which work and timers advance: digging, building, raising, repairing, carrying, farming, forestry, mining, recycling, the market, recruiting, forging, research, the opening and closing of gates, the building of gliders. A rule that counts a timer down or up, or that adds to or takes from a stock of a resource, is evaluated in this step.

Origin: GDD §19.4

### F-TICK.014

`step_combat` is the step in which hit points change by an action of a unit or a building: attacks, tower fire, anti-air fire, healing, conversion, sabotage and blasts. A rule that changes hit points or the owner of a unit or of a building is evaluated in this step.

Origin: GDD §19.4

### F-TICK.015

`step_terrain` is the step in which the terrain changes without the direct work of a worker: soil slides, terrain settling, structural support and collapse. A rule that changes the material or the level of a cell in this way is evaluated in this step.

Origin: GDD §19.4

### F-TICK.016

`step_water` is the step in which water changes: sources, flow, pooling, flooding, mud, sluices and pumps. A rule that changes the water of a cell is evaluated in this step.

Origin: GDD §19.4

### F-TICK.017

`step_removal` is the step in which units whose hit points are 0 and structures whose hit points are 0 leave the world and leave what the rules give for them, such as rubble. A rule that removes a unit or a structure is evaluated in this step.

Origin: GDD §19.4

### F-TICK.018

`step_control` is the step in which the standing of the players is counted: zones of control, population, housing, crystals, the countdown, elimination and victory. A rule that reads the result of the earlier steps of the tick to decide such a standing is evaluated in this step.

Origin: GDD §19.4

### F-TICK.019

`step_sight` is the step in which what each player sees is brought up to date: sight, the map state of each cell, detection of spies and the intelligence count. A rule that changes what a player sees or knows is evaluated in this step.

Origin: GDD §19.4

### F-TICK.020

`step_count` is the step in which F-TICK.001 is evaluated. No other rule is evaluated in this step.

Origin: GDD §19.4

### F-TICK.021

`step_snapshot` is the last step of a tick. In it the server saves a snapshot, in the ticks that the rule file of snapshots states (`F2-state-snapshots.md`), and no rule changes a value of the reversible state.

Origin: GDD §19.4

### F-TICK.022

The steps that F-TICK.009 lists are all the steps of a tick: no rule changes a state value outside one of them, and the statement of every rule that is evaluated in a tick names its step. A step enters the list only as a new rule of this file, and that rule names the step directly before it and the step directly after it.

Origin: GDD §19.4

### F-TICK.023

Within one step, the rules of that step are evaluated one after another, each completely before the next, in ascending order of their rule identifiers: first by system identifier, compared character by character by character code, then by the number of the rule. A rule whose statement names a rule of the same step as the rule that it follows is evaluated directly after that rule instead; of several rules that follow the same rule, the one with the lower rule identifier is evaluated first.

Origin: GDD §19.4

### F-TICK.024

A draw changes `random.state` and gives one drawn number. `random.state`, the drawn number and every value of the parts are whole numbers from 0 to M minus 1, where M is two to the power param:sim.number.bit_count; xor is the exclusive or of the bits of two such numbers. (a) `random.state` becomes the remainder of (`random.state` plus param:sim.random.state_offset) divided by M. (b) The value z starts as the new `random.state`. (c) The value z becomes the remainder of the product of (z xor (z divided by two to the power param:sim.random.first_shift, rounded down)) and param:sim.random.first_multiplier, divided by M. (d) The value z becomes the remainder of the product of (z xor (z divided by two to the power param:sim.random.second_shift, rounded down)) and param:sim.random.second_multiplier, divided by M. (e) The drawn number is z xor (z divided by two to the power param:sim.random.third_shift, rounded down).

Origin: GDD §19.3

### F-TICK.025

A draw below a whole number n makes one draw of F-TICK.024 and gives the product of the drawn number and n, divided by two to the power param:sim.number.bit_count, rounded down. For n below 1 the draw is made and the result is 0.

Origin: GDD §19.3

### F-TICK.026

Every rule that needs a random number makes a draw of F-TICK.024 or F-TICK.025 from the one `random.state`, at the moment at which the rule is evaluated in the order of F-TICK.009 and F-TICK.023. A rule that draws for several things in one tick states the order of those things. Nothing else changes `random.state`.

Origin: GDD §19.3

### F-TICK.027

The tick with the tick number n is an update tick if the remainder of n divided by param:sim.slow_update.interval is 0 (F-FIX.008). The rules of water flow and of terrain settling are evaluated in update ticks only; in every other tick they change no state value.

Origin: GDD §19.4
Question: Q-F1-002

### F-TICK.028

A rule that is evaluated in update ticks only converts a rate per second to an amount per update: the rate is multiplied exactly by param:sim.slow_update.interval and divided exactly by param:sim.tick.rate, and the exact result is rounded to a fixed-point number by F-FIX.004. A rate that is a parameter enters as the exact value of its decimal text; a rate that a rule computed enters as the value of its fixed-point number.

Origin: GDD §19.4
Question: Q-F1-002

### F-TICK.029

In `step_terrain` of one tick, the soil slides that are due are processed in the order that the rule file of soil states (`W4-soil.md`) until param:soil.slide.tick_count_max soil slides have been processed in that tick. A soil slide that is due and was not processed stays due in the next tick. The limit holds in every tick, whether or not the tick is an update tick.

Origin: GDD §19.4
Question: Q-F1-003

### F-TICK.030

With no rendering, the server computes every run of consecutive ticks that spans param:snapshot.save.interval of game time (F-TICK.003) in at most that duration of real time divided by param:sim.server.speed_factor. The requirement is measured on the machine and with the recorded match that the automated build uses for its speed test (`A1-automated-build.md`).

Origin: GDD §19.4

### F-TICK.031

The state after a tick depends only on the state before the tick, on the commands whose stamp equals the tick number, and on the parameters. The rules read no clock, no random source of the operating system, no file, and no value that differs between two machines or between two runs. Two runs that start from the same state and receive the same commands with the same stamps, player numbers and arrival numbers have the same value in every bit of every state value after every tick.

Origin: GDD §19.4

### F-TICK.032

A timer that starts in the tick with the tick number n and lasts a count of ticks c (F-TICK.003) ends in the tick with the tick number n plus c: the rule that owns the timer applies the effect of its end in its step of that tick. A timer of 0 ticks ends in the tick in which it starts.

Origin: GDD §19.4

### F-JOBS.001

A rule whose statement says that its work is parallel has its work divided into jobs, one job for each region. A region is a square of the map with a side of param:sim.job.region_size cells. The regions lie side by side, starting at the cell with the column number 0 and the row number 0; a region at the highest column numbers or the highest row numbers of the map holds only the cells that the map has. The count of region columns is the width of the map in cells divided by param:sim.job.region_size, rounded up, and the count of region rows is the height of the map in cells divided by param:sim.job.region_size, rounded up. The division does not depend on the count of threads.

Origin: GDD §19.4

### F-JOBS.002

The region number of the region that holds the cell with the column number x and the row number y is: the whole quotient of y and param:sim.job.region_size, multiplied by the count of region columns, plus the whole quotient of x and param:sim.job.region_size (F-FIX.008). Column numbers and row numbers are whole numbers that start at 0.

Origin: GDD §19.4

### F-JOBS.003

A job reads the state values as they are at the moment at which the first job of its rule starts, and it writes only values of the cells of its own region. A value that a job writes can be read only after the merge of F-JOBS.004. The value that a job writes for a cell depends only on the values read and on parameters, and not on the bounds of the regions.

Origin: GDD §19.4

### F-JOBS.004

When all jobs of a rule have ended, their results are merged in ascending region number: the values written become state values, and the reports of the jobs to other rules are placed in one list, the reports of a region with a lower region number before those of a region with a higher region number, and the reports of one region in the order in which its job made them.

Origin: GDD §19.4

### F-JOBS.005

The embedding program runs the jobs of a rule on the count of threads that it chooses. The state values after the merge of F-JOBS.004 are the same for every count of threads.

Origin: GDD §19.4

### F-JOBS.006

A job makes no draw of F-TICK.024 and no draw of F-TICK.025, and it does not change `random.state`.

Origin: GDD §19.4

## 6. Parameters

- param:sim.number.bit_count
- param:sim.fixed.fraction_bit_count
- param:sim.function.work_bit_count
- param:sim.function.term_count
- param:sim.function.error_bit_count
- param:sim.tick.rate
- param:sim.random.state_offset
- param:sim.random.first_shift
- param:sim.random.first_multiplier
- param:sim.random.second_shift
- param:sim.random.second_multiplier
- param:sim.random.third_shift
- param:sim.slow_update.interval
- param:soil.slide.tick_count_max
- param:snapshot.save.interval
- param:sim.server.speed_factor
- param:sim.job.region_size

## 7. Commands and events

This file has no command and no event.

## 8. Interactions

This file has no interaction.

## 9. Tests

In the cases, "raw" in a name marks the raw value of a fixed-point number (F-FIX.002). A case that names a probe uses a rule that exists only in the test: the probe does what the line `Start:` states and nothing else.

### Case 1: the limits of a whole number and of a fixed-point number

- Rules: F-FIX.001, F-FIX.002
- Start: none
- Action: the program states its largest and smallest whole number, its smallest unit, its largest and smallest fixed-point number, and the raw value of the fixed-point number 1
- Expected: whole_largest = 9223372036854775807; computed F1.py
- Expected: whole_smallest = -9223372036854775807; computed F1.py
- Expected: fixed_smallest_unit = 0.00000000023283064365386962890625; computed F1.py
- Expected: fixed_largest = 2147483647.99999999976716935634613037109375; computed F1.py
- Expected: fixed_smallest = -2147483647.99999999976716935634613037109375; computed F1.py
- Expected: raw_of_one = 4294967296; computed F1.py

### Case 2: a sum one step below the limit of a whole number

- Rules: F-FIX.001
- Start: the whole numbers a = the largest whole number minus 2 and b = the smallest whole number plus 2
- Action: a plus 1; b minus 1
- Expected: sum_upper = 9223372036854775806; computed F1.py
- Expected: sum_lower = -9223372036854775806; computed F1.py

### Case 3: a sum at the limit of a whole number

- Rules: F-FIX.001
- Start: the whole numbers a = the largest whole number minus 1 and b = the smallest whole number plus 1
- Action: a plus 1; b minus 1
- Expected: sum_upper = 9223372036854775807; computed F1.py
- Expected: sum_lower = -9223372036854775807; computed F1.py

### Case 4: a sum and a product one step above the limit of a whole number

- Rules: F-FIX.001
- Start: the whole numbers a = the largest whole number and b = the smallest whole number
- Action: a plus 1; b minus 1; a multiplied by 2
- Expected: sum_upper = 9223372036854775807; computed F1.py
- Expected: sum_lower = -9223372036854775807; computed F1.py
- Expected: product = 9223372036854775807; computed F1.py

### Case 5: sum and difference of fixed-point numbers

- Rules: F-FIX.002, F-FIX.003
- Start: the fixed-point numbers 1.5 and 2.25; the largest fixed-point number
- Action: 1.5 plus 2.25; 1.5 minus 2.25; the largest fixed-point number plus the fixed-point number with the raw value 1
- Expected: sum = 3.75; computed F1.py
- Expected: difference = -0.75; computed F1.py
- Expected: sum_at_limit_raw = 9223372036854775807; computed F1.py

### Case 6: the default rounding at a tie, below a tie and above a tie

- Rules: F-FIX.004
- Start: the exact values 5/2, −5/2, 7/3, −7/3, 8/3, 1/2 and 1/3
- Action: each value is rounded by the default rounding
- Expected: half_of_5 = 3; computed F1.py
- Expected: half_of_minus_5 = -3; computed F1.py
- Expected: third_of_7 = 2; computed F1.py
- Expected: third_of_minus_7 = -2; computed F1.py
- Expected: third_of_8 = 3; computed F1.py
- Expected: half_of_1 = 1; computed F1.py
- Expected: third_of_1 = 0; computed F1.py

### Case 7: products of fixed-point numbers

- Rules: F-FIX.004, F-FIX.005
- Start: the fixed-point numbers 1.5, 2.5, 0.5 and 65536; the fixed-point numbers with the raw values 1 and −1; the fixed-point number h whose raw value is the raw value of 0.5 minus 1
- Action: 1.5 times 2.5; raw 1 times 0.5, whose exact product is half a smallest unit; raw −1 times 0.5; raw 1 times h; 65536 times 65536; −65536 times 65536
- Expected: product = 3.75; computed F1.py
- Expected: product_tie_raw = 1; computed F1.py
- Expected: product_negative_tie_raw = -1; computed F1.py
- Expected: product_below_tie_raw = 0; computed F1.py
- Expected: product_large_raw = 9223372036854775807; computed F1.py
- Expected: product_large_negative_raw = -9223372036854775807; computed F1.py

### Case 8: quotients of fixed-point numbers, and a divisor of 0

- Rules: F-FIX.004, F-FIX.006
- Start: the fixed-point numbers 1, 2, −2, 3, 7, 3.75 and 2.5; the fixed-point numbers with the raw values 1, −1 and 0; the largest fixed-point number
- Action: 1 by 3; 2 by 3; 1 by 7; −2 by 3; 3.75 by 2.5; raw 1 by 0; raw −1 by 0; 0 by 0; the largest fixed-point number by the fixed-point number with the raw value 1
- Expected: third_raw = 1431655765; computed F1.py
- Expected: two_thirds_raw = 2863311531; computed F1.py
- Expected: seventh_raw = 613566757; computed F1.py
- Expected: minus_two_thirds_raw = -2863311531; computed F1.py
- Expected: quotient = 1.5; computed F1.py
- Expected: positive_by_zero_raw = 9223372036854775807; computed F1.py
- Expected: negative_by_zero_raw = -9223372036854775807; computed F1.py
- Expected: zero_by_zero_raw = 0; computed F1.py
- Expected: large_quotient_raw = 9223372036854775807; computed F1.py

### Case 9: conversions between whole numbers and fixed-point numbers

- Rules: F-FIX.007
- Start: the fixed-point numbers 2.5 and −2.5; the whole numbers 3 and 3000000000
- Action: each fixed-point number is converted to a whole number by each of the four roundings; each whole number is converted to a fixed-point number
- Expected: positive_down = 2; computed F1.py
- Expected: negative_down = -3; computed F1.py
- Expected: positive_up = 3; computed F1.py
- Expected: negative_up = -2; computed F1.py
- Expected: positive_toward_zero = 2; computed F1.py
- Expected: negative_toward_zero = -2; computed F1.py
- Expected: positive_nearest = 3; computed F1.py
- Expected: negative_nearest = -3; computed F1.py
- Expected: fixed_of_3_raw = 12884901888; computed F1.py
- Expected: fixed_of_large_raw = 9223372036854775807; computed F1.py

### Case 10: whole quotient and remainder

- Rules: F-FIX.008
- Start: the whole numbers 7, −7, 2 and 0
- Action: 7 by 2; −7 by 2; 7 by 0
- Expected: quotient = 3; computed F1.py
- Expected: remainder = 1; computed F1.py
- Expected: negative_quotient = -4; computed F1.py
- Expected: negative_remainder = 1; computed F1.py
- Expected: quotient_by_zero = 9223372036854775807; computed F1.py
- Expected: remainder_by_zero = 0; computed F1.py

### Case 11: decimal text that the format holds exactly and that it does not

- Rules: F-FIX.009
- Start: the decimal texts "0.1", "-0.5" and "6"
- Action: the build converts each text; tenth_error is the distance between the value of the converted "0.1" and the exact value 0.1
- Expected: tenth_raw = 429496730; computed F1.py
- Expected: minus_half_raw = -2147483648; computed F1.py
- Expected: six_raw = 25769803776; computed F1.py
- Expected: tenth_error = 0.0000000000931322574615478515625; computed F1.py

### Case 12: decimal text one step below the limit of the build

- Rules: F-FIX.009
- Start: the decimal text of the value of the largest fixed-point number plus one quarter of the smallest unit
- Action: the build converts the text
- Expected: build_failures = 0; computed F1.py

### Case 13: decimal text at the limit of the build

- Rules: F-FIX.009
- Start: the decimal text of the value of the largest fixed-point number, 2147483647.99999999976716935634613037109375
- Action: the build converts the text
- Expected: build_failures = 0; computed F1.py
- Expected: raw = 9223372036854775807; computed F1.py

### Case 14: decimal text above the limit of the build

- Rules: F-FIX.009
- Start: the decimal text of the value of the largest fixed-point number plus one half of the smallest unit; the decimal text of the value of the smallest fixed-point number minus one half of the smallest unit
- Action: the build converts each text
- Expected: build_failures = 1; computed F1.py
- Expected: build_failures_negative = 1; computed F1.py

### Case 15: a parameter in percent

- Rules: F-FIX.010
- Start: the entries `unit.move.uphill_percent` and `unit.move.downhill_percent` of `params.toml`
- Action: the build converts each entry
- Expected: uphill_raw = 2654289789; computed F1.py
- Expected: downhill_raw = 6949257085; computed F1.py

### Case 16: the working value of the natural logarithm of two

- Rules: F-FIX.011
- Start: none
- Action: the program states the constant
- Expected: ln2_work = 3196577161300663915; computed F1.py

### Case 17: exponentials

- Rules: F-FIX.012
- Start: the fixed-point numbers 0, 1, −1, 2, −2, −23 and 20, and the fixed-point number that F-FIX.009 gives for "0.1"
- Action: the exponential of each
- Expected: exp_0_raw = 4294967296; computed F1.py
- Expected: exp_1_raw = 11674931555; computed F1.py
- Expected: exp_minus_1_raw = 1580030169; computed F1.py
- Expected: exp_2_raw = 31735754293; computed F1.py
- Expected: exp_minus_2_raw = 581260615; computed F1.py
- Expected: exp_tenth_raw = 4746672950; computed F1.py
- Expected: exp_minus_23_raw = 0; computed F1.py
- Expected: exp_20_raw = 2083768647442498560; computed F1.py

### Case 18: the results of an exponential that the GDD states

- Rules: F-FIX.012, F-FIX.005
- Start: the results of case 17. Each expected number is the value of a result, rounded by the default rounding to the count of decimal places that the GDD writes. The percentages are the value times 100. The last number is the product of (1 minus the exponential of −1) with itself and again with itself, by F-FIX.005
- Action: none
- Expected: exp_minus_1_percent = 36.79 percent; GDD §5.5
- Expected: exp_minus_2_percent = 13.53 percent; GDD §5.5
- Expected: exp_1 = 2.7; GDD §12.1
- Expected: exp_2 = 7.4; GDD §12.1
- Expected: one_minus_exp_minus_1 = 0.632; GDD §8.7
- Expected: cube_of_one_minus_exp_minus_1 = 0.25; GDD §8.4

### Case 19: the exponential one step below the argument at which it reaches the largest fixed-point number

- Rules: F-FIX.012, F-FIX.004
- Start: the fixed-point number with the raw value 92288378626
- Action: the exponential
- Expected: argument_raw = 92288378626; computed F1.py
- Expected: exp_raw = 9223372035981320717; computed F1.py

### Case 20: the exponential at the argument at which it reaches the largest fixed-point number

- Rules: F-FIX.012, F-FIX.004
- Start: the fixed-point number with the raw value 92288378627
- Action: the exponential
- Expected: argument_raw = 92288378627; computed F1.py
- Expected: exp_raw = 9223372036854775807; computed F1.py

### Case 21: the exponential above that argument, and of the largest and the smallest fixed-point number

- Rules: F-FIX.012, F-FIX.004
- Start: the fixed-point number with the raw value 92288378628; the largest fixed-point number; the smallest fixed-point number
- Action: the exponential of each
- Expected: argument_raw = 92288378628; computed F1.py
- Expected: exp_raw = 9223372036854775807; computed F1.py
- Expected: exp_largest_argument_raw = 9223372036854775807; computed F1.py
- Expected: exp_smallest_argument_raw = 0; computed F1.py

### Case 22: the error of the exponential

- Rules: F-FIX.015
- Start: first set: every fixed-point number from −24 to 21 whose value is a whole multiple of one sixteenth, 721 numbers. Second set: the arguments of cases 19 and 20, the fixed-point numbers with the raw values 1 and −1, and the smallest fixed-point number
- Action: for each number, the result of F-FIX.012 is compared with the exact exponential; a number whose result breaks the bound of F-FIX.015 counts as a failure
- Expected: error_failures = 0; computed F1.py
- Expected: error_failures_near_limit = 0; computed F1.py

### Case 23: natural logarithms

- Rules: F-FIX.013
- Start: the fixed-point numbers 1, 2, 0.5, 10 and 1.5; the result exp_1_raw of case 17; the largest fixed-point number
- Action: the natural logarithm of each
- Expected: ln_1_raw = 0; computed F1.py
- Expected: ln_2_raw = 2977044472; computed F1.py
- Expected: ln_half_raw = -2977044472; computed F1.py
- Expected: ln_10_raw = 9889527671; computed F1.py
- Expected: ln_1_and_a_half_raw = 1741459379; computed F1.py
- Expected: ln_of_exp_1_raw = 4294967296; computed F1.py
- Expected: ln_largest_raw = 92288378626; computed F1.py

### Case 24: the natural logarithm one step below 0

- Rules: F-FIX.013
- Start: the fixed-point number with the raw value −1
- Action: the natural logarithm
- Expected: ln_raw = -9223372036854775807; computed F1.py

### Case 25: the natural logarithm of 0

- Rules: F-FIX.013
- Start: the fixed-point number 0
- Action: the natural logarithm
- Expected: ln_raw = -9223372036854775807; computed F1.py

### Case 26: the natural logarithm one step above 0

- Rules: F-FIX.013
- Start: the fixed-point number with the raw value 1
- Action: the natural logarithm
- Expected: ln_raw = -95265423098; computed F1.py

### Case 27: the error of the natural logarithm

- Rules: F-FIX.016
- Start: the fixed-point numbers with these raw values: every power of two from 2 to the power 0 to 2 to the power 62; each of these powers from 2 to the power 1 minus 1; each of these powers up to 2 to the power 61 plus 1; every power of three from 3 to the power 1 to 3 to the power 39; and every fixed-point number above 0 and not above 64 whose value is a whole multiple of one sixteenth
- Action: for each number, the result of F-FIX.013 is compared with the exact natural logarithm; a number whose result breaks the bound of F-FIX.016 counts as a failure
- Expected: error_failures = 0; computed F1.py

### Case 28: square roots

- Rules: F-FIX.014
- Start: the fixed-point numbers 4, 2, 5 and 0.25; the largest fixed-point number
- Action: the square root of each. square_below is 1 if the square of sqrt_2_raw is not above the raw value of 2 times the raw value of 1; square_above is 1 if the square of sqrt_2_raw plus 1 is above it
- Expected: sqrt_4_raw = 8589934592; computed F1.py
- Expected: sqrt_2_raw = 6074000999; computed F1.py
- Expected: sqrt_5_raw = 9603838834; computed F1.py
- Expected: sqrt_quarter_raw = 2147483648; computed F1.py
- Expected: sqrt_largest_raw = 199032864766430; computed F1.py
- Expected: square_below = 1; computed F1.py
- Expected: square_above = 1; computed F1.py

### Case 29: the square root one step below 0

- Rules: F-FIX.014
- Start: the fixed-point number with the raw value −1
- Action: the square root
- Expected: sqrt_raw = 0; computed F1.py

### Case 30: the square root of 0

- Rules: F-FIX.014
- Start: the fixed-point number 0
- Action: the square root
- Expected: sqrt_raw = 0; computed F1.py

### Case 31: the square root one step above 0

- Rules: F-FIX.014
- Start: the fixed-point number with the raw value 1
- Action: the square root
- Expected: sqrt_raw = 65536; computed F1.py

### Case 32: the results of a square root that the GDD states

- Rules: F-FIX.014, F-FIX.006
- Start: r = the square root of the fixed-point number 5 (case 28). Each expected number is the value of a quotient of F-FIX.006, rounded by the default rounding to the count of decimal places that the GDD writes: level_height is 2 divided by (r plus 1); golden_ratio is (r plus 1) divided by 2; average_hill_speed_percent is 2 divided by r, times 100
- Action: none
- Expected: level_height = 0.618; GDD §3.2
- Expected: golden_ratio = 1.618; GDD §3.2
- Expected: average_hill_speed_percent = 89.4 percent; GDD §10.5

### Case 33: the format holds the largest quantities of the GDD

- Rules: F-FIX.001, F-FIX.002, F-FIX.007, F-FIX.012, F-TICK.003
- Start: a deposit at level −7 (§8.5), 1280 cubes by `deposit.size.surface_amount` and `deposit.size.depth_factor`; a match of 3 hours, 10800 s; a tower cost whose exponent (§4.2) is the fixed-point number 22
- Action: the count of cubes is converted to a fixed-point number; the duration is converted to ticks; the exponential of 22 is computed. fits is 1 if deposit_raw and match_ticks are below the largest whole number
- Expected: deposit_cubes = 1280 cubes; GDD §8.5
- Expected: deposit_raw = 5497558138880; computed F1.py
- Expected: match_ticks = 216000 ticks; computed F1.py
- Expected: fits = 1; computed F1.py
- Expected: exp_22_raw = 9223372036854775807; computed F1.py

### Case 34: the count of ticks and the game time

- Rules: F-TICK.001, F-TICK.002, F-TICK.020
- Start: `sim.tick` = 0
- Action: 200 ticks are computed
- Expected: sim.tick = 200 ticks; computed F1.py
- Expected: game_time = 10 s; computed F1.py
- Expected: game_time_of_1_tick = 0.05 s; computed F1.py

### Case 35: durations as ticks

- Rules: F-TICK.003
- Start: the durations 1 minute and 0.5 s, as parameters
- Action: each is converted to ticks
- Expected: minute_ticks = 1200 ticks; computed F1.py
- Expected: half_second_ticks = 10 ticks; computed F1.py

### Case 36: a duration one step below a whole count of ticks

- Rules: F-TICK.003
- Start: a duration that a rule computed: the duration of 1 tick minus the smallest unit, in seconds
- Action: the duration is converted to ticks
- Expected: ticks = 1 ticks; computed F1.py

### Case 37: a duration of a whole count of ticks

- Rules: F-TICK.003
- Start: a duration of exactly 1 tick, 1 divided by the tick rate, in seconds
- Action: the duration is converted to ticks
- Expected: ticks = 1 ticks; computed F1.py

### Case 38: a duration one step above a whole count of ticks

- Rules: F-TICK.003
- Start: a duration of 1 tick plus the smallest unit, in seconds
- Action: the duration is converted to ticks
- Expected: ticks = 2 ticks; computed F1.py

### Case 39: a duration one step below 0

- Rules: F-TICK.003
- Start: a duration that a rule computed: the fixed-point number with the raw value −1, in seconds
- Action: the duration is converted to ticks
- Expected: ticks = 0 ticks; computed F1.py

### Case 40: a duration of 0

- Rules: F-TICK.003
- Start: a duration of 0 s
- Action: the duration is converted to ticks
- Expected: ticks = 0 ticks; computed F1.py

### Case 41: a duration one step above 0

- Rules: F-TICK.003
- Start: a duration that a rule computed: the fixed-point number with the raw value 1, in seconds
- Action: the duration is converted to ticks
- Expected: ticks = 1 ticks; computed F1.py

### Case 42: rates as amounts per tick

- Rules: F-TICK.004
- Start: the parameter `unit.move.speed`; a rate of 0.01 per minute as a parameter; rates that a rule computed: the fixed-point number that F-FIX.009 gives for "0.3", and the fixed-point numbers with the raw values 10, −10 and 9
- Action: each rate is converted to an amount per tick. amount_per_tick is the exact quotient for `unit.move.speed` before the rounding; distance_after_10_ticks_raw is 10 times amount_per_tick_raw
- Expected: amount_per_tick = 0.1 cells; GDD §19.4
- Expected: amount_per_tick_raw = 429496730; computed F1.py
- Expected: per_minute_raw = 35791; computed F1.py
- Expected: computed_rate_raw = 64424509; computed F1.py
- Expected: tie_raw = 1; computed F1.py
- Expected: negative_tie_raw = -1; computed F1.py
- Expected: below_tie_raw = 0; computed F1.py
- Expected: distance_after_10_ticks_raw = 4294967300; computed F1.py

### Case 43: a command stamped one tick below the count of ticks

- Rules: F-TICK.005, F-TICK.007
- Start: `sim.tick` = 5; `command.arrival_count` of player 0 = 0
- Action: the server receives a command of player 0 with the stamp 4; 3 ticks are computed
- Expected: commands_applied = 0; computed F1.py
- Expected: commands_rejected = 1; computed F1.py

### Case 44: a command stamped with the count of ticks

- Rules: F-TICK.005, F-TICK.007
- Start: the state of case 43
- Action: the server receives a command of player 0 with the stamp 5; 3 ticks are computed
- Expected: commands_applied = 0; computed F1.py
- Expected: commands_rejected = 1; computed F1.py

### Case 45: a command stamped one tick above the count of ticks

- Rules: F-TICK.005, F-TICK.007, F-TICK.010
- Start: the state of case 43
- Action: the server receives a command of player 0 with the stamp 6; 3 ticks are computed; the command is applied in `step_commands` of the tick with the tick number 6
- Expected: commands_applied = 1; computed F1.py
- Expected: commands_rejected = 0; computed F1.py

### Case 46: arrival numbers, and a rewind

- Rules: F-TICK.005, F-TICK.006
- Start: `sim.tick` = 5; `command.arrival_count` = 0 for player 0 and for player 1
- Action: the server receives five commands with the stamp 6, in this order of players: 0, 1, 0, 1, 0. Then 100 ticks are computed, the server rewinds to the tick 50, and the server receives one more command of player 0
- Expected: arrival_of_third_command_of_player_0 = 2; computed F1.py
- Expected: arrival_of_second_command_of_player_1 = 1; computed F1.py
- Expected: count_of_player_0 = 3; computed F1.py
- Expected: count_of_player_1 = 2; computed F1.py
- Expected: count_of_player_0_after_rewind = 3; computed F1.py
- Expected: arrival_of_next_command_of_player_0_after_rewind = 3; computed F1.py

### Case 47: the order of the commands of one tick

- Rules: F-TICK.008, F-TICK.010
- Start: a match of 3 players with the player numbers 0, 1 and 2. For each of the tick numbers 7, 8 and 9, five commands carry that stamp. The server received them in this order: player 0 with the arrival number 5, player 0 with the arrival number 4, player 1 with the arrival number 9, player 2 with the arrival number 0, player 2 with the arrival number 1. Each command adds its player number and its arrival number to a list
- Action: the ticks are computed. Each expected number is the position of a command in the list of its tick, counted from 1
- Expected: tick_7_position_of_player_0_arrival_5 = 5; computed F1.py
- Expected: tick_7_position_of_player_0_arrival_4 = 4; computed F1.py
- Expected: tick_7_position_of_player_1_arrival_9 = 1; computed F1.py
- Expected: tick_7_position_of_player_2_arrival_0 = 2; computed F1.py
- Expected: tick_7_position_of_player_2_arrival_1 = 3; computed F1.py
- Expected: tick_8_position_of_player_0_arrival_5 = 4; computed F1.py
- Expected: tick_8_position_of_player_0_arrival_4 = 3; computed F1.py
- Expected: tick_8_position_of_player_1_arrival_9 = 5; computed F1.py
- Expected: tick_8_position_of_player_2_arrival_0 = 1; computed F1.py
- Expected: tick_8_position_of_player_2_arrival_1 = 2; computed F1.py
- Expected: tick_9_position_of_player_0_arrival_5 = 2; computed F1.py
- Expected: tick_9_position_of_player_0_arrival_4 = 1; computed F1.py
- Expected: tick_9_position_of_player_1_arrival_9 = 3; computed F1.py
- Expected: tick_9_position_of_player_2_arrival_0 = 4; computed F1.py
- Expected: tick_9_position_of_player_2_arrival_1 = 5; computed F1.py

### Case 48: the order of the steps of a tick

- Rules: F-TICK.009, F-TICK.010, F-TICK.011, F-TICK.012, F-TICK.013, F-TICK.014, F-TICK.015, F-TICK.016, F-TICK.017, F-TICK.018, F-TICK.019, F-TICK.020, F-TICK.021, F-TICK.022
- Start: one probe in each step. Each probe adds the name of its step to a list and reads `sim.tick`. One more probe is given to the simulation without a step
- Action: one tick is computed. Each position is the position of the name in the list, counted from 1. steps is the count of steps that the simulation has. probes_outside_a_step is the count of probes that the simulation evaluated outside a step. The probe of `step_snapshot` reads a `sim.tick` that is 1 above the value that the probe of `step_sight` reads, and the reversible state after `step_snapshot` equals the reversible state before it
- Expected: position_of_step_commands = 1; computed F1.py
- Expected: position_of_step_behaviour = 2; computed F1.py
- Expected: position_of_step_movement = 3; computed F1.py
- Expected: position_of_step_work = 4; computed F1.py
- Expected: position_of_step_combat = 5; computed F1.py
- Expected: position_of_step_terrain = 6; computed F1.py
- Expected: position_of_step_water = 7; computed F1.py
- Expected: position_of_step_removal = 8; computed F1.py
- Expected: position_of_step_control = 9; computed F1.py
- Expected: position_of_step_sight = 10; computed F1.py
- Expected: position_of_step_count = 11; computed F1.py
- Expected: position_of_step_snapshot = 12; computed F1.py
- Expected: steps = 12; computed F1.py
- Expected: probes_outside_a_step = 0; computed F1.py

### Case 49: the order of the rules of one step

- Rules: F-TICK.023
- Start: four probes in `step_work`, given to the simulation in this order and under these identifiers: F-TICK.003, F-JOBS.001, F-FIX.012, F-FIX.004. Each probe adds its identifier to a list. Second run: the probe F-FIX.004 states that it follows F-JOBS.001
- Action: one tick is computed in each run. Each position is counted from 1; the names that start with "named" belong to the second run
- Expected: position_of_f_fix_004 = 1; computed F1.py
- Expected: position_of_f_fix_012 = 2; computed F1.py
- Expected: position_of_f_jobs_001 = 3; computed F1.py
- Expected: position_of_f_tick_003 = 4; computed F1.py
- Expected: named_position_of_f_fix_012 = 1; computed F1.py
- Expected: named_position_of_f_jobs_001 = 2; computed F1.py
- Expected: named_position_of_f_fix_004 = 3; computed F1.py
- Expected: named_position_of_f_tick_003 = 4; computed F1.py

### Case 50: draws of the random generator

- Rules: F-TICK.024
- Start: `random.state` = 1234567. Second start: `random.state` = 0. Third start: `random.state` = 18446744073709551615
- Action: three draws from the first start; one draw from the second; one draw from the third
- Expected: draw_1 = 6457827717110365317; computed F1.py
- Expected: state_after_draw_1 = 11400714819324433052; computed F1.py
- Expected: draw_2 = 3203168211198807973; computed F1.py
- Expected: state_after_draw_2 = 4354685564938079921; computed F1.py
- Expected: draw_3 = 9817491932198370423; computed F1.py
- Expected: state_after_draw_3 = 15755400384261278406; computed F1.py
- Expected: draw_from_state_0 = 16294208416658607535; computed F1.py
- Expected: draw_from_largest_state = 16490336266968443936; computed F1.py
- Expected: state_after_largest_state = 11400714819323198484; computed F1.py

### Case 51: a draw below 0, one step below the lowest count

- Rules: F-TICK.025
- Start: `random.state` = 1234567
- Action: one draw below 0
- Expected: number = 0; computed F1.py
- Expected: random.state = 11400714819324433052; computed F1.py

### Case 52: a draw below 1, the lowest count

- Rules: F-TICK.025
- Start: `random.state` = 1234567
- Action: one draw below 1
- Expected: number = 0; computed F1.py
- Expected: random.state = 11400714819324433052; computed F1.py

### Case 53: a draw below 2, and draws below 6

- Rules: F-TICK.025
- Start: `random.state` = 1234567
- Action: one draw below 2. From the same start again: three draws below 6
- Expected: number = 0; computed F1.py
- Expected: random.state = 11400714819324433052; computed F1.py
- Expected: number_below_6_draw_1 = 2; computed F1.py
- Expected: number_below_6_draw_2 = 1; computed F1.py
- Expected: number_below_6_draw_3 = 3; computed F1.py

### Case 54: two rules draw in the order of their steps

- Rules: F-TICK.026, F-TICK.009
- Start: `random.state` = 1234567; a probe in `step_combat` and a probe in `step_movement`, given to the simulation in this order; each makes one draw
- Action: one tick is computed
- Expected: number_of_probe_in_step_movement = 6457827717110365317; computed F1.py
- Expected: number_of_probe_in_step_combat = 3203168211198807973; computed F1.py
- Expected: random.state = 4354685564938079921; computed F1.py

### Case 55: the tick before an update tick

- Rules: F-TICK.027
- Start: `sim.slow_update.interval` has no value (Q-F1-002); the case takes 4 ticks. `sim.tick` = 6; a probe that is evaluated in update ticks only counts its evaluations
- Action: one tick is computed, the tick with the tick number 7
- Expected: update_ticks = 0; computed F1.py

### Case 56: an update tick

- Rules: F-TICK.027
- Start: the state of case 55 with `sim.tick` = 7
- Action: one tick is computed, the tick with the tick number 8
- Expected: update_ticks = 1; computed F1.py

### Case 57: the tick after an update tick, and twenty ticks

- Rules: F-TICK.027
- Start: the state of case 55 with `sim.tick` = 8. Second start: `sim.tick` = 0
- Action: one tick is computed, the tick with the tick number 9. From the second start, 20 ticks are computed
- Expected: update_ticks = 0; computed F1.py
- Expected: update_ticks_in_ticks_1_to_20 = 5; computed F1.py

### Case 58: a rate as an amount per update

- Rules: F-TICK.028
- Start: `sim.slow_update.interval` taken as 4 ticks (Q-F1-002); the parameter `unit.move.speed` as a rate, and a rate of 0.1 per second as a parameter
- Action: each rate is converted to an amount per update
- Expected: amount_per_update_raw = 1717986918; computed F1.py
- Expected: amount_per_update_of_tenth_raw = 85899346; computed F1.py

### Case 59: soil slides one below the limit of a tick

- Rules: F-TICK.029
- Start: `soil.slide.tick_count_max` has no value (Q-F1-003); the case takes 500 slides per tick. 499 soil slides are due
- Action: one tick is computed
- Expected: slides_processed = 499; computed F1.py
- Expected: slides_pending = 0; computed F1.py

### Case 60: soil slides at the limit of a tick

- Rules: F-TICK.029
- Start: the state of case 59 with 500 soil slides due
- Action: one tick is computed
- Expected: slides_processed = 500; computed F1.py
- Expected: slides_pending = 0; computed F1.py

### Case 61: soil slides one above the limit of a tick

- Rules: F-TICK.029
- Start: the state of case 59 with 501 soil slides due; the tick is no update tick
- Action: one tick is computed, then a second tick in which no new soil slide becomes due
- Expected: slides_processed = 500; computed F1.py
- Expected: slides_pending = 1; computed F1.py
- Expected: slides_processed_in_next_tick = 1; computed F1.py

### Case 62: the speed requirement

- Rules: F-TICK.030
- Start: the recorded match and the machine of the speed test of the automated build; no rendering
- Action: the server computes the match. ticks_of_run is the count of ticks of one run of `snapshot.save.interval`. replay_time_max is the longest real time that one such run is allowed to take; the test fails if a run takes longer. ticks_per_real_second is the count of ticks that this allows per second of real time
- Expected: replay_time_max = 0.5 s; GDD §19.4
- Expected: ticks_of_run = 200 ticks; computed F1.py
- Expected: ticks_per_real_second = 400 ticks; computed F1.py

### Case 63: the regions of a map

- Rules: F-JOBS.001, F-JOBS.002
- Start: a map 100 cells wide and 70 cells high. Second map: a map whose width is 2 times `sim.job.region_size`
- Action: the map is divided into regions
- Expected: region_columns = 4; computed F1.py
- Expected: region_rows = 3; computed F1.py
- Expected: regions = 12; computed F1.py
- Expected: region_of_last_cell = 11; computed F1.py
- Expected: region_columns_of_exact_map = 2; computed F1.py

### Case 64: a cell one step below the edge of a region

- Rules: F-JOBS.002
- Start: the first map of case 63; the cell with the column number `sim.job.region_size` minus 1 and the row number 0; the cell with the column number 0 and the row number `sim.job.region_size` minus 1
- Action: the region number of each cell
- Expected: region_of_cell = 0; computed F1.py
- Expected: region_of_cell_in_row = 0; computed F1.py

### Case 65: a cell at the edge of a region

- Rules: F-JOBS.002
- Start: the first map of case 63; the cell with the column number `sim.job.region_size` and the row number 0; the cell with the column number 0 and the row number `sim.job.region_size`
- Action: the region number of each cell
- Expected: region_of_cell = 1; computed F1.py
- Expected: region_of_cell_in_row = 4; computed F1.py

### Case 66: a cell one step above the edge of a region

- Rules: F-JOBS.002
- Start: the first map of case 63; the cell with the column number `sim.job.region_size` plus 1 and the row number 0; the cell with the column number 0 and the row number `sim.job.region_size` plus 1
- Action: the region number of each cell
- Expected: region_of_cell = 1; computed F1.py
- Expected: region_of_cell_in_row = 4; computed F1.py

### Case 67: jobs read the state from before their start

- Rules: F-JOBS.003
- Start: a map of one row whose width is 2 times `sim.job.region_size`, so that it has two regions. Every cell holds one whole number: the last cell of region 0 holds 1, the first cell of region 1 holds 2, every other cell holds 0. A parallel probe sets every cell to its own number plus the numbers of its left and right neighbours in the row
- Action: the probe is evaluated once, with one thread and one job after the other
- Expected: value_of_cell_before_last_of_region_0 = 1; computed F1.py
- Expected: value_of_last_cell_of_region_0 = 3; computed F1.py
- Expected: value_of_first_cell_of_region_1 = 3; computed F1.py
- Expected: value_of_second_cell_of_region_1 = 2; computed F1.py
- Expected: cells_written_outside_own_region = 0; computed F1.py

### Case 68: the merge puts the reports in the order of the regions

- Rules: F-JOBS.004
- Start: a map of one row with three regions; a parallel probe whose job makes one report with its region number. The embedding program starts the jobs in the order 2, 0, 1
- Action: the probe is evaluated once. Each position is the position of the report in the list after the merge, counted from 1
- Expected: position_of_report_of_region_0 = 1; computed F1.py
- Expected: position_of_report_of_region_1 = 2; computed F1.py
- Expected: position_of_report_of_region_2 = 3; computed F1.py

### Case 69: the same state with 1 thread and with 16 threads

- Rules: F-JOBS.001, F-JOBS.005
- Start: the first map of case 63, every cell with the whole number of its column number plus its row number; the probe of case 67
- Action: the probe is evaluated 10 times with 1 thread, and from the same start 10 times with 16 threads. state_differences is the count of state values that differ between the two runs
- Expected: state_differences = 0; computed F1.py

### Case 70: a job makes no draw

- Rules: F-JOBS.006, F-TICK.026
- Start: `random.state` = 1234567; the map and the probe of case 67
- Action: the probe is evaluated once. random_state_changes is 1 if `random.state` differs afterwards. numbers_drawn_by_jobs is the count of draws that the interface of a job allows a job to make
- Expected: random_state_changes = 0; computed F1.py
- Expected: numbers_drawn_by_jobs = 0; computed F1.py

### Case 71: a timer of the forging time

- Rules: F-TICK.003, F-TICK.032
- Start: the parameter `unit.forge.soldier_time`; a probe starts a timer of that duration in the tick with the tick number 5 and records the tick number in which the timer ends
- Action: 300 ticks are computed
- Expected: forging_ticks = 200 ticks; GDD §19.4
- Expected: end_tick = 205; computed F1.py

### Case 72: two runs of the same match

- Rules: F-TICK.031
- Start: `random.state` = 1234567; the probes of cases 54 and 67 and a probe that applies the commands of case 47. The simulation is built without the standard library, so that no probe can read a clock, a file or a random source of the operating system
- Action: 100 ticks are computed twice from the same start with the same commands, the second time on another machine of the automated build. state_differences is the count of ticks after which a bit of a state value differs between the two runs
- Expected: state_differences = 0; computed F1.py

## 10. Questions for the owner

- Q-F1-001 (written for the recommended option)
- Q-F1-002 (written for the recommended option)
- Q-F1-003 (written for the recommended option)

## 11. Choices of the specification

| Choice | Rule | Why a player cannot see or use the difference |
|---|---|---|
| A whole number has 64 bits, and a fixed-point number has 32 bits after the point. §19.4 names 1/65,536, which is 16 bits, as an example | F-FIX.001, F-FIX.002 | The smallest unit is below one billionth of a cell, of a resource or of a hit point. A player sees whole resources, whole hit points and positions on a screen, so no number that a player reads differs. The largest fixed-point number is above 2 billion, more than any amount a player can hold: the largest deposit is 1,280 cubes (case 33) |
| A result beyond the largest or smallest number is replaced by that limit | F-FIX.001, F-FIX.003, F-FIX.005, F-FIX.007 | No quantity of a match reaches 2 billion. A cost that reaches the limit is above every stock a player can hold, so the purchase fails with or without the limit |
| The default rounding goes to the nearest number, and a tie goes away from 0 | F-FIX.004, F-FIX.005, F-FIX.006 | One rounding moves a result by at most half a smallest unit. The rounding is the same for a value and for its negative, so a movement toward lower coordinates and one toward higher coordinates are rounded alike and no side of the map is favoured |
| A division by 0 gives the largest number, the smallest number or 0 | F-FIX.006, F-FIX.008 | No formula of the GDD divides by a quantity that can be 0 in a match; the rule only keeps two programs equal if a later rule has a defect |
| Decimal text that the format cannot hold exactly is rounded to the nearest fixed-point number; text beyond the limits stops the build | F-FIX.009, F-FIX.010 | The converted value differs from the text by at most half a smallest unit. A failed build never reaches a player |
| The method of the exponential and of the natural logarithm: the working unit, the count of terms, the order of the operations | F-FIX.011, F-FIX.012, F-FIX.013 | Any method with the error of F-FIX.015 and F-FIX.016 gives results that differ by at most a few smallest units, below anything a player reads. The method is fixed so that all machines give the same bits |
| The square root is rounded down; the square root of a number below 0 is 0; the natural logarithm of 0 or of a number below 0 is the smallest fixed-point number | F-FIX.013, F-FIX.014 | The rounding moves a result by less than one smallest unit. No formula of the GDD takes the root of a number below 0 or the logarithm of a number that is not above 0: §4.2 and §8.8 take the logarithm of 1 plus a quantity that is not below 0 |
| The error bounds of the exponential and of the natural logarithm | F-FIX.015, F-FIX.016 | The bounds are below anything a player reads; they state what a later rule can rely on |
| A duration that is not a whole count of ticks is rounded up | F-TICK.003 | The timer is longer than the stated duration by less than one tick, 0.05 s at the provisional tick rate |
| A rate is divided by the tick rate and rounded once; a rate per minute is divided in one division | F-TICK.004, F-TICK.028 | One rounding moves the amount of a tick by at most half a smallest unit. Over a match of 3 hours, 216,000 ticks, the sum differs from the exact amount by at most 0.00003 units |
| A timer of c ticks that starts in tick n ends in tick n plus c | F-TICK.032 | Another convention moves every timer by one tick, 0.05 s |
| The arrival number is counted for each player, starts at 0, and belongs to the ledger, so that a rewind does not lower it | F-TICK.005, F-TICK.006 | A player never sees the number. It decides only the order of two commands of one player in one tick, which is the order in which the player gave them |
| A command whose stamp is not above the count of ticks is rejected | F-TICK.007 | The server sets the stamp and sets it above the count of ticks; the case arises only from a defect of the server or from a changed recording |
| The twelve steps of a tick and their order | F-TICK.009, F-TICK.010, F-TICK.011, F-TICK.012, F-TICK.013, F-TICK.014, F-TICK.015, F-TICK.016, F-TICK.017, F-TICK.018, F-TICK.019, F-TICK.020, F-TICK.021, F-TICK.022 | Another order moves an effect to the next tick at most, 0.05 s at the provisional tick rate. A rule file whose rule needs a result within the same tick places the rule in a later step |
| Within one step, rules are evaluated in the order of their identifiers unless a rule names the rule it follows | F-TICK.023 | The order within a step moves an effect by less than one tick. A rule file whose rules depend on each other within a step states their order |
| The random generator: one addition, two multiplications and three shifts on 64 bits. It is the generator SplitMix64, and its constants were compared with the source text of its author (https://prng.di.unimi.it/splitmix64.c); a draw below n multiplies and keeps the upper bits | F-TICK.024, F-TICK.025 | A player sees only outcomes that look random. With a draw below n, one result is more likely than another by less than n divided by 2 to the power 64 |
| Every rule draws from one generator, in the order in which the rules are evaluated | F-TICK.026 | Another fixed order gives other random numbers of the same kind |
| Update ticks are the ticks whose number is a whole multiple of the interval, and water flow and terrain settling update in the same ticks | F-TICK.027 | Another phase moves every update by less than one interval and changes no speed in game time |
| The limit of soil slides holds in every tick, whether or not it is an update tick | F-TICK.029 | §19.4 states the limit per tick. The reading in which slides are processed in update ticks only is slower by the factor of the interval; which reading the measurement of `PP2-01` supports is recorded with Q-F1-003 |
| The speed requirement holds for every run of the length of the snapshot interval | F-TICK.030 | The requirement is about the time of computing, which a player notices only as the delay of a rewind; §19.4 states that delay for a replay of 10 s |
| Regions are squares of 32 cells, numbered row by row | F-JOBS.001, F-JOBS.002 | F-JOBS.003 makes the result of a job independent of the bounds of the regions, so the size and the numbering change only the time of computing |
| A job reads the state as it is when the jobs of its rule start. §19.4 writes "the state of the previous tick" | F-JOBS.003 | The two readings differ only for a value that an earlier step of the same tick changed, and then by one tick, 0.05 s. Reading the state from before the jobs needs no second copy of the whole state |
| A job makes no draw | F-JOBS.006 | A rule that needs random numbers for parallel work draws them before its jobs start; the outcomes look the same to a player |

## 12. Change history

- Version 1, 2026-12-09: first version, task `PP1-01a`.
