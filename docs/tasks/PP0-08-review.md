# `PP0-08` — Review of `spec/params.toml` against `GDD.md` §23, §21 and the cited sections

**Reviewed.** `spec/params.toml` (157 entries, lines 14 to 1211), compared with the rows of `GDD.md` §23 (lines 2797 to 2928), with §21 (lines 2697 to 2752) and with the section each row cites. `PLAN.md` Part 5.4 and `spec/README.md` section 5 give the format. Nothing was corrected.

**Test run.** `cargo test --manifest-path tools/spec-index/Cargo.toml`: 15 and 8 tests passed, 0 failed. The limits of the test `every_row_of_gdd_23_has_an_entry_and_the_values_agree` are finding 15 of `docs/tasks/PP0-02-review.md`: the test passes when two values of one row are exchanged.

**Classes.** 1 = wrong result. 2 = requirement not met. 3 = wording.

**Count.** Class 1: 1 (finding 1). Class 2: 8 (findings 2, 3, 4, 5, 6, 7, 8, 9). Class 3: 6 (findings 10 to 15). Total 15.

## The 40 sampled entries

Each entry was compared with its §23 row and with the text of the cited section: value, unit, status, section and formula text. "ok" means no difference found in any of the five. A number refers to a finding below.

| # | Entry | `params.toml` line | §23 row (`GDD.md` line) | Section read | Result |
|---|---|---|---|---|---|
| 1 | `world.terrain.level_count` | 14 | 2805 | §3.1 | value ok; finding 5 |
| 2 | `world.terrain.level_min` | 21 | 2805 | §3.1 | ok |
| 3 | `soil.pile.slope_max` | 44 | 2807 | §6.3 | ok |
| 4 | `sim.tick_rate` | 51 | 2808 | §19.4 | ok |
| 5 | `tower.cost.a` | 71 | 2814, 2918 | §4.2 | ok |
| 6 | `tower.range_base` | 89 | 2815 | §4.3 | ok |
| 7 | `tower.housing_offset` | 98 | 2816 | §4.4 | ok |
| 8 | `wall.cost_fraction_beta` | 106 | 2817 | §5.2 | ok; finding 13 |
| 9 | `wall.underground.depth_cost` | 116 | 2818 | §5.3 | ok |
| 10 | `gate.open_time` | 134 | 2820 | §5.5 | value ok; findings 4, 5 |
| 11 | `combat.under_attack_window` | 152 | 2821 | §5.5 | ok |
| 12 | `unit.height_soldiers_per_level` | 167 | 2822 | §5.5 | ok |
| 13 | `gate.ducking_speed` | 175 | 2823 | §5.5 | ok |
| 14 | `ladder.reach_max` | 200 | 2824 | §5.6 | value ok; findings 5, 14 |
| 15 | `ladder.climb_speed_up` | 209 | 2825 | §5.6, §10.5 | value ok; findings 2, 5 |
| 16 | `structure.damage_from_siege_brute_factor` | 232 | 2827 | §5.7 | value ok; finding 5 |
| 17 | `wall.hit_points_per_level` | 247 | 2829 | §5.7 | ok |
| 18 | `zone.unwalled_radius` | 261 | 2831 | §5.8 | ok |
| 19 | `chain.pass_time` | 314 | 2839 | §6.2 | ok |
| 20 | `building.underground.flood_damage` | 321 | 2840 | §6.6 | ok |
| 21 | `mud.drying_time` | 344 | 2843 | §7.5 | ok |
| 22 | `flood.unit_damage_rate` | 359 | 2844 | §7.6 | ok |
| 23 | `sluice.discharge_coefficient` | 373 | 2846 | §7.8 | finding 11 |
| 24 | `farm.fertility_rate.intensive` | 430 | 2854 | §8.2 | ok |
| 25 | `farm.permaculture.timber_interval` | 453 | 2856 | §8.2 | value ok; finding 3 |
| 26 | `forest.growth_time_constant` | 467 | 2857 | §8.4 | ok |
| 27 | `forest.burn.harvest_stock_fraction` | 483 | 2859 | §8.4 | finding 1 |
| 28 | `forest.research.fertilization` | 492 | 2860 | §8.4 | ok |
| 29 | `deposit.depth_ratio` | 530 | 2861 | §8.5 | ok |
| 30 | `unit.resistance` | 564 | 2869 | §10.2 | ok |
| 31 | `unit.range_per_soldier` | 580 | 2870 | §10.2 | ok |
| 32 | `unit.move.uphill_factor` | 595 | 2871 | §10.5 | value ok; finding 7 |
| 33 | `sight.empty_building` | 631 | 2872 | §10.6 | value ok; finding 10 |
| 34 | `heal.time_fraction` | 667 | 2875 | §10.9 | value ok; finding 7 |
| 35 | `mutant.structure_hit_divisor` | 695 | 2879 | §10.10 | ok |
| 36 | `spy.explosive_volume` | 769 | 2891 | §12.4 | ok |
| 37 | `time_worm.portal_damage_rate` | 892 | 2901 | §15.8 | ok |
| 38 | `snapshot.recent_window` | 920 | 2903 | §19.5 | ok |
| 39 | `spy.combo.work_rate_offset` | 955 | 2911 | §12.1 | value ok; finding 12 |
| 40 | `soldier.melee.cost` | 1022 | 2919 | §11.1, §5.6, §11.2 | finding 6 |

**Value.** In all 40 sampled entries the value agrees with the §23 row and with the cited section, apart from the rounding of findings 1 and 11. The other 117 entries were also read against their rows; no entry was found whose value differs from the row.

**Section.** In all 40 sampled entries the key `gdd` equals the cell "Section" of the row: no difference found. Finding 11 lists the entries whose row cites a section other than the one that states the number.

## Findings

1. **Class 1. `forest.burn.harvest_stock_fraction` holds a rounded result as a decided value.** `spec/params.toml` lines 483 to 490.
   `GDD.md` §8.4, line 1044: \(B_h=B_{\max}(1-e^{-1})^3\approx0.25\,B_{\max}\), "scaled so that a forest burned exactly at harvest age gives fresh land". §23, line 2859: \(B_h\approx0.25\,B_{\max}\).
   The entry has `value = "0.25"`, `status = "decided"`. The exact value is 0.25258. Code that reads 0.25 gives a fertility of 1.0103 for a forest burned at harvest age, where §8.4 states 1.0. The note of the entry says the exact value follows from the formula, and the entry still has a value that Part 5.4 makes the code read. The other rounded results of §23 were treated differently: `recycle.recovery` (about 63%), `gate.ducking_speed` (37%, 14%) and `spy.combo.conversion_speed` (2.7, 7.4) are `formula_only` and have no value.

2. **Class 2. `ladder.climb_speed_up` and `ladder.climb_speed_down` have the status `decided`; the defining section says provisional.** `spec/params.toml` lines 209 to 223.
   `GDD.md` §5.6, line 461: "All timing and damage values in this section are provisional and need playtesting." §23, line 2825: `settled`. §23, line 2799: "The defining section governs; this table must match it."
   The entries follow §23. `docs/tasks/PP0-08.md` lists this as difference 1 between §23 and §5.6. It is not entered in `spec/questions.md` (finding 9).

3. **Class 2. `farm.permaculture.timber_interval` has the status `provisional`; the defining section states the value without reservation.** `spec/params.toml` lines 453 to 458.
   `GDD.md` §8.2, line 1003: "A permaculture farm also yields a small amount of timber every 15 minutes. The amount is open (§21)." §21, line 2716: "Timber a permaculture farm yields every 15 minutes (§8.2)." §23, line 2856: value "every 15 minutes; amount open", status `open`.
   Only the amount is open. The status cell of the row holds one word for two numbers, and check 4 of `spec/README.md` section 5.3 allows only `provisional` or `set` for it. `chain.workers_per_cell` (line 307) is the same case in a weaker form: §6.2 line 659 marks only the 0.5 s as provisional, §21 line 2736 lists only the passing time, and the entry is `provisional` because the row is.

4. **Class 2. `gate.open_time` and `gate.close_time`: the key `formula` holds a formula in which the value is the result, not a constant.** `spec/params.toml` lines 134 to 150.
   `spec/README.md` line 171: `formula` is "The formula in which the number is a constant". `GDD.md` §5.5, lines 384 to 399: \(T_{\mathrm{close}}=(w+d)/v_0\), \(T_{\mathrm{open}}=T_{\mathrm{close}}/3\), "The target values are \(T_{\mathrm{open}}=1\) s and \(T_{\mathrm{close}}=3\) s."
   `gate.open_time` has `value = "1"` and `formula = 'T_open = T_close / 3'`. The constant of that formula is the divisor 3, which has no entry. `gate.close_time` has `value = "3"` and `formula = 'T_close = (w + d) / v_0'`; 3 s is the result, and w and d have no entry. If the code reads both values, the relation of §5.5 holds only while the two entries are changed together.

5. **Class 2. Entries that stand for a number another entry already fixes.** `PLAN.md` Part 5.4: "`spec/params.toml` has one entry per number".
   - `ladder.climb_speed_up` 90 and `ladder.climb_speed_down` 110 (lines 209 to 223) are `unit.move.uphill_factor` and `unit.move.downhill_factor` (lines 595 to 607). §5.6, line 504: "A unit climbs a ladder at the same speed as it climbs a hill (§10.5)". The notes of the two ladder entries say so.
   - `ladder.reach_max` 13 (line 200) is `ladder.stack_soldiers_max` 12 plus `ladder.reach_offset` 1. §5.6, line 482. The note of the entry says "A result of the two entries above."
   - `world.terrain.level_count` 15 (line 14) is `level_max` 7 minus `level_min` −7 plus 1. §3.1.
   - `structure.damage_from_siege_brute_factor` 4 (line 232) is 100% divided by `structure.damage_from_ordinary_units` 25% (line 225). §5.7, line 523: "Deals full damage to structures ..., 4 times what ordinary soldiers deal."
   - `gate.open_time` 1 (line 134) is `gate.close_time` 3 divided by 3 (finding 4).
   - `split.time_factor` 1 (line 660) is half of `merge.field_time_factor` 2 (line 653). §10.8, line 1459: "Splitting takes half as long as merging the same unit in the field, which equals the time the combining center takes to forge it."
   In each case a change of one entry without the other makes the file contradict the section. No pair of entries with different meanings was found to share one identifier, and no identifier is defined twice.

6. **Class 2. The unit of the soldier cost is `not stated in GDD`; the GDD states food.** `spec/params.toml` lines 1022 to 1055 (`soldier.melee.cost`, `soldier.ranged.cost`, `soldier.magic.cost`).
   `GDD.md` §5.6, line 470: "A siege brute costs timber on top of the food cost of its soldiers." §11.2, line 1558: "they cost timber on top of food (§5.6)". §21, line 2729: "Resource cost and production time of workers and of each soldier type (§11.1)".
   The GDD names food as a resource of the soldier cost and does not say whether there are others. The entries give no resource. §11.1, the section the row cites, states neither cost nor production time for any unit, and does not mention workers.

7. **Class 2. Identifiers with the same last word hold values on different scales.**
   - `_factor`: `move.channel_factor` 2 and `move.mud_factor` 0.5 (lines 328, 336) are multipliers; `unit.move.uphill_factor` 90 and `unit.move.downhill_factor` 110 (lines 595, 602) are percent. All four multiply a movement speed.
   - `_fraction`: `forest.burn.harvest_stock_fraction` 0.25 (line 483) and `wall.cost_fraction_beta` (line 106, range 0 to 1) are fractions of 1; `heal.time_fraction` 90 (line 667) is percent.
   - Without a scale word: `mutant.speed` 50, `mutant.damage_taken` 25, `siege_brute.tower_damage_taken` 10, `structure.damage_from_ordinary_units` 25, `building.underground.flood_damage` 20, `fall.damage_per_level` 5 are percent; `unit.resistance` 0.33 is a fraction of 1.
   Only the free text of `unit` tells the two scales apart (finding 20 of `docs/tasks/PP0-02-review.md`).

8. **Class 2. The identifiers do not follow one naming pattern.** `spec/README.md` line 158 fixes only the characters. The following differences were found.
   - First part: mostly the thing (`tower`, `gate`, `farm`, `spy`), sometimes an action (`dig`, `mine`, `move`, `forge`, `merge`, `split`, `heal`, `fall`, `recycle`), sometimes a state (`flood`, `combat`). `mine` is the action in `mine.stone_cube_time` (line 279) and the building in `storage.mine_max` (line 1100).
   - Same subject under two first parts: `unit.move.speed` (line 588) and `move.channel_factor` (line 328); `unit.swim_speed` (line 366) and `flood.unit_grace_time` (line 352); `soldier.hit_points` (line 550) and `unit.resistance` (line 564); `siege_brute.tower_damage_taken` (line 240) and `structure.damage_from_siege_brute_factor` (line 232).
   - Cost: `glider.cost.timber` (line 777) and `siege_brute.timber_cost` (line 1064), `time_tower.crystal_cost` (line 1071); `spy.cloak_cost` and `rewind.cost`; `tower.cost.c` is a constant of a formula under the same word.
   - Symbol of the GDD in the identifier: `wall.cost_fraction_beta`, `market.price_movement_lambda`, `tower.cost.c`, `tower.cost.a`, `tower.cost.h0` carry it; `deposit.surface_size` (\(S_0\)), `forest.timber_per_cell_max` (\(B_{\max}\)), `sluice.discharge_coefficient` (\(C_d\)), `unit.resistance` (\(r\)), `tower.range_base` (\(R_0\)) do not.
   - Upper limit: `_max` (`unit.soldiers_max`, `ladder.stack_soldiers_max`, `rewind.pause_max`, `storage.granary_max`) and `cap` (`spy.cap`, `farm.permaculture.yield_cap`).
   - Time: `_time` (`gate.open_time`, `mud.drying_time`), `_interval`, `_duration` (`time_worm.portal_duration`), `_delay` (`tower.retake_fight_delay`), `_window`, and no word (`time_worm.portal_grace`).
   - Depth: 116 identifiers have two parts and 41 have three. `farm.yield_factor.standard` puts the variant last; `soldier.melee.cost` puts it in the middle; `wild_source.foraging_amount` and `storage.granary_max` join it to the last part with an underscore.
   No identifier is both an entry and the parent table of another entry.

9. **Class 2. No provisional entry cites a question, and the differences that the task found are not in `spec/questions.md`.** `spec/params.toml`, all 79 entries with `status = "provisional"`; `spec/questions.md` (no entry).
   `PLAN.md` Part 5.4, line 1231: "provisional: §21 lists the value as open, or the specification had to supply it. The entry cites the question that the owner answered." Part 5.7, line 1313: "A session that finds a contradiction or a gap in the GDD does not resolve it. It writes the finding into `spec/questions.md`".
   `docs/tasks/PP0-08.md` lists seven differences between §23 and the cited sections and says "They belong in `spec/questions.md`, which this task does not write." `STATUS.md` line 621 records this as open. `spec/README.md` defines no key for the citation (finding 18 of `docs/tasks/PP0-02-review.md`).

10. **Class 3. Two pairs of entries may stand for one number each; the GDD does not decide it.**
    - `sight.empty_building` 5 (line 631) and `sight.worker` 5 (line 609). §10.6, line 1393: "Buildings that do not fire see 5 cells, as far as the workers who staff them."
    - `sight.spy` 10 (line 616) and `sight.worker` 5. §10.6, line 1393: "Workers have \(R_0=5\) and spies 10, twice a worker's."
    The GDD states each number and also states the relation, and does not say which of the two is the rule.

11. **Class 3. Entries whose row cites a section other than the one that states the number, and values stored without "about".**
    - `sluice.hit_points` (line 1199): `gdd = "§5.7"`, as the row. §7.8 states "Its hit points are open (§21)", and §21 line 2713 cites "§5.7, §7.8".
    - `spy.convert_time.unit` and `spy.convert_time.building` (lines 753 to 767): both have `gdd = "§12.3, §12.5"`. §12.3 states the unit time, §12.5 the building time.
    - `soldier.hit_points` and `soldier.damage_rate` (lines 550 to 562): `gdd = "§5.7"`. §5.7 uses the numbers as an example ("Example with soldiers of 100 hit points dealing 10 damage per second"); no section states them as a rule.
    - `sluice.discharge_coefficient` (line 373): `value = "0.6"`, `decided`. §7.8, line 907: \(C_d\approx0.6\). `glider.launch_time` (line 827): `value = "1"`. §13.7, line 1820: "about 1 s (provisional)". Both notes say so.
    - `glider.cost.*` (lines 777 to 796): `provisional`, as the row at line 2892. §13.6 states the cost without reservation and §21 does not list it. The difference is inside the GDD.
    `docs/tasks/PP0-08.md` lists the first, third and fourth of these.

12. **Class 3. Units that do not fit the number, and units that the GDD does not state.** `spec/README.md` line 167: "The text `not stated in GDD` where `GDD.md` gives no unit."
    - `spy.combo.work_rate_offset` (line 955): `value = "1"`, `unit = "times the rate of a worker"`. In the formula of the entry, "(n + 1) * rate of a worker", the number 1 is added to a count of spies.
    - The GDD gives no unit for these, and the entries state one: `hospital.capacity` "units" (line 674), `time_worm.speed` "cells per second" (line 906), `unit.swim_speed` "cells per second" (line 366), `mutant.structure_hit_rate` "hits per second" (line 1171), `spy.proximity_mine_range` "cells" (line 1178), and "s" for the times of digging, mining, production, conversion and glider building. Other entries without a stated unit hold `not stated in GDD` (`pump.flow_rate`, `storage.*`, `deposit.surface_size`, `market.price_movement_lambda`, `worker.cost`). The rule of the README is applied to some entries and not to others.

13. **Class 3. `wall.cost_fraction_beta` uses `range` for a mathematical condition.** `spec/params.toml` line 113.
    `PLAN.md` Part 5.4, line 1227: `range` holds "limits for balance searches". §5.2: \(0<\beta<1\).
    The entry has `range = ["0", "1"]`, and its note says both limits are excluded. It is the only entry with `range`. A balance search that takes the limits as allowed values would test \(\beta=0\) and \(\beta=1\).

14. **Class 3. `ladder.reach_max` holds an expression of identifiers in `formula`.** `spec/params.toml` line 206.
    `spec/README.md` line 171: `formula` is "The formula in which the number is a constant, as plain text". §5.6: \(L=3a+6b+1\), \(3a+6b\leq12\).
    The entry has `formula = 'ladder.stack_soldiers_max + ladder.reach_offset'`. All other entries give the formula of the GDD.

15. **Class 3. Numbers of the cited sections that have no entry.** `PLAN.md` Part 5.4: "one entry per number". The goal of `PP0-08` is one entry per row of §23, so these are outside the goal of the task. `docs/tasks/PP0-08.md` names the first five; the list is not complete.
    - Gravitational acceleration \(g\) of the sluice formula (§7.8, line 907); no value in the GDD, not in §21.
    - The exponent 3 of the tree growth curve (§8.4).
    - 2 to 8 players (§5.8, line 621).
    - The server speed of 20 times real time (§19.4).
    - The divisor 3 of \(T_{\mathrm{open}}=T_{\mathrm{close}}/3\) (§5.5; finding 4).
    - Automatic spy detection "within one cell" (§12.2, line 1604).
    - The yield \(Y_{\max}\) of a standard farm on fresh land (§8.2, line 975); no value in the GDD, not in §21, not in §23.
    - Metal "for every level above 7" of a tower (§4.2, line 235).
    - The base of the ducking and conversion formulas is \(e\); the three `formula_only` entries hold it in the formula text only.

## No difference found

- Every row of §23 (94 rows) has at least one entry, and every `gdd_rows` text equals the first cell of a row.
- The three entries cited by two rows (`tower.cost.c`, `tower.cost.a`, `tower.cost.h0`) are the same numbers in both rows.
- Formula text: apart from findings 4 and 14, the `formula` of every sampled entry states the formula of the cited section in plain text with the same constants (checked for `tower.cost.*`, `tower.range_base`, `tower.housing_offset`, `wall.underground.depth_cost`, `gate.cost`, `unit.height_*`, `gate.ducking_speed`, `ladder.reach_offset`, `farm.fertility_rate.*`, `forest.growth_time_constant`, `deposit.*`, `market.price_movement_lambda`, `unit.resistance`, `unit.range_*`, `spy.phasing_cost`, `spy.explosive_volume`, `recycle.recovery`).
- Status: apart from findings 2 and 3, the status of every sampled entry agrees with the row and with the cited section. Every entry with `value_missing = true` belongs to a value that §21 or the cited section calls open.
- The split of the group rows follows the cited sections: four resource buildings and five wild sources (§8.1), three soldier types and the worker (§11.1, §21), four kinds of structure (§5.7).
