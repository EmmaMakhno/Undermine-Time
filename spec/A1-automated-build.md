# A1 Automated build

## 1. Header

- Systems: `A-CI`
- GDD sections: §19.3, §19.4, §19.7
- Needs: F1-numbers-time-jobs.md, F2-state-snapshots.md
- Status: draft
- Version: 1

## 2. Function

The automated build checks every change to the repository before a player receives a program that was built from it. It builds every part of the repository, runs the tests, computes one recorded match on Windows, macOS and Linux and compares the world state after every tick, builds the rules for a processor without an operating system, starts the Godot project with no window, and measures the speed of the server. It reports for each change whether every check passed, and for a failed comparison the first tick and the first value that differ. A player sees none of this directly: the player sees that a rewind, a match recording and a match between two computers give the same match. This file holds no game rule; its rules state what the automated build checks and when a run fails. One property of the present build is no rule of this file: until task `PP1-16` has measured the minutes, the Windows machine and the macOS machine take part as often as the amount that GitHub includes without payment allows (`PLAN.md` Part 0, `Q-05`), which can be less often than on every change.

## 3. Coverage of the GDD

| GDD section | Sentence | Stated by |
|---|---|---|
| §19.3 | The repository holds one Rust workspace and one Godot project: | A-CI.004, A-CI.005, A-CI.006, A-CI.007, A-CI.008 |
| §19.3 | `crates/sim` Rust library, no standard library | A-CI.004, A-CI.021 |
| §19.3 | `crates/protocol` Rust library, no standard library | A-CI.004, A-CI.021 |
| §19.3 | `crates/server` Rust program | A-CI.004 |
| §19.3 | `crates/godot-bridge` Rust library loaded by Godot | A-CI.004 |
| §19.3 | `crates/sim-ffi` Rust library with a C interface | A-CI.004 |
| §19.3 | `godot/` Godot project | A-CI.028 |
| §19.3 | The simulation needs no standard library. | A-CI.021 |
| §19.3 | Rust's standard library is the part of Rust that calls | Explanation: defines a term of the language Rust; no check follows from it |
| §19.3 | `crates/sim` is written without it. | A-CI.021 |
| §19.3 | Rust calls such code `no_std`: it uses only the core | Explanation: names the kind of code; the check is A-CI.021 |
| §19.3 | This costs little, because a deterministic simulation must not read | Other file: `F1-numbers-time-jobs.md` states what the rules read as F-TICK.031 |
| §19.3 | The library gets each of the four things it would otherwise | Explanation: introduces the list of four items that follows |
| §19.3 | Memory: the program that embeds the library supplies the allocator. | Other file: `N1-protocol-server-bridge.md` states what the embedding program supplies |
| §19.3 | Time: the simulation counts ticks (§19.4) and never reads a clock. | Other file: `F1-numbers-time-jobs.md` states the count of ticks as F-TICK.001 and F-TICK.002 |
| §19.3 | Randomness: a seeded random generator whose state is part of | Other file: `F1-numbers-time-jobs.md` states the random generator as F-TICK.024, F-TICK.025, F-TICK.026 and F-TICK.036 |
| §19.3 | Parallel work: the simulation splits a tick's work into independent jobs | Other file: `F1-numbers-time-jobs.md` states the jobs as F-JOBS.001 and F-JOBS.005 |
| §19.3 | Consequence: `crates/sim` compiles for any processor that Rust's compiler supports | Explanation: follows from A-CI.021 |
| §19.3 | Godot scripts hold no rules. | Other file: `N2-player-views.md` states that a number reaches Godot only as part of a view |
| §19.3 | GDScript, Godot's own scripting language, is used for scene logic: | Explanation: describes what the scripts of the Godot project do; they hold no rule |
| §19.3 | Any number that decides an outcome — a range, a cost, | Other file: `N2-player-views.md` states that a number reaches Godot only as part of a view |
| §19.3 | Consequence: a balance change is a change to Rust code and | Explanation: follows from the sentence before it |
| §19.4 | The simulation advances in fixed steps called ticks, 20 per second | Other file: `F1-numbers-time-jobs.md` states the ticks as F-TICK.001, F-TICK.002 and F-TICK.035 |
| §19.4 | Every timer, speed and rate in this document converts to whole | Other file: `F1-numbers-time-jobs.md` states the conversions as F-TICK.003, F-TICK.004 and F-TICK.032 |
| §19.4 | Godot draws at the display's frame rate and places each object | Other file: `V3-units-buildings-look.md` states how a unit is drawn between two ticks |
| §19.4 | The same starting state and the same commands always produce the | A-CI.024 |
| §19.4 | Determinism is required for three things: a rewind restores a snapshot | Explanation: gives the reason for F-TICK.031 and for the checks A-CI.016, A-CI.018 and A-CI.024 |
| §19.4 | The simulation achieves determinism with four rules: | Explanation: introduces the list of four items that follows |
| §19.4 | No floating-point numbers in the rules. | A-CI.022 |
| §19.4 | Floating-point results can differ between processors and compiler settings. | Explanation: gives the reason for A-CI.022 |
| §19.4 | The simulation uses fixed-point numbers: integers that count fixed fractions | Other file: `F1-numbers-time-jobs.md` states the fixed-point numbers as F-FIX.001 to F-FIX.010 and F-FIX.018 to F-FIX.022 |
| §19.4 | Functions such as the exponentials in tower cost (§4.2), market prices | Other file: `F1-numbers-time-jobs.md` states the routines as F-FIX.011 to F-FIX.017 |
| §19.4 | Godot converts positions to floating point only for drawing, and applies | Other file: `V2-terrain-water-drawing.md` states the ratio of level height to cell width in drawing |
| §19.4 | Ordered collections only. | A-CI.023 |
| §19.4 | The rules iterate over lists and ordered maps, never over hash | A-CI.023 |
| §19.4 | Commands are stamped with a tick. | Other file: `F1-numbers-time-jobs.md` states the stamp as F-TICK.005, F-TICK.007 and F-TICK.033 |
| §19.4 | The server applies each command at the start of its tick, | Other file: `F1-numbers-time-jobs.md` states the order as F-TICK.008 and F-TICK.010 |
| §19.4 | Simultaneous rewind requests (§15.4) follow from this rule. | Other file: `T1-crystals-rewind.md` states how rewind requests of one tick resolve |
| §19.4 | Parallel jobs write separate data. | Other file: `F1-numbers-time-jobs.md` states it as F-JOBS.003 |
| §19.4 | A job — for example the water flow of one map region | Other file: `F1-numbers-time-jobs.md` states the jobs as F-JOBS.001, F-JOBS.002, F-JOBS.003, F-JOBS.006 and F-JOBS.007 |
| §19.4 | The results merge in a fixed order. | Other file: `F1-numbers-time-jobs.md` states the merge as F-JOBS.004 |
| §19.4 | The outcome is therefore the same with 1 thread or 16, | Other file: `F1-numbers-time-jobs.md` states it as F-JOBS.005 |
| §19.4 | The server must step the simulation at least 20 times faster | A-CI.030 |
| §19.4 | A rewind replays up to 10 s of recorded game time | Other file: `F1-numbers-time-jobs.md` states the window of the speed requirement as F-TICK.030 |
| §19.4 | Water flow and terrain settling may update every few ticks instead | Other file: `F1-numbers-time-jobs.md` states the update ticks as F-TICK.027 and F-TICK.028 |
| §19.4 | The interval is set by measurement in Phase 4 (§20). | Other file: `F1-numbers-time-jobs.md` records the question of the interval as Q-F1-002 and states F-TICK.027 and F-TICK.028 for its recommended option |
| §19.4 | Soil sliding (§6.3) processes at most a fixed number of slides | Other file: `F1-numbers-time-jobs.md` states the limit as F-TICK.029 |
| §19.4 | The number is set by measurement (§21); the owner's answer of | Other file: `F1-numbers-time-jobs.md` records the question of the number as Q-F1-003 and states F-TICK.029 for its recommended option |
| §19.7 | `crates/sim` carries the tests. | A-CI.009 |
| §19.7 | Every number this document states as a result of its rules becomes | A-CI.010, A-CI.011, A-CI.012, A-CI.013 |
| §19.7 | Examples: | Explanation: introduces the list of eight examples that follows |
| §19.7 | Range head start (§10.2): with damage dealt as an even flow, | Other file: `U4-combat.md` states the fights and holds the test case of the 195 fights |
| §19.7 | The test is restated from the list computed with hits (§10.2). | Other file: `U4-combat.md` states damage in hits and holds the test case |
| §19.7 | Siege brute damage (§5.7): Melee-magic-ranged deals 30/s, 2 Melee · 1 Magic | Other file: `U7-siege-brutes.md` states the damage of a siege brute and holds the test cases |
| §19.7 | Ladders (§5.6, §5.7): a unit crosses a 4-level ladder in 4.0 s | Other file: `U7-siege-brutes.md` states ladders and climbing and holds the test cases |
| §19.7 | Forging (§10.8): a 6-soldier unit merges in 120 s and splits | Other file: `U6-intelligence-field-merging.md` states merging and splitting and holds the test cases |
| §19.7 | Burning (§8.4): burning at harvest age gives fertility 1.0, at twice | Other file: `E3-forestry.md` states slash and burn and holds the test cases |
| §19.7 | Rewind (§15): stepping a match, rewinding to tick \(t\) and comparing | Other file: `T1-crystals-rewind.md` states the rewind allowance, the simultaneous requests and the opening of time worms, and holds their test cases; the comparison with a saved copy is F-SNAP.016 |
| §19.7 | Undermining (§6.5): a structure with one supporting column stands, and falls | Other file: `W6-structural-support.md` states support, collapse and tower sinking and holds the test cases |
| §19.7 | Hill speed (§10.5): a unit walks 10 cells uphill and 10 | Other file: `U2-movement.md` states the hill speed and holds the test case |
| §19.7 | Two further tests run on every change: | A-CI.001, A-CI.002, A-CI.003, A-CI.031 |
| §19.7 | Determinism: the same recorded match runs on Windows, macOS and Linux, | A-CI.003, A-CI.014, A-CI.015, A-CI.016, A-CI.017, A-CI.018, A-CI.019, A-CI.020 |
| §19.7 | No standard library: `crates/sim` and `crates/protocol` compile for `aarch64-unknown-none`, a | A-CI.021 |
| §19.7 | Any code that needs the standard library fails this build on | A-CI.021 |
| §19.7 | The automated build also starts the Godot project with no window | A-CI.028, A-CI.029 |

## 4. State

This file stores no value.

## 5. Rules

### A-CI.001

A change is a commit that becomes the newest commit of the branch `main` of the repository. For every change the automated build makes one run. The run evaluates every check that A-CI.002 lists on the files of that commit, and it reads no file of another commit. Commits that reach the branch together and are not the newest commit are no changes, and no run is made for them.

Origin: GDD §19.7

### A-CI.002

The checks of a run are the checks that these rules state: A-CI.004, A-CI.009, A-CI.010, A-CI.011, A-CI.012, A-CI.013, A-CI.014, A-CI.015, A-CI.016, A-CI.018, A-CI.020, A-CI.021, A-CI.022, A-CI.023, A-CI.024, A-CI.025, A-CI.026, A-CI.027, A-CI.028, A-CI.029, A-CI.030. Every check is evaluated in every run, also when another check of the same run has failed. A check that needs a program, a library, a record or a file that the run did not produce, because a build or another check failed, fails. The run fails if at least one check fails, and it passes if no check fails. The result of a run is one of the two words "passed" and "failed"; the automated build shows it for the commit of the run, together with the identifier of every rule whose check failed, in ascending order of the identifiers.

Origin: GDD §19.7

### A-CI.003

A run uses three machines: one whose operating system is Windows, one whose operating system is macOS and one whose operating system is Linux. A check whose statement names no machine is evaluated on the Linux machine. Each machine holds the files of the commit of the run, the Rust compiler of the version that the repository pins and, where a check starts Godot, the Godot of the version that the repository pins. Each machine builds from the source text every program and every library that it runs; no machine receives a program or a library that another machine built.

Origin: GDD §19.7

### A-CI.004

In every run the Linux machine builds the five Rust parts of the repository, each for its own processor and operating system: the library `crates/sim`, the library `crates/protocol`, the program `crates/server`, the library `crates/godot-bridge` and the library `crates/sim-ffi`. It builds them with the parameter file of the run (A-CI.005). The check fails if the build of at least one part fails and produces no program or library. A build fails in the cases that the Rust compiler reports as errors and in the cases that these rules state: F-FIX.009, F-FIX.021, F-FIX.022, F-TICK.010, F-TICK.023, F-TICK.024, F-TICK.035, F-STATE.002, F-STATE.004, F-STATE.005, F-STATE.006, F-STATE.015, F-STATE.017, F-SNAP.008. The two failures that F-STATE.003 and F-STATE.008 state for the source text of the simulation are the checks of A-CI.024 and A-CI.023; in a run they fail those checks and not this one.

Origin: GDD §19.3

### A-CI.005

The parameter file of a run is chosen once, before the first build of the run. The automated build counts the entries of `params.toml` that are marked `value_missing` and that the statement of at least one implemented rule (A-CI.012) cites with a parameter reference. If the count is 0, the parameter file of the run is `params.toml`. If the count is above 0, the parameter file of the run is the test parameter file in which no entry is named, as the section "Tests" of `F1-numbers-time-jobs.md` defines it, and the run shows the count and the identifiers of the counted entries beside its result. The choice fails no check: a counted entry to which that test parameter file gives no value fails the build by F-FIX.022, and with it the check of A-CI.004.

Origin: GDD §19.3

### A-CI.006

A test in code that proves a case of a rule file makes a test build of the library `crates/sim` if the line `Start:` of the case names a test parameter file, a probe, a probe value, a probe command, a probe event or a row of a table "State" with another mark. The test build is made by the build steps of A-CI.004 with four differences and no other: the test parameter file of the case stands in place of the parameter file of the run; the probes of the case are added to the rules of the program, each in the step of the tick that the case names; the probe values, probe commands and probe events of the case exist in the program; and each row that the case states is read in place of the row of the same name of the rule files. A case that names no parameter file is built with the test parameter file in which no entry is named. The programs and libraries that A-CI.004, A-CI.016, A-CI.021 and A-CI.030 build hold no probe, no probe value, no probe command and no probe event.

Origin: GDD §19.3

### A-CI.007

A test build (A-CI.006) that fails and produces no program fails no check by itself. The test that made the test build receives the failure as a result, counts it as the case states (as a build failure, or as no program built), and compares the count with the expected number of the case. The test reports a failure, which A-CI.009 reads, only if the count differs from the expected number.

Origin: GDD §19.3

### A-CI.008

Where a case of a rule file states the source text of a probe, the test of the case evaluates the checks of A-CI.022, A-CI.023 and A-CI.024 on the source text of the simulation (A-CI.022) together with the source text of the probe, before it makes the test build. If at least one of the three checks fails for this text, the test build fails and produces no program, and A-CI.007 holds for it. The checks A-CI.022, A-CI.023 and A-CI.024 of the run itself read no source text of a probe.

Origin: GDD §19.3

### A-CI.009

In every run the Linux machine runs every test in code that the five Rust parts of A-CI.004 hold, each test once. The check fails if at least one test reports a failure, or if at least one of the five parts could not be built for its tests.

Origin: GDD §19.7

### A-CI.010

A rule line is a comment line of the Rust source text of the five parts of A-CI.004, or of the GDScript source text of the Godot project, in which the text `Rule:` follows the comment sign of the language and one space. The check reads every rule line. It fails if at least one rule line does not have the form that `spec/README.md` states under the heading "The comment that carries a rule identifier", or names an identifier that is not the identifier of an active rule of a rule file of the commit.

Origin: GDD §19.7

### A-CI.011

The check fails if at least one test function of the five Rust parts of A-CI.004 has no rule line (A-CI.010) in the comment block that stands directly above it, with no empty line between the block and the function.

Origin: GDD §19.7

### A-CI.012

A rule is implemented if at least one function of the five Rust parts of A-CI.004 or of the Godot project that is no test function has, in the comment block directly above it, a rule line (A-CI.010) that names the identifier of the rule. The check fails if at least one implemented rule is named by no rule line of a test function.

Origin: GDD §19.7

### A-CI.013

The check reads every test case of every rule file of the commit. A case needs a test in code if at least one of its lines `Expected:` has the source `GDD` and every rule that its line `Rules:` names is implemented (A-CI.012). The check fails if, for at least one case that needs a test in code, no test function has, directly below its rule line, the comment line that names the case by its number and by the name of its rule file, in the form that `spec/README.md` states under the heading "The comment that carries a rule identifier".

Origin: GDD §19.7

### A-CI.014

The build match is the one recorded match that the repository holds for the checks of A-CI.016 and A-CI.030. It holds three things: the values from which match setup makes the start of a match, which `F3-parameters-match-setup.md` lists; a list of commands of a match recording, each with its stamp, its player number and its arrival number (F-TICK.007); and a tick count, which is a whole number. A program computes the build match in this way: match setup makes the start with the parameter file of the run (A-CI.005); the server then receives every command of the list, in the order of the list, before the first tick is computed; the server then computes ticks, with the rewinds that the commands order (F-SNAP.009), and stops at the first moment at which a tick that is not a replayed tick has ended, the rewind that follows it has ended, and `sim.tick` equals the tick count. A command whose stamp is above the tick count is received, is never applied and fails nothing. The check fails if the tick count is below the snapshot interval in ticks (F-SNAP.004), or if the server rejects at least one command of the list (F-TICK.007).

Origin: GDD §19.7

### A-CI.015

A kind of command is covered if the list of commands of the build match (A-CI.014) holds at least one command of that kind. A kind of command needs covering if the section "Commands and events" of a rule file of the commit lists it and every rule that its line `Rejected by:` names is implemented (A-CI.012). The check fails if at least one kind of command that needs covering is not covered.

Origin: GDD §19.7

### A-CI.016

In every run, each of the three machines of A-CI.003 builds the program `crates/server` for its own processor and operating system with the parameter file of the run (A-CI.005), and that program computes the build match (A-CI.014) with no rendering and with the thread count that the program chooses on that machine. The program writes one record (A-CI.017) at the end of match setup, and one record directly after `step_snapshot` of every tick that it computes has ended, replayed ticks included, before F-SNAP.009 reads `snapshot.rewind_pending`. The records of one machine form a list in the order in which they were written. The check fails if the build fails on at least one machine, or if the program of at least one machine ends before it has stopped as A-CI.014 states.

Origin: GDD §19.7

### A-CI.017

A record holds the value of `sim.tick` at the moment at which it is written, which is its tick number, and every state entry (F-SNAP.001) of the world state at that moment: the state entries of the reversible state and the state entries of the ledger. Each state entry stands in the record with its name, its owner and its value. The state entries stand in ascending order of their keys (F-SNAP.023).

Origin: GDD §19.7

### A-CI.018

The check compares the three lists of records that A-CI.016 produced. It fails if the three lists do not hold the same count of records, or if at least at one position two of the three records of that position differ. Two records differ in each of three cases: their tick numbers differ; one of them holds a state entry, identified by its name and its owner, that the other lacks; or the two values of one state entry are not equal as F-SNAP.024 states.

Origin: GDD §19.7

### A-CI.019

When a comparison of three lists of records (A-CI.018, A-CI.020) finds a difference, the run shows the first difference beside its result. If two records differ at a position that all three lists hold, the first difference is: the lowest such position, counted from 1; the tick number that the record of each machine has at that position; and, where the tick numbers are the same, the state entry with the lowest key (F-SNAP.023) among the state entries that are not the same on all three machines at that position, with its name, its owner and its value on each of the three machines. For a machine whose record lacks that state entry, the word "absent" stands in place of the value. For a state entry that is a list, the lowest position of the list at which the entries of two machines differ or at which one machine has no entry, with the entry of each machine, stands in place of the value; for an ordered map, the lowest key at which they differ or which one machine lacks, with the entry of each machine. If no two records differ at a position that all three lists hold, the first difference is the count of records of each machine.

Origin: GDD §19.7

### A-CI.020

A test in code that proves a case of a rule file whose line `Action:` names the machines of the determinism test is run once on each of the three machines of A-CI.003, each machine with its own test build (A-CI.006). On each machine the test writes the records that A-CI.016 states, for the match setup and the ticks that the case computes. The three lists are compared as A-CI.018 states, and a difference is shown as A-CI.019 states. The count that the case expects is the count of positions at which two of the three records differ, to which 1 is added if the lists do not hold the same count of records. The check fails if, for at least one such case, this count differs from the expected number of the case.

Origin: GDD §19.7

### A-CI.021

In every run the Linux machine builds the library `crates/sim` and the library `crates/protocol`, each together with every library that it depends on, for the target `aarch64-unknown-none`, with the parameter file of the run (A-CI.005). The check fails if at least one of the two builds fails.

Origin: GDD §19.7

### A-CI.022

The source text of the simulation is every file of Rust source text that the compiler reads when it builds the library `crates/sim` for a program, or for the tests that these files themselves hold, together with every file of Rust source text that the build of that library generates. A test program that stands in a file of its own and uses the library from outside is not part of it. A token is one of the units into which the Rust compiler divides source text; the text inside a comment and the text inside a string are not read by the checks that read tokens. The check fails if at least one token of the source text of the simulation is one of the type names `f16`, `f32`, `f64` and `f128`, or is a floating-point literal: a number that is written with a decimal point, with an exponent, or with one of these four names as its ending.

Origin: GDD §19.4

### A-CI.023

The list of rejected collection types holds three names: `HashMap`, `HashSet` and `HashTable`. The check fails if at least one token (A-CI.022) of the source text of the simulation is an identifier that equals one of the three names or ends with one of them. This is the check of the build that F-STATE.008 names.

Origin: GDD §19.4

### A-CI.024

The check fails if the source text of the simulation (A-CI.022) holds at least one of these: (a) an item `static` that is declared with the word `mut`; (b) an item `static` whose type holds a type name that starts with `Atomic` or is one of `Cell`, `RefCell`, `UnsafeCell`, `OnceCell`, `LazyCell`, `Mutex`, `RwLock`, `OnceLock` and `LazyLock`; (c) a use of the macro `thread_local` or of the macro `lazy_static`. The check reads an item `static` inside a function as it reads one outside every function, because both live as long as the program. An item `static` that falls under none of (a) to (c) holds a value that never changes, and the check does not fail for it. This is the check of the build that F-STATE.003 names for a changeable value that lives as long as the program.

Origin: GDD §19.4

### A-CI.025

In every run the Linux machine runs every test in code of the tool `tools/spec-index`. The check fails if at least one test reports a failure, or if the tool could not be built for its tests.

Origin: docs/decisions/2026-12-09-plan-revised.md

### A-CI.026

In every run the Linux machine runs the tool `tools/spec-index` on the directory `spec` of the commit, with no network and with a program `python3` of the version that `spec/README.md` states for calculation scripts. The tool runs the calculation script of every rule file that has one and compares its output with the expected numbers of the file, as `spec/README.md` states under the heading "How expected numbers are computed"; a script that fails and a number that differs are errors of the tool. The check fails if the tool ends with an exit code other than 0.

Origin: docs/decisions/2026-12-09-plan-revised.md

### A-CI.027

When the tool of A-CI.026 has ended with the exit code 0, the check compares the file `spec/index.md` that the tool wrote with the file `spec/index.md` of the commit, byte by byte. The check fails if the two files differ.

Origin: docs/decisions/2026-12-09-plan-revised.md

### A-CI.028

In every run the Linux machine starts the Godot project `godot/` with no window, and the project runs the scripted match. The scripted match is a match that the in-process server of the library `crates/godot-bridge` computes from one file of the repository, which holds what a build match holds (A-CI.014): the values for match setup, a list of commands and a tick count. A script of the Godot project gives the commands to the bridge and ends the Godot process with the exit code 0 when the in-process server has computed the tick count. The check fails if the tick count of the file is below 1, if Godot does not load the library `crates/godot-bridge`, or if the Godot process ends with an exit code other than 0. A script of the Godot project ends the process with an exit code other than 0 if the in-process server rejects a command of the list.

Origin: GDD §19.7

### A-CI.029

During the scripted match of A-CI.028, a script of the Godot project counts the views that the bridge hands to the scripts of the Godot project. The check fails if the count is below 1 at the moment at which the Godot process ends.

Origin: GDD §19.7

### A-CI.030

In every run the Linux machine builds the program `crates/server` with the compiler settings of the programs that players receive and with the parameter file of the run (A-CI.005), and that program computes the build match (A-CI.014) with no rendering and with the thread count that the program chooses. A test program outside the simulation reads a clock of the operating system that never goes backwards, in whole nanoseconds, at the moment before `step_commands` of each tick that is not a replayed tick starts and at the moment after `step_snapshot` of each such tick has ended. A window is a row of consecutive ticks that are not replayed ticks, in the order in which the server computes them, whose count is the count of ticks that F-TICK.030 states. The real time of a window is the reading after its last tick minus the reading before its first tick, so that the real time of a rewind that the server carries out between two ticks of the window is part of it. The windows of the check are all windows that lie completely within the ticks of the build match, one starting at each tick. The check fails if the real time of at least one window is above the real time that F-TICK.030 allows for a window. The two real times are compared exactly: the allowed real time is converted exactly to nanoseconds and is not rounded.

Origin: GDD §19.4

### A-CI.031

A check that has not ended when the real time since the start of the run is above param:build.run.time_max fails, and the run then ends. The real time is counted in whole seconds that have fully passed. The limit in seconds is the exact decimal text of the parameter, which is in minutes, multiplied exactly by sixty; it is not rounded. The run reads the parameter from the file `params.toml` of the commit, also when the parameter file of the run (A-CI.005) is a test parameter file. If the entry has no value, or a value that is not above 0, the run evaluates no check and fails.

Origin: GDD §19.7

## 6. Parameters

- param:build.run.time_max

## 7. Commands and events

This file has no command and no event.

## 8. Interactions

| Rule | Kind | Other rule | State value |
|---|---|---|---|
| A-CI.014 | reads | F-TICK.001 | `sim.tick` |
| A-CI.017 | reads | F-TICK.001 | `sim.tick` |
| A-CI.017 | reads | F-TICK.024 | `random.state` |
| A-CI.017 | reads | F-TICK.006 | `command.arrival_count` |
| A-CI.017 | reads | F-TICK.005 | `command.stored` |
| A-CI.017 | reads | F-STATE.010 | `state.next_identifier` |
| A-CI.017 | reads | F-SNAP.006 | `snapshot.stored` |
| A-CI.017 | reads | F-SNAP.009 | `snapshot.rewind_pending` |
| A-CI.017 | reads | F-SNAP.009 | `snapshot.rewind_target` |
| A-CI.017 | reads | F-SNAP.014 | `snapshot.replaying` |
| A-CI.017 | reads | F-SNAP.018 | `snapshot.rewinds` |
| A-CI.017 | reads | F-SNAP.019 | `snapshot.discarded_commands` |

## 9. Tests

A probe, a test parameter file and a test build are those that the sections "Tests" of `F1-numbers-time-jobs.md` and of `F2-state-snapshots.md` define. The probe values, the probe commands, the start of a case and the base match are those of `F2-state-snapshots.md`.

**A test repository.** A test repository is a copy of the files of a commit in which the files that the case names have the content that the case states, and every other file is as in the commit. A test of this file gives the program that evaluates a check a test repository in place of the commit. In a test repository "the simulation holds" a line means: one file of the source text of the simulation (A-CI.022) holds the line in addition.

**What a test counts.** A name that ends with `_failures` is 1 if the named check or the run fails, and 0 if it does not. run_failures is the value for the run (A-CI.002). checks_evaluated is the count of checks that the run evaluated. A test of A-CI.018 and A-CI.019 gives the comparison three lists of records that the case states, in the order Windows, macOS, Linux, in place of the lists of three machines. A test of A-CI.030 and of A-CI.031 gives the check the clock readings that the case states in place of a clock.

**The small record.** In a test build with the start of a case of `F2-state-snapshots.md` (2 players, no cell, no thing, no probe collection), the world state holds 14 state entries. Their names in ascending order of their keys are: `command.arrival_count` of the player 0, `command.arrival_count` of the player 1, `command.stored`, `probe.ledger_value`, `probe.value`, `random.state`, `sim.tick`, `snapshot.discarded_commands`, `snapshot.replaying`, `snapshot.rewind_pending`, `snapshot.rewind_target`, `snapshot.rewinds`, `snapshot.stored`, `state.next_identifier`. The position of a name among the names of the state registry is counted from 0 (F-SNAP.023): `command.arrival_count` 0, `command.stored` 1, `probe.ledger_value` 2, `probe.value` 3, `random.state` 4, `sim.tick` 5.

### Case 1: one run for each change

- Rules: A-CI.001
- Start: a test repository whose branch `main` receives three commits one after another, each alone; then two commits together, of which the second is the newest. In the first of the three commits, a rule file holds one rule identifier twice; the second of the three commits removes the duplicate
- Action: the automated build makes its runs. runs_for_three_changes is the count of runs for the three commits; runs_for_two_commits_together is the count of runs for the two commits; first_run_failures and second_run_failures are the results of the runs of the first and of the second of the three commits
- Expected: runs_for_three_changes = 3; computed A1.py
- Expected: runs_for_two_commits_together = 1; computed A1.py
- Expected: first_run_failures = 1; computed A1.py
- Expected: second_run_failures = 0; computed A1.py

### Case 2: a run in which no check fails

- Rules: A-CI.002
- Start: a test repository in which no check fails
- Action: one run
- Expected: checks_evaluated = 21; computed A1.py
- Expected: checks_failed = 0; computed A1.py
- Expected: run_failures = 0; computed A1.py

### Case 3: one check fails, and the other checks are evaluated

- Rules: A-CI.002
- Start: the test repository of case 2, in which the committed file `spec/index.md` lacks its last line
- Action: one run. rules_shown is the count of rule identifiers that the run shows beside its result
- Expected: checks_evaluated = 21; computed A1.py
- Expected: checks_failed = 1; computed A1.py
- Expected: rules_shown = 1; computed A1.py
- Expected: run_failures = 1; computed A1.py

### Case 4: a check that needs a library that was not built

- Rules: A-CI.002, A-CI.004
- Start: the test repository of case 2, in which a file of `crates/godot-bridge` holds a line that the Rust compiler reports as an error. No other part uses this library
- Action: one run. Four checks fail: the check of A-CI.004 because a part does not build, the check of A-CI.009 because a part could not be built for its tests, and the checks of A-CI.028 and A-CI.029 because they need the library
- Expected: build_check_failures = 1; computed A1.py
- Expected: checks_evaluated = 21; computed A1.py
- Expected: checks_failed = 4; computed A1.py
- Expected: run_failures = 1; computed A1.py

### Case 5: a check that ends one second below the time limit

- Rules: A-CI.031
- Start: the test repository of case 2. The clock readings: the last check ends 1 second before the limit of `build.run.time_max` has passed since the start of the run
- Action: one run. time_limit_seconds is the limit in seconds; end_second is the count of whole seconds after which the last check ends
- Expected: time_limit_seconds = 3600 s; computed A1.py
- Expected: end_second = 3599 s; computed A1.py
- Expected: run_failures = 0; computed A1.py

### Case 6: a check that ends at the time limit

- Rules: A-CI.031
- Start: the start of case 5; the last check ends when exactly the limit has passed
- Action: one run
- Expected: end_second = 3600 s; computed A1.py
- Expected: run_failures = 0; computed A1.py

### Case 7: a check that has not ended one second above the time limit

- Rules: A-CI.031
- Start: the start of case 5; the last check, which is the check of A-CI.030, would end 2 seconds after the limit has passed
- Action: one run. second_of_failure is the count of whole seconds at which the check fails and the run ends
- Expected: second_of_failure = 3601 s; computed A1.py
- Expected: checks_failed = 1; computed A1.py
- Expected: run_failures = 1; computed A1.py

### Case 8: the three machines of a run

- Rules: A-CI.003
- Start: a test repository in which no check fails
- Action: one run. machines is the count of machines that the run uses. machines_that_ran_the_tests is the count of machines on which the check of A-CI.009 was evaluated, and tests_on_linux is 1 if the Linux machine is among them. server_builds is the count of machines that built the program `crates/server` for the check of A-CI.016. programs_received is the count of programs and libraries that a machine ran and did not build itself
- Expected: machines = 3; computed A1.py
- Expected: machines_that_ran_the_tests = 1; computed A1.py
- Expected: tests_on_linux = 1; computed A1.py
- Expected: server_builds = 3; computed A1.py
- Expected: programs_received = 0; computed A1.py

### Case 9: the five parts are built

- Rules: A-CI.004
- Start: a test repository in which no check fails. Second start: a file of `crates/sim-ffi`, which no other part uses, holds a line that the Rust compiler reports as an error
- Action: one run with each start. parts_built is the count of parts that the first run built
- Expected: parts_built = 5; computed A1.py
- Expected: build_check_failures = 0; computed A1.py
- Expected: build_check_failures_with_error = 1; computed A1.py

### Case 10: a build failure that a rule of another file states

- Rules: A-CI.004
- Start: a test repository in which no entry of `params.toml` is marked `value_missing`, F-TICK.035 is implemented, and the entry `sim.job.region_size` has the value 0
- Action: one run. The build fails by F-TICK.035
- Expected: build_check_failures = 1; computed A1.py
- Expected: run_failures = 1; computed A1.py

### Case 11: the parameter file of a run when every cited entry has a value

- Rules: A-CI.005
- Start: a test repository in which F-FIX.001 and F-TICK.001 are implemented and no other rule is. `params.toml` is as it is: it holds entries that are marked `value_missing`, and the two implemented rules cite none of them
- Action: one run. entries_counted is the count of A-CI.005. uses_params_toml is 1 if the parameter file of the run is `params.toml`
- Expected: entries_counted = 0; computed A1.py
- Expected: uses_params_toml = 1; computed A1.py
- Expected: build_check_failures = 0; computed A1.py

### Case 12: the parameter file of a run when an implemented rule cites an entry without a value

- Rules: A-CI.005
- Start: the test repository of case 11, in which F-TICK.027 and F-TICK.029 are implemented too. `sim.slow_update.interval` and `soil.slide.tick_count_max` are marked `value_missing` in `params.toml`
- Action: one run. interval_in_program is the value of `sim.slow_update.interval` that the built program holds
- Expected: entries_counted = 2; computed A1.py
- Expected: uses_params_toml = 0; computed A1.py
- Expected: interval_in_program = 4 ticks; computed A1.py
- Expected: build_check_failures = 0; computed A1.py

### Case 13: an entry without a value to which the test parameter file gives none

- Rules: A-CI.005, A-CI.004
- Start: the test repository of case 11, in which F-JOBS.001 is implemented too and the entry `sim.job.region_size` of `params.toml` is marked `value_missing`
- Action: one run. The test parameter file in which no entry is named gives `sim.job.region_size` no value, so the build fails by F-FIX.022
- Expected: entries_counted = 1; computed A1.py
- Expected: uses_params_toml = 0; computed A1.py
- Expected: build_check_failures = 1; computed A1.py

### Case 14: a test build has the parameter file and the probes of its case

- Rules: A-CI.006
- Start: a test repository in which no entry of `params.toml` is marked `value_missing`. A test of a case that names the small test parameter file of `F2-state-snapshots.md` and one probe in `step_work` that adds 1 to `probe.value` in every tick. A second test of a case that names no parameter file
- Action: the first test computes 5 ticks in its test build; the run builds its programs. interval_in_test_build and interval_in_run are the snapshot interval in ticks in the test build and in the program `crates/server` of the run. update_interval_in_second_test is the value of `sim.slow_update.interval` in the test build of the second test. probes_in_run is the count of probes, probe values, probe commands and probe events that the programs and libraries of the run hold
- Expected: interval_in_test_build = 10 ticks; computed A1.py
- Expected: interval_in_run = 200 ticks; computed A1.py
- Expected: probe.value = 5; computed A1.py
- Expected: update_interval_in_second_test = 4 ticks; computed A1.py
- Expected: probes_in_run = 0; computed A1.py

### Case 15: a test build that fails is a result of its test

- Rules: A-CI.007
- Start: a test repository in which no check fails. A test of a case that expects build_failures = 1 and whose test build fails by F-FIX.022. Second start: the same test build, and the case expects build_failures = 0
- Action: one run with each start. tests_that_report_a_failure is the count of tests that report a failure in the first run
- Expected: tests_that_report_a_failure = 0; computed A1.py
- Expected: test_check_failures = 0; computed A1.py
- Expected: build_check_failures = 0; computed A1.py
- Expected: test_check_failures_with_other_expectation = 1; computed A1.py

### Case 16: the source text of a probe is checked in its test and not in the run

- Rules: A-CI.008
- Start: a test repository in which no check fails. Three tests, each of a case that states the source text of one probe: the first names the type `HashMap`, the second the type `f64`, the third holds the line `static mut COUNT: i64 = 0;`
- Action: each test makes its test build; one run. programs_built is the count of programs that the three test builds produce. The three checks of the run read no source text of a probe
- Expected: programs_built = 0; computed A1.py
- Expected: float_check_failures = 0; computed A1.py
- Expected: collection_check_failures = 0; computed A1.py
- Expected: static_check_failures = 0; computed A1.py

### Case 17: a test that reports a failure

- Rules: A-CI.009
- Start: a test repository in which no check fails. Second start: one test of `crates/protocol` reports a failure. Third start: a test file of `crates/server` holds a line that the Rust compiler reports as an error, so that the part cannot be built for its tests
- Action: one run with each start. parts_tested is the count of parts whose tests the first run ran
- Expected: parts_tested = 5; computed A1.py
- Expected: test_check_failures = 0; computed A1.py
- Expected: test_check_failures_with_failing_test = 1; computed A1.py
- Expected: test_check_failures_without_build = 1; computed A1.py

### Case 18: the form of a rule line

- Rules: A-CI.010
- Start: a test repository in which no check fails and in which one rule file holds a withdrawn rule. One comment line is added above a function of `crates/sim`, a different line in each of six runs: `/// Rule: F-FIX.001, F-FIX.002`; `/// Rule: F-FIX.001 and F-FIX.002`; `/// Rule: ` followed by an identifier of the system `F-FIX` whose number no rule has; `/// Rule: ` followed by the identifier of the withdrawn rule; `/// Rule: F-FIX.001,F-FIX.002`, with no space after the comma; `/// See the rule ` followed by the identifier that no rule has. A seventh run adds `# Rule: ` followed by the identifier that no rule has above a function of a script of the Godot project
- Action: one run with each line
- Expected: rule_line_failures_with_two_rules = 0; computed A1.py
- Expected: rule_line_failures_with_other_words = 1; computed A1.py
- Expected: rule_line_failures_with_unknown_rule = 1; computed A1.py
- Expected: rule_line_failures_with_withdrawn_rule = 1; computed A1.py
- Expected: rule_line_failures_without_space = 1; computed A1.py
- Expected: rule_line_failures_with_citation = 0; computed A1.py
- Expected: rule_line_failures_in_script = 1; computed A1.py

### Case 19: a test function without a rule line

- Rules: A-CI.011
- Start: a test repository in which no check fails. Second start: the rule line of one test function of `crates/sim` is removed. Third start: an empty line is added between the comment block and that test function
- Action: one run with each start
- Expected: test_line_failures = 0; computed A1.py
- Expected: test_line_failures_without_line = 1; computed A1.py
- Expected: test_line_failures_with_empty_line = 1; computed A1.py

### Case 20: an implemented rule without a test

- Rules: A-CI.012
- Start: a test repository in which a function of `crates/sim` that is no test function has the rule line `/// Rule: F-FIX.004` and a test function has the rule line `// Rule: F-FIX.004`. Second start: the rule line of the test function names F-FIX.001 in place of F-FIX.004, and F-FIX.001 is implemented and has a test of its own. Third start: the second start, and the rule line of the function that is no test function is removed
- Action: one run with each start. implemented is 1 if F-FIX.004 is implemented in the first start, and implemented_without_line is the same for the third start
- Expected: implemented = 1; computed A1.py
- Expected: rule_test_failures = 0; computed A1.py
- Expected: rule_test_failures_without_test = 1; computed A1.py
- Expected: implemented_without_line = 0; computed A1.py
- Expected: rule_test_failures_not_implemented = 0; computed A1.py

### Case 21: a number of the GDD needs a test in code

- Rules: A-CI.013
- Start: a test repository in which F-TICK.003 and F-TICK.032 are implemented. Case 71 of `F1-numbers-time-jobs.md` names these two rules and holds one line `Expected:` with the source `GDD`. A test function has the rule line `// Rule: F-TICK.003, F-TICK.032` and directly below it the line `// Case 71 of F1-numbers-time-jobs.md.`. Second start: the line that names the case is removed. Third start: the second start, and F-TICK.032 is not implemented. Fourth start: the first start, and the line names the case 70
- Action: one run with each start. In the second start, case 35 of that file, whose rules are implemented and whose lines `Expected:` all have the source `computed`, has no test in code either
- Expected: case_test_failures = 0; computed A1.py
- Expected: case_test_failures_without_line = 1; computed A1.py
- Expected: case_test_failures_not_implemented = 0; computed A1.py
- Expected: case_test_failures_with_other_number = 1; computed A1.py

### Case 22: a build match one tick below the snapshot interval

- Rules: A-CI.014
- Start: a test repository in which no entry of `params.toml` is marked `value_missing`; the build match has no command and the tick count 199
- Action: one run. interval_ticks is the snapshot interval in ticks
- Expected: interval_ticks = 200 ticks; computed A1.py
- Expected: tick_count = 199 ticks; computed A1.py
- Expected: build_match_failures = 1; computed A1.py

### Case 23: a build match of the snapshot interval

- Rules: A-CI.014
- Start: the start of case 22; the tick count is 200
- Action: one run. ticks_computed is the value of `sim.tick` at which the program of the Linux machine stops
- Expected: tick_count = 200 ticks; computed A1.py
- Expected: build_match_failures = 0; computed A1.py
- Expected: ticks_computed = 200 ticks; computed A1.py

### Case 24: a build match one tick above the snapshot interval

- Rules: A-CI.014
- Start: the start of case 22; the tick count is 201
- Action: one run
- Expected: tick_count = 201 ticks; computed A1.py
- Expected: build_match_failures = 0; computed A1.py
- Expected: ticks_computed = 201 ticks; computed A1.py

### Case 25: a build match with a command that the server rejects

- Rules: A-CI.014
- Start: the start of case 23; the list of commands holds one command with the stamp 0, which F-TICK.007 rejects, because the server receives it while `sim.tick` is 0. Second start: the stamp is 1
- Action: one run with each start
- Expected: build_match_failures = 1; computed A1.py
- Expected: build_match_failures_with_stamp_1 = 0; computed A1.py

### Case 26: a kind of command that the build match lacks

- Rules: A-CI.015
- Start: a test repository with one more rule file, whose section "Commands and events" lists the two commands `test_order` and `test_plan`, each with one rule in its line `Rejected by:`. The rule of `test_order` is implemented and the rule of `test_plan` is not. The build match holds no command of either kind. Second start: the build match holds one command of the kind `test_order`
- Action: one run with each start. kinds_that_need_covering is the count in the first start
- Expected: kinds_that_need_covering = 1; computed A1.py
- Expected: command_kind_failures = 1; computed A1.py
- Expected: command_kind_failures_with_command = 0; computed A1.py

### Case 27: the records of a build match

- Rules: A-CI.016
- Start: the test repository of case 23, with a build match of 200 ticks and no command
- Action: one run. records_on_windows, records_on_macos and records_on_linux are the counts of records that the three machines wrote. first_tick_number and last_tick_number are the tick numbers of the first and of the last record of the Linux machine
- Expected: records_on_windows = 201; computed A1.py
- Expected: records_on_macos = 201; computed A1.py
- Expected: records_on_linux = 201; computed A1.py
- Expected: first_tick_number = 0; computed A1.py
- Expected: last_tick_number = 200; computed A1.py
- Expected: determinism_run_failures = 0; computed A1.py

### Case 28: a machine whose program ends early

- Rules: A-CI.016, A-CI.002
- Start: the start of case 27; the program of the macOS machine ends after the tick 150, so that it wrote 151 records
- Action: one run. The check of A-CI.016 fails, and the check of A-CI.018 fails because the lists do not hold the same count of records
- Expected: determinism_run_failures = 1; computed A1.py
- Expected: comparison_failures = 1; computed A1.py
- Expected: checks_failed = 2; computed A1.py

### Case 29: records are written for replayed ticks

- Rules: A-CI.016, A-CI.020
- Start: the base match of `F2-state-snapshots.md` as a test build, in a case whose line `Action:` names the machines of the determinism test. The server computes the ticks 1 to 27; the rewind that the command of the tick 27 orders restores the snapshot of the tick 10 and replays the ticks 11 to 17
- Action: the test runs on each of the three machines until the rewind has ended. records is the count of records of each machine: one of match setup, one for each of the ticks 1 to 27, and one for each replayed tick. tick_number_of_record_29 is the tick number of the record at the position 29, counted from 1, which is the first record of a replayed tick. differing_positions is the count that A-CI.020 compares with the expected number of the case
- Expected: records = 35; computed A1.py
- Expected: tick_number_of_record_29 = 11; computed A1.py
- Expected: differing_positions = 0; computed A1.py

### Case 30: what a record holds

- Rules: A-CI.017
- Start: the start of a case of `F2-state-snapshots.md` as a test build, as "The small record" states it
- Action: the program writes the record of the end of match setup. state_entries is the count of state entries of the record; reversible_entries and ledger_entries are the counts for the two parts. position_of_sim_tick and position_of_next_identifier are the positions of `sim.tick` and of `state.next_identifier` in the record, counted from 1. first_owner_player is the player number of the owner of the first state entry
- Expected: state_entries = 14; computed A1.py
- Expected: reversible_entries = 4; computed A1.py
- Expected: ledger_entries = 10; computed A1.py
- Expected: position_of_sim_tick = 7; computed A1.py
- Expected: position_of_next_identifier = 14; computed A1.py
- Expected: first_owner_player = 0; computed A1.py
- Expected: tick_number = 0; computed A1.py

### Case 31: three equal lists of records

- Rules: A-CI.018
- Start: three lists of 6 small records with the tick numbers 0 to 5. In the record of the tick number n, `probe.value` is 10 times n and `random.state` is 100 plus n, on every machine; `sim.tick` is n; every other state entry has its starting value
- Action: the comparison
- Expected: comparison_failures = 0; computed A1.py

### Case 32: one machine differs in one value

- Rules: A-CI.018
- Start: the lists of case 31; on the Linux machine, `probe.value` of the record of the tick number 3 is 31. The Windows machine and the macOS machine agree
- Action: the comparison. differing_positions is the count of positions at which two of the three records differ
- Expected: comparison_failures = 1; computed A1.py
- Expected: differing_positions = 1; computed A1.py

### Case 33: a state entry that one machine lacks, and a tick number that differs

- Rules: A-CI.018
- Start: the lists of case 31. First start: the record of the tick number 2 of the macOS machine lacks `probe.ledger_value`. Second start: the record at the position 5 of the Windows machine has the tick number 3 in place of 4, and its state entries are those of the other two machines at that position
- Action: the comparison with each start
- Expected: comparison_failures_with_absent_entry = 1; computed A1.py
- Expected: comparison_failures_with_other_tick_number = 1; computed A1.py

### Case 34: lists of different length

- Rules: A-CI.018, A-CI.019
- Start: the lists of case 31; the list of the macOS machine lacks its last record
- Action: the comparison. No two records differ at a position that all three lists hold, so the first difference is the three counts of records
- Expected: comparison_failures = 1; computed A1.py
- Expected: shown_records_on_windows = 6; computed A1.py
- Expected: shown_records_on_macos = 5; computed A1.py
- Expected: shown_records_on_linux = 6; computed A1.py

### Case 35: the first difference of three lists

- Rules: A-CI.019
- Start: the lists of case 31, with these changes on the macOS machine: in the record of the tick number 3, `random.state` is 999 and `probe.value` is 31; in the record of the tick number 4, `probe.value` is 41. On the Linux machine, `random.state` of the record of the tick number 5 is 0
- Action: the comparison. shown_position is the position of the first difference, counted from 1; shown_tick_number is the tick number of the three records of that position; shown_name_position is the position of the name of the shown state entry among the names of the state registry, counted from 0; the three shown values follow
- Expected: shown_position = 4; computed A1.py
- Expected: shown_tick_number = 3; computed A1.py
- Expected: shown_name_position = 3; computed A1.py
- Expected: shown_value_on_windows = 30; computed A1.py
- Expected: shown_value_on_macos = 31; computed A1.py
- Expected: shown_value_on_linux = 30; computed A1.py

### Case 36: the first difference in a list, in an ordered map, and for an absent state entry

- Rules: A-CI.019
- Start: the lists of case 31 in a test build that names `probe.list` and `probe.map`. First start: in the record of the tick number 2, `probe.list` holds the entries 7, 8, 9, 4 on the Windows machine and on the Linux machine, and 7, 8, 5 on the macOS machine. Second start: in the record of the tick number 2, `probe.map` holds the keys 2, 5 and 9 with the entries 20, 50 and 90 on the Windows machine and on the macOS machine, and the keys 2 and 9 with the entries 20 and 91 on the Linux machine. Third start: the record of the tick number 2 of the macOS machine lacks `probe.ledger_value`
- Action: the comparison with each start. shown_list_position is the position in `probe.list`, counted from 1, that the run shows, with the entry of each machine. shown_map_key is the key of `probe.map` that the run shows; shown_map_entry_absent_on_linux is 1 if the run shows that the Linux machine has no entry at that key. absent_shown_for_macos is 1 if the word "absent" stands for the macOS machine
- Expected: shown_list_position = 3; computed A1.py
- Expected: shown_list_entry_on_windows = 9; computed A1.py
- Expected: shown_list_entry_on_macos = 5; computed A1.py
- Expected: shown_map_key = 5; computed A1.py
- Expected: shown_map_entry_on_windows = 50; computed A1.py
- Expected: shown_map_entry_absent_on_linux = 1; computed A1.py
- Expected: absent_shown_for_macos = 1; computed A1.py

### Case 37: a case of a rule file that runs on the three machines

- Rules: A-CI.020
- Start: case 72 of `F1-numbers-time-jobs.md`, which computes 100 ticks and expects state_differences = 0. Second start: the same case with one more probe in `step_work`, which from the tick 40 on adds to `probe.value` a number that the test gives it: 1 on the Windows machine and on the macOS machine, 2 on the Linux machine
- Action: one run with each start. machines_that_ran_the_test is the count of machines on which the test of the case ran. records is the count of records of each machine. differing_positions is the count of A-CI.020 in the second start
- Expected: machines_that_ran_the_test = 3; computed A1.py
- Expected: records = 101; computed A1.py
- Expected: determinism_case_failures = 0; computed A1.py
- Expected: differing_positions = 61; computed A1.py
- Expected: determinism_case_failures_with_probe = 1; computed A1.py

### Case 38: the build without the standard library

- Rules: A-CI.021
- Start: a test repository in which no check fails. Second start: the simulation holds the line `use std::time::Instant;`. Third start: `crates/protocol` depends on one more library, which needs the standard library. Fourth start: `crates/server` holds the line `use std::time::Instant;`
- Action: one run with each start. target_builds is the count of builds for the target `aarch64-unknown-none` that the first run made
- Expected: target_builds = 2; computed A1.py
- Expected: no_std_failures = 0; computed A1.py
- Expected: no_std_failures_with_clock = 1; computed A1.py
- Expected: no_std_failures_with_dependency = 1; computed A1.py
- Expected: no_std_failures_in_server = 0; computed A1.py

### Case 39: floating-point types and literals in the simulation

- Rules: A-CI.022
- Start: a test repository in which no check fails. In each of ten runs the simulation holds one line: `let a: f32 = x;`; `let a = 1.5;`; `let a = 2e3;`; `let a = 1f64;`; `// a value of the type f64`; `let a = "1.5";`; `let f32_bits = 15;`; `for i in 1..5 {}`; `let a: f64 = x;` inside a test function of a file of the library; `let a: f64 = x;` in a file of `crates/server` and not in the simulation
- Action: one run with each line
- Expected: float_check_failures_with_type = 1; computed A1.py
- Expected: float_check_failures_with_decimal_point = 1; computed A1.py
- Expected: float_check_failures_with_exponent = 1; computed A1.py
- Expected: float_check_failures_with_ending = 1; computed A1.py
- Expected: float_check_failures_in_comment = 0; computed A1.py
- Expected: float_check_failures_in_string = 0; computed A1.py
- Expected: float_check_failures_with_longer_name = 0; computed A1.py
- Expected: float_check_failures_with_range = 0; computed A1.py
- Expected: float_check_failures_in_test_of_library = 1; computed A1.py
- Expected: float_check_failures_in_server = 0; computed A1.py

### Case 40: rejected collection types in the simulation

- Rules: A-CI.023
- Start: a test repository in which no check fails. In each of seven runs the simulation holds one line: `let m: HashMap<i64, i64> = make();`; `let m: FxHashMap<i64, i64> = make();`; `let s: HashSet<i64> = make();`; `let t: HashTable<i64> = make();`; `let m: BTreeMap<i64, i64> = make();`; `// a HashMap would not keep its order`; `let hash_map_count = 0;`. An eighth run holds the first line in a file of `crates/server`
- Action: one run with each line
- Expected: collection_check_failures_with_hash_map = 1; computed A1.py
- Expected: collection_check_failures_with_longer_name = 1; computed A1.py
- Expected: collection_check_failures_with_hash_set = 1; computed A1.py
- Expected: collection_check_failures_with_hash_table = 1; computed A1.py
- Expected: collection_check_failures_with_ordered_map = 0; computed A1.py
- Expected: collection_check_failures_in_comment = 0; computed A1.py
- Expected: collection_check_failures_with_other_name = 0; computed A1.py
- Expected: collection_check_failures_in_server = 0; computed A1.py

### Case 41: changeable values that live as long as the program

- Rules: A-CI.024
- Start: a test repository in which no check fails. In each of seven runs the simulation holds one item: `static mut COUNT: i64 = 0;` outside every function; the same item inside a function; `static COUNT: AtomicI64 = AtomicI64::new(0);`; `static LOCK: Mutex<i64> = Mutex::new(0);`; `thread_local! { static COUNT: i64 = 0; }`; `static TABLE: [i64; 4] = [1, 2, 4, 8];`; `const LIMIT: i64 = 8;`
- Action: one run with each item
- Expected: static_check_failures_with_mut = 1; computed A1.py
- Expected: static_check_failures_inside_function = 1; computed A1.py
- Expected: static_check_failures_with_atomic = 1; computed A1.py
- Expected: static_check_failures_with_mutex = 1; computed A1.py
- Expected: static_check_failures_with_thread_local = 1; computed A1.py
- Expected: static_check_failures_with_table = 0; computed A1.py
- Expected: static_check_failures_with_constant = 0; computed A1.py

### Case 42: the tests of the tool

- Rules: A-CI.025
- Start: a test repository in which no check fails. Second start: the value of the entry `tower.range.base` of `params.toml` is 7, so that the test of the tool that compares `params.toml` with GDD §23 reports a failure
- Action: one run with each start
- Expected: tool_test_failures = 0; computed A1.py
- Expected: tool_test_failures_with_changed_value = 1; computed A1.py

### Case 43: the tool on the specification

- Rules: A-CI.026
- Start: a test repository in which no check fails. Second start: a rule file holds one rule identifier twice. Third start: the calculation script of a rule file ends with the exit code 1
- Action: one run with each start
- Expected: tool_failures = 0; computed A1.py
- Expected: tool_failures_with_duplicate = 1; computed A1.py
- Expected: tool_failures_with_script = 1; computed A1.py

### Case 44: the committed index

- Rules: A-CI.027, A-CI.002
- Start: a test repository in which no check fails. Second start: the committed file `spec/index.md` lacks its last line. Third start: the second start of case 43, in which the tool writes no file
- Action: one run with each start. In the third start the check of A-CI.027 needs a file that the run did not produce
- Expected: index_failures = 0; computed A1.py
- Expected: index_failures_with_old_index = 1; computed A1.py
- Expected: index_failures_without_tool_output = 1; computed A1.py

### Case 45: the Godot project starts and loads the bridge

- Rules: A-CI.028
- Start: a test repository in which no check fails; the scripted match has the tick count 20 and no command. Second start: the file of the Godot project that names the library `crates/godot-bridge` names a file that does not exist. Third start: the script of the scripted match ends the Godot process with the exit code 3
- Action: one run with each start. ticks_of_scripted_match is the count of ticks that the in-process server has computed when the process ends in the first start
- Expected: ticks_of_scripted_match = 20 ticks; computed A1.py
- Expected: godot_start_failures = 0; computed A1.py
- Expected: godot_start_failures_without_library = 1; computed A1.py
- Expected: godot_start_failures_with_exit_code = 1; computed A1.py

### Case 46: no view reaches Godot

- Rules: A-CI.029
- Start: the first start of case 45, with a bridge that hands no view to the scripts
- Action: one run
- Expected: views_counted = 0; computed A1.py
- Expected: view_failures = 1; computed A1.py

### Case 47: one view reaches Godot

- Rules: A-CI.029
- Start: the first start of case 45, with a bridge that hands exactly one view to the scripts
- Action: one run
- Expected: views_counted = 1; computed A1.py
- Expected: view_failures = 0; computed A1.py

### Case 48: two views reach Godot

- Rules: A-CI.029
- Start: the first start of case 45, with a bridge that hands exactly two views to the scripts
- Action: one run
- Expected: views_counted = 2; computed A1.py
- Expected: view_failures = 0; computed A1.py

### Case 49: the slowest window one nanosecond below the limit

- Rules: A-CI.030
- Start: a test repository in which no entry of `params.toml` is marked `value_missing`; a build match of 400 ticks without a command. The clock readings: every tick takes 1000000 nanoseconds, and no time passes between two ticks, except that the tick 250 takes 300999999 nanoseconds
- Action: the check. window_ticks is the count of ticks of a window; windows is the count of windows of the check; limit_nanoseconds is the real time that F-TICK.030 allows for a window; slowest_window_nanoseconds is the longest real time of a window
- Expected: window_ticks = 200 ticks; computed A1.py
- Expected: windows = 201; computed A1.py
- Expected: limit_nanoseconds = 500000000; computed A1.py
- Expected: slowest_window_nanoseconds = 499999999; computed A1.py
- Expected: speed_failures = 0; computed A1.py

### Case 50: the slowest window at the limit

- Rules: A-CI.030
- Start: the start of case 49; the tick 250 takes 301000000 nanoseconds
- Action: the check. limit_seconds is the limit of a window in seconds
- Expected: limit_seconds = 0.5 s; GDD §19.4
- Expected: slowest_window_nanoseconds = 500000000; computed A1.py
- Expected: speed_failures = 0; computed A1.py

### Case 51: the slowest window one nanosecond above the limit

- Rules: A-CI.030
- Start: the start of case 49; the tick 250 takes 301000001 nanoseconds
- Action: the check
- Expected: slowest_window_nanoseconds = 500000001; computed A1.py
- Expected: speed_failures = 1; computed A1.py

### Case 52: time between two ticks, and a slow tick at the end of the match

- Rules: A-CI.030
- Start: the start of case 49, in which every tick takes 1000000 nanoseconds. First start: 400000000 nanoseconds pass between the reading after the tick 250 and the reading before the tick 251, as the real time of a rewind between the two ticks does. Second start: no time passes between two ticks, and the tick 400 takes 301000001 nanoseconds. Third start: a build match of 200 ticks, in which every tick takes 1000000 nanoseconds
- Action: the check with each start. windows_of_short_match is the count of windows in the third start
- Expected: slowest_window_nanoseconds_with_gap = 600000000; computed A1.py
- Expected: speed_failures_with_gap = 1; computed A1.py
- Expected: speed_failures_with_slow_last_tick = 1; computed A1.py
- Expected: windows_of_short_match = 1; computed A1.py
- Expected: speed_failures_of_short_match = 0; computed A1.py

### Case 53: a time limit that is not above 0, and a time limit below one minute

- Rules: A-CI.031
- Start: the test repository of case 2. First start: the entry `build.run.time_max` of `params.toml` has the value 0. Second start: the entry is marked `value_missing`. Third start: the entry has the value 0.5, and the last check ends when exactly the limit has passed
- Action: one run with each start. half_minute_limit_seconds is the limit in seconds in the third start
- Expected: checks_evaluated_with_zero = 0; computed A1.py
- Expected: run_failures_with_zero = 1; computed A1.py
- Expected: checks_evaluated_without_value = 0; computed A1.py
- Expected: run_failures_without_value = 1; computed A1.py
- Expected: half_minute_limit_seconds = 30 s; computed A1.py
- Expected: checks_evaluated_with_half_minute = 21; computed A1.py
- Expected: run_failures_with_half_minute = 0; computed A1.py

## 10. Questions for the owner

This file has no question.

## 11. Choices of the specification

| Choice | Rule | Why a player cannot see or use the difference |
|---|---|---|
| A change is the newest commit that reaches the branch `main`; commits that reach it together with a newer one have no run of their own | A-CI.001 | A player receives a program only from a commit that a release names, and that commit is the newest commit of its push or is checked when the release is made. The choice changes only how many runs are made |
| Every check is evaluated also after another check has failed, and a check that lacks what a failed build did not produce fails | A-CI.002 | The result of the run is "failed" in both readings. The choice changes only how many failed checks a session sees at once |
| A check that names no machine runs on the Linux machine; every machine builds what it runs | A-CI.003, A-CI.009, A-CI.021, A-CI.028, A-CI.030 | §19.7 requires three operating systems for the determinism check only. A rule that gives another state on Windows or macOS fails the check of A-CI.018. A program that one machine built for another would hide a difference between the compilers of two machines, which the determinism check exists to find |
| The build fails in the cases that the rules of the other files state, and this file lists those rules | A-CI.004 | A failed build never reaches a player |
| While an implemented rule cites an entry without a value, the run builds with the test parameter file in which no entry is named, and shows the count | A-CI.005 | A program that players receive is built from a commit in which every cited entry has a value, because F-FIX.022 fails its build otherwise. The choice lets the checks run while the owner has not answered the questions on the update interval and on the count of soil slides; the values 4 and 500 are those of the recommended options of Q-F1-002 and Q-F1-003 |
| A test build is made by the build steps of the run with the parameter file, the probes and the rows of its case, and its failure is a result of the test | A-CI.006, A-CI.007, A-CI.008 | A probe exists in no program that a player receives (A-CI.006). The choice decides only how a test in code is given what its case states |
| A test cites the rule identifier, and the rule cites the section of the GDD. §19.7 writes that a test cites the section | A-CI.010, A-CI.011, A-CI.012 | The comment of a test is no part of a program. Through the line `Origin:` of the rule, each test still leads to the section whose number it proves |
| The check for a test in code covers the cases with a number of the GDD whose rules are all implemented | A-CI.013 | §19.7 requires a test for every number that the GDD states as a result. A case with computed numbers only is proved through A-CI.012, which requires a test for each implemented rule. Neither reading changes a program |
| One recorded match, the build match, serves the determinism check and the speed test. Its tick count is at least one snapshot interval, and it holds each kind of command whose rules are implemented | A-CI.014, A-CI.015, A-CI.030 | The build match is a file of the repository that no player receives. A longer or richer match makes the two checks find more defects and changes no rule of the game. The speed at the largest scale of a match is measured by the tasks of `PLAN.md` that measure performance, not by this check |
| Each machine runs with the thread count that its program chooses | A-CI.016, A-CI.030 | F-JOBS.005 states that the state is the same for every thread count, so the choice changes no state; different counts on the three machines make the determinism check also compare thread counts |
| A record is written at the end of match setup and after every tick, replayed ticks included, and holds both parts of the world state in the order of the keys | A-CI.016, A-CI.017 | §19.7 requires the state at every tick. F-TICK.031 states equality for every bit of every state value, and the ledger holds state values. The order of a record changes only which difference is shown first |
| Records are compared position by position; the first difference shown is the state entry with the lowest key at the lowest position | A-CI.018, A-CI.019 | The check fails for every difference in each reading. The choice decides only which of several differences a session reads first |
| A case of a rule file that names the machines of the determinism test is run on the three machines with the same comparison | A-CI.020 | The case is a test; no player receives a test build |
| The source text of the simulation holds the files of the library and the tests inside them, and the generated files; comments and strings are not read | A-CI.022, A-CI.023, A-CI.024 | A comment and a string compute nothing. A test inside the library is compiled with the rules and can be called by them, so it is checked with them; a test program in a file of its own embeds the library as the server does and needs threads and a clock |
| The names that the three checks of the source text reject: four type names and the literals of floating-point numbers; three names of collections that find an entry by a number computed from its key, also at the end of a longer name; items `static` that can change, and two macros | A-CI.022, A-CI.023, A-CI.024 | A rejected name stops a build and reaches no player. A name that the lists lack and that makes two machines differ is found by the check of A-CI.018 |
| An item `static` inside a function is rejected like one outside every function | A-CI.024 | In Rust both live as long as the program, so both keep a value outside the world state, which a rewind would not restore (F-STATE.003). No player sees a rejected build |
| The Godot project runs on the Linux machine; the check requires at least one view | A-CI.028, A-CI.029 | §19.7 states the purpose of the check: the bridge loads and views reach Godot. How many views a match sends is a rule of `N1-protocol-server-bridge.md`; a player sees the views of a real match, not of the scripted match |
| The speed test reads a clock that never goes backwards, in nanoseconds, before and after each tick; a window includes the time between its ticks; only complete windows are measured | A-CI.030 | The speed requirement is about the time of computing, which a player notices only as the delay of a rewind (F-TICK.030). The readings and the windows decide how that time is measured on the machine of the build, not how fast the game is |
| A run ends when its time limit has passed, and a check that has not ended fails; a run whose time limit has no value above 0 fails | A-CI.031 | A run without an end shows no result, which is the same for a player as a failed run: no program is released from the commit |

## 12. Change history

- Version 1, 2026-12-09: first version, task `PP1-03a`.
