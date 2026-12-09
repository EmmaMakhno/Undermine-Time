# F2 World state, snapshots and replay

## 1. Header

- Systems: `F-STATE`, `F-SNAP`
- GDD sections: §15.2, §15.3, §15.6, §19.4, §19.5
- Needs: F1-numbers-time-jobs.md
- Status: draft
- Version: 1

## 2. Function

The server holds the whole world of a match as one world state with two parts. The reversible state is everything that a rewind sets back: terrain, water, buildings, units, resources, what each player has seen, and the state of the random generator. The ledger is what a rewind does not set back, such as the crystals that were spent and the rewind seconds that each player has used. During a match the server saves a snapshot of the reversible state at fixed intervals and keeps every command of the players. When a player rewinds, the server restores the last snapshot before the chosen moment and applies the kept commands again up to that moment, so that every player sees the world exactly as it was then. A player sees none of the storing: the player sees that the world after a rewind is the earlier world, and that what was paid for the rewind stays paid.

## 3. Coverage of the GDD

| GDD section | Sentence | Stated by |
|---|---|---|
| §15.2 | Rewind affects the shared world, not only the player initiating it. | F-SNAP.011, F-SNAP.016 |
| §15.2 | Reversible world state includes: | Explanation: introduces the list of 23 items that follows; F-STATE.004 states the list |
| §15.2 | Tower construction and destruction. | F-STATE.004 |
| §15.2 | Wall construction and destruction. | F-STATE.004 |
| §15.2 | Excavation. | F-STATE.004 |
| §15.2 | Soil deposition and rubble records. | F-STATE.004 |
| §15.2 | Building damage. | F-STATE.004 |
| §15.2 | Structural collapse. | F-STATE.004 |
| §15.2 | Unit positions. | F-STATE.004 |
| §15.2 | Unit hit points. | F-STATE.004 |
| §15.2 | Worker assignments. | F-STATE.004 |
| §15.2 | Ordinary resource inventories. | F-STATE.004 |
| §15.2 | Spy identities and conversions. | F-STATE.004 |
| §15.2 | Water movement and flooding. | F-STATE.004 |
| §15.2 | Channel states. | F-STATE.004 |
| §15.2 | Sluice gate states and held water. | F-STATE.004 |
| §15.2 | Gate open or closed states. | F-STATE.004 |
| §15.2 | Ladder positions and stacks, climbing units, and structure hit points. | F-STATE.004 |
| §15.2 | Units in the middle of merging, and mutants with their path | F-STATE.004 |
| §15.2 | City centers, time towers, zones of control, and elimination countdowns | F-STATE.004 |
| §15.2 | Trade carriers, their loads, and players' price factors (§8.8). | F-STATE.004 |
| §15.2 | Building conversion. | F-STATE.004 |
| §15.2 | Glider positions and flight states. | F-STATE.004 |
| §15.2 | Glider building. | F-STATE.004 |
| §15.2 | Other reversible simulation changes. | F-STATE.004 |
| §15.2 | Each player's map state (the black, fog, and visible states | F-STATE.004, F-SNAP.016 |
| §15.2 | Players keep only what they remember themselves. | Explanation: follows from F-STATE.004 and F-SNAP.011; no state value holds what a person remembers |
| §15.2 | Every player must see the same restored world. | F-SNAP.011, F-SNAP.016 |
| §15.3 | Time Crystal expenditure is recorded outside the reversible world state, | F-STATE.001, F-STATE.005 |
| §15.3 | Otherwise, rewinding could restore the crystals used to initiate the | Explanation: gives the reason for F-STATE.005 and F-SNAP.017 |
| §15.3 | The crystal expenditure ledger must persist across rewinds within the | F-SNAP.015, F-SNAP.017 |
| §15.3 | Crystals a mutant eats (§10.10) count as spent, except that | Other file: `T1-crystals-rewind.md` states what a rewind does to the crystals that a mutant ate |
| §15.6 | The server resolves every rewind by restoring a snapshot and | F-SNAP.009, F-SNAP.011, F-SNAP.014 |
| §15.6 | Clients never restore their own world state. | Other file: `N2-player-views.md` states that a client holds views and no world state |
| §15.6 | Every system's state must be part of the reversible state | F-STATE.002, F-STATE.003 |
| §19.4 | The simulation advances in fixed steps called ticks, 20 per second | Other file: `F1-numbers-time-jobs.md` states the ticks as F-TICK.001, F-TICK.002 and F-TICK.035 |
| §19.4 | Every timer, speed and rate in this document converts to whole | Other file: `F1-numbers-time-jobs.md` states the conversions as F-TICK.003, F-TICK.004 and F-TICK.032 |
| §19.4 | Godot draws at the display's frame rate and places each object | Other file: `V3-units-buildings-look.md` states how a unit is drawn between two ticks |
| §19.4 | The same starting state and the same commands always produce the | Other file: `F1-numbers-time-jobs.md` states determinism as F-TICK.031 |
| §19.4 | Determinism is required for three things: a rewind restores a snapshot | Explanation: gives the reason for F-TICK.031; F-SNAP.016 states what a rewind needs from it |
| §19.4 | The simulation achieves determinism with four rules: | Explanation: introduces the list of four items that follows |
| §19.4 | No floating-point numbers in the rules. | Other file: `F1-numbers-time-jobs.md` states it as F-FIX.001 |
| §19.4 | Floating-point results can differ between processors and compiler settings. | Explanation: gives the reason for F-FIX.001 |
| §19.4 | The simulation uses fixed-point numbers: integers that count fixed fractions | Other file: `F1-numbers-time-jobs.md` states the fixed-point numbers as F-FIX.001 to F-FIX.010 and F-FIX.018 to F-FIX.022 |
| §19.4 | Functions such as the exponentials in tower cost (§4.2), market prices | Other file: `F1-numbers-time-jobs.md` states the routines as F-FIX.011 to F-FIX.017 |
| §19.4 | Godot converts positions to floating point only for drawing, and applies | Other file: `V2-terrain-water-drawing.md` states the ratio of level height to cell width in drawing |
| §19.4 | Ordered collections only. | F-STATE.007, F-STATE.008 |
| §19.4 | The rules iterate over lists and ordered maps, never over hash | F-STATE.007, F-STATE.008, F-STATE.009, F-STATE.010, F-STATE.011, F-STATE.012, F-STATE.013 |
| §19.4 | Commands are stamped with a tick. | Other file: `F1-numbers-time-jobs.md` states the stamp as F-TICK.005, F-TICK.007 and F-TICK.033 |
| §19.4 | The server applies each command at the start of its tick, | Other file: `F1-numbers-time-jobs.md` states the order as F-TICK.008 and F-TICK.010 |
| §19.4 | Simultaneous rewind requests (§15.4) follow from this rule. | Other file: `T1-crystals-rewind.md` states how rewind requests of one tick resolve |
| §19.4 | Parallel jobs write separate data. | Other file: `F1-numbers-time-jobs.md` states it as F-JOBS.003 |
| §19.4 | A job — for example the water flow of one map region | Other file: `F1-numbers-time-jobs.md` states the jobs as F-JOBS.001, F-JOBS.002, F-JOBS.003, F-JOBS.006 and F-JOBS.007 |
| §19.4 | The results merge in a fixed order. | Other file: `F1-numbers-time-jobs.md` states the merge as F-JOBS.004 |
| §19.4 | The outcome is therefore the same with 1 thread or 16, | Other file: `F1-numbers-time-jobs.md` states it as F-JOBS.005 |
| §19.4 | The server must step the simulation at least 20 times faster | Other file: `F1-numbers-time-jobs.md` states the speed requirement as F-TICK.030 |
| §19.4 | A rewind replays up to 10 s of recorded game time | F-SNAP.004, F-SNAP.011, F-SNAP.014 |
| §19.4 | Water flow and terrain settling may update every few ticks instead | Other file: `F1-numbers-time-jobs.md` states the update ticks as F-TICK.027 and F-TICK.028 |
| §19.4 | The interval is set by measurement in Phase 4 (§20). | Other file: `F1-numbers-time-jobs.md` records the question of the interval |
| §19.4 | Soil sliding (§6.3) processes at most a fixed number of slides | Other file: `F1-numbers-time-jobs.md` states the limit as F-TICK.029 |
| §19.4 | The number is set by measurement (§21); the owner's answer of | Other file: `F1-numbers-time-jobs.md` records the question of the number |
| §19.5 | The world state is split into two parts: | F-STATE.001 |
| §19.5 | Reversible state: everything §15.2 lists, including each player's map state | F-STATE.004 |
| §19.5 | Ledger: what a rewind must not undo — the crystal expenditure | F-STATE.005 |
| §19.5 | The ledger is stored apart from the reversible state and only | F-STATE.001, F-SNAP.015, F-SNAP.017 |
| §19.5 | The server keeps every command the players gave, stamped with its | F-SNAP.013 |
| §19.5 | It saves a snapshot of the reversible state every 10 s | F-SNAP.001, F-SNAP.004, F-SNAP.005, F-SNAP.006, F-SNAP.007, F-SNAP.008 |
| §19.5 | Each snapshot stores only what changed since the previous one. | F-SNAP.002, F-SNAP.003 |
| §19.5 | To rewind to tick \(t\), the server restores the last snapshot | F-SNAP.009, F-SNAP.010, F-SNAP.011, F-SNAP.014, F-SNAP.016, F-SNAP.018 |
| §19.5 | Commands after \(t\) are discarded, because the players act again | F-SNAP.012, F-SNAP.013 |
| §19.5 | One rewind goes back at most 10 minutes from the moment | F-SNAP.007, F-SNAP.008, F-SNAP.010 |
| §19.5 | A rewind replays at most 10 s of game time, at | F-SNAP.004, F-SNAP.011, F-SNAP.014 |
| §19.5 | Consequence: rewind needs no separate undo code in each system. | Explanation: follows from F-SNAP.011 and F-SNAP.014, which restore and replay without a rule of another file |
| §19.5 | Every system is rewindable as long as its state is part | F-STATE.002, F-STATE.003, F-STATE.006, F-SNAP.016 |

## 4. State

| Name | Type | Unit | Range | Start | Kind |
|---|---|---|---|---|---|
| `state.next_identifier` | whole number (F-FIX.001), one for the match | none | 1 to the largest whole number | 1 | reversible |
| `snapshot.stored` | list of snapshots in ascending order of their tick numbers; the first is a full snapshot (F-SNAP.001) and every other a difference snapshot (F-SNAP.002) | none | 1 snapshot or more | the list with the one full snapshot of the tick number 0, set by F-SNAP.005 | ledger |
| `snapshot.rewind_pending` | true or false | none | true or false | false | ledger |
| `snapshot.rewind_target` | whole number (F-FIX.001): the tick number to which the pending rewind goes | ticks | the smallest whole number to the largest whole number | 0 | ledger |
| `snapshot.replaying` | true or false | none | true or false | false | ledger |
| `snapshot.rewinds` | list of pairs of whole numbers, in the order in which the rewinds were carried out: the value of `sim.tick` before the rewind, and the tick number to which the rewind went (F-SNAP.018) | ticks | 0 pairs or more | the empty list | ledger |
| `snapshot.discarded_commands` | list of commands, each with its stamp, its player number, its arrival number and a rewind number, in the order in which F-SNAP.013 added them | none | 0 commands or more | the empty list | ledger |

## 5. Rules

### F-STATE.001

Every state value belongs to exactly one of two parts of the world state. The reversible state holds every state value that has the mark "reversible" in the section "State" of the rule file that lists the value. The ledger holds every state value that has the mark "ledger" there. The server stores the two parts apart: a snapshot holds no value of the ledger (F-SNAP.001, F-SNAP.002), and the restoring of a snapshot changes no value of the ledger (F-SNAP.011).

Origin: GDD §19.5

### F-STATE.002

The program holds a state registry: one entry for each value that the simulation keeps from one tick to the next, with the name of the value and its part, which is the reversible state or the ledger. The build fails and produces no program if an entry of the state registry has a name that no section "State" of a rule file lists, or a part that differs from the mark that the section "State" gives that name.

Origin: GDD §15.6

### F-STATE.003

The simulation keeps a value from one tick to the next only as a state value that has an entry in the state registry (F-STATE.002). The build fails and produces no program if a rule keeps a value that outlives the evaluation of the rule in another place.

Origin: GDD §15.6

### F-STATE.004

The reversible state holds every stored value of the kinds (a) to (z), and the rule file that is named after a kind lists the state values of that kind. (a) Tower construction and destruction, `S2-towers.md`. (b) Wall construction and destruction, `S3-walls.md`. (c) Excavation, `X1-digging-tunnels.md`. (d) Soil deposition and rubble records, `W4-soil.md` and `W1-terrain.md`. (e) Building damage, `S4-structure-damage.md`. (f) Structural collapse, `W6-structural-support.md`. (g) Unit positions, `U2-movement.md`. (h) Unit hit points, `U1-units.md`. (i) Worker assignments, `U3-workers-unit-behaviour.md`. (j) Ordinary resource inventories, `E1-resources.md`. (k) Spy identities and conversions, `Y1-spies-detection.md` and `Y3-conversion.md`. (l) Water movement and flooding, `W2-water.md` and `W5-flooding-sluices-pumps.md`. (m) Channel states, `W3-channels.md`. (n) Sluice gate states and held water, `W5-flooding-sluices-pumps.md`. (o) Gate open or closed states, the rule file of the system `S-GATE`. (p) Ladder positions and stacks, climbing units and structure hit points, `U7-siege-brutes.md` and `S4-structure-damage.md`. (q) Units in the middle of merging, `U6-intelligence-field-merging.md`, and mutants with their path state, `U8-mutants-healing.md`. (r) City centers, time towers, zones of control and elimination countdowns, `S5-zone-victory.md`. (s) Trade carriers, their loads and the price factors of the players, `E5-market.md`. (t) Building conversion, `Y3-conversion.md`. (u) Glider positions and flight states, `G1-gliders-anti-air.md`. (v) Glider building, `G1-gliders-anti-air.md`. (w) The map state of each player, `U5-sight-fog.md`, and the intelligence count of each player, `U6-intelligence-field-merging.md`. (x) `sim.tick` and `random.state`, which `F1-numbers-time-jobs.md` lists. (y) `state.next_identifier`. (z) Every other state value that F-STATE.005 does not place in the ledger.

Origin: GDD §15.2

### F-STATE.005

The ledger holds the state values of the kinds (a) to (g). (a) The crystal expenditure ledger, `T1-crystals-rewind.md`. (b) The rewind seconds that each player has used, `T1-crystals-rewind.md`. (c) The pauses that each player has used, `F3-parameters-match-setup.md`. (d) The match clock, `T2-time-worms.md`. (e) The time-worm window, `T2-time-worms.md`. (f) `command.stored` and `command.arrival_count`, which `F1-numbers-time-jobs.md` lists. (g) The state values of this file whose names start with `snapshot.`: `snapshot.stored`, `snapshot.rewind_pending`, `snapshot.rewind_target`, `snapshot.replaying`, `snapshot.rewinds` and `snapshot.discarded_commands`.

Origin: GDD §19.5
Question: Q-GEN-037

### F-STATE.006

A rule that is evaluated in a step of a tick and that changes a value of the reversible state reads no value of the ledger. One reading is excepted: F-TICK.008 and the rules of a command (F-TICK.010) read, in `command.stored`, the commands that are applied in the tick. A rule that changes values of the ledger only is allowed to read values of both parts. The build fails and produces no program if a rule changes a value of the reversible state and reads a value of the ledger other than a command that is applied in the tick.

Origin: GDD §19.5

### F-STATE.007

The world state holds every collection as a list or as an ordered map. A list keeps its entries in the order in which they were added, and a rule that walks a list goes from its first entry to its last. An ordered map holds one entry for each key, and a rule that walks an ordered map goes through the entries in ascending order of their keys. A key is a whole number, or a row of whole numbers of one fixed length; two rows are compared by their first numbers, and where these are equal by the next numbers in turn.

Origin: GDD §19.4

### F-STATE.008

The simulation holds no hash map, and no other collection in which the order of walking depends on anything but the entries and the order in which they were added. The build fails and produces no program if the simulation holds a hash map.

Origin: GDD §19.4

### F-STATE.009

A cell is identified by its column number and its row number, the whole numbers that F-JOBS.002 states. A state value that exists once for each cell is held in ascending row number and, within one row, in ascending column number. A rule that acts on several cells in one evaluation and whose statement states no other order acts on them in this order. For the jobs of a parallel rule, F-JOBS.003 and F-JOBS.004 state the order.

Origin: GDD §19.4

### F-STATE.010

When a rule creates a thing, in a step of a tick or in match setup, the thing receives the value of `state.next_identifier` as its identifier, and `state.next_identifier` then rises by 1. A rule that creates several things in one evaluation creates them one after another, in the order that its statement states. If `state.next_identifier` equals the largest whole number, the thing is not created and no state value changes. A job of a parallel rule creates no thing (F-JOBS.003); a parallel rule creates a thing only when it applies a report (F-JOBS.007).

Origin: GDD §19.4

### F-STATE.011

The things of one kind are held in an ordered map whose key is the identifier (F-STATE.007). A rule that acts on several things in one evaluation and whose statement states no other order acts on them in ascending order of their identifiers. A rule that acts on several players in one evaluation and whose statement states no other order acts on them in ascending order of their player numbers.

Origin: GDD §19.4

### F-STATE.012

When a rule removes a thing, every state entry (F-SNAP.001) whose owner is the thing leaves the reversible state, and `state.next_identifier` does not change. A state value of another owner that holds the identifier of the removed thing keeps its value.

Origin: GDD §19.4

### F-STATE.013

A rule that reads a state value which holds an identifier finds the thing that has this identifier, if the reversible state holds a state entry whose owner is that thing. If the reversible state holds no such state entry, the rule finds no thing.

Origin: GDD §19.4

### F-SNAP.001

A state entry is one state value of one owner. The owner is what the value exists once for: the match, one player, one cell, one thing, or another owner that the rule file of the value names. A state value that is a collection is one state entry as a whole. A full snapshot holds a tick number and every state entry of the reversible state, each with its name, its owner and its value, as they are at the moment at which the snapshot is saved. A full snapshot holds no value of the ledger.

Origin: GDD §19.5

### F-SNAP.002

A difference snapshot holds a tick number and two lists. Both are formed at the moment at which the snapshot is saved, by comparing the reversible state with the state (F-SNAP.003) of the snapshot that stands last in `snapshot.stored` at that moment. (a) The first list holds every state entry of the reversible state that the compared state lacks, and every state entry of the reversible state whose value differs in at least one bit from its value in the compared state, each with its name, its owner and its value. (b) The second list holds the name and the owner of every state entry of the compared state that the reversible state lacks. A state entry that has the same value in both states stands in neither list, also when a rule changed it between the two moments. A difference snapshot holds no value of the ledger.

Origin: GDD §19.5

### F-SNAP.003

The state of a snapshot of `snapshot.stored` is a set of state entries. The state of a full snapshot is the state entries that it holds. The state of a difference snapshot is the state of the snapshot directly before it in the list, changed in two ways: each state entry of its list (a) (F-SNAP.002) replaces the state entry of the same name and owner, or is added where the state has none; and each state entry that its list (b) names is removed.

Origin: GDD §19.5

### F-SNAP.004

The snapshot interval in ticks is param:snapshot.save.interval, converted to ticks by part (a) of F-TICK.003. The tick with the tick number n is a snapshot tick if the remainder of n divided by the snapshot interval in ticks is 0 (F-FIX.008).

Origin: GDD §19.5

### F-SNAP.005

As the last act of match setup, which `F3-parameters-match-setup.md` states, and before the first tick is computed, the server sets `snapshot.stored` to the list that holds one full snapshot (F-SNAP.001) with the tick number 0.

Origin: GDD §19.5

### F-SNAP.006

In `step_snapshot` of a snapshot tick (F-SNAP.004) that is not a replayed tick, the server adds a difference snapshot (F-SNAP.002) to the end of `snapshot.stored`. Its tick number is `sim.tick`, which in `step_snapshot` equals the tick number of the tick (F-TICK.001). In `step_snapshot` of every other tick, this rule changes no state value.

Origin: GDD §19.5

### F-SNAP.007

This rule follows F-SNAP.006 in `step_snapshot`. When F-SNAP.006 has added a snapshot, the server removes from `snapshot.stored` every snapshot for which the snapshot directly after it in the list has a tick number that is not above `sim.tick` minus the kept ticks. The kept ticks are param:snapshot.keep.window_time, converted to ticks by part (a) of F-TICK.003, multiplied by the count of players that F-TICK.008 states; the product and the difference are limited as F-FIX.018 states. Before the removal, the first snapshot that stays becomes a full snapshot that holds its state (F-SNAP.003), so that the state of every snapshot that stays is the same before and after the removal. In a tick in which F-SNAP.006 adds no snapshot, this rule changes no state value.

Origin: GDD §19.5
Question: Q-F2-002

### F-SNAP.008

The build fails and produces no program in each of two cases. (a) The snapshot interval in ticks (F-SNAP.004) is below 1. (b) param:snapshot.keep.window_time, converted to ticks by part (a) of F-TICK.003, is below param:rewind.player.allowance_time, converted to ticks in the same way.

Origin: GDD §19.5

### F-SNAP.009

Directly after `step_snapshot` of a tick that is not a replayed tick has ended, and before the server receives a waiting command (F-TICK.034), the server reads `snapshot.rewind_pending`. If it is false, no state value changes. If it is true, the server sets it to false and carries out the rewind to the tick number t, where t is the value of `snapshot.rewind_target`: it evaluates F-SNAP.010, F-SNAP.018, F-SNAP.011, F-SNAP.012, F-SNAP.013 and F-SNAP.014 in this order, each completely before the next. The server receives the waiting commands after the rewind has ended, so that F-TICK.033 stamps each of them with the restored `sim.tick` plus 1. The rewind is the restoring of a snapshot that F-TICK.022 names as a change of state outside a step. A rule of `T1-crystals-rewind.md` sets `snapshot.rewind_pending` to true and sets `snapshot.rewind_target`, in `step_commands`; no rule of this file does.

Origin: GDD §15.6

### F-SNAP.010

A rewind to the tick number t is carried out only if all of these conditions hold. (a) t is not below 0. (b) t is not above `sim.tick`. (c) `sim.tick` minus t is not above param:snapshot.keep.window_time, converted to ticks by part (a) of F-TICK.003. (d) `snapshot.stored` holds a snapshot whose tick number is not above t. If one of the conditions does not hold, the rewind ends at once: F-SNAP.018 and F-SNAP.011 to F-SNAP.014 are not evaluated, and no state value changes other than `snapshot.rewind_pending`, which F-SNAP.009 has set to false.

Origin: GDD §19.5

### F-SNAP.018

When the conditions of F-SNAP.010 hold, the server adds one pair to the end of `snapshot.rewinds`: the value that `sim.tick` has before the restoring, and t. The rewind number of the rewind is the count of pairs that `snapshot.rewinds` holds after the adding.

Origin: GDD §19.5
Question: Q-F2-001

### F-SNAP.011

The server sets the reversible state to the state (F-SNAP.003) of the last snapshot of `snapshot.stored` whose tick number is not above t: every state entry of that state receives its value, and every state entry of the reversible state that the state lacks is removed. `sim.tick` then equals the tick number of that snapshot. No value of the ledger changes.

Origin: GDD §19.5

### F-SNAP.012

After F-SNAP.011, the server removes from `snapshot.stored` every snapshot whose tick number is above t.

Origin: GDD §19.5

### F-SNAP.013

After F-SNAP.012, the server removes from `command.stored` every command whose stamp is above t. It adds each removed command, with its content, its stamp, its player number, its arrival number and the rewind number of the rewind (F-SNAP.018), to the end of `snapshot.discarded_commands`, in the order that the removed commands had in `command.stored`. The commands whose stamp is not above t stay in `command.stored` in their order. `command.arrival_count` does not change. No rule applies a command of `snapshot.discarded_commands`.

Origin: GDD §19.5
Question: Q-F2-001

### F-SNAP.014

After F-SNAP.013, the server sets `snapshot.replaying` to true and computes, one after another, the ticks with the tick numbers from `sim.tick` plus 1 to t, each with the steps of F-TICK.009; each of these ticks is a replayed tick. In `step_commands` of a replayed tick, F-TICK.008 applies the commands of `command.stored` whose stamp equals the tick number. Between two replayed ticks the server receives no command. When `sim.tick` equals t, the server sets `snapshot.replaying` to false, and the rewind has ended. If `sim.tick` equals t directly after F-SNAP.011, no tick is replayed.

Origin: GDD §19.5

### F-SNAP.015

In a replayed tick, which is a tick that is computed while `snapshot.replaying` is true, no rule changes a value of the ledger: where the statement of a rule changes a value of the ledger, that change is left out, and every other part of the rule is evaluated.

Origin: GDD §15.3

### F-SNAP.016

When a rewind to the tick number t has been carried out, `sim.tick` equals t, and the reversible state holds exactly the state entries that it held directly after `step_snapshot` of the tick with the tick number t had ended, the last time that this tick was computed before the rewind, each with the same value in every bit. For t equal to 0, this is the reversible state at the end of match setup.

Origin: GDD §19.5

### F-SNAP.017

A rewind changes these values of the ledger and no other: `snapshot.rewind_pending` (F-SNAP.009), `snapshot.rewinds` (F-SNAP.018), `snapshot.stored` (F-SNAP.012), `command.stored` and `snapshot.discarded_commands` (F-SNAP.013), and `snapshot.replaying`, which is false before the rewind and after it (F-SNAP.014). Every other value of the ledger has, after the rewind, the value that it had before the rewind.

Origin: GDD §15.3

## 6. Parameters

- param:snapshot.save.interval
- param:snapshot.keep.window_time
- param:rewind.player.allowance_time

## 7. Commands and events

This file has no command and no event.

## 8. Interactions

| Rule | Kind | Other rule | State value |
|---|---|---|---|
| F-SNAP.006 | reads | F-TICK.021 | `sim.tick` |
| F-SNAP.007 | reads | F-TICK.001 | `sim.tick` |
| F-SNAP.010 | reads | F-TICK.001 | `sim.tick` |
| F-SNAP.018 | reads | F-TICK.001 | `sim.tick` |
| F-SNAP.011 | changes | F-TICK.022 | `sim.tick` |
| F-SNAP.011 | changes | F-TICK.022 | `random.state` |
| F-SNAP.013 | changes | F-TICK.005 | `command.stored` |

## 9. Tests

A probe and a test parameter file are those that section 9 of `F1-numbers-time-jobs.md` defines. A case that names no parameter file builds the program with the test parameter file in which the case names no entry; the three entries that this file cites have the same values in it as in `params.toml`.

**The small test parameter file.** It is the test parameter file in which `snapshot.save.interval` is 0.5 s, `snapshot.keep.window_time` is 0.05 minutes and `rewind.player.allowance_time` is 0.05 minutes. The snapshot interval is then 10 ticks, and the window is 60 ticks.

**Probe values.** Three state values exist only in a test. `probe.value` is a whole number of the reversible state that exists once for the match and starts at 0. `probe.ledger_value` is a whole number of the ledger that exists once for the match and starts at 0. A probe thing is a thing with one state value, `probe.thing_value`, a whole number of the reversible state. In a test build, the state registry holds the three names with these parts, and the lists that F-STATE.002 compares hold them with the same marks.

**Probe commands.** A probe command is a command of one of three kinds, and its content is one whole number. A command of the kind `add` adds its content to `probe.value`. A command of the kind `create` creates one probe thing whose `probe.thing_value` is the content. A command of the kind `order` sets `snapshot.rewind_pending` to true and `snapshot.rewind_target` to its content; it stands in the place of the rule of `T1-crystals-rewind.md` that orders a rewind. A probe command reaches the server as a command of a match recording (F-TICK.007), with the stamp, the player number and the arrival number that the case states, or from a client where the case says so.

**The start of a case.** Unless a case states another value: the match has 2 players, `random.state` is 1234567, `state.next_identifier` is 1, the map has no cell, and no thing exists. The reversible state at the end of match setup then holds four state entries: `sim.tick`, `random.state`, `state.next_identifier` and `probe.value`.

**What a test counts.** A value that is true or false is written as 1 or 0. snapshots is the count of snapshots in `snapshot.stored`. commands_stored is the count of commands in `command.stored`, and commands_discarded the count in `snapshot.discarded_commands`. things is the count of probe things that exist. rewinds_carried_out is the count of rewinds for which F-SNAP.011 was evaluated, and it equals the count of pairs in `snapshot.rewinds`. replayed_ticks is the count of ticks that were computed while `snapshot.replaying` was true, summed over the case. A saved copy of the tick n is a copy of every state entry of the reversible state that the test makes directly after `step_snapshot` of the tick with the tick number n has ended, each time that tick is computed outside a replay; a later copy of the same tick replaces the earlier one. reversible_state_differences is the count of state entries that the saved copy or the reversible state holds and that the other lacks or holds with another value. In a case of the build, build_failures is 1 if the build fails and produces no program, and programs_built is the count of programs that the build produces.

**The base match.** Several cases start from this match. It is built with the small test parameter file. Two probes are evaluated in `step_work`, in this order: the first makes one draw below 1000 (F-TICK.025) in every tick and adds the number to `probe.value`; the second creates a probe thing with the `probe.thing_value` 30 in the tick 3 and one with 140 in the tick 14, removes the thing with the identifier 1 in the tick 18, and creates a probe thing with 220 in the tick 22. A third probe, in `step_control`, raises `probe.ledger_value` by 1 in every tick. Before the first tick, the server receives four probe commands of a match recording, in this order: stamp 25, player 0, arrival number 1, kind `add`, content 1000; stamp 12, player 1, arrival number 0, kind `add`, content 5; stamp 27, player 1, arrival number 1, kind `order`, content 17; stamp 17, player 0, arrival number 0, kind `add`, content 100. The rewind that the command of the tick 27 orders goes to the tick 17: it restores the snapshot of the tick 10 and replays the ticks 11 to 17.

### Case 1: the two parts and the state registry

- Rules: F-STATE.001, F-STATE.002
- Start: a test build whose lists hold `probe.value` with the mark "reversible" and `probe.ledger_value` with the mark "ledger". First registry: both names with these parts. Second registry: `probe.value` in the reversible state, and `probe.other_value`, a name that no list holds, in the reversible state. Third registry: `probe.value` in the ledger and `probe.ledger_value` in the ledger
- Action: the build builds the program with each registry
- Expected: build_failures = 0; computed F2.py
- Expected: build_failures_of_unlisted_name = 1; computed F2.py
- Expected: build_failures_of_other_part = 1; computed F2.py

### Case 2: a value that is kept outside the state registry

- Rules: F-STATE.003
- Start: a probe in `step_work` that counts its evaluations in a place of the program that is no state value with an entry in the state registry
- Action: the build builds the program with the probe
- Expected: programs_built = 0; computed F2.py

### Case 3: the kinds of the reversible state

- Rules: F-STATE.004, F-STATE.001
- Start: the base match. For each kind of F-STATE.004 whose rule file exists, one more probe changes one state value of that kind in the tick 20. Today these are the kinds (x), (y) and (z), which the probes of the base match change: `sim.tick`, `random.state`, `state.next_identifier`, `probe.value` and `probe.thing_value`. The test in code receives one probe for each other kind when the rule file that F-STATE.004 names for the kind exists
- Action: 27 ticks are computed, and the rewind to the tick 17 is carried out. reversible_state_differences compares the reversible state with the saved copy of the tick 17
- Expected: reversible_state_differences = 0; computed F2.py

### Case 4: the kinds of the ledger

- Rules: F-STATE.005, F-STATE.001
- Start: the base match. For each of the kinds (a) to (e) of F-STATE.005 whose rule file exists, one more probe in `step_control` changes one state value of that kind in every tick. Today no such rule file exists, and the case holds `probe.ledger_value` and `command.arrival_count`. The test in code receives one probe for each kind when the rule file that F-STATE.005 names for the kind exists
- Action: 27 ticks are computed, and the rewind to the tick 17 is carried out. ledger_differences is the count of these values of the ledger whose value directly after the rewind differs from the value directly before the rewind, which is the value after `step_snapshot` of the tick 27
- Expected: ledger_differences = 0; computed F2.py

### Case 5: a rule that reads the ledger and changes the reversible state

- Rules: F-STATE.006
- Start: three probes in `step_work`, each given to a build of its own. The first reads `probe.ledger_value` and sets `probe.value` to the value read. The second reads `probe.value` and `probe.ledger_value` and changes `probe.ledger_value` only. The third reads `probe.value` and changes `probe.value` and `probe.ledger_value`
- Action: the build builds a program with each probe. programs_built belongs to the first probe, build_failures_of_ledger_rule to the second and build_failures_of_writing_rule to the third
- Expected: programs_built = 0; computed F2.py
- Expected: build_failures_of_ledger_rule = 0; computed F2.py
- Expected: build_failures_of_writing_rule = 0; computed F2.py

### Case 6: the order of a list and of an ordered map

- Rules: F-STATE.007
- Start: a probe that adds the whole numbers 5, 2 and 9, in this order, to a list of the world state, and as keys to an ordered map of the world state
- Action: the probe walks the list and then the ordered map. Each position is the position at which the walk reaches the number, counted from 1
- Expected: list_position_of_5 = 1; computed F2.py
- Expected: list_position_of_2 = 2; computed F2.py
- Expected: list_position_of_9 = 3; computed F2.py
- Expected: map_position_of_2 = 1; computed F2.py
- Expected: map_position_of_5 = 2; computed F2.py
- Expected: map_position_of_9 = 3; computed F2.py

### Case 7: a hash map in the simulation

- Rules: F-STATE.008
- Start: a probe that holds a hash map in the world state
- Action: the build builds the program with the probe
- Expected: programs_built = 0; computed F2.py

### Case 8: the order of the cells

- Rules: F-STATE.009
- Start: a map 3 cells wide and 2 cells high, given to the simulation as the maps of case 63 of `F1-numbers-time-jobs.md` are. A probe acts on every cell of the map in one evaluation and adds the column number and the row number of the cell to a list
- Action: one tick is computed. Each position is the position of the cell in the list, counted from 1
- Expected: position_of_column_0_row_0 = 1; computed F2.py
- Expected: position_of_column_1_row_0 = 2; computed F2.py
- Expected: position_of_column_2_row_0 = 3; computed F2.py
- Expected: position_of_column_0_row_1 = 4; computed F2.py
- Expected: position_of_column_1_row_1 = 5; computed F2.py
- Expected: position_of_column_2_row_1 = 6; computed F2.py

### Case 9: identifiers in the order of creation

- Rules: F-STATE.010
- Start: two probes, given to the simulation in this order: a probe in `step_combat` that creates one probe thing with the `probe.thing_value` 1, and a probe in `step_movement` that creates two probe things in one evaluation, first one with the `probe.thing_value` 2 and then one with 3
- Action: one tick is computed
- Expected: identifier_of_thing_of_step_combat = 3; computed F2.py
- Expected: identifier_of_first_thing_of_step_movement = 1; computed F2.py
- Expected: identifier_of_second_thing_of_step_movement = 2; computed F2.py
- Expected: state.next_identifier = 4; computed F2.py

### Case 10: a thing is created one step below the largest identifier

- Rules: F-STATE.010
- Start: `state.next_identifier` = 9223372036854775806, the largest whole number minus 1. A probe in `step_work` creates one probe thing in every tick
- Action: one tick is computed; then a second tick is computed, and things_after_second_tick is the count of probe things after it
- Expected: things = 1; computed F2.py
- Expected: state.next_identifier = 9223372036854775807; computed F2.py
- Expected: identifier_of_thing = 9223372036854775806; computed F2.py
- Expected: things_after_second_tick = 1; computed F2.py

### Case 11: no thing is created at the largest identifier

- Rules: F-STATE.010
- Start: the state of case 10 with `state.next_identifier` = 9223372036854775807, the largest whole number. No case one step above exists, because a whole number holds no higher value
- Action: one tick is computed
- Expected: things = 0; computed F2.py
- Expected: state.next_identifier = 9223372036854775807; computed F2.py

### Case 12: the order in which a rule acts on things and on players

- Rules: F-STATE.011
- Start: a match of 3 players; three probe things with the identifiers 1, 2 and 3. A probe acts in one evaluation on the things that a list names, states no order, and adds the identifier of each thing to a second list. The first list names the things in this order: 3, 1, 2. A second probe acts in one evaluation on the players that a list names, states no order, and adds the player number of each player to a list of its own. Its first list names the players in this order: 2, 0, 1
- Action: one tick is computed. Each position is the position of the identifier or of the player number in the list to which the probe adds, counted from 1
- Expected: position_of_thing_1 = 1; computed F2.py
- Expected: position_of_thing_2 = 2; computed F2.py
- Expected: position_of_thing_3 = 3; computed F2.py
- Expected: position_of_player_0 = 1; computed F2.py
- Expected: position_of_player_1 = 2; computed F2.py
- Expected: position_of_player_2 = 3; computed F2.py

### Case 13: a removed thing and its identifier

- Rules: F-STATE.012, F-STATE.013
- Start: three probes in `step_work`. The first creates three probe things in the tick 1. The second removes the thing with the identifier 2 in the tick 2. The third creates one probe thing in the tick 3. A fourth probe, in `step_combat`, looks up the identifiers 2 and 3 in every tick and counts the things that it finds
- Action: 2 ticks are computed; the first four numbers are read then. A third tick is computed; the last two numbers are read then
- Expected: things = 2; computed F2.py
- Expected: things_found_with_identifier_2 = 0; computed F2.py
- Expected: things_found_with_identifier_3 = 1; computed F2.py
- Expected: state.next_identifier = 4; computed F2.py
- Expected: identifier_of_new_thing = 4; computed F2.py
- Expected: things_found_with_identifier_2_after_new_thing = 0; computed F2.py

### Case 14: the full snapshot of the start of a match

- Rules: F-SNAP.001, F-SNAP.005
- Start: the small test parameter file; match setup has ended, and no tick is computed
- Action: the test reads `snapshot.stored`. entries_held is the count of state entries that the snapshot holds, and ledger_values_held the count of values of the ledger that it holds
- Expected: snapshots = 1; computed F2.py
- Expected: tick_number_of_snapshot = 0; computed F2.py
- Expected: entries_held = 4; computed F2.py
- Expected: ledger_values_held = 0; computed F2.py

### Case 15: a difference snapshot holds what differs

- Rules: F-SNAP.002, F-SNAP.006
- Start: the small test parameter file. A probe in `step_work` does this: in the tick 2 it creates a probe thing with the `probe.thing_value` 5; in the tick 4 it sets `probe.value` to 9; in the tick 6 it sets `probe.value` to 0; in the tick 7 it creates a probe thing with 7; in the tick 9 it removes the thing with the identifier 2; in the tick 12 it removes the thing with the identifier 1; in the tick 15 it sets `probe.value` to 4. No rule makes a draw
- Action: 20 ticks are computed. The names with "snapshot_10" and "snapshot_20" belong to the difference snapshots with these tick numbers. entries_held counts the state entries of list (a), and entries_named_as_removed those of list (b). The snapshot of the tick 10 holds `sim.tick`, `state.next_identifier` and the `probe.thing_value` of the thing 1; it does not hold `probe.value`, which was changed and has its earlier value again, and it names no state entry of the thing 2, which the compared state lacks. The snapshot of the tick 20 holds `sim.tick` and `probe.value` and names the `probe.thing_value` of the thing 1 as removed
- Expected: snapshots = 3; computed F2.py
- Expected: entries_held_by_snapshot_10 = 3; computed F2.py
- Expected: entries_named_as_removed_by_snapshot_10 = 0; computed F2.py
- Expected: probe_value_held_by_snapshot_10 = 0; computed F2.py
- Expected: entries_held_by_snapshot_20 = 2; computed F2.py
- Expected: entries_named_as_removed_by_snapshot_20 = 1; computed F2.py
- Expected: ledger_values_held = 0; computed F2.py

### Case 16: the state of a snapshot

- Rules: F-SNAP.003
- Start: `snapshot.stored` at the end of case 15
- Action: the test forms the state of each of the three snapshots. differences_to_saved_copy_of_tick_10 compares the state of the snapshot of the tick 10 with the saved copy of the tick 10
- Expected: entries_of_state_of_snapshot_0 = 4; computed F2.py
- Expected: entries_of_state_of_snapshot_10 = 5; computed F2.py
- Expected: entries_of_state_of_snapshot_20 = 4; computed F2.py
- Expected: probe_value_of_state_of_snapshot_10 = 0; computed F2.py
- Expected: probe_value_of_state_of_snapshot_20 = 4; computed F2.py
- Expected: next_identifier_of_state_of_snapshot_20 = 3; computed F2.py
- Expected: differences_to_saved_copy_of_tick_10 = 0; computed F2.py

### Case 17: the tick one step below a snapshot tick

- Rules: F-SNAP.004, F-SNAP.006
- Start: the entries `snapshot.save.interval` and `sim.tick.rate` as `params.toml` holds them; `sim.tick` = 198
- Action: one tick is computed, the tick with the tick number 199. ticks_of_interval is the snapshot interval in ticks
- Expected: ticks_of_interval = 200 ticks; computed F2.py
- Expected: snapshots_saved_in_tick = 0; computed F2.py
- Expected: snapshots = 1; computed F2.py

### Case 18: a snapshot tick

- Rules: F-SNAP.004, F-SNAP.006
- Start: the state of case 17 with `sim.tick` = 199
- Action: one tick is computed, the tick with the tick number 200
- Expected: snapshots_saved_in_tick = 1; computed F2.py
- Expected: snapshots = 2; computed F2.py

### Case 19: the tick one step above a snapshot tick, and two intervals

- Rules: F-SNAP.004, F-SNAP.006
- Start: the state of case 17 with `sim.tick` = 200 and the two snapshots of case 18. Second start: `sim.tick` = 0
- Action: one tick is computed, the tick with the tick number 201. From the second start, 401 ticks are computed
- Expected: snapshots_saved_in_tick = 0; computed F2.py
- Expected: snapshots = 2; computed F2.py
- Expected: snapshots_after_two_intervals = 3; computed F2.py
- Expected: tick_number_of_last_snapshot = 400; computed F2.py

### Case 20: the second snapshot lies one tick inside the limit of removal

- Rules: F-SNAP.007
- Start: a match of 1 player; the small test parameter file with `snapshot.keep.window_time` = 0.0491 minutes, which is 59 ticks, and `rewind.player.allowance_time` = 0.04 minutes. The first probe of the base match
- Action: 70 ticks are computed. In `step_snapshot` of the tick 70, `sim.tick` minus the kept ticks is 11, and the snapshot of the tick 10 is not above it
- Expected: ticks_of_window = 59 ticks; computed F2.py
- Expected: tick_number_of_oldest_snapshot = 10; computed F2.py
- Expected: snapshots = 7; computed F2.py

### Case 21: the second snapshot lies at the limit of removal

- Rules: F-SNAP.007, F-SNAP.003
- Start: a match of 1 player; the small test parameter file, in which the window is 60 ticks. The first probe of the base match
- Action: 70 ticks are computed. In `step_snapshot` of the tick 70, `sim.tick` minus the kept ticks is 10, the tick number of the second snapshot, so the snapshot of the tick 0 is removed. entries_held_by_oldest_snapshot is the count of state entries that the snapshot of the tick 10 holds after it became a full snapshot. The two counts of differences compare the states of the snapshots of the ticks 10 and 20 with the saved copies of these ticks. Then 9 more ticks are computed, to the tick 79, in which no snapshot is added and none is removed
- Expected: ticks_of_window = 60 ticks; computed F2.py
- Expected: tick_number_of_oldest_snapshot = 10; computed F2.py
- Expected: snapshots = 7; computed F2.py
- Expected: entries_held_by_oldest_snapshot = 4; computed F2.py
- Expected: differences_of_state_of_oldest_snapshot = 0; computed F2.py
- Expected: differences_of_state_of_second_snapshot = 0; computed F2.py
- Expected: tick_number_of_oldest_snapshot_before_next_snapshot_tick = 10; computed F2.py

### Case 22: the second snapshot lies one tick outside the limit of removal

- Rules: F-SNAP.007
- Start: a match of 1 player; the small test parameter file with `snapshot.keep.window_time` = 0.0508 minutes, which is 61 ticks. The first probe of the base match
- Action: 70 ticks are computed. In `step_snapshot` of the tick 70, `sim.tick` minus the kept ticks is 9, and the snapshot of the tick 10 is above it
- Expected: ticks_of_window = 61 ticks; computed F2.py
- Expected: tick_number_of_oldest_snapshot = 0; computed F2.py
- Expected: snapshots = 8; computed F2.py

### Case 23: the snapshots that a match of 2 players keeps

- Rules: F-SNAP.007, F-SNAP.004
- Start: the entries `snapshot.save.interval`, `snapshot.keep.window_time` and `sim.tick.rate` as `params.toml` holds them; a match of 2 players, so that the kept ticks are 2 times the window
- Action: 24000 ticks are computed; the two numbers with "after_two_windows" are read then. Then 200 more ticks are computed, to the tick 24200. ticks_of_window is `snapshot.keep.window_time` in ticks
- Expected: ticks_of_window = 12000 ticks; computed F2.py
- Expected: snapshots_after_two_windows = 121; computed F2.py
- Expected: tick_number_of_oldest_snapshot_after_two_windows = 0; computed F2.py
- Expected: snapshots = 121; computed F2.py
- Expected: tick_number_of_oldest_snapshot = 200; computed F2.py

### Case 24: a snapshot interval one step below 1 tick

- Rules: F-SNAP.008
- Start: the small test parameter file with `snapshot.save.interval` = 0 s
- Action: the build builds the program
- Expected: ticks_of_interval = 0 ticks; computed F2.py
- Expected: build_failures = 1; computed F2.py

### Case 25: a snapshot interval of 1 tick

- Rules: F-SNAP.008
- Start: the small test parameter file with `snapshot.save.interval` = 0.05 s
- Action: the build builds the program
- Expected: ticks_of_interval = 1 ticks; computed F2.py
- Expected: build_failures = 0; computed F2.py

### Case 26: a snapshot interval one step above 1 tick

- Rules: F-SNAP.008
- Start: the small test parameter file with `snapshot.save.interval` = 0.1 s
- Action: the build builds the program
- Expected: ticks_of_interval = 2 ticks; computed F2.py
- Expected: build_failures = 0; computed F2.py

### Case 27: a window one tick below the rewind allowance

- Rules: F-SNAP.008
- Start: the small test parameter file with `snapshot.keep.window_time` = 0.0491 minutes
- Action: the build builds the program
- Expected: ticks_of_window = 59 ticks; computed F2.py
- Expected: ticks_of_allowance = 60 ticks; computed F2.py
- Expected: build_failures = 1; computed F2.py

### Case 28: a window that equals the rewind allowance

- Rules: F-SNAP.008
- Start: the small test parameter file
- Action: the build builds the program
- Expected: ticks_of_window = 60 ticks; computed F2.py
- Expected: ticks_of_allowance = 60 ticks; computed F2.py
- Expected: build_failures = 0; computed F2.py

### Case 29: a window one tick above the rewind allowance

- Rules: F-SNAP.008
- Start: the small test parameter file with `snapshot.keep.window_time` = 0.0508 minutes. Second start: the three entries as `params.toml` holds them
- Action: the build builds the program of each start
- Expected: ticks_of_window = 61 ticks; computed F2.py
- Expected: ticks_of_allowance = 60 ticks; computed F2.py
- Expected: build_failures = 0; computed F2.py
- Expected: build_failures_of_params_toml = 0; computed F2.py

### Case 30: step, save a copy, step, rewind, compare

- Rules: F-SNAP.009, F-SNAP.010, F-SNAP.011, F-SNAP.012, F-SNAP.013, F-SNAP.014, F-SNAP.015, F-SNAP.016, F-SNAP.017, F-SNAP.018
- Start: the base match
- Action: 17 ticks are computed, and probe_value_after_tick_17 is read. 9 more ticks are computed, to the tick 26, and the three numbers with "before" and "after_tick_26" are read. One more tick is computed, the tick 27, after which the rewind to the tick 17 is carried out; every other number is read then. reversible_state_differences compares the reversible state with the saved copy of the tick 17. things_found_with_identifier_1 is 1 if the thing that was removed in the tick 18 exists again. `probe.ledger_value` is 27: the third probe raised it in each of the 27 ticks, the rewind did not set it back to 17, and the 7 replayed ticks did not raise it to 34. The two discarded commands are those with the stamps 25 and 27
- Expected: probe_value_after_tick_17 = 7821; computed F2.py
- Expected: commands_stored_before = 4; computed F2.py
- Expected: snapshots_before = 3; computed F2.py
- Expected: probe_value_after_tick_26 = 12236; computed F2.py
- Expected: sim.tick = 17; computed F2.py
- Expected: reversible_state_differences = 0; computed F2.py
- Expected: probe.value = 7821; computed F2.py
- Expected: random.state = 9344711191400092652; computed F2.py
- Expected: state.next_identifier = 3; computed F2.py
- Expected: things = 2; computed F2.py
- Expected: things_found_with_identifier_1 = 1; computed F2.py
- Expected: probe.ledger_value = 27; computed F2.py
- Expected: commands_stored = 2; computed F2.py
- Expected: commands_discarded = 2; computed F2.py
- Expected: snapshots = 2; computed F2.py
- Expected: tick_number_of_last_snapshot = 10; computed F2.py
- Expected: replayed_ticks = 7 ticks; computed F2.py
- Expected: snapshot.rewind_pending = 0; computed F2.py
- Expected: snapshot.replaying = 0; computed F2.py
- Expected: rewinds_recorded = 1; computed F2.py
- Expected: tick_number_of_recorded_rewind = 27; computed F2.py
- Expected: target_of_recorded_rewind = 17; computed F2.py

### Case 31: the match after a rewind

- Rules: F-SNAP.012, F-SNAP.013, F-SNAP.016, F-STATE.010
- Start: the state at the end of case 30. The server then receives a probe command of a match recording with the stamp 18, the player 0, the arrival number 2, the kind `create` and the content 180
- Action: 10 ticks are computed, to the tick 27; the numbers up to stamp_of_second_discarded_command are read then. No second rewind is carried out in the tick 27, because the command that ordered the first was discarded. The thing of the command receives the identifier 3, which the thing of the tick 22 had before the rewind, and the thing of the tick 22 now receives 4. The snapshot of the tick 20 is saved again. The server then receives a probe command with the stamp 28, the player 0, the arrival number 3, the kind `order` and the content 20, and one more tick is computed. The second rewind restores the snapshot of the tick 20 that was saved after the first rewind; differences_after_second_rewind compares the reversible state with the saved copy of the tick 20 that was made after the first rewind
- Expected: sim.tick = 27; computed F2.py
- Expected: rewinds_carried_out = 1; computed F2.py
- Expected: probe.value = 12023; computed F2.py
- Expected: probe.ledger_value = 37; computed F2.py
- Expected: identifier_of_thing_of_command = 3; computed F2.py
- Expected: identifier_of_thing_of_tick_22 = 4; computed F2.py
- Expected: things_found_with_identifier_1 = 0; computed F2.py
- Expected: snapshots = 3; computed F2.py
- Expected: commands_stored = 3; computed F2.py
- Expected: commands_discarded = 2; computed F2.py
- Expected: rewind_number_of_discarded_commands = 1; computed F2.py
- Expected: stamp_of_first_discarded_command = 25; computed F2.py
- Expected: stamp_of_second_discarded_command = 27; computed F2.py
- Expected: sim_tick_after_second_rewind = 20; computed F2.py
- Expected: differences_after_second_rewind = 0; computed F2.py
- Expected: replayed_ticks_of_second_rewind = 0 ticks; computed F2.py

### Case 32: the moment of a rewind

- Rules: F-SNAP.009
- Start: the base match, computed to the tick 26. While the tick 27 is computed, one probe command of the kind `add` with the content 7 reaches the server from the client of player 0, during `step_work`. Second start: the base match, computed to the tick 26, in which no rewind is ordered
- Action: the tick 27 is computed and the rewind is carried out. `probe.ledger_value` is 27, because `step_control` of the tick 27 was evaluated after the command of the kind `order` was applied. The waiting command is received after the rewind: it is not discarded, and its stamp is 18. One more tick is computed, the tick 18, and commands_applied_in_next_tick is the count of commands applied in it. From the second start, nothing more is computed
- Expected: probe.ledger_value = 27; computed F2.py
- Expected: stamp_of_waiting_command = 18; computed F2.py
- Expected: commands_stored = 3; computed F2.py
- Expected: commands_applied_in_next_tick = 1; computed F2.py
- Expected: rewinds_carried_out_without_order = 0; computed F2.py
- Expected: sim_tick_without_order = 26; computed F2.py

### Case 33: a rewind one tick shorter than the window

- Rules: F-SNAP.010
- Start: the small test parameter file; a probe command of the kind `order` with the stamp 75, the player 0, the arrival number 0 and the content 16
- Action: 75 ticks are computed. target is the content of the command
- Expected: target = 16; computed F2.py
- Expected: rewinds_carried_out = 1; computed F2.py
- Expected: sim.tick = 16; computed F2.py
- Expected: replayed_ticks = 6 ticks; computed F2.py
- Expected: snapshot.rewind_pending = 0; computed F2.py
- Expected: commands_stored = 0; computed F2.py

### Case 34: a rewind of the length of the window

- Rules: F-SNAP.010
- Start: the state of case 33 with the content 15
- Action: 75 ticks are computed
- Expected: target = 15; computed F2.py
- Expected: rewinds_carried_out = 1; computed F2.py
- Expected: sim.tick = 15; computed F2.py
- Expected: replayed_ticks = 5 ticks; computed F2.py
- Expected: snapshot.rewind_pending = 0; computed F2.py
- Expected: commands_stored = 0; computed F2.py

### Case 35: a rewind one tick longer than the window

- Rules: F-SNAP.010
- Start: the state of case 33 with the content 14
- Action: 75 ticks are computed. The rewind is not carried out, and the command stays in `command.stored`
- Expected: target = 14; computed F2.py
- Expected: rewinds_carried_out = 0; computed F2.py
- Expected: sim.tick = 75; computed F2.py
- Expected: replayed_ticks = 0 ticks; computed F2.py
- Expected: snapshot.rewind_pending = 0; computed F2.py
- Expected: commands_stored = 1; computed F2.py

### Case 36: a target one tick below the present tick

- Rules: F-SNAP.010, F-SNAP.014
- Start: the small test parameter file; a probe command of the kind `order` with the stamp 25, the player 0, the arrival number 0 and the content 24
- Action: 25 ticks are computed
- Expected: target = 24; computed F2.py
- Expected: rewinds_carried_out = 1; computed F2.py
- Expected: sim.tick = 24; computed F2.py
- Expected: replayed_ticks = 4 ticks; computed F2.py
- Expected: snapshot.rewind_pending = 0; computed F2.py
- Expected: commands_stored = 0; computed F2.py

### Case 37: a target at the present tick

- Rules: F-SNAP.010, F-SNAP.014
- Start: the state of case 36 with the content 25
- Action: 25 ticks are computed. The rewind restores the snapshot of the tick 20 and replays 5 ticks; the command, whose stamp is not above the target, stays in `command.stored`
- Expected: target = 25; computed F2.py
- Expected: rewinds_carried_out = 1; computed F2.py
- Expected: sim.tick = 25; computed F2.py
- Expected: replayed_ticks = 5 ticks; computed F2.py
- Expected: snapshot.rewind_pending = 0; computed F2.py
- Expected: commands_stored = 1; computed F2.py

### Case 38: a target one tick above the present tick

- Rules: F-SNAP.010
- Start: the state of case 36 with the content 26
- Action: 25 ticks are computed. The rewind is not carried out
- Expected: target = 26; computed F2.py
- Expected: rewinds_carried_out = 0; computed F2.py
- Expected: sim.tick = 25; computed F2.py
- Expected: replayed_ticks = 0 ticks; computed F2.py
- Expected: snapshot.rewind_pending = 0; computed F2.py
- Expected: commands_stored = 1; computed F2.py

### Case 39: a target one tick below the start of the match

- Rules: F-SNAP.010
- Start: the small test parameter file; a probe command of the kind `order` with the stamp 5, the player 0, the arrival number 0 and the content −1
- Action: 5 ticks are computed. The rewind is not carried out
- Expected: target = -1; computed F2.py
- Expected: rewinds_carried_out = 0; computed F2.py
- Expected: sim.tick = 5; computed F2.py
- Expected: replayed_ticks = 0 ticks; computed F2.py
- Expected: snapshot.rewind_pending = 0; computed F2.py
- Expected: commands_stored = 1; computed F2.py

### Case 40: a target at the start of the match

- Rules: F-SNAP.010, F-SNAP.014, F-SNAP.016
- Start: the state of case 39 with the content 0
- Action: 5 ticks are computed. The rewind restores the snapshot of the tick 0 and replays no tick
- Expected: target = 0; computed F2.py
- Expected: rewinds_carried_out = 1; computed F2.py
- Expected: sim.tick = 0; computed F2.py
- Expected: replayed_ticks = 0 ticks; computed F2.py
- Expected: snapshot.rewind_pending = 0; computed F2.py
- Expected: commands_stored = 0; computed F2.py

### Case 41: a target one tick above the start of the match

- Rules: F-SNAP.010, F-SNAP.014
- Start: the state of case 39 with the content 1
- Action: 5 ticks are computed
- Expected: target = 1; computed F2.py
- Expected: rewinds_carried_out = 1; computed F2.py
- Expected: sim.tick = 1; computed F2.py
- Expected: replayed_ticks = 1 ticks; computed F2.py
- Expected: snapshot.rewind_pending = 0; computed F2.py
- Expected: commands_stored = 0; computed F2.py

### Case 42: rewinds one after another, and a target at the oldest snapshot

- Rules: F-SNAP.007, F-SNAP.010, F-SNAP.016
- Start: the small test parameter file and a match of 2 players, so that the kept ticks are 120; the first probe of the base match; a probe command of the kind `order` with the stamp 130, the player 0, the arrival number 0 and the content 70
- Action: 130 ticks are computed, and the first rewind goes to the tick 70; the snapshot of the tick 0 was removed in the tick 130. The server then receives a command of the kind `order` with the stamp 71, the player 1, the arrival number 0 and the content 11, and one tick is computed: the second rewind goes to the tick 11, and differences_after_second_rewind compares the reversible state with the saved copy of the tick 11. From this state three times: the server receives a command of the kind `order` with the stamp 12, the player 0 and the arrival number 1, whose content is 9, 10 or 11, and one tick is computed. The oldest snapshot has the tick number 10. For the content 9, condition (d) of F-SNAP.010 does not hold, and `sim.tick` stays 12
- Expected: sim_tick_after_first_rewind = 70; computed F2.py
- Expected: tick_number_of_oldest_snapshot = 10; computed F2.py
- Expected: sim_tick_after_second_rewind = 11; computed F2.py
- Expected: differences_after_second_rewind = 0; computed F2.py
- Expected: target_one_below_oldest_snapshot = 9; computed F2.py
- Expected: sim_tick_after_order_to_one_below_oldest_snapshot = 12; computed F2.py
- Expected: rewinds_carried_out_after_order_to_one_below_oldest_snapshot = 2; computed F2.py
- Expected: rewind_pending_after_order_to_one_below_oldest_snapshot = 0; computed F2.py
- Expected: target_oldest_snapshot = 10; computed F2.py
- Expected: sim_tick_after_order_to_oldest_snapshot = 10; computed F2.py
- Expected: rewinds_carried_out_after_order_to_oldest_snapshot = 3; computed F2.py
- Expected: rewind_pending_after_order_to_oldest_snapshot = 0; computed F2.py
- Expected: target_one_above_oldest_snapshot = 11; computed F2.py
- Expected: sim_tick_after_order_to_one_above_oldest_snapshot = 11; computed F2.py
- Expected: rewinds_carried_out_after_order_to_one_above_oldest_snapshot = 3; computed F2.py
- Expected: rewind_pending_after_order_to_one_above_oldest_snapshot = 0; computed F2.py

### Case 43: the longest replay

- Rules: F-SNAP.014, F-SNAP.016
- Start: the entries `snapshot.save.interval`, `snapshot.keep.window_time` and `sim.tick.rate` as `params.toml` holds them; the first probe of the base match; a probe command of the kind `order` with the stamp 401, the player 0, the arrival number 0 and the content 399
- Action: 401 ticks are computed. The rewind restores the snapshot of the tick 200 and replays the ticks 201 to 399, one tick less than the snapshot interval. replayed_game_time_max is the game time that §19.5 states as the most that a rewind replays
- Expected: sim.tick = 399; computed F2.py
- Expected: replayed_ticks = 199 ticks; computed F2.py
- Expected: reversible_state_differences = 0; computed F2.py
- Expected: replayed_game_time_max = 10 s; GDD §19.5

### Case 44: a replayed tick applies a command that orders a rewind

- Rules: F-SNAP.015, F-SNAP.014
- Start: the small test parameter file; the third probe of the base match; a probe command of the kind `order` with the stamp 15, the player 0, the arrival number 0 and the content 15
- Action: 15 ticks are computed. The rewind to the tick 15 restores the snapshot of the tick 10 and replays the ticks 11 to 15. In the replayed tick 15 the command is applied again; it sets no `snapshot.rewind_pending`, and the third probe does not raise `probe.ledger_value`, which stays 15. Then 3 more ticks are computed
- Expected: rewinds_carried_out = 1; computed F2.py
- Expected: replayed_ticks = 5 ticks; computed F2.py
- Expected: snapshot.rewind_pending = 0; computed F2.py
- Expected: probe.ledger_value = 15; computed F2.py
- Expected: commands_stored = 1; computed F2.py
- Expected: snapshots = 2; computed F2.py
- Expected: sim_tick_after_three_more_ticks = 18; computed F2.py
- Expected: rewinds_carried_out_after_three_more_ticks = 1; computed F2.py

### Case 45: the ledger after a rewind

- Rules: F-SNAP.017, F-SNAP.013, F-STATE.005
- Start: the base match, computed to the tick 20. The server then receives three probe commands of the kind `add` with the content 1 from clients: two from the client of player 0 and one from the client of player 1; F-TICK.033 stamps each with 21
- Action: 7 more ticks are computed, to the tick 27, and the rewind to the tick 17 is carried out. The five discarded commands are the three with the stamp 21 and those with the stamps 25 and 27. `command.arrival_count` of each player, `probe.ledger_value` and `snapshot.rewind_target` have the values that they had before the rewind. The server then receives one more command from the client of player 0
- Expected: arrival_count_of_player_0 = 2; computed F2.py
- Expected: arrival_count_of_player_1 = 1; computed F2.py
- Expected: probe.ledger_value = 27; computed F2.py
- Expected: snapshot.rewind_target = 17; computed F2.py
- Expected: commands_stored = 2; computed F2.py
- Expected: commands_discarded = 5; computed F2.py
- Expected: arrival_of_next_command_of_player_0 = 2; computed F2.py
- Expected: stamp_of_next_command_of_player_0 = 18; computed F2.py

## 10. Questions for the owner

- Q-GEN-037 (written for the recommended option)
- Q-F2-001 (written for the recommended option)
- Q-F2-002 (written for the recommended option)

## 11. Choices of the specification

| Choice | Rule | Why a player cannot see or use the difference |
|---|---|---|
| The program holds a state registry, and the build compares it with the sections "State" of the rule files and stops for a value kept elsewhere | F-STATE.002, F-STATE.003 | A failed build never reaches a player. §15.6 requires that the state of every system is part of the reversible state from the start; the registry is the means by which the build checks it |
| The ledger also holds the stored commands, the arrival counts and the six values with which the server carries out a rewind | F-STATE.005 | These values are the tools of the rewind itself. A player sees none of them; if a snapshot held them, a rewind would undo its own bookkeeping |
| A rule that changes the reversible state reads no value of the ledger | F-STATE.006 | The reversible state after a tick then depends only on the reversible state before it and on the commands of the tick, so the replay of F-SNAP.014 gives the state that the tick had, whatever the ledger holds in the meantime. Every effect of the ledger on the world that the GDD states still takes place: the rule file of that effect lets it enter the world as a stored command. A player sees the effect, not the path |
| A list is walked from its first entry to its last, an ordered map in ascending order of its keys, the cells row by row, things by their identifiers and players by their player numbers, wherever a rule states no other order | F-STATE.007, F-STATE.009, F-STATE.011 | §19.4 requires a fixed order and names none. Where the order decides an outcome that a player sees, the rule of that outcome states its own order |
| One counter gives every thing of every kind its identifier, in the order of creation, starting at 1; the counter is part of the reversible state | F-STATE.010 | A player never reads an identifier. The counter has to be reversible: the things that a replay creates again then receive the identifiers that they had, which F-SNAP.016 requires. A thing that is created after a rewind can receive an identifier that a thing of the discarded time had; no state value of the restored world holds an identifier of that time |
| No thing is created when the counter has reached the largest whole number | F-STATE.010 | The largest whole number is above 9 times 10 to the power 18. A match of 3 hours has 216,000 ticks, so no match reaches it |
| The identifier of a removed thing is not given to another thing; a stored identifier of a removed thing finds no thing | F-STATE.012, F-STATE.013 | The rule file that stores an identifier states what its rule does when it finds no thing, and that is what a player sees |
| A snapshot is compared with the state of the snapshot before it, entry by entry and bit by bit; a state entry that was changed and has its earlier value again is not stored | F-SNAP.001, F-SNAP.002, F-SNAP.003 | Every form of storing gives the same restored world. The form decides only how much memory the snapshots take |
| Snapshot ticks are the ticks whose number is a whole multiple of the snapshot interval, and the start of the match has a full snapshot | F-SNAP.004, F-SNAP.005, F-SNAP.006 | Another phase of the same interval restores the same worlds and changes the length of a replay by less than one interval |
| A snapshot interval below 1 tick and a window below the rewind allowance stop the build | F-SNAP.008 | A failed build never reaches a player |
| The oldest snapshot that is kept is the last one that is not younger than the kept ticks, so one snapshot is older than them; when older snapshots are removed, it becomes a full snapshot | F-SNAP.007 | Without it, a rewind of the full window from a tick that is no snapshot tick would find no snapshot at or before its target. The player sees only that the rewind is possible |
| The tick in which a rewind is ordered is computed to its end, and the rewind is carried out before the next commands are received | F-SNAP.009 | The rest of that tick changes values of the reversible state, which the rewind replaces, and it lasts 0.05 s at the provisional tick rate. The result is the same as if the order had been applied at the very end of the tick |
| A rewind whose target lies before the start of the match, after the present tick, farther back than the window, or before the oldest snapshot is not carried out | F-SNAP.010 | The rule file of rewind requests lets a player request only what the rewind allowance permits, which lies inside these limits (F-SNAP.007, F-SNAP.008). The rule only keeps two programs equal if a later rule has a defect |
| The snapshots after the target are removed, and the replay saves no snapshot | F-SNAP.012, F-SNAP.015 | Those snapshots hold a world that no longer exists. Between the restored snapshot and the target lies no snapshot tick, so the replay has none to save |
| In a replayed tick every change of a value of the ledger is left out | F-SNAP.015 | §15.3 requires that a rewind does not change what was spent. The ledger already holds what the replayed ticks did when they were first computed; a second change would count it twice |
| `snapshot.replaying`, `snapshot.rewind_pending` and `snapshot.rewind_target` are stored values of the ledger | F-SNAP.009, F-SNAP.014 | They exist so that the order of a rewind survives from `step_commands` to the end of the tick and so that a rule knows a replayed tick. A player sees none of them |

## 12. Change history

- Version 1, 2026-12-09: first version, task `PP1-02a`.
