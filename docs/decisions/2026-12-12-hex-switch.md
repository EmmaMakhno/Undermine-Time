# The world changes to hexagonal cells; the volume of one cell at one level is a prism, 2026-12-12

## 1. The owner's order

After the second measurement (`docs/measurements/hex-vs-square.md`, decision "go" by the thresholds of commit `ba0bbaf`), the owner wrote on 2026-12-12: "ok do all the hex stuff and then figure out all that other stuff you just said".

In force from this date:

1. The tasks `HX-03` to `HX-18` of `docs/hex-switch-plan.md` are performed. The world of the game is made of hexagonal cells as section 2 of that plan states.
2. The order approves the GDD wording of `docs/decisions/2026-12-12-hex-gdd-change-proposal.md` as the wording that task `HX-05` applies, with the term of section 2 below. A difference that the review `HX-06` finds is corrected in the same way and recorded in the result section of `docs/tasks/HX-07.md`.
3. The owner's earlier words "standard square grid" (`docs/decisions/2026-12-09-form-answers.md`) are replaced by this order.
4. "All that other stuff" is the list of speed rules missing from the specification that this session gave the owner on 2026-12-12. Tasks `HX-19` (measurement) and `HX-20` (recording) perform it; `HX-09` and `HX-10` write the two of them that belong to rule files already written.

## 2. The term "prism"

The owner's words, on the sentence "rebuild a body only if one of its cubes, or a cube touching it, changed": "we are using hex now remember".

A cell (§3.2) is a hexagonal column of the map split into 15 levels. The volume of one cell at one level was called a cube. With hexagonal cells that volume is a hexagonal prism: a solid with a hexagonal top, a hexagonal bottom and six rectangular sides. From this date the term is **prism** in `GDD.md`, in the specification, in parameter identifiers and in the interface. Every use of "cube" for that volume is replaced; "cube" stays only where it means the third power of a number. The term is the subject of question `Q-GEN-076`, which records the recommended option; the work continues with it.

A prism touches 8 others across a face: the 6 prisms of the neighbouring cells at the same level, the prism above and the prism below. A rule that says "a prism touching it" means these 8.

## 3. Defaults taken by the recommended option

The owner is asked these questions in `spec/questions.md` and the work continues with the recommended option of each:

| Question | Recommended option taken |
|---|---|
| `Q-GEN-071` Tower footprint | 4 cells in a rhombus, in one of 3 directions |
| `Q-GEN-072` Breach balance | Wall hit points per level set against the breach table for two brutes |
| `Q-GEN-073` Meaning of a radius | Distance between cell centres in cell widths; every radius keeps its number |
| `Q-GEN-074` Sight method | Exact: every cell of the hex line checked, through a stored tree of lines (`docs/measurements/hex-sight-exact.md`) |
| `Q-GEN-075` Route search | Answered by the owner, section 6 |
| `Q-GEN-084` Units see each other | Line from eye to eye for units; line from eye to ground for the ground of a cell |
| `Q-GEN-076` Name of the volume of one cell at one level | prism |
| `Q-GEN-077` Map height that the chosen symmetry does not allow (added by the correction of review `HX-03`) | Match setup offers only the heights that the chosen kind of map and number of players allow |

## 4. Claims of other sessions

`PP3-03b` (review of `W2-water.md`) and `PP3-04b` (review of `U2-movement.md`) carry claims of session `session_01BsZbzUeWQeGbYzqHWib8AK` from 2026-12-11 near 06:20 UTC, with no commit for those tasks since. By claim rule 3 only that session may take them over. `HX-09` and `HX-10` rewrite those files for hex cells; they are other tasks and do not take over the claims. A review of the square version found after the rewrite is applied to the hex version by the step d of `HX-09` or `HX-10` where it still applies. A defect line in `STATUS.md` records the overlap.

## 5. Facts the review `HX-03` found after the order

The review `docs/tasks/HX-03-review.md` (14 differences) found that the measured "go" holds only for the recorded set of runs and for a route method added after the thresholds:

1. Water on hexagonal cells cost 1.23 to 1.65 times water on square cells across 9 sets of 5 runs; 3 of the 4 sets of the review exceeded the threshold 1.5. Water costs about 0.19 ms per tick on hexagonal cells at 512 cells, 8 % of the 2.5 ms limit.
2. The thresholds of `ba0bbaf` fixed a flat route search (`prototypes/HX-01/src/path2.rs`); it fails the per-tick threshold on both grids (5.3 to 6.0 ms on hexagonal cells). The hierarchical search (`src/hpa.rs`) that passes was written after the times of `path2.rs` were seen. Its routes take on average 1.064 times, and at worst 1.327 times, the time of the fastest route.
3. With 2,400 units the sight term is 340 of 2,000 observers per tick, not 300; the per-tick total on hexagonal cells is then 2.42 ms (recorded set) or 2.58 ms (review run), and rebuilding route blocks adds at least 0.36 ms more. Square cells measured more in every set (2.56 ms recorded).

The owner's order of section 1 was given before these facts were known. The work continues by that order, because the switch is reversible to the rollback point `3a014ab` and because hexagonal cells measured cheaper than square cells in the per-tick total; the facts are reported to the owner with the result of this work. The speed rules measured by `HX-19` (sight computed again only on change, and the others of section 1, item 4) are the planned answer to item 3.

## 6. Routes are the fastest routes

The owner's words of 2026-12-12, on the effect of option 1 of `Q-GEN-075` (routes up to a third longer than the fastest route): "unacceptable, make better pathfinding".

Decision: a route is a fastest route, as an exact search over single cells finds it. A faster method is allowed only if it returns routes of the same time. Task `HX-22` measures such a method (an overlay of blocks with exact times between all boundary cells, as in customizable route planning for road maps). Task `HX-10` writes `U2-movement.md` for the method that `HX-22` finds; until then `U2` keeps its exact search over single cells.
