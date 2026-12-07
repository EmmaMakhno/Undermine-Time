# `PP0-07` — Review of `spec/glossary.md`

Review session for the check "R" of `docs/tasks/PP0-07.md`. Read in full: `CLAUDE.md`, `docs/tasks/PP0-07.md`, `spec/glossary.md`, `GDD.md`. Nothing was corrected. This file is the only file written.

Classes: 1 = wrong meaning, 2 = missing or wrong citation (a missing entry is counted here), 3 = wording (this includes a dropped condition that leaves the remaining text true, and a count or statement in the file or the task Result that does not match the file).

## Summary

| Check | Result |
|---|---|
| 1. Sample of 30 entries against the GDD | 15 agree with the GDD in definition and section. 15 have a finding: 1 of class 1, 5 of class 2, 9 of class 3. |
| 2. Rows of "Words the GDD uses for the same concept" | The table "Different words" has 27 rows. The task Result says 26; the task Result is wrong. `spec/glossary.md` states no count for this table. |
| 3. Alphabetical order | All 340 entries are in order under the rule the file states (capital letters and punctuation ignored, hyphen counted as a space, compared word by word). No entry is out of place and no entry is duplicated. The stated count of 340 is correct. Every entry ends with a section citation. |
| 4. 15 GDD terms searched for | 3 have an entry. 12 have none (findings 20 to 31). |

Findings by class: class 1: 1. Class 2: 17. Class 3: 13. Total 31.

## Check 1: the 30 entries sampled

| # | Entry | Cited | Result |
|---|---|---|---|
| 1 | attack alert | §18.8 | agrees |
| 2 | black market | §12.2 | finding 8 |
| 3 | breach | §5.7 | agrees |
| 4 | channel | §7.2, §7.3 | finding 11 |
| 5 | city center | §5.8, §16 | finding 4 |
| 6 | combo spy | §12.1 | agrees |
| 7 | drop-off | §8.1 | finding 5 |
| 8 | ducking speed | §5.5 | agrees |
| 9 | fertility | §8.2 | finding 10 |
| 10 | flooded unit | §7.6 | agrees |
| 11 | garrison | §10.4 | finding 2 |
| 12 | glider altitude | §13.2 | agrees |
| 13 | hill speed | §5.6, §10.5 | finding 14 |
| 14 | human chain | §6.2 | agrees |
| 15 | launch tower | §13.7 | finding 15 |
| 16 | ledger | §15.3, §19.5 | agrees |
| 17 | merge interface | §10.8 | finding 9 |
| 18 | metal ore | §3.2, §8.6 | finding 12 |
| 19 | passing rule | §5.5, §6.1 | agrees |
| 20 | permaculture | §8.2 | finding 3 |
| 21 | portal | §15.8 | finding 7 |
| 22 | range | §10.2 | finding 1 |
| 23 | repair (of a breach) | §5.7 | finding 6 |
| 24 | siege brute | §5.7 | agrees |
| 25 | snapshot | §19.5 | agrees |
| 26 | tower range | §4.3 | agrees |
| 27 | under-attack state | §5.5 | agrees |
| 28 | water channel | §7.2 | finding 13 |
| 29 | weapon range | §4.1 | finding 1 |
| 30 | zone of control | §5.8 | agrees |

The remaining entries were also read against the GDD while reading it in full. No further difference of meaning was found in them, but they were not compared with the same care as the 30 above.

## Findings

### Class 1

1. **weapon range** and **range**.
   - GDD: "weapon range" occurs 6 times (§1.1, §4.1, §4.6, §14.2, §14.4, §20 Phase 2), each time for a tower. A tower's range is `D = R_0 + h` with `R_0 = 6` and "is the same whatever the size of the unit in the top position" (§4.3). A unit's range is `R_attack(n) = 4.6 + 0.4 n` (§10.2). These are two different quantities.
   - Glossary: "weapon range — Same concept as range, the chosen word, used for towers. (§4.1)". The entry "range" gives the unit formula of §10.2 and says "the GDD also writes 'attack range' and 'weapon range'". The table row "range | attack range, weapon range" repeats this. The glossary has a separate entry "tower range" (§4.3), which is the concept "weapon range" names.
   - Class 1.

### Class 3 (sample entries)

2. **garrison**.
   - GDD: no sentence defines "garrison". §10.4 "Tower garrisons" states that one unit holds the top position and fires the weapon, and in the same paragraph that workers and soldiers are housed in the lower levels. §4.5 and §5.7 use "garrison" for the unit that fires ("the damage per second of one tower's garrison"). §1.2 writes "garrison positions", and §12.2 writes "A spy housed in an enemy tower sees its garrison", which can mean the units inside the tower.
   - Glossary: "The unit that holds a tower's top position and fires its weapon. Chosen word; the GDD also writes 'top unit'. (§10.4)". The entry states the identity of "garrison" and "top unit" as a GDD definition. The task Result (finding 5 there) records the doubt, and the entry does not.
   - Class 3. The reading is the one most GDD uses support, but it is an inference and the entry does not say so.

3. **permaculture**.
   - GDD: §8.2 "is the only way to bring depleted land back". §8.4 "Forest restores land only when it is burned instead of cut", and a forest burned at harvest age "gives fresh land".
   - Glossary: "it is the only way to restore depleted land. (§8.2)".
   - Class 3. The glossary restates §8.2 correctly; §8.4 gives a second way. The two GDD sections disagree, and the glossary does not note it.

4. **city center**.
   - GDD §5.8: "Accepts every gathered ordinary resource, and time crystals while the player has no time tower (§15.7), and stores a bare minimum of each".
   - Glossary: "accepts every gathered ordinary resource and stores a bare minimum of each". The time crystal condition is dropped.
   - Class 3.

5. **drop-off**.
   - GDD §8.1: the nearest building that stores the resource is "a city center or one of the resource's own buildings. Time crystals go to the time tower; only a player with no time tower drops crystals at a city center (§15.7)."
   - Glossary: "A worker carries what it gathers to the nearest building that stores that resource, and goes on to the next nearest if that building is full." The time crystal rule is dropped.
   - Class 3.

6. **repair (of a breach)**.
   - GDD §5.7 rule 3: the rubble returns the recycling fraction of the stone; "the remaining 37% comes from the player's stock"; repair "cannot proceed while an enemy unit stands in the breach".
   - Glossary: gives the rubble, the recycling fraction and the time. The two conditions quoted above are dropped.
   - Class 3.

7. **portal** (and **grace period**).
   - GDD §15.8: after the 60 s grace period "a unit that crosses loses 1% of its maximum hit points for each second since the grace period ended".
   - Glossary: "portal" gives the teleport and the 100 s; "grace period" gives the harmless first 60 s. Neither entry states the damage after the grace period.
   - Class 3.

8. **black market**.
   - GDD §12.2: "The stock stays available while that spy lives and keeps working in the enemy's zone."
   - Glossary: gives the stock, the price and no slippage. The condition quoted above is dropped.
   - Class 3.

9. **merge interface**.
   - GDD §10.8: the interface lists every regrouping into units of at most 6 soldiers that are not siege brutes, "plus, for a selected brute, its splits that keep brutes".
   - Glossary: gives the first part only.
   - Class 3.

10. **fertility**.
    - GDD: §8.2 "Each farm cell has a fertility F". §3.2 "Each surface cell also holds its fertility". §8.4 applies F to forest cells and to wild forest.
    - Glossary: "A value of each farm cell". This follows §8.2 and is narrower than §3.2 and §8.4.
    - Class 3.

### Class 2 (sample entries)

11. **channel**.
    - GDD: "Channels are not automatically exclusive to the player who constructed them. An opponent can use a functioning water channel." is §7.4.
    - Glossary: "any player can use it", cited (§7.2, §7.3). §7.4 is not cited.
    - Class 2.

12. **metal ore**.
    - GDD: "Stone, metal ore, and time crystals cannot be dug. A worker removes a cube of them only by mining it" is §6.2.
    - Glossary: "A terrain material that cannot be dug and is mined", cited (§3.2, §8.6). §6.2 is not cited.
    - Class 2.

13. **water channel**.
    - GDD: the words "water channel" do not occur in the body of §7.2. They occur in §1.1, §1.3, §7.1, §7.3, §7.4, §7.5, §7.6, §7.7, §10.5, §16, §17.2 and §22. §16 writes "Water channels (§7.2)", so the GDD itself points to §7.2 for the concept.
    - Glossary: "Same concept as channel, the chosen word. (§7.2)". The table row also gives §7.2 only.
    - Class 2.

14. **hill speed**.
    - GDD: the term "hill speed" occurs in §6.4, §20 Phase 2 and §23. §5.6 writes "at the same speed as it climbs a hill (§10.5)" and §10.5 gives the 90% and 110% without the term.
    - Glossary: cited (§5.6, §10.5). The rule is in those sections; the term is in neither. §6.4 is not cited in the entry.
    - Class 2.

15. **launch tower**.
    - GDD: no sentence defines "launch tower". It first occurs in §13.2 ("one above the launch tower's top") and §13.4, where it means the tower a glider was launched from. §13.7 uses "launch towers" and defines nothing.
    - Glossary: "A tower with a launchpad top. (§13.7)". The meaning agrees with §13.6 ("Only a tower with a glider launchpad top builds and launches gliders"), which is not cited; §13.7 is not the place of definition or of first use.
    - Class 2.

### Class 3 (counts and statements about the file)

16. **Count of same-concept groups.**
    - File: the table "Different words" has 27 rows (level; nominal ground surface; garrison; ladder; pile; backfilling; structural state; channel; range; merging; combined unit; mixed dual; hill speed; map state; barracks; tech tree; building conversion; launchpad top; launch tower; counter (rewind); attack alert; godot-rust; enemy; soldier; hit points; eliminated; recruit).
    - Task Result: "26 groups of different words". `spec/glossary.md` gives no number.
    - The true count is 27. The task Result is the place that is wrong.
    - Class 3.

17. **Count of terms used without definition.**
    - File: the table "Terms used without definition" has 45 rows.
    - Task Result: "43 rows".
    - The task Result is wrong.
    - Class 3.

18. **"Both words have an entry."**
    - Glossary, introduction: "Where the GDD uses two words for one concept, both words have an entry." The sentence after the table says four pairs (enemy, soldier, hit points, recruit) have no entry.
    - File: these other words in the table have no entry: "heap", "take over", "glider launchpad top", "glider launch tower", "cancel", "alert", "defeated". The row "eliminated | defeated" has the entry "elimination", not "eliminated".
    - Class 3.

19. **Short forms.**
    - File: of the short forms in the table "Short forms", four have their own entry ("brute", "crystal", "sluice", "zone"). The others have none: "segment", "sight", "torso symbol", "symbol", "spy charge", "intelligence count", "reversible world state", "base type", "type". The introduction does not state which short forms get an entry.
    - In the row "launchpad top | glider launchpad top, launch platform | 9 and 3", three words have two counts. The GDD has "launchpad top" 9 times in all, of which "glider launchpad top" 2, and "launch platform" 3.
    - Class 3.

### Class 2 (check 4: GDD terms without an entry)

Fifteen terms were searched for. They were chosen while reading the GDD as terms that did not appear as entry headings, so the share that lacks an entry is not a measure of the whole glossary. Three have an entry: **pump** (§7.9), **crystal link** (§12.2), **ghost** (§18.9). Twelve have none:

20. **complete Melee-Magic-Ranged set** (complete set).
    - GDD: §5.7 "the soldiers that form complete Melee-Magic-Ranged sets"; "Leftover soldiers outside a complete set deal the ordinary 25%". §18.2 defines the number of complete sets: "k is the smallest of m, g, and r". §10.8 uses it for splitting brutes.
    - Glossary: no entry. The words occur inside "siege brute" and "hexagon (symbol step)".
    - Class 2.

21. **swimming** (and swimming speed).
    - GDD §7.6: "A flooded cell is passable only by swimming"; a flooded unit "swims by the shortest route to the nearest cell with air"; "Swimming speed is open (§21)". §23 lists "Swimming speed".
    - Glossary: no entry. The word occurs inside "flooded cell" and "flooded unit".
    - Class 2.

22. **discharge coefficient** (`C_d`) and **orifice equation**.
    - GDD §7.8: `Q = C_d A √(2g Δh)`, "the orifice equation"; "C_d ≈ 0.6 is the discharge coefficient of a sharp-edged opening". §23 lists "Sluice discharge coefficient C_d".
    - Glossary: no entry and no mention.
    - Class 2.

23. **yield factor** (`m`) and **`Y_max`**.
    - GDD §8.2: "Y_max is the yield of a standard farm on fresh land and m is the method's yield factor". §23 lists "Farm yield factor".
    - Glossary: no entry for either. Both occur inside "yield". The glossary gives `B_max` (§8.4) its own entry, so symbols are not treated the same way.
    - Class 2.

24. **`B_h`**.
    - GDD §8.4: "B_h is the timber any cell holds at harvest age", `B_h = B_max (1 − e^(−1))^3 ≈ 0.25 B_max`.
    - Glossary: no entry. The symbol occurs inside "slash and burn" without its definition.
    - Class 2.

25. **spy against spy**.
    - GDD §12.2: "A spy that attacks another spy has a strong advantage inside its own player's zone of control (§5.8), an even match outside every zone, and a disadvantage inside the other spy's zone", with provisional factors of 2 and 0.5. §23 lists "Spy against spy".
    - Glossary: no entry and no mention.
    - Class 2.

26. **tower weapon lockout**.
    - GDD §13.8 (section title and rule): "A tower cannot fire while it builds a glider. Launching a stored glider does not stop the tower firing." §20 Phase 9 uses the term.
    - Glossary: no entry and no mention.
    - Class 2.

27. **simultaneous requests**.
    - GDD §15.4: "Requests that arrive in the same server tick resolve as one: the longest request goes ahead, and the others are cancelled and their crystals refunded." §19.4 and §19.7 use the term.
    - Glossary: no entry. "request" does not state the rule.
    - Class 2.

28. **time-worm window**.
    - GDD: §19.5 names "the time-worm window" as a part of the ledger. §15.8 gives its content: the last 10 minutes on the match clock, within which rewinds are summed.
    - Glossary: no entry. The term occurs inside "ledger" without a definition.
    - Class 2.

29. **geology**.
    - GDD: §6.2 "Geology is hidden until a tunnel reaches it (§18.5)"; §18.5 "Geology is discovered by digging. An underground cell's material and any deposit in it become known when an open cell beside it is in sight of one of the player's units"; §18.9 "Cells whose geology is still unknown".
    - Glossary: no entry, and the term is not in "Terms used without definition".
    - Class 2.

30. **`aarch64-unknown-none`**.
    - GDD §19.7: "`aarch64-unknown-none`, a 64-bit ARM processor with no operating system".
    - Glossary: no entry and no mention. Other names of §19.3 (`no_std`, the crates) have entries.
    - Class 2.

31. **technical decision** and **technical value**.
    - GDD §21 has four lists: "Design decisions", "Playtesting values", "Technical decisions", "Technical values".
    - Glossary: entries for "design decision" and "playtesting value" only.
    - Class 2.

Also seen without an entry while searching, not counted among the 15: "glider cost" (§13.6, §23), "module" (§19.8: "A module is compiled into the engine itself"), "fight model" (§10.2, used in §10.7 and §10.10), `S_0` (§8.5), `H_0` (§4.2).

## Check 3 in detail

The entries were compared in pairs by a script, with capital letters and punctuation removed and a hyphen turned into a space. Under comparison word by word, which is what "a hyphen counts as a space" implies, no pair is out of order. Under comparison letter by letter with spaces ignored, 8 pairs would be in the other order (auto-merge / automatic detection; launch tower / launchpad top; merge interface / merged unit; open zone / opening (drawn); range head start / Ranged; see-through ground / seeded random generator; time worm / timed mine; work under disguise / worker). This is not a finding, because the file states its rule; the file does not say in words that it compares word by word.
