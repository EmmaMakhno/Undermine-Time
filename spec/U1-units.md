# U1 Soldier units

## 1. Header

- Systems: `U-UNIT`
- GDD sections: §5.5, §10.1, §10.2, §10.3
- Needs: F1-numbers-time-jobs.md, F2-state-snapshots.md, F3-parameters-match-setup.md
- Status: reviewed
- Version: 3

## 2. Function

Every unit of a match is a soldier unit, a worker or a spy, and it belongs to one player. A soldier unit holds from one soldier up to the largest size, in any mix of Melee, Ranged and Magic soldiers. Its hit points are one count for the whole unit, the same amount for each of its soldiers. Each soldier gives the unit one attack of its own damage type and resists one other damage type, so that a unit with several soldiers of one type takes much less of the damage that type resists. A larger unit reaches farther and stands taller: its range grows with each soldier, and its height grows by one level for every few soldiers, so that large units need tall gates.

## 3. Coverage of the GDD

| GDD section | Sentence | Stated by |
|---|---|---|
| §5.5 | A gate is an opening in a wall through which units move. | Other file: `S6-gates-attack-alert.md` states the gate |
| §5.5 | Gate height \(G\) is the height of the opening, in levels. | Other file: `S6-gates-attack-alert.md` states the gate height |
| §5.5 | A player can build a gate in two ways: | Other file: `S6-gates-attack-alert.md` states the placement of a gate |
| §5.5 | Insert it into an existing wall segment. | Other file: `S6-gates-attack-alert.md` states the placement of a gate |
| §5.5 | Build it first as a standalone node, then connect walls to it, | Other file: `S6-gates-attack-alert.md` states the placement of a gate |
| §5.5 | A gate's height may exceed the height of the wall it sits in. | Other file: `S6-gates-attack-alert.md` states the gate height |
| §5.5 | The owner opens and closes a gate. | Other file: `S6-gates-attack-alert.md` states who opens and closes a gate |
| §5.5 | An open gate lets any unit pass, including enemy units, under | Other file: `S6-gates-attack-alert.md` states which units pass an open gate |
| §5.5 | A closed gate blocks every unit. | Other file: `S6-gates-attack-alert.md` states which units pass a gate |
| §5.5 | An open gate is therefore a route into the owner's zone | Explanation: consequence of the access to a gate, which `S6-gates-attack-alert.md` states |
| §5.5 | A gate opens fast and closes slowly. | Other file: `S6-gates-attack-alert.md` states the opening time and the closing time |
| §5.5 | It closes in \(T_{\mathrm{close}}=3\) s (provisional) and opens in a third | Other file: `S6-gates-attack-alert.md` states the opening time and the closing time |
| §5.5 | The closing time is the number that testing tunes; the opening | Other file: `S6-gates-attack-alert.md` states the opening time and the closing time |
| §5.5 | The closing time is long enough that an enemy unit following | Other file: `S6-gates-attack-alert.md` states the opening time and the closing time |
| §5.5 | A gate cannot close while any unit is inside the opening. | Other file: `S6-gates-attack-alert.md` states the closing of a gate |
| §5.5 | Closing pauses and resumes once the opening is clear. | Other file: `S6-gates-attack-alert.md` states the closing of a gate |
| §5.5 | When the owner orders a gate to close, the owner's own units | Other file: `S6-gates-attack-alert.md` states how units leave a closing gate |
| §5.5 | Each unit leaves toward one side: | Other file: `S6-gates-attack-alert.md` states how units leave a closing gate |
| §5.5 | A unit with an order to go out continues out. | Other file: `S6-gates-attack-alert.md` states how units leave a closing gate |
| §5.5 | Otherwise, if the owner is under attack, the unit moves inward, | Other file: `S6-gates-attack-alert.md` states how units leave a closing gate |
| §5.5 | Otherwise, the unit continues in its current direction of travel. | Other file: `S6-gates-attack-alert.md` states how units leave a closing gate |
| §5.5 | A player is under attack while any enemy unit has attacked | Other file: `S6-gates-attack-alert.md` states the under-attack state |
| §5.5 | An attack on a wall counts only if one of the player's | Other file: `S6-gates-attack-alert.md` states the under-attack state |
| §5.5 | The same state triggers the attack alert (§18.8). | Other file: `S6-gates-attack-alert.md` states the under-attack state and the attack alert |
| §5.5 | Enemy units do not move aside. | Other file: `S6-gates-attack-alert.md` states the closing of a gate |
| §5.5 | An enemy unit in the opening stops the gate closing until | Other file: `S6-gates-attack-alert.md` states the closing of a gate |
| §5.5 | Consequence: a defender cannot shut the gate behind a sortie in | Explanation: consequence of the closing of a gate, which `S6-gates-attack-alert.md` states |
| §5.5 | The owner's own units never hold a gate open against a | Explanation: consequence of the closing of a gate and of the size class of U-UNIT.016 |
| §5.5 | Under attack, units default to retreating inside, so a player who | Explanation: consequence of how units leave a closing gate, which `S6-gates-attack-alert.md` states |
| §5.5 | A gate of height \(G\) costs the same as a tower of | Other file: `S6-gates-attack-alert.md` states the cost of a gate |
| §5.5 | Each additional level of opening height therefore costs more than the | Explanation: consequence of the cost of a gate, which `S6-gates-attack-alert.md` states |
| §5.5 | A unit made of \(n\) merged soldiers (§10.3) has height: | U-UNIT.004, U-UNIT.015, U-UNIT.017, U-UNIT.018 |
| §5.5 | Height rises by 1 for every 3 soldiers merged. | U-UNIT.015 |
| §5.5 | A size of 1, or a size that is a multiple of 3, is a full size. | U-UNIT.016, U-UNIT.017 |
| §5.5 | Every other size is an interim size. | U-UNIT.016 |
| §5.5 | A unit of size \(n\) at a gate of height \(G\): | Other file: `S6-gates-attack-alert.md` states the passing rule at a gate |
| §5.5 | \(G<S(n)\): the unit cannot pass. | Other file: `S6-gates-attack-alert.md` states the passing rule at a gate |
| §5.5 | \(G=S(n)\) and full size: the unit passes at normal speed. | Other file: `S6-gates-attack-alert.md` states the passing rule at a gate |
| §5.5 | \(G=S(n)\) and interim size: the unit ducks and passes at reduced speed. | Other file: `S6-gates-attack-alert.md` states the passing rule at a gate |
| §5.5 | Units queued behind it wait, so the flow of units through | Other file: `S6-gates-attack-alert.md` states the passing rule at a gate |
| §5.5 | \(G>S(n)\): the unit passes at normal speed. | Other file: `S6-gates-attack-alert.md` states the passing rule at a gate |
| §5.5 | An interim unit therefore moves at normal speed only through a | Explanation: consequence of U-UNIT.015, U-UNIT.016 and the passing rule at a gate |
| §5.5 | The largest unit that passes a gate of height \(G\) at normal | Other file: `S6-gates-attack-alert.md` states the ducking speed |
| §5.5 | A unit with \(k\) soldiers more than \(n_G\) passes at: | Other file: `S6-gates-attack-alert.md` states the ducking speed |
| §5.5 | One soldier over gives about 37% speed. | Explanation: a result of the formula of the ducking speed, rounded to whole percent |
| §5.5 | Two soldiers over gives about 14% speed. | Explanation: a result of the formula of the ducking speed, rounded to whole percent |
| §5.5 | Three soldiers over raises the unit's height above \(G\), so the unit | Explanation: consequence of U-UNIT.015 and the passing rule at a gate |
| §5.5 | 1 \| 1 | U-UNIT.015, U-UNIT.016 |
| §5.5 | 2 \| 1 | U-UNIT.015, U-UNIT.016 |
| §5.5 | 3 \| 2 | U-UNIT.015, U-UNIT.016 |
| §5.5 | 4 \| 2 | U-UNIT.015, U-UNIT.016 |
| §5.5 | 5 \| 2 | U-UNIT.015, U-UNIT.016 |
| §5.5 | 6 \| 3 | U-UNIT.015, U-UNIT.016 |
| §5.5 | The formula \(v_0e^{-k}\) is the rule. | Other file: `S6-gates-attack-alert.md` states the ducking speed |
| §5.5 | The percentages in this table and in the breach table of | Explanation: the results of the formula of the ducking speed, rounded to whole percent |
| §5.5 | Consequence: merging trades mobility through the player's own fortifications for | Explanation: consequence of U-UNIT.015 and the passing rule at a gate |
| §5.5 | A unit made of one melee, one ranged, and one magic soldier | U-UNIT.015 |
| §5.5 | A player who merges must build gates at least as tall | Explanation: consequence of U-UNIT.015, the passing rule at a gate and the cost of a gate |
| §5.5 | Interim-sized units clog narrow gates and slow every unit queued behind | Explanation: consequence of U-UNIT.016 and the passing rule at a gate |
| §10.1 | A **soldier** is one Melee, Ranged or Magic fighter. | U-UNIT.003 |
| §10.1 | A **unit** is anything a player selects and orders as one | U-UNIT.001, U-UNIT.002, U-UNIT.005, U-UNIT.019 |
| §10.1 | **Hit points** are the damage a unit or structure can take | U-UNIT.007, U-UNIT.008, U-UNIT.009, U-UNIT.020, U-UNIT.021 |
| §10.1 | The military has three base unit types: Melee, Ranged, and Magic. | U-UNIT.003 |
| §10.1 | Each type defeats one other type and loses to the third, | Other file: `U4-combat.md` states the fights and their results |
| §10.1 | Ranged defeats Melee. | Other file: `U4-combat.md` states the fights and their results |
| §10.1 | Melee defeats Magic. | Other file: `U4-combat.md` states the fights and their results |
| §10.1 | Magic defeats Ranged. | Other file: `U4-combat.md` states the fights and their results |
| §10.2 | Each base type deals one damage type and resists the damage | U-UNIT.010, U-UNIT.012 |
| §10.2 | Ranged \| Ranged damage | U-UNIT.010, U-UNIT.012 |
| §10.2 | Melee \| Melee damage | U-UNIT.010, U-UNIT.012 |
| §10.2 | Magic \| Magic damage | U-UNIT.010, U-UNIT.012 |
| §10.2 | Resistance \(r=0.33\) is the fraction of incoming damage of a resisted | U-UNIT.013, U-UNIT.018 |
| §10.2 | Resistance stacks: a unit with \(k\) soldiers that resist a damage | U-UNIT.012, U-UNIT.013 |
| §10.2 | One Melee soldier takes 67% of magic damage, two take 45%, | U-UNIT.013 |
| §10.2 | The winner of a base matchup wins because it resists the | Explanation: reason for the results of the fights, which follow from U-UNIT.012 and U-UNIT.013 |
| §10.2 | In a one-on-one fight between two singles with equal hit points | Other file: `U4-combat.md` states the fights and their results |
| §10.2 | Every soldier of every type has 100 hit points and deals | U-UNIT.007, U-UNIT.011 |
| §10.2 | These are starting values. | Explanation: the two numbers are provisional parameters, which a balance change can change (`Q-GEN-007`) |
| §10.2 | Testing is expected to lower the damage per second so that | Explanation: states how testing tunes a provisional parameter |
| §10.2 | Any change keeps the symmetry rule below. | Explanation: a condition on a later change of the parameters, no rule of the game |
| §10.2 | A unit deals its damage in separate hits. | Other file: `U4-combat.md` states the hits and the strikes of an attack |
| §10.2 | Each attack of a unit is a row of strikes. | Other file: `U4-combat.md` states the hits and the strikes of an attack |
| §10.2 | A strike is the act that brings one hit to the target: | Other file: `U4-combat.md` states the hits and the strikes of an attack |
| §10.2 | A strike takes the strike time \(t_{\mathrm{strike}}=0.5\) s (provisional), which is | Other file: `U4-combat.md` states the hits and the strikes of an attack |
| §10.2 | The first strike of an attack starts in the tick in which | Other file: `U4-combat.md` states the hits and the strikes of an attack |
| §10.2 | The hit lands in the tick in which the strike ends, and | Other file: `U4-combat.md` states the hits and the strikes of an attack |
| §10.2 | Each further strike starts \(t_{\mathrm{hit}}\) seconds after the start of the | Other file: `U4-combat.md` states the hits and the strikes of an attack |
| §10.2 | \(t_{\mathrm{hit}}=1\) s (provisional) and is the same for every unit, | Other file: `U4-combat.md` states the hits and the strikes of an attack |
| §10.2 | A hit deals the damage per second times \(t_{\mathrm{hit}}\), before resistance. | Other file: `U4-combat.md` states the damage of a hit |
| §10.2 | Testing tunes both times (§21); \(t_{\mathrm{strike}}\) is never above \(t_{\mathrm{hit}}\). | Other file: `U4-combat.md` states the hits and the strikes of an attack |
| §10.2 | A strike that has started cannot miss: its hit lands also | Other file: `U4-combat.md` states the hits and the strikes of an attack |
| §10.2 | A strike is broken off, and its hit does not land, | Other file: `U4-combat.md` states the hits and the strikes of an attack |
| §10.2 | Hits that land in the same tick all land, also the | Other file: `U4-combat.md` states the hits and the strikes of an attack |
| §10.2 | Every fight result this document states, in this section, in §5.7, | Other file: `U4-combat.md` states the fights and computes their results, task `PP3-50` |
| §10.2 | With hits, a fight that the even flow decides by less | Explanation: consequence of the hits, which `U4-combat.md` states |
| §10.2 | The results are computed again with the provisional \(t_{\mathrm{hit}}\) and | Explanation: states how the GDD is kept up to date, no rule of the game |
| §10.2 | A one-soldier unit has a range of 5 cells and moves | U-UNIT.014 |
| §10.2 | Melee soldiers fight with whips that reach as far as the | U-UNIT.014 |
| §10.2 | Range grows by 0.4 cells for each soldier beyond the first: | U-UNIT.014 |
| §10.2 | 5 cells for 1 soldier, 5.8 for 3, 7 for 6. | U-UNIT.014 |
| §10.2 | Range is a straight-line distance between unit centres, so half cells | Other file: `U4-combat.md` states when a target is in range |
| §10.2 | Every unit moves at the same speed whatever its size. | Other file: `U2-movement.md` states the speed of movement |
| §10.2 | Going uphill a unit moves at 61.8% of that speed and | Other file: `U2-movement.md` states the speed of movement on a hill |
| §10.2 | When a smaller unit walks up to a larger one, the | Explanation: consequence of U-UNIT.014 and of the strikes, which `U4-combat.md` states |
| §10.2 | Both units have the same strike time, so the first hit | Explanation: consequence of U-UNIT.014 and of the strikes, which `U4-combat.md` states |
| §10.2 | Fights between equal sizes run as the one-on-one exchange described | Other file: `U4-combat.md` states the fights and their results |
| §10.2 | The step of 0.4 cells is set so that the head | Explanation: reason for the value of the range step |
| §10.2 | The closest of them are three 5-soldier against 6-soldier fights, | Other file: `U4-combat.md` states the fights and their results |
| §10.2 | On flat ground any step up to 0.43 cells keeps all | Explanation: results of other values of the range step, no rule of the game |
| §10.2 | The limit scales with approach speed: a unit approaching uphill (61.8% | Explanation: results of other speeds of approach, no rule of the game |
| §10.2 | This is accepted: an attacker can choose its approach. | Explanation: reason for accepting the results of the sentence before |
| §10.2 | Every rule treats the three types the same way. | Explanation: the rules of this file state each base unit type alike, U-UNIT.010 and U-UNIT.012 |
| §10.2 | Rotating the type names through the cycle (Ranged to Melee, Melee | Explanation: consequence of the symmetry of the rules |
| §10.2 | Any new rule must keep this property. | Explanation: a condition on later rules, no rule of the game |
| §10.2 | Resistance must stay below \(\frac13\) for every unit of 2 or | Explanation: reason for the decided value of the resistance and a condition on a later change of it; no match can use another value (F-PARAM.005), and U-UNIT.018 does not check the limit, as section 11 states |
| §10.2 | At \(r=\frac13\) each same-type triple ties with the same-type dual of | Explanation: reason for the value of the resistance |
| §10.3 | Friendly units can merge into one stronger combined unit. | Other file: `P1-production-combining.md` states merging |
| §10.3 | Merging exchanges unit count for individual power. | Explanation: consequence of merging and of U-UNIT.007 and U-UNIT.010 |
| §10.3 | Two soldiers of different types merge into one of three mixed | U-UNIT.003 |
| §10.3 | Melee-ranged \| Melee and ranged damage | U-UNIT.010, U-UNIT.012 |
| §10.3 | Melee-magic \| Melee and magic damage | U-UNIT.010, U-UNIT.012 |
| §10.3 | Magic-ranged \| Magic and ranged damage | U-UNIT.010, U-UNIT.012 |
| §10.3 | A mixed dual: | Explanation: introduces the list of three items that follows |
| §10.3 | Has double the hit points of a single. | U-UNIT.007 |
| §10.3 | Keeps both resistances of the two soldiers it is made from. | U-UNIT.012 |
| §10.3 | Keeps the attacks of both soldiers, so it deals both damage types. | U-UNIT.010 |
| §10.3 | Two soldiers of the same type merge into Ranged-ranged, Melee-melee, or | U-UNIT.003 |
| §10.3 | A same-type dual has double hit points, two attacks of its | U-UNIT.007, U-UNIT.010, U-UNIT.012, U-UNIT.013 |
| §10.3 | It fights exactly as two singles of that type fighting together, | U-UNIT.006, U-UNIT.010 |
| §10.3 | The cycles that follow from resistance are shown in the diagram | Explanation: refers to the diagram that follows |
| §10.3 | ![Unit matchup cycles](docs/unit-matchups.svg) | Explanation: a diagram of the cycles that the list after it states |
| §10.3 | **Base cycle:** Ranged defeats Melee, Melee defeats Magic, Magic defeats Ranged. | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **Mixed dual cycle:** Melee-ranged defeats Melee-magic, Melee-magic defeats Magic-ranged, | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | In each of these fights the winner resists both of the | Explanation: consequence of U-UNIT.010 and U-UNIT.012 |
| §10.3 | **Same-type dual cycle:** Ranged-ranged defeats Melee-melee, Melee-melee defeats Magic-magic, | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **Dual against single:** every dual, mixed or same-type, defeats every single | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | A same-type dual against a single of its counter type is | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | Example: Melee-melee deals \(2d(1-r)\) to a Ranged soldier and takes | U-UNIT.010, U-UNIT.013 |
| §10.3 | **Counter:** each mixed dual lacks resistance to exactly one damage type. | U-UNIT.012 |
| §10.3 | Two soldiers of that type defeat it, either as two singles | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | Ranged counters Melee-ranged, Melee counters Melee-magic, and Magic counters Magic-ranged. | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | Against two soldiers of either other type, the mixed dual still | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **Same-type dual against mixed dual:** a same-type dual defeats only the | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | Ranged-ranged defeats Melee-ranged and loses to Melee-magic and Magic-ranged. | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | Add up the damage each unit deals per attack round, which | Other file: `U4-combat.md` states the attack round and the fights |
| §10.3 | The unit with the higher total wins, because both have equal | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | Example: Magic-magic against Melee-ranged. | Explanation: introduces the example that follows |
| §10.3 | Magic-magic deals two magic attacks, each reduced once by the Melee | U-UNIT.010, U-UNIT.013 |
| §10.3 | Melee-ranged deals one melee attack in full and one ranged attack | U-UNIT.010, U-UNIT.013 |
| §10.3 | Melee-ranged wins and keeps 8% of its hit points. | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **Full matchup list** at \(r=0.33\). | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | Each row lists every unit that the row's unit beats, with | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **Ranged** \| Melee (33%) | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **Melee** \| Magic (33%) | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **Magic** \| Ranged (33%) | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **Ranged-ranged** \| Ranged (75%), Melee (89%), Magic (63%) | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **Melee-melee** \| Ranged (63%), Melee (75%), Magic (89%) | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **Magic-magic** \| Ranged (89%), Melee (63%), Magic (75%) | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **Melee-ranged** \| Ranged (70%), Melee (83%), Magic (80%) | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **Melee-magic** \| Ranged (80%), Melee (70%), Magic (83%) | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **Magic-ranged** \| Ranged (83%), Melee (80%), Magic (70%) | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | Among the six duals, each mixed dual wins 3 and loses | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | No two different units tie. | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | A mixed dual defeats the two same-type duals whose damage it | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | A same-type dual defeats the mixed dual that does not resist | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | Consequence: a mixed dual beats more matchups than a same-type dual, | Explanation: consequence of the results of the fights |
| §10.3 | A player answers an enemy mixed dual with two soldiers of | Explanation: consequence of the results of the fights |
| §10.3 | Three soldiers merge into one of ten triples: | U-UNIT.003, U-UNIT.005 |
| §10.3 | Three of one type: Melee-melee-melee, Magic-magic-magic, Ranged-ranged-ranged. | U-UNIT.003 |
| §10.3 | Two of one type and one of another: Melee-melee-magic, Melee-melee-ranged, | U-UNIT.003 |
| §10.3 | One of each type: Melee-magic-ranged. | U-UNIT.003 |
| §10.3 | A triple has triple the hit points of a single, keeps | U-UNIT.007, U-UNIT.010, U-UNIT.012, U-UNIT.013 |
| §10.3 | A triple has height 2 (§5.5), so it cannot pass a | U-UNIT.015 |
| §10.3 | Every triple beats every single and every dual. | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | Among triples, each triple beats every triple not listed in its | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **Magic-magic-magic** \| ranged ×3 | U-UNIT.012 |
| §10.3 | **Melee-melee-melee** \| magic ×3 | U-UNIT.012 |
| §10.3 | **Ranged-ranged-ranged** \| melee ×3 | U-UNIT.012 |
| §10.3 | **Magic-magic-ranged** \| melee, ranged ×2 | U-UNIT.012 |
| §10.3 | **Magic-ranged-ranged** \| melee ×2, ranged | U-UNIT.012 |
| §10.3 | **Melee-magic-magic** \| magic, ranged ×2 | U-UNIT.012 |
| §10.3 | **Melee-melee-magic** \| magic ×2, ranged | U-UNIT.012 |
| §10.3 | **Melee-melee-ranged** \| magic ×2, melee | U-UNIT.012 |
| §10.3 | **Melee-ranged-ranged** \| magic, melee ×2 | U-UNIT.012 |
| §10.3 | **Melee-magic-ranged** \| magic, melee, ranged | U-UNIT.012 |
| §10.3 | Properties of the triples, at \(r=0.33\): | Explanation: introduces the list of two items that follows |
| §10.3 | **Melee-magic-ranged loses to nothing** of three soldiers or fewer. | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | It resists all three damage types, so every attack against it | U-UNIT.010, U-UNIT.012 |
| §10.3 | **Every other triple** beats 4 of the other 9 triples and | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | Stacked resistance makes the second and third soldier of a type | Explanation: consequence of U-UNIT.010 and U-UNIT.013 |
| §10.3 | Consequence: apart from Melee-magic-ranged, the choice of triple is a | Explanation: consequence of the results of the fights |
| §10.3 | Melee-magic-ranged is the strongest unit of three soldiers or fewer | Explanation: consequence of the results of the fights, and the reason for them |
| §10.3 | Its limits are its cost of three soldiers in one body, | Explanation: consequence of the cost of merging and of U-UNIT.015 |
| §10.3 | A controllable unit holds at most 6 soldiers. | U-UNIT.005, U-UNIT.018, U-UNIT.019 |
| §10.3 | A merge of more than 6 soldiers makes a mutant (§10.10). | Other file: `P1-production-combining.md` states the mutant that a merge of too many soldiers makes |
| §10.3 | Every mix of the three types is allowed: 15 mixes of | U-UNIT.005, U-UNIT.019 |
| §10.3 | The same rules apply at every size: hit points and attacks | U-UNIT.007, U-UNIT.010, U-UNIT.013, U-UNIT.020 |
| §10.3 | A unit of 4 or 5 soldiers has height 2, and | U-UNIT.015 |
| §10.3 | Large units are written by soldier count, for example 2 Melee | Explanation: a way of writing the name of a unit, no rule of the game |
| §10.3 | Up to 3 soldiers, every larger unit beats every smaller unit. | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | From 4 soldiers up, a smaller unit of the right counter | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | Each extra resisting soldier multiplies the damage let through by 0.67, | U-UNIT.010, U-UNIT.011, U-UNIT.013 |
| §10.3 | Example: 6 Magic against Melee units of each size: | Explanation: introduces the table that follows |
| §10.3 | 3 Melee \| 30% | U-UNIT.013 |
| §10.3 | 4 Melee \| 20% | U-UNIT.013 |
| §10.3 | 5 Melee \| 13.5% | U-UNIT.013 |
| §10.3 | Across all sizes, standing still from the start of the fight, | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | No smaller unit beats a larger unit that is twice its | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | Consequence: size alone does not decide a fight between large units. | Explanation: consequence of the results of the fights |
| §10.3 | A player facing a large unit of one type answers it | Explanation: consequence of the results of the fights |
| §10.3 | A large unit of one type is close to immune to | U-UNIT.013 |
| §10.3 | Wins against the other units of the same size: | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | In this table, "A beats B" refers to the base cycle: | Explanation: explains the words of the table that follows |
| §10.3 | 4 (14 enemies) \| 8: one soldier of each type plus | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | 5 (20 enemies) \| 13: 2 · 2 · 1 of all | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | 6 (27 enemies) \| 27: 2 Melee · 2 Magic · 2 Ranged. | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | **2 Melee · 2 Magic · 2 Ranged beats every other unit of every size, by design.** | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | It is meant to be the most powerful unit in the game. | Explanation: reason for the results of the fights |
| §10.3 | It plays the role at size 6 that Melee-magic-ranged plays at | Explanation: consequence of the results of the fights |
| §10.3 | **A unit of one type is the weakest of its size**, because | Other file: `U4-combat.md` states the fights and their results |
| §10.3 | `docs/matchups.html` lists every fight between all 83 units of 1 | Explanation: names a document that lists the results of the fights |
| §10.3 | Open it in a browser; GitHub shows only its source. | Explanation: says how to read the document, no rule of the game |
| §10.3 | The cards below cover units of 1 to 3 soldiers: | Explanation: introduces the list of three cards that follows |
| §10.3 | [Singles](docs/cards-singles.svg) | Explanation: a link to a card of the fights of singles |
| §10.3 | [Duals](docs/cards-duals.svg) | Explanation: a link to a card of the fights of duals |
| §10.3 | [Triples](docs/cards-triples.svg) | Explanation: a link to a card of the fights of triples |
| §10.3 | Fewer individual units. | Explanation: a consequence of merging |
| §10.3 | Less territorial coverage. | Explanation: a consequence of merging |
| §10.3 | Fewer towers can be garrisoned. | Explanation: a consequence of merging |
| §10.3 | Reduced ability to flank or occupy multiple positions. | Explanation: a consequence of merging |
| §10.3 | Unit height rises by 1 for every 3 soldiers merged. | U-UNIT.015 |
| §10.3 | Taller units need taller gates and tunnels (§5.5). | Explanation: consequence of U-UNIT.015 and the passing rule at a gate |

## 4. State

| Name | Type | Unit | Range | Start | Kind |
|---|---|---|---|---|---|
| `unit.kind` | one of: soldier unit, worker, spy; one for each unit | none | soldier unit, worker or spy | set by the rule that creates the unit (F-STATE.010) | reversible |
| `unit.owner` | whole number (F-FIX.001), one for each unit: the player number of the player to whom the unit belongs | none | 0 to `setup.player_count` minus 1 (U-UNIT.005) | set by the rule that creates the unit (F-STATE.010) | reversible |
| `unit.melee_soldiers` | whole number (F-FIX.001), one for each unit: the count of its Melee soldiers | soldiers | 0 to param:unit.size.soldiers_max (U-UNIT.005, U-UNIT.019) | set by the rule that creates the unit (F-STATE.010) | reversible |
| `unit.ranged_soldiers` | whole number (F-FIX.001), one for each unit: the count of its Ranged soldiers | soldiers | 0 to param:unit.size.soldiers_max (U-UNIT.005, U-UNIT.019) | set by the rule that creates the unit (F-STATE.010) | reversible |
| `unit.magic_soldiers` | whole number (F-FIX.001), one for each unit: the count of its Magic soldiers | soldiers | 0 to param:unit.size.soldiers_max (U-UNIT.005, U-UNIT.019) | set by the rule that creates the unit (F-STATE.010) | reversible |
| `unit.hit_points` | fixed-point number (F-FIX.002), one for each unit | hit points | 0 to the maximum hit points of the unit (U-UNIT.005, U-UNIT.007, U-UNIT.008, U-UNIT.009, U-UNIT.020) | set by the rule that creates the unit (F-STATE.010) | reversible |

## 5. Rules

### U-UNIT.001

A unit is one of three kinds: a soldier unit, a worker or a spy. `unit.kind` holds the kind of the unit.

Origin: GDD §10.1

### U-UNIT.002

Every unit belongs to one player: the player whose player number `unit.owner` holds. That player is the owner of the unit.

Origin: GDD §10.1

### U-UNIT.003

A soldier unit is made of soldiers of the three base unit types, Melee, Ranged and Magic. Its three soldier counts are `unit.melee_soldiers`, `unit.ranged_soldiers` and `unit.magic_soldiers`: the count of its Melee soldiers, of its Ranged soldiers and of its Magic soldiers.

Origin: GDD §10.1

### U-UNIT.004

The size of a unit, at the moment at which a rule reads it, is the sum of its three soldier counts.

Origin: GDD §5.5

### U-UNIT.005

A rule that creates a unit (F-STATE.010) does not create it if one of these would hold for the new unit: (a) a soldier count is below 0; (b) the unit is a soldier unit, and its size is 0 or above param:unit.size.soldiers_max; (c) the unit is a worker or a spy, and its size is above 0; (d) `unit.owner` is below 0, or is not below `setup.player_count` (F-SETUP.006); (e) `unit.hit_points` is below 0 or above the maximum hit points of the unit (U-UNIT.007). A unit that is not created adds no state entry and changes no state value, `state.next_identifier` included, as F-STATE.010 states for a thing that is not created; every other part of the rule that creates is evaluated.

Origin: GDD §10.1, §10.3

### U-UNIT.006

A soldier unit has one count of hit points for all its soldiers, `unit.hit_points`. A rule that lowers `unit.hit_points` of a soldier unit changes none of its soldier counts, also when `unit.hit_points` falls to 0.

Origin: GDD §10.3

### U-UNIT.007

The maximum hit points of a soldier unit, at the moment at which a rule reads them, are the exact product of its size and the exact value of the decimal text of param:soldier.base.hit_points, rounded once to a fixed-point number by F-FIX.019. The maximum hit points of a worker are those that `U3-workers-unit-behaviour.md` states for a worker, and the maximum hit points of a spy are those that `Y1-spies-detection.md` states for a spy.

Origin: GDD §10.1, §10.3

### U-UNIT.008

When a rule raises `unit.hit_points` of a unit by an amount, and `unit.hit_points` of the unit is above 0 at that moment, then in the step in which that rule is evaluated `unit.hit_points` becomes the sum of `unit.hit_points` and the amount (F-FIX.003). An amount below 0 is first replaced by 0. A sum above the maximum hit points of the unit (U-UNIT.007) is replaced by the maximum hit points. U-UNIT.021 holds for a unit whose `unit.hit_points` is 0.

Origin: GDD §10.1

### U-UNIT.009

When a rule lowers `unit.hit_points` of a unit by an amount, in the step in which that rule is evaluated, `unit.hit_points` becomes `unit.hit_points` minus the amount (F-FIX.003). An amount below 0 is first replaced by 0. A difference below 0 is replaced by 0.

Origin: GDD §10.1

### U-UNIT.010

A soldier unit has one attack for each of its soldiers, and each attack has the damage type of its soldier: at the moment at which a rule reads them, the unit has `unit.melee_soldiers` attacks of melee damage, `unit.ranged_soldiers` attacks of ranged damage and `unit.magic_soldiers` attacks of magic damage.

Origin: GDD §10.2

### U-UNIT.011

The damage per second of every attack of a soldier unit, before resistance, is param:soldier.base.damage_rate, whatever the damage type of the attack.

Origin: GDD §10.2

### U-UNIT.012

The resisting soldiers of a soldier unit for a damage type, at the moment at which a rule reads them, are its soldiers of the base unit type that resists that damage type: its Ranged soldiers for melee damage, its Melee soldiers for magic damage, and its Magic soldiers for ranged damage.

Origin: GDD §10.2

### U-UNIT.013

When a rule deals damage to a unit, damage of one of the three damage types or damage without a damage type, that rule lowers `unit.hit_points` of the unit by U-UNIT.009, as part of its own evaluation, by the damage taken. The damage taken is the exact value of the damage d that the rule deals, which is a fixed-point number, multiplied exactly by (1 minus r) to the power k and by the exact value of every damage factor that a rule states for that damage to that unit, and then rounded once to a fixed-point number by F-FIX.019. Here r is the exact value of the decimal text of param:unit.resistance.soldier_fraction, and k is the count of the resisting soldiers of the unit for the damage type of the damage (U-UNIT.012); k is 0 for a worker, for a spy and for damage without a damage type. A damage d below 0 is first replaced by 0.

Origin: GDD §10.2, §5.7, §9.1, §10.10, §12.1

### U-UNIT.014

The range of a soldier unit, at the moment at which a rule reads it, is the exact value of the decimal text of param:unit.range.base plus the exact product of the size of the unit and the exact value of the decimal text of param:unit.range.per_soldier, rounded once to a fixed-point number of cells by F-FIX.019.

Origin: GDD §10.2

### U-UNIT.015

The unit height of a soldier unit, in levels, at the moment at which a rule reads it, is the whole number param:unit.height.base plus the whole quotient (F-FIX.008) of the size of the unit divided by param:unit.height.soldiers_per_level. The sum is formed and limited as F-FIX.018 states.

Origin: GDD §5.5

### U-UNIT.016

At the moment at which a rule reads the size class of a soldier unit, a single has full size, and so has a soldier unit whose size divided by param:unit.height.soldiers_per_level leaves the remainder 0 (F-FIX.008). Every other soldier unit has interim size.

Origin: GDD §5.5

### U-UNIT.017

A worker and a spy have the unit height that U-UNIT.015 gives a single, and full size.

Origin: GDD §5.5

### U-UNIT.018

The build fails and produces no program if one of these holds: (a) param:unit.size.soldiers_max is below 1; (b) param:unit.height.soldiers_per_level is below 1; (c) the decimal text of param:unit.height.base holds a decimal point, so that the build does not read it as a whole number (F-FIX.021), or param:unit.height.base is below 1; (d) the exact value of the decimal text of param:unit.resistance.soldier_fraction is below 0 or above 1; (e) the exact value of the decimal text of param:soldier.base.hit_points is 0 or below; (f) the exact value of the decimal text of param:soldier.base.damage_rate is below 0; (g) the exact value of the decimal text of param:unit.range.base or of param:unit.range.per_soldier is below 0.

Origin: GDD §5.5, §10.2, §10.3

### U-UNIT.019

A rule that changes soldier counts of a unit changes none of them if one of these would hold for the unit afterwards: (a) a soldier count is below 0; (b) the unit is a soldier unit, and its size is 0 or above param:unit.size.soldiers_max; (c) the unit is a worker or a spy, and its size is above 0. Every other part of the rule that changes is evaluated.

Origin: GDD §10.1, §10.3

### U-UNIT.020

When a rule has changed soldier counts of a soldier unit (U-UNIT.019), and `unit.hit_points` of the unit is above its maximum hit points (U-UNIT.007) at the end of the evaluation of that rule, `unit.hit_points` is replaced by the maximum hit points, as the last part of the evaluation of that rule.

Origin: GDD §10.1, §10.3

### U-UNIT.021

When a rule raises `unit.hit_points` of a unit whose `unit.hit_points` is 0, `unit.hit_points` stays 0, whatever the amount.

Origin: GDD §10.1, §10.2

## 6. Parameters

- param:soldier.base.hit_points
- param:soldier.base.damage_rate
- param:unit.resistance.soldier_fraction
- param:unit.range.base
- param:unit.range.per_soldier
- param:unit.size.soldiers_max
- param:unit.height.base
- param:unit.height.soldiers_per_level

## 7. Commands and events

This file has no command and no event.

## 8. Interactions

| Rule | Kind | Other rule | State value |
|---|---|---|---|
| U-UNIT.002 | is read by | U-MOVE.008 | `unit.owner` |
| U-UNIT.002 | is read by | U-MOVE.017 | `unit.owner` |
| U-UNIT.004 | is read by | U-MOVE.007 | `unit.melee_soldiers` |
| U-UNIT.004 | is read by | U-MOVE.007 | `unit.ranged_soldiers` |
| U-UNIT.004 | is read by | U-MOVE.007 | `unit.magic_soldiers` |
| U-UNIT.004 | is read by | U-MOVE.027 | `unit.melee_soldiers` |
| U-UNIT.004 | is read by | U-MOVE.027 | `unit.ranged_soldiers` |
| U-UNIT.004 | is read by | U-MOVE.027 | `unit.magic_soldiers` |
| U-UNIT.013 | is changed by | U-MOVE.014 | `unit.hit_points` |

## 9. Tests

A probe, a test parameter file and "raw" in a name are those that section 9 of `F1-numbers-time-jobs.md` defines. A test build and the start of a case are those that section 9 of `F2-state-snapshots.md` defines: the match has 2 players, with the player numbers 0 and 1, and no thing exists before the first probe of a case. A case that names no parameter file builds the program with the test parameter file in which the case names no entry; the entries that this file cites have the same values in it as in `params.toml`.

**The probes of this file.** The rules of other files that create units, change soldier counts, deal damage, state damage factors, raise hit points and state the maximum hit points of a worker and of a spy do not exist yet (`P1-production-combining.md`, `U3-workers-unit-behaviour.md`, `U4-combat.md`, `U6-intelligence-field-merging.md`, `U7-siege-brutes.md`, `U8-mutants-healing.md`, `Y1-spies-detection.md`). The cases use probes in their place, each in the step that this paragraph names. (a) The creating probe is evaluated in `step_work` of the tick 1. It creates the units that the case lists, one after another in the order of the case, each with the next letter of the alphabet as its name, from A, and each with the `unit.kind`, the `unit.owner`, the three soldier counts and the `unit.hit_points` that the case states. A case writes a soldier unit by its soldier counts, as "3 Ranged, 1 Melee, 2 Magic"; a count that it does not write is 0. Where a case states no value, `unit.owner` is 0, `unit.hit_points` of a soldier unit is its maximum hit points (U-UNIT.007), and `unit.hit_points` of a worker and of a spy is 100 hit points. (b) The changing probe is evaluated in `step_work` of the tick 2 and sets the soldier counts of a unit to the counts that the case states, as one change. (c) The damage probe is evaluated in `step_combat` of the tick 2. It deals the damage that the case lists, one damage after another in the order of the case, each with its damage type or without a damage type, with its amount d, a fixed-point number that the case gives as a count of hit points or as a raw value, and with the damage factors that the case states for it, each as a decimal text whose exact value is the factor (U-UNIT.013); a damage for which the case states no factor has none. (d) The lowering probe and the raising probe are evaluated in `step_combat` of the tick 2 and lower or raise `unit.hit_points` of a unit by the amount that the case states, one after another in the order of the case. (e) The reading probe is evaluated in `step_combat` of the tick 2, after every other probe of its case, and reads the values that the case names. It reads before `step_removal` of the tick 2, so it also reads a unit whose `unit.hit_points` is 0. (f) In every case the maximum hit points of a worker and of a spy (U-UNIT.007) are 100 hit points: a probe gives them in place of the rules of `U3-workers-unit-behaviour.md` and `Y1-spies-detection.md`.

**What a test reads.** created is the count of units that the creating probe created, and created_a is 1 if it created the unit A and 0 if not. changed_a is 1 if the changing probe changed the soldier counts of the unit A and 0 if it changed none of them. kind_is_soldier_unit_of_a, kind_is_worker_of_a and kind_is_spy_of_a are 1 if `unit.kind` of the unit A is that kind and 0 if not. identifier_of_a is the identifier that the unit A received (F-STATE.010), and state.next_identifier is the value of `state.next_identifier` when the reading probe reads. owner_of_a is `unit.owner`; melee_soldiers_of_a, ranged_soldiers_of_a and magic_soldiers_of_a are the three soldier counts; and hit_points_raw_of_a is the raw value of `unit.hit_points` of the unit A. damage_taken_raw_of_a is the raw value of `unit.hit_points` of the unit A before the damage probe minus its raw value after the damage probe. size_of_a is the size (U-UNIT.004); maximum_hit_points_raw_of_a the raw value of the maximum hit points (U-UNIT.007); melee_attacks_of_a, ranged_attacks_of_a and magic_attacks_of_a the counts of attacks of each damage type (U-UNIT.010), and attacks_of_a their sum; damage_per_second_of_melee_attacks_of_a, damage_per_second_of_ranged_attacks_of_a and damage_per_second_of_magic_attacks_of_a the damage per second of the attacks of that damage type (U-UNIT.011); resisting_for_melee_damage_of_a, resisting_for_magic_damage_of_a and resisting_for_ranged_damage_of_a the counts of resisting soldiers for that damage type (U-UNIT.012); range_raw_of_a the raw value of the range (U-UNIT.014); height_of_a the unit height in levels (U-UNIT.015, U-UNIT.017); and full_size_of_a is 1 for full size and 0 for interim size (U-UNIT.016, U-UNIT.017), each as the reading probe reads it for the unit A. A name that ends with another letter names the unit of that letter. In a case of the build, build_failures is 1 if the build fails and produces no program, and 0 if it produces a program. A number that the GDD states is compared with the result of the rules after that result is rounded by the default rounding (F-FIX.004) to the count of decimal places that the GDD writes; a percentage is the ratio times 100.

### Case 1: the kind, the owner and the soldier counts of a new unit

- Rules: U-UNIT.001, U-UNIT.002, U-UNIT.003
- Start: the creating probe creates three units: A, a soldier unit of the player 1 with 2 Ranged, 1 Melee and the hit points 300; B, a worker of the player 0 with no soldier; C, a spy of the player 1 with no soldier
- Action: the ticks 1 and 2 are computed; the reading probe reads the units
- Expected: created = 3; computed U1.py
- Expected: kind_is_soldier_unit_of_a = 1; computed U1.py
- Expected: kind_is_worker_of_a = 0; computed U1.py
- Expected: kind_is_worker_of_b = 1; computed U1.py
- Expected: kind_is_spy_of_b = 0; computed U1.py
- Expected: kind_is_spy_of_c = 1; computed U1.py
- Expected: owner_of_a = 1; computed U1.py
- Expected: owner_of_b = 0; computed U1.py
- Expected: owner_of_c = 1; computed U1.py
- Expected: melee_soldiers_of_a = 1 soldiers; computed U1.py
- Expected: ranged_soldiers_of_a = 2 soldiers; computed U1.py
- Expected: magic_soldiers_of_a = 0 soldiers; computed U1.py
- Expected: melee_soldiers_of_b = 0 soldiers; computed U1.py

### Case 2: the size of a unit

- Rules: U-UNIT.004
- Start: the creating probe creates A, a soldier unit with 3 Ranged, 1 Melee, 2 Magic; B, a soldier unit with 4 Magic; C, a worker
- Action: the ticks 1 and 2 are computed; the reading probe reads the size of each unit
- Expected: size_of_a = 6 soldiers; computed U1.py
- Expected: size_of_b = 4 soldiers; computed U1.py
- Expected: size_of_c = 0 soldiers; computed U1.py

### Case 3: a soldier unit at the upper limit of the size

- Rules: U-UNIT.005
- Start: the creating probe tries to create three soldier units, each with the hit points 100: A with 2 Magic, 3 Melee, a size one below the limit param:unit.size.soldiers_max; B with 6 Ranged, at the limit; C with 3 Magic, 4 Melee, one above the limit
- Action: the ticks 1 and 2 are computed; the reading probe counts the units
- Expected: created = 2; computed U1.py
- Expected: created_a = 1; computed U1.py
- Expected: created_b = 1; computed U1.py
- Expected: created_c = 0; computed U1.py

### Case 4: a unit at the lower limit of the size, and the soldier counts of a worker and of a spy

- Rules: U-UNIT.005
- Start: the creating probe tries to create seven units, each with the hit points 100 except A, which has the hit points 0: A, a soldier unit with no soldier; B, a soldier unit with 1 Ranged; C, a soldier unit with 1 Magic, 1 Melee; D, a worker with no soldier; E, a worker with 1 Melee; F, a spy with 1 Ranged; G, a soldier unit with 2 Ranged and the Melee count −1. `state.next_identifier` is 1 at the start of the case (section 9 of `F2-state-snapshots.md`)
- Action: the ticks 1 and 2 are computed; the reading probe counts the units and reads the identifiers of B, C and D and `state.next_identifier`. A program that gives a unit that it does not create an identifier gives D the identifier 4 and `state.next_identifier` the value 8
- Expected: created = 3; computed U1.py
- Expected: created_a = 0; computed U1.py
- Expected: created_b = 1; computed U1.py
- Expected: created_c = 1; computed U1.py
- Expected: created_d = 1; computed U1.py
- Expected: created_e = 0; computed U1.py
- Expected: created_f = 0; computed U1.py
- Expected: created_g = 0; computed U1.py
- Expected: identifier_of_b = 1; computed U1.py
- Expected: identifier_of_c = 2; computed U1.py
- Expected: identifier_of_d = 3; computed U1.py
- Expected: state.next_identifier = 4; computed U1.py

### Case 5: a rule changes the soldier counts of a unit

- Rules: U-UNIT.019
- Start: the creating probe creates A, a soldier unit with 2 Ranged, 1 Magic, 2 Melee; B, a soldier unit with 6 Magic; C, a soldier unit with 1 Ranged; D, a soldier unit with 1 Magic, 1 Melee; E, a worker; F, a soldier unit with 1 Ranged, 1 Melee
- Action: in the tick 2 the changing probe sets the counts of A to 2 Ranged, 2 Magic, 2 Melee (size 6); of B to 7 Magic (size 7); of C to no soldier (size 0); of D to 1 Melee (size 1); of E to 1 Melee; of F to 2 Ranged and the Melee count −1 (size 1); the reading probe reads the units
- Expected: changed_a = 1; computed U1.py
- Expected: magic_soldiers_of_a = 2 soldiers; computed U1.py
- Expected: changed_b = 0; computed U1.py
- Expected: magic_soldiers_of_b = 6 soldiers; computed U1.py
- Expected: changed_c = 0; computed U1.py
- Expected: ranged_soldiers_of_c = 1 soldiers; computed U1.py
- Expected: changed_d = 1; computed U1.py
- Expected: magic_soldiers_of_d = 0 soldiers; computed U1.py
- Expected: changed_e = 0; computed U1.py
- Expected: melee_soldiers_of_e = 0 soldiers; computed U1.py
- Expected: changed_f = 0; computed U1.py
- Expected: ranged_soldiers_of_f = 1 soldiers; computed U1.py
- Expected: melee_soldiers_of_f = 1 soldiers; computed U1.py

### Case 6: the mixes of soldiers that a soldier unit can have

- Rules: U-UNIT.003, U-UNIT.005
- Start: the creating probe tries to create one soldier unit with the hit points 100 for every combination of a Melee count, a Ranged count and a Magic count, each from 0 to 7: 512 tries, in ascending order of the Melee count, then of the Ranged count, then of the Magic count
- Action: the ticks 1 and 2 are computed; the reading probe counts the created units by size. units_of_size_1 to units_of_size_6 are the counts of the units of each size; same_type_duals, triples_of_one_type, triples_of_two_types and triples_of_three_types count the units of size 2 with soldiers of one type and the units of size 3 with soldiers of one, two and three types. The numbers of the GDD are these counts: base_unit_types is the count of size 1, mixed_duals the count of size 2 with soldiers of two types, triples the count of size 3, mixes_of_4_soldiers, mixes_of_5_soldiers and mixes_of_6_soldiers the counts of size 4, 5 and 6, units_across_all_sizes the count of all created units, and enemies_of_the_same_size_4, enemies_of_the_same_size_5 and enemies_of_the_same_size_6 the count of size 4, 5 and 6 minus 1
- Expected: created = 83; computed U1.py
- Expected: units_of_size_1 = 3; computed U1.py
- Expected: units_of_size_2 = 6; computed U1.py
- Expected: units_of_size_3 = 10; computed U1.py
- Expected: units_of_size_4 = 15; computed U1.py
- Expected: units_of_size_5 = 21; computed U1.py
- Expected: units_of_size_6 = 28; computed U1.py
- Expected: same_type_duals = 3; computed U1.py
- Expected: triples_of_one_type = 3; computed U1.py
- Expected: triples_of_two_types = 6; computed U1.py
- Expected: triples_of_three_types = 1; computed U1.py
- Expected: base_unit_types = 3; GDD §10.1
- Expected: mixed_duals = 3; GDD §10.3
- Expected: triples = 10; GDD §10.3
- Expected: mixes_of_4_soldiers = 15; GDD §10.3
- Expected: mixes_of_5_soldiers = 21; GDD §10.3
- Expected: mixes_of_6_soldiers = 28; GDD §10.3
- Expected: units_across_all_sizes = 83; GDD §10.3
- Expected: enemies_of_the_same_size_4 = 14; GDD §10.3
- Expected: enemies_of_the_same_size_5 = 20; GDD §10.3
- Expected: enemies_of_the_same_size_6 = 27; GDD §10.3

### Case 7: damage changes no soldier count

- Rules: U-UNIT.006, U-UNIT.009
- Start: the creating probe creates A, a soldier unit with 1 Ranged, 1 Melee and the hit points 200; B, a soldier unit with 3 Magic and the hit points 300
- Action: in the tick 2 the lowering probe lowers `unit.hit_points` of A by 150 hit points and of B by 300 hit points; the reading probe reads the units
- Expected: hit_points_raw_of_a = 214748364800; computed U1.py
- Expected: melee_soldiers_of_a = 1 soldiers; computed U1.py
- Expected: ranged_soldiers_of_a = 1 soldiers; computed U1.py
- Expected: hit_points_raw_of_b = 0; computed U1.py
- Expected: magic_soldiers_of_b = 3 soldiers; computed U1.py

### Case 8: the maximum hit points

- Rules: U-UNIT.007
- Start: the creating probe creates A, a soldier unit with 1 Magic; B, with 1 Ranged, 1 Melee; C, with 2 Ranged; D, with 1 Ranged, 1 Magic, 1 Melee; E, with 2 Ranged, 2 Magic, 2 Melee
- Action: the ticks 1 and 2 are computed; the reading probe reads the maximum hit points of each unit. maximum_hit_points_of_single is the value of the maximum hit points of A; hit_points_of_dual_per_single is the maximum hit points of B divided by those of A, and hit_points_of_triple_per_single those of D divided by those of A
- Expected: maximum_hit_points_raw_of_a = 429496729600; computed U1.py
- Expected: maximum_hit_points_raw_of_b = 858993459200; computed U1.py
- Expected: maximum_hit_points_raw_of_c = 858993459200; computed U1.py
- Expected: maximum_hit_points_raw_of_d = 1288490188800; computed U1.py
- Expected: maximum_hit_points_raw_of_e = 2576980377600; computed U1.py
- Expected: maximum_hit_points_of_single = 100 hit points; GDD §10.2
- Expected: hit_points_of_dual_per_single = 2; GDD §10.3
- Expected: hit_points_of_triple_per_single = 3; GDD §10.3

### Case 9: the maximum hit points are formed exactly and rounded once

- Rules: U-UNIT.007
- Start: the test parameter file in which `soldier.base.hit_points` is 33.3. The creating probe creates A, a soldier unit with 1 Magic; B, with 1 Ranged, 1 Magic, 1 Melee; C, with 2 Ranged, 2 Magic, 2 Melee
- Action: the ticks 1 and 2 are computed; the reading probe reads the maximum hit points of each unit. A program that multiplies the fixed-point number of 33.3 by the size gives the raw values 429067232871 for B and 858134465742 for C
- Expected: maximum_hit_points_raw_of_a = 143022410957; computed U1.py
- Expected: maximum_hit_points_raw_of_b = 429067232870; computed U1.py
- Expected: maximum_hit_points_raw_of_c = 858134465741; computed U1.py

### Case 10: the hit points of a soldier unit at the upper limit

- Rules: U-UNIT.008
- Start: the creating probe creates three soldier units, each with 1 Magic, 1 Melee and the maximum hit points 200: A with `unit.hit_points` of the raw value 837518622719, which is 195 hit points minus one smallest unit; B with 195 hit points, the raw value 837518622720; C with the raw value 837518622721
- Action: in the tick 2 the raising probe raises `unit.hit_points` of each unit by 5 hit points; the reading probe reads the units
- Expected: maximum_hit_points_raw_of_a = 858993459200; computed U1.py
- Expected: hit_points_raw_of_a = 858993459199; computed U1.py
- Expected: hit_points_raw_of_b = 858993459200; computed U1.py
- Expected: hit_points_raw_of_c = 858993459200; computed U1.py

### Case 11: the hit points of a unit at the lower limit

- Rules: U-UNIT.009
- Start: the creating probe creates three soldier units, each with 1 Ranged: A with `unit.hit_points` of the raw value 42949672959, which is 10 hit points minus one smallest unit; B with 10 hit points, the raw value 42949672960; C with the raw value 42949672961. It then creates D, a worker with 3 hit points
- Action: in the tick 2 the lowering probe lowers `unit.hit_points` of A, B and C by 10 hit points each and of D by 5 hit points; the reading probe reads the units
- Expected: hit_points_raw_of_a = 0; computed U1.py
- Expected: hit_points_raw_of_b = 0; computed U1.py
- Expected: hit_points_raw_of_c = 1; computed U1.py
- Expected: hit_points_raw_of_d = 0; computed U1.py

### Case 12: the attacks of a soldier unit and their damage per second

- Rules: U-UNIT.010, U-UNIT.011
- Start: the creating probe creates A, a soldier unit with 3 Ranged, 1 Melee, 2 Magic; B, with 1 Magic; C, with 1 Ranged, 1 Melee
- Action: the ticks 1 and 2 are computed; the reading probe reads the attacks of each unit and their damage per second
- Expected: melee_attacks_of_a = 1; computed U1.py
- Expected: ranged_attacks_of_a = 3; computed U1.py
- Expected: magic_attacks_of_a = 2; computed U1.py
- Expected: melee_attacks_of_b = 0; computed U1.py
- Expected: ranged_attacks_of_b = 0; computed U1.py
- Expected: magic_attacks_of_b = 1; computed U1.py
- Expected: melee_attacks_of_c = 1; computed U1.py
- Expected: ranged_attacks_of_c = 1; computed U1.py
- Expected: magic_attacks_of_c = 0; computed U1.py
- Expected: attacks_of_a = 6; computed U1.py
- Expected: damage_per_second_of_melee_attacks_of_a = 10 damage per second; computed U1.py
- Expected: damage_per_second_of_ranged_attacks_of_a = 10 damage per second; computed U1.py
- Expected: damage_per_second_of_magic_attacks_of_a = 10 damage per second; computed U1.py

### Case 13: the damage per second follows the parameter

- Rules: U-UNIT.011
- Start: the test parameter file in which `soldier.base.damage_rate` is 7.5. The creating probe creates A, a soldier unit with 2 Ranged, 1 Magic
- Action: the ticks 1 and 2 are computed; the reading probe reads the damage per second of the attacks of A
- Expected: damage_per_second_of_ranged_attacks_of_a = 7.5 damage per second; computed U1.py
- Expected: damage_per_second_of_magic_attacks_of_a = 7.5 damage per second; computed U1.py

### Case 14: the resisting soldiers of a unit

- Rules: U-UNIT.012
- Start: the creating probe creates A, a soldier unit with 3 Ranged, 1 Melee, 2 Magic; B, with 1 Ranged, 1 Melee; C, with 1 Magic, 1 Melee; D, with 1 Ranged, 1 Magic
- Action: the ticks 1 and 2 are computed; the reading probe reads the resisting soldiers of each unit for each damage type
- Expected: resisting_for_melee_damage_of_a = 3 soldiers; computed U1.py
- Expected: resisting_for_magic_damage_of_a = 1 soldiers; computed U1.py
- Expected: resisting_for_ranged_damage_of_a = 2 soldiers; computed U1.py
- Expected: resisting_for_melee_damage_of_b = 1 soldiers; computed U1.py
- Expected: resisting_for_magic_damage_of_b = 1 soldiers; computed U1.py
- Expected: resisting_for_ranged_damage_of_b = 0 soldiers; computed U1.py
- Expected: resisting_for_melee_damage_of_c = 0 soldiers; computed U1.py
- Expected: resisting_for_magic_damage_of_c = 1 soldiers; computed U1.py
- Expected: resisting_for_ranged_damage_of_c = 1 soldiers; computed U1.py
- Expected: resisting_for_melee_damage_of_d = 1 soldiers; computed U1.py
- Expected: resisting_for_magic_damage_of_d = 0 soldiers; computed U1.py
- Expected: resisting_for_ranged_damage_of_d = 1 soldiers; computed U1.py

### Case 15: the resistances of the ten triples

- Rules: U-UNIT.012
- Start: the creating probe creates the ten triples of §10.3, each a soldier unit, in this order: Magic-magic-magic (3 Magic), Melee-melee-melee (3 Melee), Ranged-ranged-ranged (3 Ranged), Magic-magic-ranged (1 Ranged, 2 Magic), Magic-ranged-ranged (2 Ranged, 1 Magic), Melee-magic-magic (2 Magic, 1 Melee), Melee-melee-magic (1 Magic, 2 Melee), Melee-melee-ranged (1 Ranged, 2 Melee), Melee-ranged-ranged (2 Ranged, 1 Melee), Melee-magic-ranged (1 Ranged, 1 Magic, 1 Melee)
- Action: the ticks 1 and 2 are computed; the reading probe reads the resisting soldiers of each triple for each damage type that the column "Resists" of §10.3 names for it. A name ends with the name of the triple in place of a letter
- Expected: resisting_for_ranged_damage_of_magic_magic_magic = 3 soldiers; GDD §10.3
- Expected: resisting_for_magic_damage_of_melee_melee_melee = 3 soldiers; GDD §10.3
- Expected: resisting_for_melee_damage_of_ranged_ranged_ranged = 3 soldiers; GDD §10.3
- Expected: resisting_for_melee_damage_of_magic_magic_ranged = 1 soldiers; GDD §10.3
- Expected: resisting_for_ranged_damage_of_magic_magic_ranged = 2 soldiers; GDD §10.3
- Expected: resisting_for_melee_damage_of_magic_ranged_ranged = 2 soldiers; GDD §10.3
- Expected: resisting_for_ranged_damage_of_magic_ranged_ranged = 1 soldiers; GDD §10.3
- Expected: resisting_for_magic_damage_of_melee_magic_magic = 1 soldiers; GDD §10.3
- Expected: resisting_for_ranged_damage_of_melee_magic_magic = 2 soldiers; GDD §10.3
- Expected: resisting_for_magic_damage_of_melee_melee_magic = 2 soldiers; GDD §10.3
- Expected: resisting_for_ranged_damage_of_melee_melee_magic = 1 soldiers; GDD §10.3
- Expected: resisting_for_magic_damage_of_melee_melee_ranged = 2 soldiers; GDD §10.3
- Expected: resisting_for_melee_damage_of_melee_melee_ranged = 1 soldiers; GDD §10.3
- Expected: resisting_for_magic_damage_of_melee_ranged_ranged = 1 soldiers; GDD §10.3
- Expected: resisting_for_melee_damage_of_melee_ranged_ranged = 2 soldiers; GDD §10.3
- Expected: resisting_for_magic_damage_of_melee_magic_ranged = 1 soldiers; GDD §10.3
- Expected: resisting_for_melee_damage_of_melee_magic_ranged = 1 soldiers; GDD §10.3
- Expected: resisting_for_ranged_damage_of_melee_magic_ranged = 1 soldiers; GDD §10.3

### Case 16: the damage taken for each damage type

- Rules: U-UNIT.013, U-UNIT.009
- Start: the creating probe creates A, B and C, three soldier units, each with 3 Ranged, 1 Melee, 2 Magic and the hit points 600; and D, a worker with the hit points 100
- Action: in the tick 2 the damage probe deals 10 hit points of melee damage to A, 10 of magic damage to B, 10 of ranged damage to C and 10 of ranged damage to D; the reading probe reads the units. For A, a program that rounds after each of the three factors 1 minus r gives the raw value 12917672489, and a program that first converts r to a fixed-point number gives 12917672484
- Expected: damage_taken_raw_of_a = 12917672488; computed U1.py
- Expected: hit_points_raw_of_a = 2564062705112; computed U1.py
- Expected: damage_taken_raw_of_b = 28776280883; computed U1.py
- Expected: hit_points_raw_of_b = 2548204096717; computed U1.py
- Expected: damage_taken_raw_of_c = 19280108192; computed U1.py
- Expected: hit_points_raw_of_c = 2557700269408; computed U1.py
- Expected: damage_taken_raw_of_d = 42949672960; computed U1.py
- Expected: hit_points_raw_of_d = 386547056640; computed U1.py

### Case 17: the magic damage that one, two and three Melee soldiers take

- Rules: U-UNIT.013
- Start: the creating probe creates A, a soldier unit with 1 Melee; B, with 2 Melee; C, with 3 Melee
- Action: in the tick 2 the damage probe deals 10 hit points of magic damage to each unit; the reading probe reads the units. percent_taken_by_a is the damage taken by A divided by the 10 hit points of the damage, times 100; the same for B and C
- Expected: damage_taken_raw_of_a = 28776280883; computed U1.py
- Expected: damage_taken_raw_of_b = 19280108192; computed U1.py
- Expected: damage_taken_raw_of_c = 12917672488; computed U1.py
- Expected: percent_taken_by_a = 67 percent; GDD §10.2
- Expected: percent_taken_by_b = 45 percent; GDD §10.2
- Expected: percent_taken_by_c = 30 percent; GDD §10.2

### Case 18: the damage of one attack round between two units of equal size

- Rules: U-UNIT.010, U-UNIT.013
- Start: the creating probe creates A, a Melee-ranged soldier unit with 1 Ranged, 1 Melee; B, a Magic-magic soldier unit with 2 Magic; C, a Ranged single with 1 Ranged
- Action: in the tick 2 the damage probe deals, in this order, the two magic attacks of a Magic-magic unit to A, 10 hit points of magic damage each; one attack of melee damage and one of ranged damage of a Melee-ranged unit to B, 10 hit points each; the two melee attacks of a Melee-melee unit to C, 10 hit points each; the reading probe reads the units. taken_by_a_per_damage is the damage taken by A divided by the 10 hit points of one damage; the same for B
- Expected: damage_taken_raw_of_a = 57552561766; computed U1.py
- Expected: damage_taken_raw_of_b = 62229781152; computed U1.py
- Expected: damage_taken_raw_of_c = 57552561766; computed U1.py
- Expected: taken_by_a_per_damage = 1.34; GDD §10.3
- Expected: taken_by_b_per_damage = 1.45; GDD §10.3

### Case 19: the magic damage that Melee units of 3 to 6 soldiers let through

- Rules: U-UNIT.013
- Start: the creating probe creates A, a soldier unit with 3 Melee; B, with 4 Melee; C, with 5 Melee; D, with 6 Melee
- Action: in the tick 2 the damage probe deals 10 hit points of magic damage to each unit; the reading probe reads the units. let_through_percent_of_a is the damage taken by A divided by the 10 hit points of the damage, times 100; the same for B, C and D. let_through_factor_of_one_more_soldier is the damage taken by B divided by the damage taken by A
- Expected: damage_taken_raw_of_a = 12917672488; computed U1.py
- Expected: damage_taken_raw_of_b = 8654840567; computed U1.py
- Expected: damage_taken_raw_of_c = 5798743180; computed U1.py
- Expected: damage_taken_raw_of_d = 3885157931; computed U1.py
- Expected: let_through_percent_of_a = 30 percent; GDD §10.3
- Expected: let_through_percent_of_b = 20 percent; GDD §10.3
- Expected: let_through_percent_of_c = 13.5 percent; GDD §10.3
- Expected: let_through_percent_of_d = 9 percent; GDD §10.3
- Expected: let_through_factor_of_one_more_soldier = 0.67; GDD §10.3

### Case 20: the rounding of the damage taken

- Rules: U-UNIT.013
- Start: the creating probe creates A, B and D, three soldier units, each with 1 Ranged, and C, a soldier unit with 2 Ranged
- Action: in the tick 2 the damage probe deals melee damage of the raw value 150 to A, of the raw value 1 to B, of the raw value 1 to C and of the raw value 50 to D; the reading probe reads the units. The exact damage taken by A is the raw value 100.5, a tie, and that of D is 33.5
- Expected: damage_taken_raw_of_a = 101; computed U1.py
- Expected: damage_taken_raw_of_b = 1; computed U1.py
- Expected: damage_taken_raw_of_c = 0; computed U1.py
- Expected: damage_taken_raw_of_d = 34; computed U1.py

### Case 21: the range of soldier units of 1 to 6 soldiers

- Rules: U-UNIT.014
- Start: the creating probe creates A, a soldier unit with 1 Melee; B, with 1 Magic, 1 Ranged; C, with 1 Ranged, 1 Magic, 1 Melee; D, with 4 Ranged; E, with 2 Magic, 3 Melee; F, with 6 Magic; G, with 1 Ranged; H, with 1 Magic
- Action: the ticks 1 and 2 are computed; the reading probe reads the range of each unit. range_of_one_soldier, range_of_three_soldiers and range_of_six_soldiers are the values of the ranges of A, C and F; range_step_per_soldier is the range of B minus the range of A. A program that adds the fixed-point numbers of the two parameters gives the raw values 24910810316 for C and 30064771070 for F
- Expected: range_raw_of_a = 21474836480; computed U1.py
- Expected: range_raw_of_b = 23192823398; computed U1.py
- Expected: range_raw_of_c = 24910810317; computed U1.py
- Expected: range_raw_of_d = 26628797235; computed U1.py
- Expected: range_raw_of_e = 28346784154; computed U1.py
- Expected: range_raw_of_f = 30064771072; computed U1.py
- Expected: range_raw_of_g = 21474836480; computed U1.py
- Expected: range_raw_of_h = 21474836480; computed U1.py
- Expected: range_of_one_soldier = 5 cells; GDD §10.2
- Expected: range_of_three_soldiers = 5.8 cells; GDD §10.2
- Expected: range_of_six_soldiers = 7 cells; GDD §10.2
- Expected: range_step_per_soldier = 0.4 cells; GDD §10.2

### Case 22: the unit height and the size class of soldier units of 1 to 6 soldiers

- Rules: U-UNIT.015, U-UNIT.016
- Start: the creating probe creates A, a soldier unit with 1 Melee; B, with 1 Magic, 1 Ranged; C, with 1 Ranged, 1 Magic, 1 Melee; D, with 4 Ranged; E, with 2 Magic, 3 Melee; F, with 2 Ranged, 2 Magic, 2 Melee
- Action: the ticks 1 and 2 are computed; the reading probe reads the unit height and the size class of each unit. height_of_melee_magic_ranged and height_of_a_triple are the unit height of C; height_of_4_soldiers, height_of_5_soldiers and height_of_6_soldiers are those of D, E and F
- Expected: height_of_a = 1 levels; GDD §5.5
- Expected: full_size_of_a = 1; GDD §5.5
- Expected: height_of_b = 1 levels; GDD §5.5
- Expected: full_size_of_b = 0; GDD §5.5
- Expected: height_of_c = 2 levels; GDD §5.5
- Expected: full_size_of_c = 1; GDD §5.5
- Expected: height_of_d = 2 levels; GDD §5.5
- Expected: full_size_of_d = 0; GDD §5.5
- Expected: height_of_e = 2 levels; GDD §5.5
- Expected: full_size_of_e = 0; GDD §5.5
- Expected: height_of_f = 3 levels; GDD §5.5
- Expected: full_size_of_f = 1; GDD §5.5
- Expected: height_of_melee_magic_ranged = 2 levels; GDD §5.5
- Expected: height_of_a_triple = 2 levels; GDD §10.3
- Expected: height_of_4_soldiers = 2 levels; GDD §10.3
- Expected: height_of_5_soldiers = 2 levels; GDD §10.3
- Expected: height_of_6_soldiers = 3 levels; GDD §10.3

### Case 23: the unit height above 6 soldiers

- Rules: U-UNIT.015, U-UNIT.016
- Start: the test parameter file in which `unit.size.soldiers_max` is 9. The creating probe creates A, a soldier unit with 2 Ranged, 2 Magic, 3 Melee (size 7); B, with 8 Ranged (size 8); C, with 3 Ranged, 3 Magic, 3 Melee (size 9)
- Action: the ticks 1 and 2 are computed; the reading probe reads the unit height and the size class of each unit
- Expected: created = 3; computed U1.py
- Expected: height_of_a = 3 levels; computed U1.py
- Expected: full_size_of_a = 0; computed U1.py
- Expected: height_of_b = 3 levels; computed U1.py
- Expected: full_size_of_b = 0; computed U1.py
- Expected: height_of_c = 4 levels; computed U1.py
- Expected: full_size_of_c = 1; computed U1.py

### Case 24: the unit height and the size class with other parameters

- Rules: U-UNIT.015, U-UNIT.016, U-UNIT.017
- Start: the test parameter file in which `unit.height.base` is 2 and `unit.height.soldiers_per_level` is 4. The creating probe creates A, a soldier unit with 1 Ranged (size 1); B, with 1 Ranged, 1 Magic, 1 Melee (size 3); C, with 2 Magic, 2 Melee (size 4); D, with 3 Ranged, 2 Melee (size 5); E, a worker
- Action: the ticks 1 and 2 are computed; the reading probe reads the unit height and the size class of each unit. A has full size only because it is a single: its size divided by 4 leaves the remainder 1
- Expected: height_of_a = 2 levels; computed U1.py
- Expected: full_size_of_a = 1; computed U1.py
- Expected: height_of_b = 2 levels; computed U1.py
- Expected: full_size_of_b = 0; computed U1.py
- Expected: height_of_c = 3 levels; computed U1.py
- Expected: full_size_of_c = 1; computed U1.py
- Expected: height_of_d = 3 levels; computed U1.py
- Expected: full_size_of_d = 0; computed U1.py
- Expected: height_of_e = 2 levels; computed U1.py
- Expected: full_size_of_e = 1; computed U1.py

### Case 25: the unit height and the size class of a worker and of a spy

- Rules: U-UNIT.017
- Start: the creating probe creates A, a worker of the player 0, and B, a spy of the player 1
- Action: the ticks 1 and 2 are computed; the reading probe reads the unit height and the size class of A and B
- Expected: height_of_a = 1 levels; computed U1.py
- Expected: full_size_of_a = 1; computed U1.py
- Expected: height_of_b = 1 levels; computed U1.py
- Expected: full_size_of_b = 1; computed U1.py

### Case 26: the build checks the parameters of this file

- Rules: U-UNIT.018
- Start: one build with the test parameter file in which the case names no entry, and one build for each line below with a test parameter file in which one entry has the value that the name of the line states: `unit.size.soldiers_max` 0, 1 and 2; `unit.height.soldiers_per_level` 0, 1 and 2; `unit.height.base` 0, 1.5, 1.0 and 2; `unit.resistance.soldier_fraction` -0.00000000023283064365386962890625 (one smallest unit below 0), 0, 0.00000000023283064365386962890625 (one smallest unit above 0), 0.99999999976716935634613037109375 (one smallest unit below 1), 1 and 1.00000000023283064365386962890625 (one smallest unit above 1); `soldier.base.hit_points`, `soldier.base.damage_rate`, `unit.range.base` and `unit.range.per_soldier` each -0.00000000023283064365386962890625, 0 and 0.00000000023283064365386962890625. The value 1 of `unit.height.base` is the value of the test parameter file in which the case names no entry
- Action: the build builds the program from each file
- Expected: build_failures = 0; computed U1.py
- Expected: build_failures_with_soldiers_max_0 = 1; computed U1.py
- Expected: build_failures_with_soldiers_max_1 = 0; computed U1.py
- Expected: build_failures_with_soldiers_max_2 = 0; computed U1.py
- Expected: build_failures_with_soldiers_per_level_0 = 1; computed U1.py
- Expected: build_failures_with_soldiers_per_level_1 = 0; computed U1.py
- Expected: build_failures_with_soldiers_per_level_2 = 0; computed U1.py
- Expected: build_failures_with_height_base_0 = 1; computed U1.py
- Expected: build_failures_with_height_base_1_point_5 = 1; computed U1.py
- Expected: build_failures_with_height_base_1_point_0 = 1; computed U1.py
- Expected: build_failures_with_height_base_2 = 0; computed U1.py
- Expected: build_failures_with_resistance_below_0 = 1; computed U1.py
- Expected: build_failures_with_resistance_0 = 0; computed U1.py
- Expected: build_failures_with_resistance_above_0 = 0; computed U1.py
- Expected: build_failures_with_resistance_below_1 = 0; computed U1.py
- Expected: build_failures_with_resistance_1 = 0; computed U1.py
- Expected: build_failures_with_resistance_above_1 = 1; computed U1.py
- Expected: build_failures_with_hit_points_below_0 = 1; computed U1.py
- Expected: build_failures_with_hit_points_0 = 1; computed U1.py
- Expected: build_failures_with_hit_points_above_0 = 0; computed U1.py
- Expected: build_failures_with_damage_per_second_below_0 = 1; computed U1.py
- Expected: build_failures_with_damage_per_second_0 = 0; computed U1.py
- Expected: build_failures_with_damage_per_second_above_0 = 0; computed U1.py
- Expected: build_failures_with_range_base_below_0 = 1; computed U1.py
- Expected: build_failures_with_range_base_0 = 0; computed U1.py
- Expected: build_failures_with_range_base_above_0 = 0; computed U1.py
- Expected: build_failures_with_range_per_soldier_below_0 = 1; computed U1.py
- Expected: build_failures_with_range_per_soldier_0 = 0; computed U1.py
- Expected: build_failures_with_range_per_soldier_above_0 = 0; computed U1.py

### Case 27: the owner and the hit points of a new unit at their limits

- Rules: U-UNIT.005
- Start: the match has 2 players, so `setup.player_count` is 2. The creating probe tries to create thirteen units: A, B, C and D, each a soldier unit with 1 Magic, with `unit.owner` −1, 0, 1 and 2; E, F and G, each a soldier unit with 1 Magic, with `unit.hit_points` of the raw values −1, 0 and 1; H, I and J, each a soldier unit with 1 Magic, with its maximum hit points (U-UNIT.007) minus one smallest unit, with its maximum hit points, and with its maximum hit points plus one smallest unit; K and L, two workers, with the maximum hit points of a worker and with these plus one smallest unit; M, a spy, with the maximum hit points of a spy plus one smallest unit
- Action: the ticks 1 and 2 are computed; the reading probe counts the units
- Expected: created = 7; computed U1.py
- Expected: created_a = 0; computed U1.py
- Expected: created_b = 1; computed U1.py
- Expected: created_c = 1; computed U1.py
- Expected: created_d = 0; computed U1.py
- Expected: created_e = 0; computed U1.py
- Expected: created_f = 1; computed U1.py
- Expected: created_g = 1; computed U1.py
- Expected: created_h = 1; computed U1.py
- Expected: created_i = 1; computed U1.py
- Expected: created_j = 0; computed U1.py
- Expected: created_k = 1; computed U1.py
- Expected: created_l = 0; computed U1.py
- Expected: created_m = 0; computed U1.py

### Case 28: the hit points after a change of the soldier counts

- Rules: U-UNIT.020
- Start: the creating probe creates A, B, C and D, each a soldier unit with 1 Magic, 1 Melee: A with `unit.hit_points` one smallest unit below the maximum hit points of a single (U-UNIT.007), B with the maximum hit points of a single, C with one smallest unit above them, and D with its own maximum hit points, twice those of a single. It then creates E, a soldier unit with 1 Melee and its maximum hit points
- Action: in the tick 2 the changing probe sets the counts of A, B, C and D to 1 Melee, and the counts of E to 1 Magic, 1 Melee; the reading probe reads the units. A program without U-UNIT.020 gives C the raw value 429496729601 and D the raw value 858993459200
- Expected: hit_points_raw_of_a = 429496729599; computed U1.py
- Expected: hit_points_raw_of_b = 429496729600; computed U1.py
- Expected: hit_points_raw_of_c = 429496729600; computed U1.py
- Expected: hit_points_raw_of_d = 429496729600; computed U1.py
- Expected: hit_points_raw_of_e = 429496729600; computed U1.py
- Expected: maximum_hit_points_raw_of_e = 858993459200; computed U1.py

### Case 29: a raise of the hit points of a unit whose hit points are 0

- Rules: U-UNIT.021, U-UNIT.008
- Start: the creating probe creates A and B, each a soldier unit with 1 Ranged, 1 Melee and the hit points 10, and C, a soldier unit with 1 Ranged, 1 Melee and `unit.hit_points` of the raw value 1
- Action: in the tick 2 the lowering probe lowers `unit.hit_points` of A by 10 hit points, and then the raising probe raises `unit.hit_points` of A, of B and of C by 5 hit points each; the reading probe reads the units. A program without U-UNIT.021 gives A the raw value 21474836480
- Expected: hit_points_raw_of_a = 0; computed U1.py
- Expected: hit_points_raw_of_b = 64424509440; computed U1.py
- Expected: hit_points_raw_of_c = 21474836481; computed U1.py

### Case 30: an amount below 0

- Rules: U-UNIT.008, U-UNIT.009, U-UNIT.013
- Start: the creating probe creates A, B, C, D, E and F, each a soldier unit with 1 Ranged, 1 Melee and the hit points 100, and G, H and I, each a soldier unit with 1 Melee
- Action: in the tick 2 the raising probe raises `unit.hit_points` of A, B and C by the raw values −1, 0 and 1; the lowering probe lowers `unit.hit_points` of D, E and F by the raw values −1, 0 and 1; the damage probe deals ranged damage of the raw values −1, 0 and 1 to G, H and I; the reading probe reads the units. A program that applies an amount below 0 as it stands gives A the raw value 429496729599, D the raw value 429496729601 and G the damage taken −1
- Expected: hit_points_raw_of_a = 429496729600; computed U1.py
- Expected: hit_points_raw_of_b = 429496729600; computed U1.py
- Expected: hit_points_raw_of_c = 429496729601; computed U1.py
- Expected: hit_points_raw_of_d = 429496729600; computed U1.py
- Expected: hit_points_raw_of_e = 429496729600; computed U1.py
- Expected: hit_points_raw_of_f = 429496729599; computed U1.py
- Expected: damage_taken_raw_of_g = 0; computed U1.py
- Expected: damage_taken_raw_of_h = 0; computed U1.py
- Expected: damage_taken_raw_of_i = 1; computed U1.py

### Case 31: a raise of the hit points of a worker and of a spy

- Rules: U-UNIT.007, U-UNIT.008
- Start: the creating probe creates A, a worker with the hit points 98; B, a spy with the hit points 98; C, a worker with the hit points 90
- Action: in the tick 2 the raising probe raises `unit.hit_points` of A, B and C by 5 hit points each; the reading probe reads the units. A program that raises the hit points of a worker and of a spy without their maximum hit points gives A and B the raw value 442381631488
- Expected: hit_points_raw_of_a = 429496729600; computed U1.py
- Expected: hit_points_raw_of_b = 429496729600; computed U1.py
- Expected: hit_points_raw_of_c = 408021893120; computed U1.py

### Case 32: damage factors and damage without a damage type

- Rules: U-UNIT.013
- Start: the creating probe creates A, a soldier unit with 1 Melee; B, a spy; C, a soldier unit with 3 Ranged, 1 Melee, 2 Magic; D, a soldier unit with 1 Ranged, 1 Magic, 1 Melee
- Action: in the tick 2 the damage probe deals magic damage of the raw value 7 to A with the damage factor 0.1; ranged damage of 10 hit points to B with the damage factor 0.5; damage without a damage type of 10 hit points to C; ranged damage of 10 hit points to D with the damage factors 0.1 and 0.5; the reading probe reads the units. The exact damage taken by A is the raw value 0.469. A program that rounds after the resistance and again after the factor gives A the damage taken 1; a program that gives damage without a damage type the resistance of a damage type gives C less than 10 hit points
- Expected: damage_taken_raw_of_a = 0; computed U1.py
- Expected: damage_taken_raw_of_b = 21474836480; computed U1.py
- Expected: damage_taken_raw_of_c = 42949672960; computed U1.py
- Expected: damage_taken_raw_of_d = 1438814044; computed U1.py

### Case 33: the unit height of a single, a worker and a spy with one soldier per level

- Rules: U-UNIT.015, U-UNIT.017
- Start: the test parameter file in which `unit.height.soldiers_per_level` is 1. The creating probe creates A, a soldier unit with 1 Ranged; B, a worker; C, a spy
- Action: the ticks 1 and 2 are computed; the reading probe reads the unit height and the size class of A, B and C. A program that gives a worker and a spy the unit height of a unit of 0 soldiers gives B and C the height 1
- Expected: height_of_a = 2 levels; computed U1.py
- Expected: full_size_of_a = 1; computed U1.py
- Expected: height_of_b = 2 levels; computed U1.py
- Expected: full_size_of_b = 1; computed U1.py
- Expected: height_of_c = 2 levels; computed U1.py
- Expected: full_size_of_c = 1; computed U1.py

## 10. Questions for the owner

- Q-GEN-007

## 11. Choices of the specification

| Choice | Rule | Why a player cannot see or use the difference |
|---|---|---|
| The damage taken is the exact product of the damage, (1 − r) to the power k and every damage factor, with r taken from its decimal text, and it is rounded once. It is not rounded after each factor, and neither r nor a damage factor is first converted to a fixed-point number | U-UNIT.013 | The ways differ by a few smallest units of a hit point (case 16: the raw values 12917672488, 12917672489 and 12917672484; case 32: the raw values 0 and 1), which is less than one billionth of a hit point. A player sees whole hit points. The order of the factors does not change an exact product, so a damage factor applies after the resistances, as §5.7 and §10.10 state for a siege brute and a mutant |
| An amount below 0 by which a rule raises or lowers the hit points, and a damage below 0, is replaced by 0, so that a raise never lowers the hit points and a lowering or a damage never raises them | U-UNIT.008, U-UNIT.009, U-UNIT.013 | No rule of the GDD raises or lowers hit points by an amount below 0 or deals a damage below 0. The case arises only from an error of another rule, and the replacing keeps the hit points between 0 and the maximum hit points |
| When a rule has changed the soldier counts of a soldier unit and leaves the unit more hit points than its maximum hit points with the new counts, the hit points are replaced by that maximum at the end of the evaluation of the rule | U-UNIT.020 | §10.3 gives a unit the hit points of its soldiers added up, and no sentence of the GDD gives a unit more. How merging and splitting share the hit points of the units they change is a rule of `U6-intelligence-field-merging.md` (§10.8); the replacing changes nothing where that rule gives each unit at most its maximum hit points |
| The maximum hit points are the exact product of the size and the decimal text of the hit points of a soldier, rounded once | U-UNIT.007 | The result differs from the product of the converted number by at most a few smallest units of a hit point (case 9), and with the value of `params.toml` both are exact |
| The range is the exact sum of the decimal text of the base range and the exact product of the size and the decimal text of the step, rounded once | U-UNIT.014 | The result differs from the sum of the converted numbers by at most a few smallest units of a cell (case 21: the raw value 24910810317 against 24910810316 for 3 soldiers), which is less than one billionth of a cell |
| Hit points are fixed-point numbers with the smallest unit of F-FIX.002, not whole numbers | U-UNIT.009, U-UNIT.013 | The GDD states hit points as whole numbers and damage that is not whole: a Melee soldier takes 6.7 of a hit of 10 magic damage. The fixed-point number keeps such damage to within one smallest unit, so the fights come out as the GDD computes them. A player sees whole hit points |
| A worker and a spy have the unit height and the size class of a single | U-UNIT.017 | No sentence of the GDD states the height of a worker or of a spy. A worker and a spy hold no soldier, and with the values of `params.toml` the formula of §5.5 gives 0 soldiers the same height as 1 soldier, the height 1, and both sizes are full sizes. A worker and a spy therefore pass the same gates at the same speed whether a rule reads them as a single or as a unit of 0 soldiers |
| A fall of the hit points below 0 leaves 0 | U-UNIT.009 | A unit whose hit points are 0 leaves the world in `step_removal` of the same tick (F-TICK.017), so no player sees a count below 0, and damage beyond 0 changes no outcome |
| A rule that would create a soldier unit of size 0 or above the largest size, a worker or a spy with a soldier, a unit with a soldier count below 0, a unit whose owner is no player of the match, or a unit whose hit points lie below 0 or above its maximum hit points, creates no unit, and the unit takes no identifier; a rule that would change the soldier counts to such counts changes none of them; every other part of the rule is evaluated | U-UNIT.005, U-UNIT.019 | The GDD allows no such unit, and no order of a player asks for one: a merge of more soldiers than the largest size makes a mutant (§10.3), which is no unit, and every unit belongs to a player (§10.1). The case arises only from an error of another rule |
| The size, the maximum hit points, the attacks, the resisting soldiers, the range, the unit height and the size class are computed from the soldier counts at the moment at which a rule reads them, and no state value holds them | U-UNIT.004, U-UNIT.007, U-UNIT.010, U-UNIT.012, U-UNIT.014, U-UNIT.015, U-UNIT.016 | A stored value and a value that is computed when it is read are the same number whenever the soldier counts have not changed since; the order of the steps of a tick (F-TICK.009) is the same either way |
| The build fails for a value of a parameter of this file for which a formula of the file has no meaning: a largest size, a count of soldiers per level or a base height below 1, a base height that is not a whole number, a resistance below 0 or above 1, hit points of a soldier of 0 or below, a damage per second, a base range or a range step below 0. Match setup checks a changed value of the provisional parameters in the same way (F-PARAM.007) | U-UNIT.018 | A failed build never reaches a player, and the values of `params.toml` pass (case 26) |
| The build accepts a resistance from one third up to 1, although §10.2 keeps it below one third; it fails only for a resistance below 0 or above 1 | U-UNIT.018 | The resistance is decided, so match setup cannot change it (F-PARAM.005), and every match uses the value of `params.toml`, 0.33. A value of one third or more enters the parameter file only by an owner decision that changes §10.2 by the change procedure of `CLAUDE.md`. One third has no exact decimal text, so a check of it would need an entry of its own |
| The size class uses param:unit.height.soldiers_per_level: a single, and every size that is a whole multiple of the count of soldiers per level, has full size. §5.5 writes the 3 of the full size apart from the 3 of the unit height | U-UNIT.016 | A size that is a whole multiple of the count is the smallest size of its unit height, which is the largest size that passes a gate of that height at normal speed (§5.5: \(n_G=3(G-1)\)), so the two 3s state the same count. The parameter is decided, so no match uses another value than 3 (F-PARAM.005) |

## 12. Change history

- Version 1, 2026-12-10: first version, task `PP3-02a`.
- Version 2, 2026-12-10: corrected after the review `docs/tasks/PP3-02b-review.md`, task `PP3-02d`: U-UNIT.005 split into U-UNIT.005 for a creation and U-UNIT.019 for a change, and U-UNIT.005 extended to the owner, the hit points and the identifier of a unit that is not created; new rules U-UNIT.020 (the hit points after a change of the soldier counts) and U-UNIT.021 (no raise at 0 hit points); U-UNIT.007 names the maximum hit points of a worker and of a spy; U-UNIT.008 for every unit; U-UNIT.008, U-UNIT.009 and U-UNIT.013 for an amount below 0; U-UNIT.013 for every unit, for damage without a damage type and with damage factors; the origin of U-UNIT.018; nine coverage rows changed; four new choices and two changed choices; cases 4 and 5 changed, cases 27 to 33 new; status "reviewed".
- Version 3, 2026-12-12: task `HX-14` (exclusive): section 8 lists the interactions with `U2-movement.md`: U-MOVE.008 and U-MOVE.017 read `unit.owner`, U-MOVE.007 and U-MOVE.027 read `unit.melee_soldiers`, `unit.ranged_soldiers` and `unit.magic_soldiers` through the size of U-UNIT.004, and U-MOVE.014 changes `unit.hit_points` by U-UNIT.013, each with its mirror in `U2-movement.md`. No rule and no case changed; the status stays "reviewed".
