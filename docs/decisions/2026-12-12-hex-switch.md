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
| `Q-GEN-074` Sight method | One comparison per cell, with the horizon taken from the predecessor on the line |
| `Q-GEN-075` Route search | Hierarchical search over blocks of 16 × 16 cells |
| `Q-GEN-076` Name of the volume of one cell at one level | prism |

## 4. Claims of other sessions

`PP3-03b` (review of `W2-water.md`) and `PP3-04b` (review of `U2-movement.md`) carry claims of session `session_01BsZbzUeWQeGbYzqHWib8AK` from 2026-12-11 near 06:20 UTC, with no commit for those tasks since. By claim rule 3 only that session may take them over. `HX-09` and `HX-10` rewrite those files for hex cells; they are other tasks and do not take over the claims. A review of the square version found after the rewrite is applied to the hex version by the step d of `HX-09` or `HX-10` where it still applies. A defect line in `STATUS.md` records the overlap.
