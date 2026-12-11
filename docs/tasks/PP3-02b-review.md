# `PP3-02b` — Review of `U1-units.md` against the GDD and as the programmer

**Reviewed.** `spec/U1-units.md`, version 1, status "draft" (commit `6d2fc88`), compared with `GDD.md` §5.5, §10.1, §10.2 and §10.3 (the sections of its header), with the rules of `F1-numbers-time-jobs.md` that the file cites, with `F2-state-snapshots.md` (version 11) and `F3-parameters-match-setup.md` as far as the file uses them (F-STATE.010 to F-STATE.013, F-PARAM.004, F-PARAM.007, F-SETUP.006 and section 9 of `F2`), with the glossary entries of its terms, the table "Chosen words", the eight parameter entries that the file cites and the question `Q-GEN-007`. Under `docs/decisions/2026-12-10-faster-procedure.md`, section 2, this is the one review of the file: part 1 applies the checklist of step b (`spec/README.md`, section 13.2), and part 2 the checklist of step c (section 13.3). The expected numbers were computed with a script of this session, written before `spec/calc/U1.py` was read and deleted after the comparison. The script was not part of the repository.

**Own lists.**

Rules that the GDD sections require, written before the file was opened. The column "In the file" was filled after it was opened.

| No. | Expected rule | Sentence it comes from | In the file |
|---|---|---|---|
| E1 | A soldier is of one of three types: Melee, Ranged or Magic | §10.1, "A **soldier** is one Melee, Ranged or Magic fighter."; "The military has three base unit types" | U-UNIT.003 |
| E2 | A soldier unit holds 1 to 6 soldiers | §10.1, "a soldier unit of 1 to 6 soldiers"; §10.3, "A controllable unit holds at most 6 soldiers." | U-UNIT.005 |
| E3 | A unit is a soldier unit, a worker or a spy, and a player orders it | §10.1, "A **unit** is anything a player selects and orders as one body" | U-UNIT.001, U-UNIT.002 |
| E4 | Hit points are the damage a unit takes before it dies | §10.1, "**Hit points** are the damage a unit or structure can take" | U-UNIT.008, U-UNIT.009; death at 0 is F-TICK.017 and `U4-combat.md` |
| E5 | Each soldier deals the damage type of its own type | §10.2, table "Deals" | U-UNIT.010 |
| E6 | Ranged resists melee damage, Melee resists magic damage, Magic resists ranged damage | §10.2, table "Resists" | U-UNIT.012 |
| E7 | A unit with k resisting soldiers takes d(1 − r)^k of a damage d, r = 0.33; full damage from a type it does not resist | §10.2, "Resistance \(r=0.33\) is the fraction", "Resistance stacks" | U-UNIT.013 |
| E8 | Every soldier of every type has 100 hit points and 10 damage per second (provisional) | §10.2, "Every soldier of every type has 100 hit points" | U-UNIT.007, U-UNIT.011 |
| E9 | Hits, strikes, \(t_{\mathrm{hit}}\), \(t_{\mathrm{strike}}\) | §10.2, "**Hits.**" | `U4-combat.md` (PLAN Part 1.1, `U-COMBAT`) |
| E10 | Range \(R_{\mathrm{attack}}(n)=4.6+0.4\,n\), the same for every type | §10.2, "A one-soldier unit has a range of 5 cells", "Range grows by 0.4 cells" | U-UNIT.014 |
| E11 | A target is in range when its centre lies within that straight-line distance | §10.2, "Range is a straight-line distance between unit centres" | `U4-combat.md`; see "No difference found" |
| E12 | Every unit moves at the same speed; hill factors | §10.2, "Every unit moves at the same speed whatever its size." | `U2-movement.md` |
| E13 | The three types are treated alike (rotation symmetry) | §10.2, "**Symmetry.**" | Explanation; the rules state each type alike |
| E14 | Resistance stays below 1/3 | §10.2, "Resistance must stay below \(\frac13\)" | Explanation; difference 2 |
| E15 | A mixed dual: double hit points, both resistances, both attacks | §10.3, "A mixed dual:" and its three items | U-UNIT.007, U-UNIT.010, U-UNIT.012 |
| E16 | A same-type dual: double hit points, two attacks, its resistance twice; fights as two singles in one body | §10.3, "A same-type dual has double hit points" | U-UNIT.006, U-UNIT.007, U-UNIT.010, U-UNIT.013 |
| E17 | Ten triples: triple hit points, all attacks, resistance stacked per soldier | §10.3, "Three soldiers merge into one of ten triples", "A triple has triple the hit points" | U-UNIT.003, U-UNIT.005, U-UNIT.007, U-UNIT.010, U-UNIT.012 |
| E18 | Every mix of 1 to 6 soldiers is allowed (83 units); hit points and attacks add up and resistance stacks at every size | §10.3, "Every mix of the three types is allowed", "The same rules apply at every size" | U-UNIT.005, U-UNIT.007, U-UNIT.010, U-UNIT.013 |
| E19 | A merge of more than 6 soldiers makes a mutant | §10.3, "A merge of more than 6 soldiers makes a mutant" | `P1-production-combining.md` |
| E20 | Merging itself | §10.3, "Friendly units can merge" | `P1-production-combining.md`, `U6-intelligence-field-merging.md` |
| E21 | Fight results: cycles, matchup list, 195 fights, records within each size | §10.3, "**Matchups.**" to "**Fight reference.**" | `U4-combat.md` |
| E22 | Unit height \(S(n)=1+\lfloor n/3\rfloor\) | §5.5, "A unit made of \(n\) merged soldiers (§10.3) has height" | U-UNIT.015 |
| E23 | Full size: 1 or a multiple of 3; every other size is interim | §5.5, "A size of 1, or a size that is a multiple of 3, is a full size." | U-UNIT.016 |
| E24 | Gate placement, access, times, closing, cost, passing rule, ducking speed, under-attack state | §5.5, every other sentence | `S6-gates-attack-alert.md` (`S-GATE`, `U-ALERT`) |

Numbers that the GDD sections state as a result of a rule of the file, with the case that tests each:

| Section | Numbers | Case |
|---|---|---|
| §5.5 | Unit heights 1, 1, 2, 2, 2, 3 and the size classes Full, Interim, Full, Interim, Interim, Full for 1 to 6 soldiers | 22 |
| §5.5 | Height 2 of a unit of one melee, one ranged and one magic soldier | 22 |
| §10.1 | Three base unit types | 6 |
| §10.2 | 67%, 45% and 30% of magic damage for one, two and three Melee soldiers | 17 |
| §10.2 | 100 hit points of a single | 8 |
| §10.2 | Range 5, 5.8 and 7 cells for 1, 3 and 6 soldiers; 0.4 cells for each soldier | 21 |
| §10.3 | Double and triple hit points of a dual and of a triple | 8 |
| §10.3 | \(2(1-r)=1.34d\) and \(d+(1-r)^2d=1.45d\) | 18 |
| §10.3 | Three mixed duals, ten triples, 15, 21 and 28 mixes of 4, 5 and 6 soldiers, 83 units | 6 |
| §10.3 | 14, 20 and 27 enemies of the same size | 6 |
| §10.3 | The resistances of the ten triples | 15 |
| §10.3 | Height 2 of a triple and of 4 or 5 soldiers, height 3 of 6 soldiers | 22 |
| §10.3 | Factor 0.67 per extra resisting soldier; 30%, 20% and 13.5% let through by 3, 4 and 5 Melee; 9% for 6 Melee | 19 |

The numbers of fights (33%, about 10 s, 0.2 s, 0.217 s, the matchup list, 17%, 55%, 81%, 195 fights, the records within each size) and of the ducking speed (37%, 14%) are results of rules of `U4-combat.md` and `S6-gates-attack-alert.md`; the coverage table marks them so.

One line per rule, as the programmer reads it (step c, point 3): what programs the rule, what it reads, what it changes, and the step.

| Rule | Function or data | Reads | Changes | Step |
|---|---|---|---|---|
| U-UNIT.001 | data `unit.kind` | — | — (set by the creating rule) | none; a definition |
| U-UNIT.002 | data `unit.owner` | — | — (set by the creating rule) | none; a definition |
| U-UNIT.003 | data: three soldier counts | — | — | none; a definition |
| U-UNIT.004 | `size(unit)` | the three soldier counts | nothing | the step of the reading rule |
| U-UNIT.005 | `allowed(kind, counts)`, called by every creating and changing rule | `unit.kind`, the new counts, param:unit.size.soldiers_max | refuses the creation or the change; whether `state.next_identifier` rises is not stated (difference 8) | the step of the calling rule |
| U-UNIT.006 | constraint on every lowering rule | — | no soldier count | the step of the lowering rule |
| U-UNIT.007 | `maximum_hit_points(unit)` | size, decimal text of param:soldier.base.hit_points | nothing | the step of the reading rule |
| U-UNIT.008 | `raise_hit_points(unit, amount)` | `unit.hit_points`, amount, U-UNIT.007 | `unit.hit_points`; a worker and a spy, a unit at 0 and an amount below 0 are not stated (differences 9, 10, 11) | the step of the raising rule |
| U-UNIT.009 | `lower_hit_points(unit, amount)` | `unit.hit_points`, amount | `unit.hit_points`; an amount below 0 is not stated (difference 11) | the step of the lowering rule |
| U-UNIT.010 | `attacks(unit, damage type)` | the three soldier counts | nothing | the step of the reading rule |
| U-UNIT.011 | `damage_per_second()` | param:soldier.base.damage_rate | nothing | the step of the reading rule |
| U-UNIT.012 | `resisting_soldiers(unit, damage type)` | the three soldier counts | nothing | the step of the reading rule |
| U-UNIT.013 | `deal(unit, damage type, d)` | d, `unit.hit_points`, U-UNIT.012, decimal text of param:unit.resistance.soldier_fraction | `unit.hit_points` through U-UNIT.009; a spy and a further factor are not stated (difference 12) | the step of the dealing rule |
| U-UNIT.014 | `range(unit)` | size, decimal texts of param:unit.range.base and param:unit.range.per_soldier | nothing | the step of the reading rule |
| U-UNIT.015 | `unit_height(unit)` | size, param:unit.height.base, param:unit.height.soldiers_per_level | nothing | the step of the reading rule |
| U-UNIT.016 | `full_size(unit)` | size, param:unit.height.soldiers_per_level | nothing | the step of the reading rule |
| U-UNIT.017 | the same two functions for a worker and a spy | `unit.kind`, the two parameters of U-UNIT.015 | nothing | the step of the reading rule |
| U-UNIT.018 | value check of the build and of match setup (F-PARAM.007) | the decimal texts of the eight parameters | the build fails | the build; match setup |

## Differences

### Part 1: against the GDD (checklist of step b)

1. **Coverage table, line 79** — kind: coverage. The row of the sentence "A **unit** is anything a player selects and orders as one body: a soldier unit of 1 to 6 soldiers, a worker, or a spy." cites U-UNIT.017. U-UNIT.017 states the unit height and the size class of a worker and of a spy; the sentence states neither. The line `Origin:` of U-UNIT.017 names §5.5, and no row of §5.5 cites it. Proposed correction: cite U-UNIT.017 in the row of §5.5 "A unit made of \(n\) merged soldiers (§10.3) has height:" (line 50), beside U-UNIT.015, and remove it from line 79.

    Disposition: corrected. U-UNIT.017 stands in the row of §5.5 "A unit made of \(n\) merged soldiers" beside U-UNIT.015, and also in the row "A size of 1, or a size that is a multiple of 3, is a full size", because the rule gives a worker and a spy full size. The row of §10.1 "A **unit** is anything a player selects" no longer cites it; it cites U-UNIT.001, U-UNIT.002, U-UNIT.005 and U-UNIT.019.

2. **Coverage table, line 133** — kind: coverage. The sentence "Resistance must stay below \(\frac13\) for every unit of 2 or 3 soldiers to beat every smaller unit." is marked "Explanation: reason for the value of the resistance". The sentence states an upper limit of r. U-UNIT.018 (d) checks r and fails the build only above 1, so a parameter file with r = 0.4, which §10.2 says breaks the property that every unit of 2 or 3 soldiers beats every smaller unit, builds a program. Proposed correction: U-UNIT.018 (d) fails the build if the exact value of the decimal text is not below one third, with cases on both sides of one third (one third has no exact decimal text, so the case "at the limit" is the nearest text on each side); or the row states why the build accepts values from one third to 1, and section 11 holds the choice.

    Disposition: corrected, by the second correction that the difference proposes. The row of "Resistance must stay below \(\frac13\)" states that the sentence is the reason for the decided value and a condition on a later change of it, that no match can use another value (F-PARAM.005), and that U-UNIT.018 does not check the limit. A new row of section 11 (rule U-UNIT.018) states why: the entry `unit.resistance.soldier_fraction` is decided (§23, row "Resistance \(r\)", "settled"), so a changed set of match setup cannot change it (F-PARAM.005), and a value of one third or more enters the parameter file only by an owner decision that changes §10.2 by the change procedure of `CLAUDE.md`. The first correction was not taken: one third has no exact decimal text, so the check would need a new entry of `params.toml` for the limit that §23 does not list, and the check could fail only for a parameter file that the change procedure has already changed together with §10.2.

3. **Coverage table, line 220** — kind: coverage. The sentence "Each extra resisting soldier multiplies the damage let through by 0.67, while one extra attacking soldier adds only \(\frac1n\) more damage." states two behaviours. The row cites U-UNIT.013, which states the first. The second follows from U-UNIT.010 and U-UNIT.011: each soldier adds one attack of the same damage per second. Proposed correction: the row cites U-UNIT.010, U-UNIT.011 and U-UNIT.013.

    Disposition: corrected. The row cites U-UNIT.010, U-UNIT.011 and U-UNIT.013.

4. **U-UNIT.005** — kind: condition 1. The rule states two effects: a creating rule does not create the unit, and a changing rule changes no soldier count. The two have different consequences (difference 8 concerns the first only) and different cases (cases 3 and 4 against case 5). Proposed correction: two rules, U-UNIT.005 for the creation and a new rule U-UNIT.019 for the change, each with its own cases.

    Disposition: corrected. U-UNIT.005 states the creation that is not made, and the new rule U-UNIT.019 the change that is not made, each with the conditions (a) to (c). Cases 3, 4, 6 and 27 name U-UNIT.005, and case 5 names U-UNIT.019. The coverage rows of §10.1 "A **unit** is anything", §10.3 "A controllable unit holds at most 6 soldiers" and "Every mix of the three types is allowed", the ranges of the three soldier counts in section 4 and the row of section 11 cite both rules.

5. **U-UNIT.016** — kind: condition 8. §5.5 writes "a size that is a multiple of 3"; §23 and the entry `unit.height.soldiers_per_level` (`gdd_text = 'n/3'`, row "Unit height") tie that parameter to the formula of the unit height only. The rule takes the 3 of the full size from the same parameter. A rule that states more than its origin is a choice of the specification (`spec/README.md`, section 11, condition 8), and section 11 of the file has no row for it. Case 24 shows that the choice decides the size class when the parameter changes. Proposed correction: a row of section 11: the full size uses param:unit.height.soldiers_per_level, because a size that is a multiple of it is the smallest size of its unit height (or a single), which is the size that passes a gate of that height at normal speed (§5.5, \(n_G=3(G-1)\)); the parameter is decided, so no player sees a value other than 3.

    Disposition: corrected. Section 11 has the row of U-UNIT.016 with the reason that the difference proposes: a whole multiple of the count of soldiers per level is the smallest size of its unit height, which is the largest size that passes a gate of that height at normal speed (§5.5, \(n_G=3(G-1)\)), and the parameter is decided (F-PARAM.005).

6. **U-UNIT.018** — kind: condition 8. The line `Origin:` names §5.5. Parts (a), (d), (e), (f) and (g) check the parameters of §10.3 (`unit.size.soldiers_max`) and of §10.2 (`unit.resistance.soldier_fraction`, `soldier.base.hit_points`, `soldier.base.damage_rate`, `unit.range.base`, `unit.range.per_soldier`). Proposed correction: `Origin: GDD §5.5, §10.2, §10.3`, as `W1-terrain.md` writes an origin of several sections.

    Disposition: corrected. U-UNIT.018 has the line `Origin: GDD §5.5, §10.2, §10.3`.

### Part 2: as the programmer (checklist of step c)

7. **Section 4, rows `unit.owner` and `unit.hit_points`** — kind: unhandled state. The rows state the ranges "0 to `setup.player_count` minus 1" and, for a soldier unit, "0 to its maximum hit points (U-UNIT.007, U-UNIT.008)". No rule keeps either range. (a) U-UNIT.005 accepts a change of soldier counts that lowers the maximum hit points below `unit.hit_points`: in case 5 the unit D is created with 1 Magic, 1 Melee and its maximum of 200 hit points and is changed to 1 Melee, whose maximum is 100; it then holds 200 hit points. A later raise by U-UNIT.008 replaces the sum by the maximum, so a raise lowers the hit points. (b) A creating rule can give a new soldier unit hit points above its maximum, and any unit an owner that is no player number; U-UNIT.005 checks the soldier counts only. Proposed correction: a rule that states what holds after a change of soldier counts (the hit points above the new maximum are replaced by the maximum, or the changing rule states the new hit points), with a case; and U-UNIT.005 extended to refuse a unit whose `unit.owner` lies outside its range or whose `unit.hit_points` lies outside 0 to its maximum, with cases; the reading of `setup.player_count` is then an interaction with F-SETUP.006, listed in section 8 of both files.

    Disposition: corrected. (a) The new rule U-UNIT.020 states that when a rule has changed soldier counts of a soldier unit and `unit.hit_points` is above the new maximum hit points at the end of the evaluation of that rule, `unit.hit_points` is replaced by the maximum hit points, as the last part of the evaluation of that rule; case 28 tests it with units at one smallest unit below, at and one smallest unit above the new maximum, with the unit D of the difference, and with a unit whose maximum rises. A section 11 row states the choice. (b) U-UNIT.005 refuses also a unit whose `unit.owner` is below 0 or not below `setup.player_count` (condition (d)) and a unit whose `unit.hit_points` is below 0 or above its maximum hit points (condition (e)); case 27 tests both limits on both sides. The ranges of section 4 cite the rules that keep them. The interaction with F-SETUP.006 is not listed in section 8: `tools/spec-index` accepts a row of interaction only if the row of the other side stands in `F3-parameters-match-setup.md` (`spec/README.md`, section 7, case 20), and this lane may not change that file (`CLAUDE.md`, rule 12.6). A defect line in `STATUS.md` hands both rows to the next exclusive task, as `PP3-01a` did for `W1-terrain.md`.

8. **U-UNIT.005** — kind: two programs. The rule says that a creating rule "does not create" the unit. It does not say whether `state.next_identifier` rises. F-STATE.010 states for its own refusal that "the creating adds no state entry and changes no state value"; U-UNIT.005 has no such sentence. One program refuses before F-STATE.010 and keeps the identifier; another runs F-STATE.010 and removes the unit, so the next unit receives an identifier 1 higher. Identifiers decide the order in which a rule acts on several units (F-STATE.011), so the two programs act on later units in different orders. No case reads the identifier of a unit created after a refused try. Proposed correction: state that the refused creation adds no state entry and changes no state value, `state.next_identifier` included, and add to case 4 the identifier of the unit D (3, computed, if the refused unit A takes no identifier; 4 otherwise) as a value that the reading probe reads.

    Disposition: corrected. U-UNIT.005 states that a unit that is not created adds no state entry and changes no state value, `state.next_identifier` included, as F-STATE.010 states for a thing that is not created, and that every other part of the creating rule is evaluated. Case 4 reads the identifiers of B, C and D and `state.next_identifier`: 1, 2, 3 and 4 (computed U1.py); a program that gives each refused try an identifier reads 4 for D and 8 for the next identifier, as the line `Action:` states.

9. **U-UNIT.008** — kind: unhandled state. The file states the lowering of `unit.hit_points` for every unit (U-UNIT.009) and the raising for a soldier unit only. A rule that raises the hit points of a worker or of a spy, such as healing (§10.9 heals "a unit"), has no rule here and no upper limit: section 4 gives a worker and a spy the range "0 or more". The maximum hit points of a worker and of a spy are stated outside this file (§9.1, §12.1). Proposed correction: U-UNIT.008 for every unit, with the maximum hit points of a worker and of a spy named as the values that `U3-workers-unit-behaviour.md` and `Y1-spies-detection.md` state; or a sentence that those files state the raising for their kinds.

    Disposition: corrected, by the first correction that the difference proposes. U-UNIT.008 holds for every unit. U-UNIT.007 states that the maximum hit points of a worker are those that `U3-workers-unit-behaviour.md` states for a worker, and those of a spy are those that `Y1-spies-detection.md` states for a spy. Until those files exist, a probe of section 9 (item (f)) gives a worker and a spy 100 hit points as maximum; case 31 raises a worker and a spy to a sum above that maximum, and a worker to a sum below it.

10. **U-UNIT.008** — kind: unhandled state. The rule raises `unit.hit_points` also when it is 0. A unit whose hit points a hit of `step_combat` brought to 0 stays in the world until `step_removal` of the same tick (F-TICK.017). A rule of healing that is evaluated after the rules of attacks in `step_combat` (F-TICK.023 orders `U-COMBAT` before `U-HEAL` and `Y-MEDIC`) raises it above 0, and the unit does not die. §10.2 says that a hit of that tick "kills" the unit ("Hits that land in the same tick all land, also the hit of a unit that another hit of that tick kills"), and §10.1 defines hit points as the damage a unit takes "before it dies". Proposed correction: a rule that raises the hit points of a unit whose `unit.hit_points` is 0 changes no state value, with a case in which the lowering probe brings a unit to 0 and the raising probe then raises it (expected 0).

    Disposition: corrected. The new rule U-UNIT.021 states that when a rule raises `unit.hit_points` of a unit whose `unit.hit_points` is 0, `unit.hit_points` stays 0, whatever the amount; U-UNIT.008 raises only a unit whose `unit.hit_points` is above 0 and names U-UNIT.021 for the other case. Case 29 lowers a unit to 0 and raises it (expected 0), and checks that a unit at one raw unit above 0 is still raised.

11. **U-UNIT.008, U-UNIT.009 and U-UNIT.013** — kind: two programs. The rules state no range of the amount by which a rule raises or lowers `unit.hit_points`, and none of the damage d. An amount below 0 makes U-UNIT.009 raise the hit points without the limit of U-UNIT.008, and U-UNIT.008 lower them without the limit of U-UNIT.009. One program applies a negative amount as stated, another rejects it or replaces it by 0. Proposed correction: state that the amount and d are 0 or more, and what the rule does with a value below 0 (for example, replaces it by 0), with a case for each of the three rules.

    Disposition: corrected. U-UNIT.008, U-UNIT.009 and U-UNIT.013 each state that an amount, or a damage d, below 0 is first replaced by 0. Case 30 gives each of the three rules the amounts of the raw values −1, 0 and 1, and section 11 has a row for the choice of replacing by 0.

12. **U-UNIT.013** — kind: two programs. The rule fixes the effect of every damage of a damage type dealt to a soldier unit: `unit.hit_points` falls by d(1 − r)^k, rounded once, "as part of its own evaluation". Other rules apply a further factor to such damage. §5.7: a siege brute, which is a soldier unit, "Takes 10% of tower fire after its resistances apply", and tower fire has the damage types of the garrison (§4.5). §12.1: a spy takes 50% of all damage, and U-UNIT.013 does not name a spy, so a hit of a soldier on a spy has no rule in this file. §10.10: a mutant takes its stacked resistances and then 25%. A program of `U7-siege-brutes.md` can apply the 10% to d before this rule (against "after its resistances apply") or to the damage taken after this rule (a second rounding, and a second lowering that U-UNIT.013 does not provide). Proposed correction: the damage taken is the exact product of d, (1 − r)^k and every factor that the dealing rule names, rounded once; and a sentence that the damage to a spy is stated by `Y1-spies-detection.md`.

    Disposition: corrected. U-UNIT.013 holds for every unit and for damage of one of the three damage types or without a damage type. The damage taken is the exact product of d, (1 − r)^k and the exact value of every damage factor that a rule states for that damage to that unit, rounded once by F-FIX.019; k is 0 for a worker, for a spy and for damage without a damage type. The 50% of a spy (§12.1), the 10% of tower fire to a siege brute (§5.7) and the 25% of a mutant (§10.10) are damage factors that `Y1-spies-detection.md`, `U7-siege-brutes.md` and `U8-mutants-healing.md` state; until those files exist the damage probe of section 9 gives the factors. The glossary has the new entry "damage factor", and the entry "damage taken" names it. Case 32 tests a damage factor on a soldier unit after its resistance, where one rounding gives the raw value 0 and two roundings give 1; a damage factor on a spy, which has no resisting soldier; damage without a damage type on a soldier unit that resists every damage type; and two damage factors on one damage. The section 11 row of the damage taken names the factors.

13. **Section 9, case 5** — kind: weak test. Part (a) of U-UNIT.005, a soldier count below 0, is tested only for a creation (case 4, unit G). A program that checks part (a) at the creation and not at a change passes case 5. Proposed correction: case 5 changes one more soldier unit to 2 Ranged and the Melee count −1 (size 1, inside the size limit); expected changed = 0 and the counts unchanged.

    Disposition: corrected. Case 5 creates the unit F of 1 Ranged and 1 Melee soldier and changes it to 2 Ranged and the Melee count −1; expected `changed_f = 0`, `ranged_soldiers_of_f = 1`, `melee_soldiers_of_f = 1` (computed U1.py). The case names U-UNIT.019, the rule of the change since difference 4.

14. **Section 9, cases 24 and 25** — kind: weak test. A program without U-UNIT.017, which applies U-UNIT.015 and U-UNIT.016 to a worker and a spy as units of size 0, passes both cases. The whole quotient of 0 and of 1 by a count of 2 or more soldiers per level is 0, so the unit height is the same (case 25: 1 level; case 24, unit E: 2 levels), and 0 leaves the remainder 0, so the size class is full. The two differ only where param:unit.height.soldiers_per_level is 1: a single then has the unit height 2 and a unit of size 0 the height 1 (own script). U-UNIT.018 accepts the value 1 (case 26). Proposed correction: a case with the test parameter file in which `unit.height.soldiers_per_level` is 1: a single, a worker and a spy each have the unit height 2 levels (computed U1.py).

    Disposition: corrected. The new case 33 uses the test parameter file with `unit.height.soldiers_per_level` 1: a single, a worker and a spy each have the unit height 2 levels, and each has full size (computed U1.py).

## No difference found

- **Coverage.** Every sentence, list item and table row of §5.5, §10.1, §10.2 and §10.3 has a row, in the order of the GDD. The bold line "Costs of merging:" has no row and is read as a heading, as "**Placement.**" of §5.5 is. The row of "Range is a straight-line distance between unit centres" names `U4-combat.md`; `PLAN.md` Part 1.1 gives "range" to `U-UNIT`, but the test needs the positions of units, which `U2-movement.md` states and this file does not need, so the mark is right. The row of "A one-soldier unit has a range of 5 cells and moves 2 cells per second" cites U-UNIT.014 alone; the form of the table allows no row that cites a rule and also names another file for the speed. The rows of the passing rule and of the ducking speed carry the open defect line of `PP3-02a` about `U2` and `S6`, which this review does not count again.
- **Rules of the own list.** E1 to E8, E10, E15 to E18, E22 and E23 are stated by the rules that the column "In the file" names; the other expected rules belong to the files that the coverage table names, by `PLAN.md` Part 1.1. U-UNIT.006 (one count of hit points, no soldier lost to damage) agrees with the results of §10.3: Ranged-ranged keeps 75% against Ranged, and 6 Magic keeps 17% against 3 Melee, only with one count and every attack kept until the unit dies.
- **Numbers.** The own script reproduced all 177 numbers with the source `computed U1.py`, among them every raw value of the cases 7 to 11, 16 to 21 and the 29 build results of case 26, and the six numbers of wrong programs that the lines `Action:` of the cases 9, 16 and 21 state (429067232871, 858134465742, 12917672489, 12917672484, 24910810316, 30064771070). The 62 numbers with the source `GDD` stand in the sections they cite, and the rules give them after the rounding that section 9 states (for example 13.50125 % to 13.5, 1.4489 to 1.45). `spec/calc/U1.py` gives the same 177 numbers.
- **State.** The six values of section 4 are the only values the rules keep; size, maximum hit points, attacks, resisting soldiers, range, unit height and size class are computed when read, as section 11 states. Every value carries "reversible", which F-STATE.004 (g), (h) and (k) require for units.
- **Choices.** The nine rows of section 11 concern details that no player sees with the values of `params.toml`; difference 5 names one detail without a row.
- **Files that the file needs.** U-UNIT.005 and F-STATE.010 do not contradict each other (difference 8 concerns what U-UNIT.005 leaves open). The probes act in `step_work` and `step_combat`, as F-TICK.013 and F-TICK.014 place the creation of units and the changes of hit points. U-UNIT.018 is a value check in the sense of F-PARAM.007, so match setup repeats it for a changed set.
- **Terms.** Every term of the rules is a glossary entry or a term of `F1` to `F3`; no word of the second column of "Chosen words" occurs. The file writes "single", not "single soldier".
- **Limits with three cases.** The size of a soldier unit at both ends (cases 3, 4, 5), the hit points at the maximum (case 10) and at 0 (case 11), the tie of the rounding of the damage taken (case 20), and every limit of U-UNIT.018 (case 26).
- **Commands.** The file has no command, so no command can be invalid.
- **Tool.** `tools/spec-index` ends without an error on the repository and changes no file.

**Count by kind.** coverage 3 (1, 2, 3); condition 1: 1 (4); condition 8: 2 (5, 6); unhandled state 3 (7, 9, 10); two programs 3 (8, 11, 12); weak test 2 (13, 14).

**Differences: 14**
