# Glossary

First version, task `PP0-07`, corrected after the review `docs/tasks/PP0-07-review.md`. Source: `GDD.md`.

This file holds one entry for each term that the GDD defines or uses as a fixed concept, and for each quantity that the GDD names. Each definition restates the GDD and adds no rule. The sections in brackets are the GDD sections that define the term or state the rule restated; where the term itself occurs in a different section, the entry says so.

**Quantities and symbols.** A quantity that the GDD names in words has its entry under that name, and the entry gives the symbol. A quantity that the GDD gives only as a symbol has its entry under the symbol. The section "Symbols" lists every symbol of a GDD formula with the entry that explains it.

**Two words for one concept.** Where the GDD uses two words for one concept, one word is the chosen word. The chosen word is the word the GDD uses most, with the exceptions that the table states. Every other word has an entry that points to the chosen word. The chosen word has an entry too, except where the GDD does not define it ("enemy", "soldier", "hit points", "recruit"); it is then listed in "Terms used without definition", and the entry of the other word says so. The pairs are listed again in "Words the GDD uses for the same concept".

**Short forms.** Where the GDD defines a full name and then writes a short form, the full name holds the definition, and every short form has an entry that points to it. A form that differs only in capital letters, such as "time crystal" for "Time Crystal", has no separate entry.

**Terms without a definition.** Terms that the GDD uses and does not define have no entry; they are listed in "Terms used without definition". The exceptions are terms about which the GDD states enough to restate ("garrison", "launch tower", "player", "rated height", "time-worm window"); each of these entries says that the GDD gives no defining sentence.

**Disagreements.** Where two statements of the GDD disagree, the entry restates both and does not choose. The pairs are listed in "Statements of the GDD that disagree".

**Order.** The entries are in alphabetical order. Capital letters and punctuation are ignored, and a hyphen counts as a space. Entries are compared word by word, so "launch tower" comes before "launchpad top". Digits come before letters, and Greek letters come after the Latin letters. There are 533 entries.

## Entries

**1 · 1 · 1** — Same concept as **Melee-magic-ranged**. (§5.6)

**1 Melee · 1 Magic · 1 Ranged** — Same concept as **Melee-magic-ranged**. (§5.6)

**2 · 2 · 2** — Same concept as **2 Melee · 2 Magic · 2 Ranged**. (§5.6)

**2 Melee · 2 Magic · 2 Ranged** — The 6-soldier unit with two soldiers of each type, also written 2 · 2 · 2. It beats every other unit of every size and is the largest siege brute. (§10.3, §5.7)

**`aarch64-unknown-none`** — The compile target of the no standard library test: a 64-bit ARM processor with no operating system. (§19.7)

**active spy** — A spy that is converting a unit or a building. A spy sees every enemy spy within its sight that is doing so; a spy that is not converting is recognised only by inspection or within one cell. (§12.2)

**aerial transport** — Gliders transporting individual units from tower launch platforms. (§17.4)

**agricultural research** — Research related to food. It happens at the university, and each granary adds a parallel slot for it. Agricultural items beyond the three farming methods are open. (§8.3)

**alarm** — Same concept as **attack alert**, the chosen word. (§5.7)

**alert** — Same concept as **attack alert**, the chosen word. (§5.1)

**altitude function** — Z(t) = Z_launch + 1 − ⌊t/T⌋, where Z(t) is the glider altitude, Z_launch is the elevation of the launch tower's top, and T is the duration of each altitude segment. The glider descends one level at each segment boundary. (§13.4)

**altitude segment** — One period T of flight at one altitude. The number of segments N_H is one for each level from one above the launch tower's top down to one above the ground beneath the glider. Short form: "segment". (§13.2)

**Annihilation** — The victory condition that eliminates a player whose every unit and building has been destroyed. (§5.8)

**art direction** — Stylized 3D with restrained cel shading and simplified, highly readable units. (§18.1)

**attack alert** — A sound that plays when a player enters the under-attack state. It plays only for the attacked player and does not repeat while attacks continue. Chosen word; the GDD also writes "alert" and "alarm". (§18.8)

**attack range** — Same concept as **range**, the chosen word. (§10.2)

**auto-merge** — The player's choice that applies the best grouping from the merge interface. (§10.8)

**automated build** — The build that runs the tests. It also starts the Godot project with no window and runs a short scripted match, which checks that the bridge loads and that views reach Godot. (§19.7)

**automatic detection** — A spy recognises, without inspecting, any spy that comes within one cell of it. (§12.2)

**backfilling** — Filling a tunnel or an undermined foundation, which restores the ground there. Chosen word; the GDD also writes "refilling". (§6.3)

**balanced siege brute** — One of the two siege brutes that convert into ladders: 1 Melee · 1 Magic · 1 Ranged and 2 Melee · 2 Magic · 2 Ranged. (§5.6)

**bare minimum** — The small amount of each resource that a city center stores, far less than the resource buildings, enough to start a settlement before it has resource buildings. Its value is open. (§5.8, §8.1, §21)

**barracks** — A production building that produces one base unit type. It is shaped as its type's symbol in its type's colour. Chosen word; the GDD also writes "base production building". (§11.1)

**barren** — The state of land whose fertility has fallen to 0.1. (§8.2)

**base cycle** — Ranged defeats Melee, Melee defeats Magic, Magic defeats Ranged. (§10.3)

**base production building** — Same concept as **barracks**, the chosen word. (§11.1)

**base sight radius** — The sight radius R_0 of an observer's type: workers 5, spies 10, a soldier unit 5.6 + 0.4 n, towers 6, buildings that do not fire 5. (§10.6)

**base type** — Short form of **base unit type**. (§10.2)

**base unit type** — One of the three types of the military: Melee, Ranged, and Magic. Each type defeats one other type and loses to the third. Short forms: "base type", "type". (§10.1)

**B_h** — The timber any cell holds at harvest age: B_h = B_max (1 − e^(−1))^3 ≈ 0.25 B_max. (§8.4)

**black** — The map state of a cell never seen. The player sees nothing there, not even terrain. (§10.6)

**black market** — A research after which what a sabotaging spy gathers builds up as stock that the spy's owner can buy at the nonplayer market price with no slippage. The stock stays available while that spy lives and keeps working in the enemy's zone. (§12.2)

**blast cube** — The unit of explosive volume. One blast cube is one cube of the world. (§12.4)

**blast size** — A charge of v blast cubes destroys a cube of the world ∛v cells on a side, centred on the charge. (§12.4)

**blocking (of a breach)** — A unit cannot pass through an enemy unit standing in a breach. A breach is one unit wide, so one defending unit standing in it stops the attack through it until the attacker kills that unit. (§5.7)

**blocking (of sight)** — Terrain and structures that rise above the straight line between observer and target block sight. (§10.6)

**B_max** — The most timber one cell can hold. Its value is open. (§8.4)

**breach** — The opening that a destroyed wall segment leaves, one unit wide. Its size m is the number of soldiers in the largest siege brute that damaged the segment, and it limits which units pass and at what speed. (§5.7)

**breach size** — The number m of soldiers in the largest siege brute that damaged the destroyed segment. A unit of n soldiers passes the breach at normal speed if n ≤ m, at the ducking speed v_0 e^(−k) if n = m + k with k = 1 or 2, and is blocked if n ≥ m + 3. Symbol m. (§5.7)

**breaking a ladder** — Defenders break a brute ladder by killing the brute. The ladder has its brute's hit points and cannot attack, and towers deal it only 10% damage. A unit on a broken ladder falls and takes fall damage. (§5.6)

**brute** — Short form of **siege brute**. (§5.6)

**brute ladder** — Same concept as **ladder**, the chosen word. (§5.6)

**brute timber cost** — The timber a siege brute costs on top of the food cost of its soldiers. The timber pays for its ladder. Its value is open. (§5.6, §21)

**building appropriation** — Same concept as **building conversion**, the chosen word. (§19.1)

**building conversion** — Spies temporarily changing the allegiance of an enemy building, which then produces for the converting player. The converting player chooses the duration at the start and pays 1 time crystal per second of it up front. Chosen word; the GDD also writes "building appropriation" and "take over". (§12.5)

**building research** — The research that a player must complete at the university before building a building type. Every building type except the city center needs it. (§11.3)

**building sight** — The sight of a building that does not fire. An occupied building sees as far as its occupant with the longest sight, anywhere. An empty building inside its owner's zone of control sees 5 cells, but only cells inside that zone. An empty building outside every zone sees nothing. Towers follow only their own rule: a tower with a unit in its top position sees 6 + h, and a tower with no unit there sees nothing. Walls never have sight. (§10.6)

**building type** — One row of the building catalog: tower, wall, gate, Melee barracks, Ranged barracks, Magic barracks, tube, city center, time tower, combining center, university, glider launchpad top, farm, granary, mine, quarry, lumber mill, hospital, market, pump, sluice gate. Every type except the city center must be researched before it can be built. (§16)

**built feature** — Something built that is terrain rather than a building: water channels and drainage channels, reservoirs, tunnels and underground chambers, spoil sites, and earthworks. (§16)

**burned fertility** — The fertility that burning gives a forest cell: F_burn = B/B_h, where B is the timber on the cell when it burns. A forest burned exactly at harvest age gives fresh land; the cell keeps its old fertility if that is higher. Symbol F_burn. (§8.4, §23)

**burned land** — Land whose fertility was raised by burning forest. Fertility above 1 falls under farming by the rates of §8.2. (§8.4)

**cancel** — Same concept as **counter (rewind)**, the chosen word, where an opponent cancels requested seconds. §15.4 also writes "cancelled" for the requests that do not go ahead among simultaneous requests. (§15.4)

**capture** — An enemy who builds both a city center and a time tower inside the walls of a player who has neither takes control of all that player's remaining buildings and infrastructure. (§5.8)

**carrying** — Workers each carrying their own cube the whole way along a route. At 2 cells/s, carrying moves N/L cubes per second for N workers on a route of L cells. The game uses carrying or a human chain, whichever moves more cubes per second with the workers assigned. (§6.2)

**cavity** — Open space beneath a structure's footprint, roofed by the ground still left between the cavity and the structure's foundation. (§6.5)

**cavity span** — The width of a cavity that a roof can carry. It is larger for a thicker roof and smaller for a heavier structure. The largest span, as a function of roof thickness and structure weight, is open. (§6.5, §21)

**cell** — A square column of the map. Each cell is split into the 15 levels and is as wide as a level is tall, about 1.4 m. (§3.2)

**cell-to-cell flow rule** — The rule by which water moves between neighbouring cells toward lower hydraulic head, collects in depressions, and fills connected underground spaces. The exact rule is open and is chosen by measured speed in Phase 4. (§7.1, §21)

**cell with air** — An unflooded underground cell or the surface. (§7.6)

**channel** — A built feature of the terrain that transports water and improves logistics. A filled channel doubles movement speed. A channel is not exclusive to the player who constructed it: an opponent can use a functioning channel. Chosen word; the GDD also writes "water channel". (§7.2, §7.3, §7.4)

**channel state** — One of three states of a channel: filled with water, drained and muddy, or dry and recovered. (§7.5)

**Chapman–Richards curve** — The growth curve of the timber on a cell: B(t) = B_max (1 − e^(−kt))^3 with k = G F/30 per minute, where t is the minutes since planting. (§8.4)

**charge** — A part of a spy's explosive, of any size the spy chooses, set as a timed mine, a proximity mine, or an instant detonation. Also written "spy charge". (§12.4)

**city center** — A building that anchors the zone of control, trains workers, carries out research until the player builds a first university, accepts every gathered ordinary resource, and time crystals while the player has no time tower, and stores a bare minimum of each, and houses population. It is the only building that needs no research. (§5.8, §15.7, §16)

**client** — Each client sends commands to the server and receives a view. A client never receives the full world and does not predict outcomes ahead of the server. (§19.6)

**climbing** — A unit going over a wall on a ladder. One unit climbs a ladder at a time and units queue at its foot. A unit climbs at hill speed, with one level counted as one cell of distance, whatever its size. A climbing unit cannot attack and is a target for every tower that has it in range. (§5.6)

**cloaking** — A researched spy ability that makes the spy invisible to every enemy, enemy spies included. It costs 1 crystal per second. (§12.2)

**clones** — A forestry research item that multiplies G by 1.4 and replaces orchard seed. (§8.4)

**closing time** — The time a gate takes to close: T_close = (w + d)/v_0, with a target value of 3 s. (§5.5)

**collapse by explosives** — A spy charge set beneath a structure blows out a cube of ground, which counts as cavity under the rule of collapse by undermining. A charge large enough to open a cavity past the limit brings the structure down at once. (§6.5)

**collapse by undermining** — A structure collapses under its own weight when the cavity under it is wide enough and its roof thin enough. The exact limit, as a function of roof thickness in levels and structure weight, is open. (§6.5)

**colour wheel** — The order red, yellow, green, cyan, blue, magenta, on which each colour beats the colour one third of the wheel behind it. (§18.2)

**combined unit** — One unit made by merging two or more soldiers. Its hit points and attacks add up, and its resistance stacks per soldier. Chosen word; the GDD also writes "merged unit". (§10.3)

**combining** — Same concept as **merging**, the chosen word. (§5.5)

**combining center** — The building that produces combined units and the only place where siege brutes are forged. It is a black hexagon whose six faces each connect by a tube to one barracks, two of each type. (§11.2)

**combo spy** — Two or three spies combined into one, which looks to every other player like one ordinary worker. A combo of n spies converts e^(n−1) times as fast as one spy and works n + 1 times as fast as a worker. (§12.1)

**command** — What a client sends to the server from player input. Each command is stamped with a tick, and the server applies it at the start of its tick. (§19.2, §19.4)

**complete engagement conditions** — A tower can engage a glider only if the glider's altitude is at or below the elevation of the tower's top, the glider is within effective weapon range, the tower has a unit in its top position, the tower is not building a glider, and the tower has a valid line of sight. (§14.2)

**complete Melee-Magic-Ranged set** — One Melee, one Magic, and one Ranged soldier of the same unit, taken together. The number of complete sets in a unit is k, the smallest of m, g, and r, the numbers of its Melee, Magic, and Ranged soldiers. A siege brute deals full damage to structures with the soldiers that form complete sets, and splitting a brute can keep each complete set in it as a brute. Short form: "complete set". (§5.7, §10.8, §18.2)

**complete set** — Short form of **complete Melee-Magic-Ranged set**. (§5.7)

**Consequence** — A paragraph that starts with this word explains what a rule leads to and adds no rule of its own. (How to read this document)

**console path** — The way to a console port: `crates/sim-ffi` is compiled into a static library, and a small C++ Godot module calls its C functions, so nothing is loaded at runtime. (§19.3, §19.8)

**controllable unit** — A controllable unit holds at most 6 soldiers. Workers, spies, soldiers, combined units, and siege brutes are controllable units; mutants are not, because no player controls them. (§10.3, §13.1)

**conversion (of a brute into a ladder)** — A balanced siege brute converts into a ladder as soon as it reaches an enemy wall segment, with no delay. The ladder stands across the segment and reaches both sides; it cannot be placed against a tower or a gate. The brute converts back just as quickly, once no unit is on the ladder. (§5.6)

**conversion speed** — The factor by which a combo of n spies converts units and buildings faster than one spy: e^(n−1), which is 1×, 2.7×, or 7.4×. (§12.1, §12.3, §12.5)

**conversion time** — The time one spy takes to convert a unit, and a building. Both are open. (§12.3, §12.5, §21)

**converted building** — A building whose allegiance spies have changed. It keeps its production type, rate, and capacity; the converting player pays for what it produces; and it produces with the better of the two players' research for that building type. (§12.5)

**converted unit** — A unit whose allegiance a spy has changed. It keeps its original unit type and combat characteristics and stays converted until an enemy spy converts it back. (§12.3)

**count** — The record of enemy soldier units a player has seen, each counted once under its composition the first time it enters the player's sight. Also written "intelligence count". (§10.7)

**counter-conversion** — The owner converting a converted building back. (§12.5)

**counter-excavation** — Excavation to intercept the enemy's tunnel. (§6.5)

**counter (rewind)** — An opponent's cancelling of any number of the requested seconds of a rewind at 1 crystal per second. Chosen word; the GDD also writes "counter-rewind". (§15.4)

**counter-rewind** — Same concept as **counter (rewind)**, the chosen word. (§20 Phase 11)

**counter (unit)** — For a mixed dual, two soldiers of the one damage type it does not resist, which defeat it. Ranged counters Melee-ranged, Melee counters Melee-magic, and Magic counters Magic-ranged. (§10.3)

**covered building** — A building on which soil has come to rest because the pile rose above the building's roof. It collapses and is destroyed. Soil piled against a building does it no harm, and towers and walls never collapse from soil, however deep. The table in "How to read this document" names this "burial". (§6.3)

**`crates/godot-bridge`** — The Rust library loaded by Godot. It holds Godot classes that connect to a server, send commands, and hand each received view to Godot scripts, and it runs an in-process server for single-player and local matches. (§19.3)

**`crates/protocol`** — The Rust library, with no standard library, that holds the command and view message types that pass between server and client, and their encoding. (§19.3)

**`crates/server`** — The Rust program that is the headless match server. (§19.3)

**`crates/sim`** — The Rust library, with no standard library, that holds every game rule and carries the tests. (§19.3, §19.7)

**`crates/sim-ffi`** — The Rust library with a C interface: about ten C functions over `sim`. It is unused on PC and kept compiling for the console path. (§19.3)

**crystal** — Short form of **Time Crystal**. (§15.1)

**crystal expenditure ledger** — The record of Time Crystals spent. It is kept outside the reversible world state, in the ledger, and persists across rewinds within the match. Crystals a mutant eats count as spent, except that a rewind to a time before the mutant was made restores them. §19.5 writes "crystal expenditure record". (§15.3, §19.5)

**crystal expenditure record** — Same concept as **crystal expenditure ledger**. (§19.5)

**crystal link** — The link between a spy and its player's time tower supply, made by the crystals the spy holds: one for each researched ability. Every crystal the spy's abilities spend comes from that supply. (§12.2)

**crystal source** — A place where time crystals are obtained: time crystal outcroppings, which workers gather with no building and no research, and underground time crystal, which is mined. These are the only sources; whether any further source exists and whether any source regrows is open. (§15.5)

**crystal storage** — Time crystals are stored only in the time tower, except while a player has none; such a player stores crystals in city centers until there are enough to build a time tower, and city centers together hold at most the crystal cost of a time tower. When the time tower is destroyed, its crystals stay in the ruins. §12.2 states that a spy holds one crystal for each researched ability; see "Statements of the GDD that disagree". (§15.7, §12.2)

**crystals needed** — The number of time crystals a mutant must eat before it reverts: one for each second between its making and its arrival at the time tower it targets. (§10.10)

**cube** — The volume of one cell at one level. A worker carries one cube at a time. (§3.2, §6.2)

**cut level** — The level at which a level view cuts the world. It is drawn sharp, with the cell grid shown. (§18.5)

**damage to structures** — Structures have no damage-type resistances. Every unit deals 25% of its normal damage to a structure (provisional), except the soldiers of a siege brute that form complete Melee-Magic-Ranged sets, which deal full damage. §5.7 names three ways to damage a structure: undermining, spy explosives, and direct attack by units. The table in "How to read this document" also names burial, flooding, and mutants; see "Statements of the GDD that disagree". (§5.7)

**damage type** — Melee damage, ranged damage, or magic damage. Each base type deals one damage type. (§10.2)

**deep foundation** — A foundation that extends deep below a structure. Deep foundations and underground wall extensions raise a structure's resistance to undermining but never make it immune. (§5.3, §6.5)

**default rate** — The rate at which every barracks produces. It is the same for every barracks, so two barracks of one type produce twice as many units per unit of time. (§11.2)

**default speed** — The match speed that uses the timings in the GDD, which suit matches of 1.5 to 3 hours. Faster speeds divide the economic and construction timers by a fixed factor. (§5.8)

**defeated** — The GDD writes "defeated player" for a player who has been eliminated; see **elimination**. (§5.8)

**deposit** — A finite quantity of a resource material in the terrain. (§8.5)

**deposit size** — The quantity a deposit holds. A deposit at level −d holds S_0 2^d, so one at −7 holds 128 times a surface deposit. §8.5 marks S_0 and the ratio of 2 per level provisional; §23 marks S_0 open; see "Statements of the GDD that disagree". (§8.5, §23)

**design decision** — An open item that changes how a system works. (§21)

**detection mode** — A spy setting in which the spy inspects people one by one and recognises any spy it inspects. (§12.2)

**detection (of a ladder)** — A ladder raised where any of the defender's units or structures can see it counts as an attack: it puts the defender in the under-attack state and plays the attack alert. A ladder raised out of every defender's sight sets off nothing until a defender sees it or a unit crossing it attacks. (§5.6)

**determinism** — The same starting state and the same commands always produce the same state, bit for bit, on every machine. (§19.4)

**determinism test** — The test, run on every change, in which the same recorded match runs on Windows, macOS and Linux, and the state at every tick compares equal across all three. (§19.7)

**digging** — The removal of a cube of soil by a worker. Only soil is dug. (§6.2)

**discharge coefficient** — The factor C_d ≈ 0.6 of the orifice equation, the discharge coefficient of a sharp-edged opening. Symbol C_d. (§7.8)

**disguise** — The enemy sees a spy as one of the enemy's own workers. (§12.2)

**D_map** — The larger of the map's width and height. (§13.3)

**`docs/unit-symbols.html`** — The file that draws every type symbol by size. (§18.2)

**drainage channel** — A channel dug to lower ground as a countermeasure against flooding. (§7.6)

**draining** — Removing the water from a channel, which an enemy can do. After draining, the channel becomes temporarily muddy. (§7.5)

**drawing tool** — An interface tool with which long walls, tunnels, and dug volumes are drawn as shapes, not ordered cell by cell. (§18.9)

**drop-off** — A worker carries what it gathers to the nearest building that stores that resource: a city center or one of the resource's own buildings. Time crystals go to the time tower; only a player with no time tower drops crystals at a city center. If that building is full, the worker goes on to the next nearest, and so on. (§8.1, §15.7)

**drying** — The change of mud cells to dry ground over 90 s, the cells beside the banks first and the centre line last. A worker dries a mud cell at once by laying spoil on it. (§7.5)

**D_segment** — The horizontal distance a glider covers in each altitude segment: D_segment = v_g T. (§13.3)

**dual** — A unit of two soldiers, mixed or same-type. (§10.3)

**ducking speed** — The speed of a unit with k soldiers more than the largest unit that passes the gate at normal speed: v = v_0 e^(−k), about 37% for one soldier over and 14% for two. (§5.5)

**edge-to-edge flight duration** — The time T a glider takes to fly the map's longer side, from one edge to the opposite edge. (§13.2)

**elevation level** — Same concept as **level**, the chosen word. (§3.1)

**eliminated** — The state of a player after **elimination**. Chosen word; the GDD also writes "defeated". (§5.8)

**elimination** — The removal of a player from the match. A player who builds a time tower on the ruins of an enemy's time tower eliminates that enemy. The GDD also writes "defeated" for an eliminated player. (§5.8)

**embedding program** — The program that embeds the simulation library. It supplies the allocator, runs the jobs, and chooses the thread count. (§19.3, §19.4)

**enemy control** — A switch the spy's owner sets for each spy. On: the enemy can select the spy and give it worker orders, and the owner cannot. Off: the owner controls the spy. (§12.2)

**escalade** — Going over a wall by ladder. The GDD uses the word for real armies. (§5.7)

**excavation volume** — A volume the player sets in a level view by dragging a rectangle on the cut level and then setting the depth. Workers dig every soil cell in it. (§18.9)

**explosive** — The fixed volume V_0 = 343 blast cubes that each newly produced spy starts with. It cannot be replenished. (§12.4)

**F_0** — The fertility of a farm cell when a farming method starts. All three methods change fertility by a fixed percentage per minute, so fertility follows an exponential curve from F_0. (§8.2)

**face** — One of the six sides of the combining center. Each face connects by a tube to one barracks, and any face takes any type. (§11.2)

**fall damage** — A unit that falls or jumps loses 5% of its maximum hit points for each level it falls. (§10.5)

**farm** — A field worked from a granary that produces food by one of three methods. (§8.2, §16)

**farming method** — One of three methods the player chooses for each farm: standard, intensive, or permaculture. (§8.2)

**feeding** — Connected barracks produce their units and send them through their tubes into the combining center. (§11.2)

**fertility** — A value that each surface cell holds. §8.2 states it for each farm cell, and §8.4 applies it to forest cells and wild forest. It scales a farm's yield and the growth rate of trees, and it is 1 on fresh land and wild forest. Symbol F. (§3.2, §8.2, §8.4)

**fertilization** — A forestry research item that multiplies G by 1.39. (§8.4)

**field medic** — A spy acting to heal units in the field, one unit at a time. (§10.9, §12.6)

**field merging** — Merging units anywhere on the map. It takes twice as long as the combining center takes to forge the same new unit, and it cannot make a siege brute. (§10.8)

**fight model** — The rules of §10.2 by which a fight between units is decided: each base type deals one damage type, each resisting soldier blocks the fraction r of a resisted type, resistance stacks, and range grows with unit size. §10.7 and §10.10 refer to them as "the fight model of §10.2". (§10.2, §10.7, §10.10)

**fight reference** — The file `docs/matchups.html`, which lists every fight between all 83 units of 1 to 6 soldiers, with the hit points the winner keeps. (§10.3)

**figure size** — The drawn height h(n) of a unit of n soldiers, in wall levels: 1.28 for 1 soldier and 3.00 for 6. (§18.2)

**fill** — Spoil placed to raise ground. (§6.3)

**finite volume** — Water must have finite volume: diverting water into one channel reduces the amount available elsewhere, and water held by a closed sluice remains part of it. (§7.1, §7.8)

**fixed-point number** — An integer that counts fixed fractions of a unit, for example 1/65,536 of a cell. The simulation uses fixed-point numbers and no floating-point numbers. (§19.4)

**flat terrain** — Terrain where every cell beneath a building footprint has the same elevation: max(Z_i) − min(Z_i) = 0. Ordinary buildings can only be constructed on flat terrain. (§3.3)

**floating** — Units and workers float in a filled channel and move along it at the water speed. There are no boats or other vessels, so no unit is ever loaded into anything. (§7.3)

**flooded cell** — A cell filled with water. It is passable only by swimming. (§7.6)

**flooded underground building** — An underground building that water has reached. It loses 20% of its maximum hit points once per flooding and stops working, and it works again only after the water is drained and the building repaired. (§6.6)

**flooded unit** — A unit in an underground cell that fills with water. It takes no damage for 7 s, then loses 10 hit points per second until it reaches a cell with air, and swims there by the shortest route. (§7.6)

**flooding** — Diverting water into tunnels, underground production facilities, underground resource deposits, underground defensive structures, or underground infiltration routes, so that their cells fill with water. (§7.6)

**flow rate (of a sluice)** — The quantity Q that the orifice equation gives for an open sluice. Symbol Q. (§7.8)

**fog** — The map state of a cell seen before and not in sight now. The player sees terrain and structures as they were when last seen, and no units. (§10.6)

**food** — An ordinary resource. Farms produce it, foraging gives it as a wild source, and the granary stores it. (§8.1, §8.2)

**forestry research** — The research items that each multiply the growth multiplier G: fertilization, irrigation, orchard seed, and clones. A larger G shortens the harvest age and speeds growth along the whole curve; B_max is unchanged. Slash and burn is also a forestry research item. (§8.4)

**forging** — The making of a combined unit by the combining center. (§11.2)

**forging time** — The time the combining center takes to forge a combined unit: 10 s per soldier in it. (§10.8, §11.2)

**fortification network** — The geometric network in which towers and gates act as nodes and walls as edges. It can form polygons and enclosed areas. (§4.1, §5.1)

**fresh land** — Land with fertility 1. (§8.2)

**full size** — A unit size of 1 soldier, or a size that is a multiple of 3. (§5.5)

**game minute** — In tree growth, one game minute stands for one year of a real plantation. (§8.4)

**garrison** — The GDD gives no sentence that defines this word. §10.4, under the title "Tower garrisons", states that one unit holds a tower's top position and fires its weapon, and that workers and soldiers are housed in the lower levels. §4.5 and §5.7 use "garrison" for the unit that fires. §12.2 writes that a spy housed in an enemy tower "sees its garrison", which can mean the units inside the tower. This entry reads "garrison" as the unit that holds a tower's top position and fires its weapon; that reading is an inference from §4.5, §5.7, and §10.4. Chosen word; the GDD also writes "top unit". (§4.5, §5.7, §10.4, §12.2)

**gate** — An opening in a wall through which units move. The owner opens and closes it; an open gate lets any unit pass, enemy units included, and a closed gate blocks every unit. (§5.5)

**gate cost** — A gate of height G costs the same as a tower of height G: R_gate(G) = C(e^((G−H_0)/a) − 1). A gate's height may exceed the height of the wall it sits in. (§5.5)

**gate height** — The height of a gate's opening, in levels. Symbol G. (§5.5)

**gate state** — Whether a sluice gate is open or closed, and its held volume. It is world state and is recorded for rewind with the other channel states. (§7.8)

**gdext** — Same concept as **godot-rust**, the chosen word. (§19.2)

**GDScript** — Godot's own scripting language, used for scene logic. Godot scripts hold no rules. (§19.3)

**geology** — The material of an underground cell and any deposit in it. It is hidden until discovered: it becomes known when an open cell beside it is in sight of one of the player's units, and before that the cell is black. In a drawing tool, cells whose geology is still unknown show as unknown. (§6.2, §18.5, §18.9)

**ghost** — The preview of the result that every drawing tool shows before the player confirms it, labelled with its dimensions, its number of cubes or wall levels, its resource cost, and its spoil site with the pile it will make. (§18.9)

**glider** — Hang-glider-style equipment that carries one controllable unit through the air. It must be launched from the top of a tower and has a resource cost. (§13.1)

**glider altitude** — The elevation of a glider, counted in levels on the same scale as terrain. A glider first flies one level above its launch tower's top and drops one level after each period T. (§13.2)

**glider build time** — The time a launch tower takes to build one glider. It is open. (§13.7, §21)

**glider cost** — 25 timber, 25 food, and 25 metal for each soldier in the unit the glider is built for (provisional). A glider for a worker or a spy costs the same as one for a single soldier. (§13.6)

**glider launch tower** — Same concept as **launch tower**, the chosen word. (§4.6)

**glider launchpad top** — Same concept as **launchpad top**, the chosen word. (§13.6, §16)

**glider on top** — The glider that a raiding unit leaves on the top of a tower it has landed on. The unit can go back out to it and fly away; if the enemy retakes the tower first, the enemy can use the glider. (§13.11)

**glider storage** — The gliders a tower with a launchpad top holds: at most one per level of its height. (§13.6)

**Godot** — The engine used for everything the player sees and hears. It draws the state it receives, turns player input into commands, and never decides an outcome. (§19.2)

**`godot/`** — The Godot project: scenes, meshes, materials, shaders, animation, audio, user interface, camera, input. (§19.3)

**godot-rust** — A maintained project that lets Rust code register classes and functions that Godot calls directly. Chosen word; the GDD also writes "gdext". (§19.2)

**grace period** — The first 60 s of a portal, during which crossing is harmless. After it, a unit that crosses loses 1% of its maximum hit points for each second since the grace period ended. (§15.8)

**granary** — The food building. Farms are worked from it, it stores food up to its storage maximum, and each granary adds a parallel slot for agricultural research. (§8.3)

**greyscale ground** — The ground's lightness states its elevation: darkest grey at Z = −7 and lightest grey at Z = +7, in 15 even steps. Neither end is pure black or white. Within that grey, terrain materials and states are shown by surface pattern, not hue. (§18.4)

**grouping** — One way to regroup the soldiers of a selected group into new units. The merge interface lists every allowed grouping, ranked by intelligence. (§10.8)

**growth multiplier** — The player's multiplier on tree growth from forestry research, 1 with none. Symbol G. (§8.4)

**harvest age** — The age from which a cell can be cut: t_h = 30/(G F) minutes. (§8.4)

**head** — The head of a unit's figure, 0.24 of the figure's height. (§18.2)

**heading** — One of the four directions, at right angles to each other, in which a glider flies. Each 90° turn costs one level of altitude. (§13.9)

**healing** — The removal of damage from a unit, by a hospital or by a spy as field medic. A unit heals to full hit points in 90% of the time it takes to produce a new unit of the same composition. (§10.9)

**healing time** — The time in which a unit heals from any damage to full hit points: 90% of the time it takes to produce a new unit of the same composition. (§10.9)

**health** — Same concept as "hit points", the chosen word. The GDD does not define "hit points", so it has no entry; it is listed in "Terms used without definition". (§15.2)

**heap** — Same concept as **pile**, the chosen word. (§6.3)

**held water** — The water a closed sluice holds on its upstream side. It remains part of the finite volume. (§7.8)

**hexagon (symbol step)** — The third step of the symbol shape: the share of soldiers in complete Melee-Magic-Ranged sets moves the outline toward a regular hexagon. (§18.2)

**hidden position** — A place where a unit is not visible to the enemy. Units inside a structure are not visible, except a tower's top unit; a spy inside an enemy structure is the exception. Units underground are not visible from the surface. (§10.6)

**hill-climbing speed** — Same concept as **hill speed**, the chosen word. (§5.7)

**hill speed** — 90% of normal speed going up and 110% going down. Units climb ladders at the same speed as they climb a hill, and walk up ramps at hill speed. Chosen word; the GDD also writes "hill-climbing speed". The term is used in §6.4; the rule is in §5.6 and §10.5. (§6.4, §5.6, §10.5)

**hitting a wall** — A glider that flies into a wall falls to the ground at the wall's foot. Its unit takes fall damage for each level it falls, and the glider is ruined, good only as scrap. (§13.5)

**horizontal glider speed** — The speed v_g, calibrated so that v_g T = D_map, the larger of the map's width and height. (§13.3)

**hospital** — A building that heals units inside it, every unit at once up to its capacity. (§10.9)

**hospital capacity** — The number of units a hospital heals at once. It is open. (§10.9, §21)

**housing** — The population capacity that towers and city centers provide. Each tower houses its height plus one: P_tower = H + 1. (§4.4, §9.2)

**housing capacity** — Same concept as **housing**: if a tower is destroyed, its housing capacity is lost. (§4.4)

**human chain** — Workers standing in a line one cell apart who pass each cube from hand to hand. A chain needs one worker per cell of the route and passes one cube every 0.5 s (provisional). (§6.2)

**hybrid** — Same concept as **mixed dual**, the chosen word. (§10.3)

**hybrid cycle** — Melee-ranged defeats Melee-magic, Melee-magic defeats Magic-ranged, Magic-ranged defeats Melee-ranged. (§10.3)

**hydraulic head** — H = z + p/(ρg), where z is elevation, p is pressure, ρ is water density, and g is gravitational acceleration. Water flows from higher hydraulic head toward lower hydraulic head. (§7.1)

**improved trees** — The group of two forestry research items, orchard seed and clones. Clones replaces orchard seed. (§8.4)

**in-process server** — The same server run inside the game process, through `godot-bridge`, for single-player and local matches. (§19.3, §19.6)

**initial height** — The constant H_0 of the tower cost function. Its value is open. Symbol H_0. (§4.2)

**initial segment** — The first altitude segment of a flight. It is calibrated so that v_g T = D_map, so it can cross the map in either direction in the absence of obstacles. (§13.3)

**instant detonation** — A charge that explodes at once. (§12.4)

**intelligence** — A technology researched at the university that counts the enemy units a player has seen and recommends a counter army in the combining center interface. (§10.7)

**intelligence count** — Same concept as **count**. (§10.7)

**intensive** — The farming method with yield factor 2. Fertility falls 2% per minute. (§8.2)

**interim size** — Every unit size that is not a full size. (§5.5)

**interrupting (a conversion)** — Killing the converting spy stops a building conversion only while it is still in progress. Once the conversion has taken hold, the owner can end it only by converting the building back with the owner's own spies and crystals, or by destroying the building. (§12.5)

**irrigation** — A forestry research item that multiplies G by 1.3. It acts only on cells beside channel water. (§8.4)

**job** — An independent part of a tick's work, which reads the state of the previous tick and writes only its own region. (§19.3, §19.4)

**key layout** — The assignment of keys. Every key is rebindable. The number keys are taken by level views, so the default keys for control groups are open. (§18.5, §21)

**kite** — The first step of the symbol shape: a four-pointed outline set by the leftover Melee and Ranged soldiers. (§18.2)

**ladder** — A balanced siege brute that has converted itself into a ladder at an enemy wall segment, so that units cross the wall without a gate. There are no built ladders. Chosen word; the GDD also writes "siege ladder" and "brute ladder". (§5.6)

**land command** — A command that brings a glider down where it is, in a short smooth arc. (§13.9)

**land speed** — The movement speed on land, v_land, of which the speed in a filled channel is twice and the speed in mud is half. (§7.3, §7.5)

**land transport** — The baseline transportation system. It is affected by terrain and surface conditions. (§17.1)

**landing** — The end of a flight. A glider lands on terrain, or on top of a tower, wall, or gate, when its altitude reaches the ground beneath it or its available altitude is exhausted, or where a land command brings it down. (§13.2, §13.4)

**landing on a wall** — A glider can land on the top of any wall or gate, friendly or enemy, if it reaches the wall no lower than the wall's top. The unit then stands on the wall top, and its glider stays where it landed. (§13.11)

**launch platform** — Same concept as **launchpad top**, the chosen word. (§17.4)

**launch queue** — The units waiting to launch from a tower. A tower queues as many units as it has stored gliders, at most one per level of its height. (§13.6)

**launch time** — The time launching takes: about 1 s (provisional), so queued units launch back to back. (§13.7)

**launch tower** — The tower from which a glider is launched. The GDD gives no sentence that defines the term; it first occurs in §13.2. Only a tower with a launchpad top builds and launches gliders. Chosen word; the GDD also writes "launchpad tower" and "glider launch tower". (§13.2, §13.6)

**launchpad top** — A top built onto a tower that lets the tower build, store, and launch gliders. Chosen word; the GDD also writes "glider launchpad top" and "launch platform". (§13.6)

**launchpad tower** — Same concept as **launch tower**, the chosen word. (§13.6)

**ledger** — The part of the world state that a rewind must not undo: the crystal expenditure record, the match clock, and the time-worm window. It is stored apart from the reversible state and only moves forward. (§15.3, §19.5)

**leftover soldier** — A soldier of a unit outside its complete Melee-Magic-Ranged sets. Against structures a leftover soldier of a siege brute deals the ordinary 25%. In the symbol shape, m' = m − k, g' = g − k, and r' = r − k are the soldiers left over. (§5.7, §18.2)

**level** — One of the 15 discrete elevation levels of the terrain, Z from −7 to +7. Structure height and glider altitude are counted in levels on the same scale. Chosen word; the GDD also writes "elevation level" and "terrain level". (§3.1)

**level view** — A view that cuts the world horizontally at one elevation and removes everything above the cut. It has three styles: cut with faded depth, cut level only, and all levels. (§18.5)

**light level** — The red, green, or blue value of a symbol colour, from 0 to 1: red = 1 − r/M, green = 1 − g/M, blue = 1 − m/M, where m, g, and r are the numbers of Melee, Magic, and Ranged soldiers and M is the largest of the three. (§18.2)

**line of sight** — The rule that decides what a player can see of the enemy: an enemy unit or structure appears on a player's map only while it lies within the sight radius of one of the player's units or structures and the straight line between them is not blocked. (§10.6)

**lumber mill** — The timber building. It cuts and stores timber up to its storage maximum, and its workers plant trees on the empty cells nearest the mill. (§8.4)

**Magic** — The base unit type that defeats Ranged and loses to Melee. It deals magic damage and resists ranged damage. (§10.1, §10.2)

**Magic-ranged** — The mixed dual of one Magic and one Ranged soldier. It deals magic and ranged damage, resists ranged and melee damage, and is weak to magic damage. (§10.3)

**maker** — The player whose merge made a mutant. (§10.10)

**managed production** — Farming, tree planting, and the other managed ways of producing resources. They are research items that unlock their capabilities and buildings. (§8.1)

**map knowledge** — Same concept as **map state**, the chosen word. (§15.2)

**map size** — The map's width and height in cells, set independently in steps of one cell at match setup or by the map generator. The smallest and largest sizes are open. (§3.2)

**map state** — The state of each surface cell and each underground cube for each player: black, fog, or visible. Chosen word; the GDD also writes "map knowledge". (§10.6)

**map's total stone** — All the stone on the map. It limits every player's population and the length and height of walls together, and it sets the largest possible population. It is open as part of map generation. (§9.2, §21)

**market** — A building that lets a player trade resources, with other players who have a market and with the nonplayer market. (§8.8)

**match** — A match has 2 to 8 players. §2.5, §6.4, §13.8, and §15.2 write "both players"; see "Statements of the GDD that disagree". (§5.8)

**match clock** — The clock that counts real time played and only moves forward. (§15.8)

**match speed** — A match setup option that scales every economic and construction timer together. Combat, movement, and crystal costs are the same at every speed. (§5.8)

**material** — What a cell holds at one level: soil, stone, metal ore, time crystal, spoil, or open space. §6.2 lists spoil as a kind of soil, where §3.2 lists it beside soil; see "Statements of the GDD that disagree". (§3.2, §6.2)

**material balance** — The rule that excavated terrain must be deposited somewhere: V_excavated = V_deposited + V_stored + V_used. (§6.3)

**Melee** — The base unit type that defeats Magic and loses to Ranged. It deals melee damage and resists magic damage. (§10.1, §10.2)

**Melee-magic** — The mixed dual of one Melee and one Magic soldier. It deals melee and magic damage, resists magic and ranged damage, and is weak to melee damage. (§10.3)

**Melee-magic-ranged** — The triple with one soldier of each type, also written 1 Melee · 1 Magic · 1 Ranged and 1 · 1 · 1. It loses to nothing of three soldiers or fewer and is the smallest siege brute. (§10.3, §5.7)

**Melee-ranged** — The mixed dual of one Melee and one Ranged soldier. It deals melee and ranged damage, resists magic and melee damage, and is weak to ranged damage. (§10.3)

**merge interface** — The interface that, when a group is selected, lists every way to regroup its soldiers into new units of at most 6 soldiers that are not siege brutes, plus, for a selected brute, its splits that keep brutes. Intelligence ranks the list; with an empty intelligence count, the list is not ranked. (§10.8)

**merged unit** — Same concept as **combined unit**, the chosen word. (§22)

**merging** — Friendly units joining into one stronger combined unit. Chosen word; the GDD also writes "combining". (§10.3)

**metal** — An ordinary resource obtained from metal ore through processing. The mine extracts ore, smelts it, and stores the metal. (§8.6)

**metal ore** — A terrain material that cannot be dug; a worker removes a cube of it only by mining it. Mines extract it and smelt it into metal. (§3.2, §6.2, §8.6)

**mine (building)** — The metal building. It extracts metal ore, smelts it into metal, stores the metal up to its storage maximum, and adds a parallel slot for mining and metal research. (§8.6)

**mining** — The removal of a cube of stone, metal ore, or time crystal by a worker, under that resource's gathering rules. A mined cube becomes the resource, not spoil, and mining takes much longer than digging. (§6.2)

**mining and metal research** — Research related to metal. It happens at the university, and each mine adds a parallel slot for it. Mining items are open. (§8.6)

**mix** — A composition of a unit by the number of soldiers of each type. Every mix of the three types is allowed: 10 mixes of 3 soldiers, 15 of 4, 21 of 5, and 28 of 6, for 83 units in total across all sizes. (§10.3)

**mixed dual** — A unit of two soldiers of different types: Melee-ranged, Melee-magic, or Magic-ranged. It has double the hit points of a single soldier and keeps both resistances and both attacks. Chosen word; the GDD also writes "hybrid". (§10.3)

**module** — A part of Godot that is compiled into the engine itself, so it needs no runtime loading. (§19.8)

**movement speed** — Every unit moves 2 cells per second on flat ground, whatever its size, 90% of that going uphill and 110% going downhill. (§10.5)

**mud** — The condition of a drained channel, in which movement speed is half the land speed. Mud dries from the banks inward over 90 s. (§7.5)

**mutant** — What a merge of more than 6 soldiers makes instead of a unit. The maker loses all control of it, and it turns against its maker. (§10.10)

**mutant damage taken** — The share of all damage, from units and towers alike, that a mutant takes on top of its stacked resistances: 25% (provisional). It replaces the 10% tower protection of siege brutes. (§10.10, §23)

**mutant figure** — The look of a mutant: a naked, flesh-coloured, deformed figure with no torso symbol and no player-coloured sleeves, drawn at twice the height of a 6-soldier figure, 6 levels, whatever number of soldiers it holds. (§18.2)

**mutant hit** — A mutant's strike on a structure that stands in its path. Each hit removes 1/3 of the structure's maximum hit points, and hits add up, so three hits destroy any building, wall, or tower. The rate of hits is open. (§10.10, §21)

**mutant speed** — 50% of normal walking speed on every terrain. No terrain stops a mutant: it walks over ground, swims through water, and climbs cliffs and walls. (§10.10)

**natural recovery** — Land does not recover fertility on its own. An unfarmed cell keeps the fertility it was left at until permaculture restores it. (§8.2)

**neutral ground** — Ground outside every player's zone. Any player can build there. (§5.8)

**neutral unit** — A unit of an eliminated player. It stays on the map and defends itself when attacked. (§5.8)

**n_G** — The number of soldiers in the largest unit that passes a gate of height G at normal speed: n_1 = 1 and n_G = 3(G − 1) for G ≥ 2. (§5.5)

**no standard library test** — The test, run on every change, in which `crates/sim` and `crates/protocol` compile for `aarch64-unknown-none`. Any code that needs the standard library fails this build. (§19.7)

**node** — A tower or a gate. Walls connect two nodes. (§5.1)

**nominal ground surface** — Level zero of the terrain. Positive levels are above it and negative levels are below it. Chosen word; the GDD also writes "reference surface". (§3.1)

**nonplayer market** — A market that trades at prices that move with every trade. Every player who has a market sees and trades at one shared set of its prices, and prices change only through trades. (§8.8)

**normal speed** — The speed v_0 of a single soldier, used in the closing time; in the ducking speed, v_0 is the unit's normal speed. Symbol v_0. (§5.5)

**`no_std`** — Rust's name for code written without the standard library, which uses only the core language and memory allocation. (§19.3)

**observer** — A unit or structure that sees. (§10.6)

**occupancy** — What a cell holds for each level about what is built or made there: occupancy by a building, wall, tunnel, or channel. (§3.2)

**open** — The mark for something not yet decided. §21 lists every open item. (How to read this document, §23)

**open zone** — The ground that a zone covered, after its player has no city center and no time tower. Enemies can build there, and so can the player. (§5.8)

**opening (drawn)** — The drawn height of a gate or tunnel opening of rated height G: D(G) = 0.6 + 0.8 G levels. (§18.2)

**opening time** — The time a gate takes to open: T_open = T_close/3, with a target value of 1 s. (§5.5)

**operation (of a sluice)** — The owner opens and closes a sluice. An enemy spy that stands at it inside the owner's zone of control and has not been detected can also open or close it. Any other enemy can only destroy it. Spies do not convert sluice gates. (§7.8, §12.2)

**opponent** — Same concept as "enemy", the chosen word. The GDD does not define "enemy", so it has no entry; it is listed in "Terms used without definition". (§7.4, §15.4)

**orchard seed** — A forestry research item that multiplies G by 1.2. (§8.4)

**ordered collection** — A list or an ordered map. The rules iterate only over ordered collections, never over hash maps, whose order of iteration can differ between runs. (§19.4)

**ordinary building** — A building that requires flat terrain: production buildings, the university, farms, granaries, mines, and other buildings. Towers and walls are exempt. (§3.3)

**ordinary resource** — Food, timber, stone, or metal. (§8.1)

**orifice equation** — The equation by which an open sluice passes water: Q = C_d A √(2g Δh), where Q is the flow rate, A is the open area of the sluice, Δh is the difference between the upstream and downstream water levels, g is gravitational acceleration, and C_d is the discharge coefficient. Flow slows as the two levels approach each other and stops when they are equal. (§7.8)

**parallel research** — The rule that each resource building a player owns lets the university research one item related to that building's resource at the same time. Research not related to a resource building runs one item at a time. (§11.3)

**parameter table** — The table that lists every number a rule uses, with its status and the section that defines it. (§23)

**passing rule** — The rule for a unit of size n at a gate of height G: it cannot pass if G < S(n); it passes at normal speed if G > S(n) or if G = S(n) and the size is full; it ducks and passes at reduced speed if G = S(n) and the size is interim. The rule also applies to tunnels, with tunnel height in place of gate height. (§5.5, §6.1)

**path (of a mutant)** — The route a mutant takes. It walks in a straight line to the maker's nearest city center, destroys it, and eats the crystals stored there, then goes to the next nearest until the maker has none left. It then walks to the maker's time tower, its prime target, destroys it, and eats the time crystals stored there. If the maker has no time tower at all, it walks to the nearest enemy time tower instead. (§10.10)

**permaculture** — The farming method with yield factor 0.6 and yield capped at 2 Y_max. Fertility rises 2% per minute. §8.2 states that permaculture "is the only way to bring depleted land back". §8.4 states that "Forest restores land only when it is burned instead of cut", and that a forest burned at harvest age gives fresh land. The two sections disagree; see "Statements of the GDD that disagree". (§8.2, §8.4)

**phasing** — A researched spy ability to pass through walls and other solids. It costs t(t + 1)/2 crystals for t seconds inside one solid. (§12.2)

**pile** — Deposited soil. It stands at most 1 level higher than any cell next to it (provisional); soil above that slides to the lowest neighbouring cell. Chosen word; the GDD also writes "spoil heap" and "heap". (§6.3)

**pinned versions** — The one Godot version, one godot-rust version, and one Rust compiler version that the project fixes together: at the start Godot 4.7, godot-rust 0.5, and the Rust stable release current at that time. Upgrades happen together. (§19.2)

**planting** — Workers assigned to a lumber mill plant trees on the empty cells nearest the mill and work outward from it. (§8.4)

**platform** — A system the game may run on. Windows, macOS, and Linux are supported by Godot and godot-rust; PlayStation, Xbox, and Switch need checking under a console licence; Web, Android, and iOS are not targets. (§19.8)

**player** — One of the 2 to 8 participants of a match. The GDD gives no other definition. (§5.8)

**player colour** — The colour of a unit's arm and leg sleeves, which states its owner. (§18.2)

**playtesting value** — A number that a prototype can start with as a placeholder and tune in play. (§21)

**population** — The count of a player's soldiers and workers. Every soldier and worker counts as one, and a combined unit counts as the number of soldiers it is made of. (§9.2)

**population cap** — The sum of the housing of a player's towers and city centers. A player cannot recruit while population exceeds it. (§4.4, §9.3)

**population capacity** — Same concept as **population cap**, the chosen word: a tower provides it, and destroying a tower reduces it. (§4.1, §9.3)

**portal** — What a cell gets when a time worm touches it. A unit that touches a portal teleports to a random other portal. Portals last 100 s. The first 60 s are a grace period, in which crossing is harmless; after that, a unit that crosses loses 1% of its maximum hit points for each second since the grace period ended. (§15.8)

**price** — The value p_i of resource i at the nonplayer market. Selling a resource lowers its price and buying one raises it, exponentially in the amount traded, at a rate set by λ. (§8.8)

**produce** — Same concept as "recruit", the chosen word, where the GDD writes it for workers, soldiers, and spies: each base production building produces its associated unit type. The GDD does not define "recruit", so it has no entry; it is listed in "Terms used without definition". (§11.1)

**production building** — A building of the production architecture: the Melee, Ranged, and Magic production buildings, the combining center, and the university. (§11.1)

**production research** — The managed-production research items: the three farming methods and the forestry items. (§11.3)

**provisional** — The mark for a decided rule whose number may change in playtesting. (How to read this document, §23)

**proximity mine** — A charge that explodes when a unit comes within range. (§12.4)

**pump** — A building that lifts water from its cell to any higher level. (§7.9)

**pump flow rate** — The rate at which a pump lifts water. It is open, as is whether it depends on the lift height. (§7.9, §21)

**quarry** — The stone building. It extracts, cuts, dresses, and stores stone up to its storage maximum. (§8.5)

**raising a wall** — Adding levels to a standing wall. The player pays only the difference, C_wall(H + 1) − C_wall(H) for each level added, so a wall built low and raised later costs the same in total as one built tall at once. (§5.2)

**ramp** — Soil piled against a wall up to the wall's height. Units walk up it at hill speed and step onto the wall top. (§6.4)

**range** — The straight-line distance between unit centres within which a unit attacks: R_attack(n) = 4.6 + 0.4 n cells for n soldiers. Chosen word; the GDD also writes "attack range". A tower's range is a different quantity; see **tower range**. (§10.2)

**range head start** — The time for which a larger unit fires first when a smaller unit walks up to it: the range difference divided by the approach speed, 0.2 s per soldier of difference on flat ground. (§10.2)

**Ranged** — The base unit type that defeats Melee and loses to Magic. It deals ranged damage and resists melee damage. (§10.1, §10.2)

**rated height** — The height of an opening, wall, tower, or terrain in levels under the rules, as distinct from the height at which an opening is drawn. The GDD uses the term and gives no sentence that defines it. (§18.2)

**reach** — The height in levels that a ladder reaches, which must be at least the wall's height. A stack of a brutes of 1 · 1 · 1 and b brutes of 2 · 2 · 2 reaches L = 3a + 6b + 1. Symbol L. (§5.6)

**Real basis** — A paragraph that records where a number came from. (How to read this document)

**recommendation** — For each counted enemy unit, the unit with the fewest soldiers that beats it in the fight model of §10.2, with ties broken by the most hit points kept. (§10.7)

**recycling** — The recovery of stone and metal by a worker who mines a ruin, rubble, a dismantled building, or a scrapped glider like a deposit. (§8.7)

**recycling fraction** — The fraction of material that each recycling cycle recovers: q = 1 − 1/e ≈ 0.632. (§8.7)

**reference surface** — Same concept as **nominal ground surface**, the chosen word. (§3.1)

**reference values (soldier)** — The soldier values against which the numbers of §5.7 are set: 100 hit points and 10 damage per second (provisional). (§5.7, §23)

**refilling** — Same concept as **backfilling**, the chosen word. (§6.3)

**regrouping** — Rearranging the soldiers of a selected group of units into new units, by merging units, splitting them, or both. (§10.8)

**relaunch** — The action of a unit that has landed on an enemy tower with a launchpad top: it launches again, and its flight starts over as if launched from that tower. (§13.11)

**renewal** — How water sources get water: springs and streams add water at a fixed inflow per second that the map sets, and ponds and reservoirs hold only the water that flows into them. (§7.1)

**repair (of a breach)** — Defender workers rebuild a breached segment from the rubble on site. The rubble returns the recycling fraction q ≈ 63% of the segment's stone, and the remaining 37% comes from the player's stock. Repair takes provisionally twice as long as the breach took to make, and cannot proceed while an enemy unit stands in the breach. (§5.7)

**replay** — The server applying the recorded commands again from a restored snapshot up to a tick. (§19.5)

**request** — A player's demand for a rewind of X seconds, for which the player pays X crystals. The game pauses for up to 5 s and every opponent sees it. §15.4 states that every crystal spent on a request or a counter stays spent, and also that the crystals of simultaneous requests that do not go ahead are refunded; see "Statements of the GDD that disagree". (§15.4)

**research capture** — When a building changes hands by conversion, the player who takes it keeps that building type's research level permanently, whenever it is higher than the player's own. (§12.5)

**research item** — One entry of the tech tree. Every building type except the city center has one, and the managed-production items and spy abilities are research items too. (§11.3)

**research tree** — Same concept as **tech tree**, the chosen word. (§20 Phase 7)

**resistance** — The fraction of incoming damage of a resisted type that each resisting soldier blocks, r = 0.33. It stacks: a unit with k resisting soldiers takes d(1 − r)^k from an attack of damage d. (§10.2)

**resource building** — The one building for each ordinary resource that extracts it, processes it, and stores it: granary, mine, quarry, lumber mill. (§8.1)

**resource investment** — The resources R invested in a tower's height. Height bought with resources follows H(R) = H_0 + a ln(1 + R/C). Symbol R. (§4.2)

**restoring land** — Raising the fertility of depleted land. §8.2 states that permaculture restores depleted land, its fertility rising 2% per minute from whatever level it was depleted to, and that permaculture is the only way to bring depleted land back. §8.4 states that forest restores land only when it is burned instead of cut. The two sections disagree; see "Statements of the GDD that disagree". (§8.2, §8.4)

**retaking a tower** — The owner sends units into a taken tower. The fight inside starts 10 s after the first of them enters. (§13.11)

**reuse and salvage** — A glider that lands safely can fly again, carrying a unit of the size it was built for or smaller, from any launchpad tower. A ruined or unwanted glider can be scavenged by any player's worker for the recycling fraction of its resources. (§13.6)

**reversible state** — The part of the world state that a rewind restores: everything §15.2 lists, including each player's map knowledge and intelligence count, and the random generator's state. Also written "reversible world state". (§15.2, §19.5)

**reversible world state** — Same concept as **reversible state**. (§15.2)

**revert** — A mutant that has eaten the number of crystals it needs turns back into the units it was merged from, at full hit points, and they rejoin the maker. (§10.10)

**rewind** — Returning the shared game timeline to an earlier moment, paid for with Time Crystals at one crystal per second. It affects the shared world, not only the player initiating it. (§15.1, §15.2)

**rewind pause** — The pause of up to 5 s after a rewind request, during which every opponent sees the request and can counter it. (§15.4)

**roof** — The ground left between a cavity and the foundation of the structure above it. (§6.5)

**rounding** — The second step of the symbol shape: the leftover Magic share moves the outline toward a circle. (§18.2)

**rubble** — What a collapse or a blast leaves. §6.3 states that it is spoil and is dug and moved as spoil. §8.7 states that a worker ordered to rubble mines it like a deposit and recovers the recycling fraction of the stone and metal in it. The two sections disagree; see "Statements of the GDD that disagree". (§6.3, §8.7)

**rule for any two units of equal size** — Add up the damage each unit deals per attack round after the opponent's stacked resistance. The unit with the higher total wins, because both have equal hit points. (§10.3)

**Rust** — The language used for every rule that decides an outcome. (§19.2)

**S_0** — The size of a deposit at the surface, level 0, in the deposit size S_0 2^d. §8.5 marks it provisional; §23 marks it open, and §21 lists it among the playtesting values as "surface deposit size". (§8.5, §21, §23)

**sabotage (research)** — A research after which a spy working under disguise destroys what it gathers, so nothing reaches the enemy's economy. (§12.2)

**same-type dual** — A unit of two soldiers of the same type: Ranged-ranged, Melee-melee, or Magic-magic. It has double hit points, two attacks of its type, and its type's resistance twice, stacked. (§10.3)

**same-type dual cycle** — Ranged-ranged defeats Melee-melee, Melee-melee defeats Magic-magic, Magic-magic defeats Ranged-ranged. (§10.3)

**see-through ground** — Ground above underground cells that the player has seen, drawn partly transparent. The player switches between three settings: graded, in sight only, and off. (§18.5)

**seeded random generator** — The simulation's source of randomness. Its state is part of the world state, so a replay from a snapshot draws the same numbers. (§19.3)

**segment** — Short form of **wall segment** (§5.1) and of **altitude segment** (§13.2). (§5.1, §13.2)

**server** — The only authority in a match. It runs the simulation, receives commands, sends each player its view, and keeps the snapshots. (§19.3, §19.6)

**settled** — The parameter status that means decided by design. (§23)

**shared timeline** — The one timeline of the match, which every player's rewinds affect together. (§15.2)

**siege brute** — A unit containing at least one Melee, one Magic, and one Ranged soldier. It deals full damage to structures with the soldiers that form complete Melee-Magic-Ranged sets, takes 10% of tower fire, and is forged only at the combining center. Short form: "brute". (§5.7)

**siege ladder** — Same concept as **ladder**, the chosen word. (§5.6)

**sight** — Short form of **sight radius**. (§10.6)

**sight radius** — The distance in map cells out to which an observer sees: R_sight = R_0 + h, where h is the observer's elevation in levels above the map's base ground level. Short form: "sight". (§10.6)

**simulation** — The Rust rules that decide every outcome. It is discrete and deterministic. (§3.2, §19.2)

**simultaneous requests** — Requests that arrive in the same server tick. They resolve as one: the longest request goes ahead, and the others are cancelled and their crystals refunded. Of equally long requests, one is picked at random. During the pause, other players can only counter the pending request, not make a new one. (§15.4)

**single** — A unit of one soldier. The GDD also writes "single soldier". (§10.3)

**single soldier** — Same concept as **single**. (§10.3)

**size** — The number of soldiers a unit is made of. Symbol n. (§5.5)

**size class** — Full or interim; see **full size** and **interim size**. (§5.5)

**size limit (of a ladder)** — The largest unit that can climb a ladder, set by the mix of brutes in the stack: up to 3 soldiers with only 1 · 1 · 1 brutes, up to 5 with both kinds, up to 6 with only 2 · 2 · 2 brutes. (§5.6)

**slash and burn** — A forestry research item. With it a player can burn any forest cell that has reached its harvest age; burning yields no timber and sets the cell's fertility to F_burn = B/B_h, or leaves it at its old value if that is higher. (§8.4)

**slippage** — The worse average rate of a large trade compared with a small one, because each unit in a trade is priced after the units before it. (§8.8)

**slot** — The capacity to research one item in parallel, added by each resource building for its resource. For the combining center, a slot is a place for one barracks: two of each type. (§11.3, §11.2)

**slow system** — A system that may update every few ticks instead of every tick, on a fixed schedule: water flow and terrain settling. (§19.4)

**sluice** — Short form of **sluice gate**. (§7.8)

**sluice gate** — A building on a channel cell that opens or closes water flow through that cell. It spans a channel between two bank cells at the same elevation. Short form: "sluice". (§7.8)

**smelting** — The processing of metal ore into metal, done by the mine. (§8.6)

**snapshot** — A saved copy of the reversible state. The server saves one every 10 s for the last 10 minutes and every 60 s before that (provisional), and each stores only what changed since the previous one. (§19.5)

**soil** — The material that workers dig: ordinary ground, farmland, spoil, and fill. (§6.2)

**soil pile slope** — The limit on a pile: at most 1 level above each neighbouring cell (provisional). Soil above that slides to the lowest neighbouring cell and keeps sliding until every slope meets the limit. (§6.3, §23)

**spacing (of units)** — The distance d between consecutive units in a moving column, used in the closing time. Symbol d. (§5.5)

**spatial alignment** — All views share one camera position and one cell grid, so a cell stays at the same place on screen when the player changes view. (§18.5)

**special resource** — Time Crystals, or explosives. Explosives are supplied as part of spy production. (§8.1)

**speed requirement** — The server must step the simulation at least 20 times faster than real time with no rendering. §19.4 states that a rewind replays up to 10 s of recorded game time, which then takes at most 0.5 s; §19.5 states that a rewind more than 10 minutes back replays up to 60 s, at most 3 s; see "Statements of the GDD that disagree". (§19.4, §19.5)

**splitting** — Dividing a unit into any smaller units made of its soldiers. It takes half as long as merging the same unit in the field. (§10.8)

**spoil** — Excavated material deposited on the terrain. Spoil, fill, and rubble are one material, and it keeps its volume wherever it is put. (§6.3)

**spoil heap** — Same concept as **pile**, the chosen word. (§6.3)

**spoil site** — The place where workers deposit spoil. By default the workers choose the nearest place where the pile can never cover one of the player's own buildings; the player can instead click a site. (§6.3)

**spy** — A specialized infiltration unit, trained at the university. The enemy sees a spy as one of the enemy's own workers. (§12.1, §12.2)

**spy ability** — Cloaking, phasing, or stasis bombs. Each is researched, in that order. Each new spy costs one time crystal for each researched ability and holds those crystals: a spy holding 1 crystal can cloak, 2 can also phase, and 3 can also set stasis bombs. A player with no time tower has no supply, so its spies cannot use these abilities. (§12.2)

**spy against spy** — A spy that attacks another spy has a strong advantage inside its own player's zone of control, an even match outside every zone, and a disadvantage inside the other spy's zone. Provisionally, a spy deals double damage to spies in its own zone and half damage to spies in the enemy's zone. (§12.2)

**spy cap** — The maximum spy population, three. A combo spy counts as its number of spies. (§12.1)

**spy charge** — Same concept as **charge**. (§6.5)

**spy sight** — A spy has base sight radius 10. The spy's owner sees through the spy at the spy's full sight radius; the enemy, who takes the spy for a worker, sees through it only at a worker's sight radius. A spy inside any building sees the enemy units inside that building, and a spy inside a tower also gives its owner that tower's sight. (§12.2)

**stack (buildings)** — The combining center with the university on top of it. Undermining the combining center destroys the whole stack. (§11.2)

**stack (ladder)** — Brutes standing on each other to reach higher. A stack holds at most 12 brute soldiers, so the highest reach is 13 levels. (§5.6)

**standard (farming method)** — The farming method with yield factor 1. Fertility falls 1% per minute. (§8.2)

**standard library** — The part of Rust that calls the operating system for files, threads, clocks and networking. `crates/sim` is written without it. (§19.3)

**Standard (victory condition)** — The victory condition in which a player is eliminated when an enemy builds a time tower on the ruins of that player's time tower. (§5.8)

**stasis bomb** — A researched spy ability that stops time for every unit within its radius for a duration. Units held in stasis can still be damaged; it costs 1 time crystal per second per cell of area. (§12.4)

**stay inside** — The converting player's choice, after a conversion, that the spies stay inside the building. They block it from being converted back, unless a conversion by more spies than those inside succeeds; those spies then die inside. Destroying the building also kills them. The other choice is that the spies leave, still disguised and free. (§12.5)

**stone** — An ordinary resource obtained from finite deposits. Towers, walls, and gates are built of it, and the quarry extracts, cuts, dresses, and stores it. (§8.5, §4.2)

**storage maximum** — The most of its resource that a resource building stores. A player's storage for a resource is the sum of the maxima of the buildings that hold it. (§8.1)

**structural damage state** — Same concept as **structural state**, the chosen word. (§20 Phase 5)

**structural state** — One of five states a building moves through: Stable, Compromised, Critical, Collapsing, Destroyed. Chosen word; the GDD also writes "structural damage state". (§6.5)

**structure** — A tower, wall, or gate; sluices and pumps are also structures. A structure has hit points and moves through the structural states as it takes damage. (§5.7, §7.8, §7.9)

**structure height** — The height of a structure. A tower's height is measured from its foundation, and a wall has its own geometry and height. It is a separate property from terrain elevation, and it has no maximum, so structures occupy heights above +7. The GDD also writes "building height". (§3.1, §3.4)

**structure hit points** — The hit points of a structure, which rise with its height. A wall segment has 1,400 per level, provisional; those of towers, gates, sluices, and other buildings are open. (§5.7)

**subterranean building** — A research item that allows ordinary buildings in excavated space. (§11.3, §6.6)

**support model** — The rule that sets how structural support decides the state of a structure, including how much a failed tower weakens the wall segments joined to it. It is open. (§5.4, §21)

**surface condition** — A property of each surface cell: ordinary, farmland, mud, or channel. (§3.2)

**surface view** — The default view, which shows the world from above with ground opaque except where the see-through setting makes it transparent. (§18.5)

**survival time** — The time a brute survives under fire from two towers: T_s = H_b / (2 t D_g (1 − r)^k), where H_b is the brute's hit points, t = 0.1 is the tower damage fraction, D_g is the damage per second of one tower's garrison, r = 0.33, and k is the number of brute soldiers resisting the garrison's damage type. Three brutes breach a segment within that time if the segment's hit points are at most 3 D_b T_s, where D_b is one brute's damage per second against structures. Symbol T_s. (§5.7)

**swimming** — The only way to pass a flooded cell. A flooded unit stops its current order and swims by the shortest route to the nearest cell with air; the player cannot override this. (§7.6)

**swimming speed** — The speed of a swimming unit. It is open. (§7.6, §21)

**symbol** — Short form of **type symbol**. (§18.2)

**symbol colour** — The colour of a type symbol: yellow for Melee, magenta for Magic, cyan for Ranged, mixed as paint mixes for a combined unit. (§18.2)

**symbol shape** — The shape of a type symbol: a diamond for Melee, a circle for Magic, a triangle pointing down for Ranged, blended in three steps for a combined unit. (§18.2)

**symmetry** — The property that every rule treats the three types the same way: rotating the type names through the cycle maps every fight to another fight with the same winner and the same remaining hit points. (§10.2)

**take over** — Same concept as **building conversion**, the chosen word. (§1.2)

**take the tower** — The action of a unit that has landed on an enemy tower: it fights the tower's top unit and, if it wins, controls the tower until the enemy retakes it. (§13.11)

**tech tree** — The set of every research item, of every kind, shown in the university's tech tree window. Chosen word; the GDD also writes "research tree". (§11.3)

**technical decision** — An item of the list "Technical decisions": the cell-to-cell water flow rule, the default keys for control groups, and the network library and online platform services. (§21)

**technical value** — An item of the list "Technical values": the tick rate, the snapshot intervals, and the water and terrain update interval. (§21)

**terrain elevation** — The level of the terrain surface at a cell, bounded to −7 through +7. It is a separate property from structure height. Symbol Z. (§3.1, §3.4)

**terrain level** — Same concept as **level**, the chosen word. (§5.3)

**tick** — One fixed step of the simulation, 20 per second of game time (provisional). (§19.4)

**timber** — An ordinary resource, renewable through planting. The lumber mill cuts and stores it. (§8.1, §8.4)

**timber bonus** — The small amount of timber that a permaculture farm also yields every 15 minutes. The amount is open. (§8.2)

**timber stock** — The timber on a surface cell. Symbol B. (§3.2, §8.4)

**Time Crystal** — A special resource. One Time Crystal provides one second of rewind. The GDD also writes "time crystal"; short form: "crystal". (§15.1)

**time tower** — The building that stores a player's time crystals and anchors the zone of control together with city centers. Each player has at most one, and a player with none can neither request nor counter a rewind. §5.8 and §15.7 let a player build a time tower on the ruins of an enemy's time tower and do not say that this player must have none; see "Statements of the GDD that disagree". (§15.7, §5.8)

**time worm** — Time worms come out of a wormhole when the timeline tears, and move at random across the map; every cell a worm touches gets a portal. They open when the rewinds made within the last 10 minutes of the match add up to more than 5 minutes. (§15.8)

**time-worm window** — A part of the ledger. §19.5 names it and gives no definition. §15.8 states what it holds: the rewinds made within the last 10 minutes on the match clock, whose sum decides whether time worms open; rewinding cannot remove earlier rewinds from the window. (§15.8, §19.5)

**timed mine** — A charge that explodes after a delay the player sets. (§12.4)

**top position** — The one position at the top of each tower, held by one unit of any size. The unit in it fires the tower's weapon; without a unit there the tower cannot fire. (§4.4)

**top unit** — Same concept as **garrison**, the chosen word. (§4.6)

**torso symbol** — Same concept as **type symbol**. (§18.2)

**total flight time** — T_total = N_H T, where N_H is the number of altitude segments and T is the edge-to-edge flight duration. Tower height determines it. (§13.2)

**tower** — A structure that is a primary node of the fortification network. It provides an elevated firing position, weapon range, one top position, housing, population capacity, sight, and, with a launchpad top, glider launches. (§4.1)

**tower cost** — The resource investment R that reaches tower height H: R(H) = C(e^((H−H_0)/a) − 1), where H_0 is the initial height, a controls the rate of height increase, and C controls the investment scale. The curve applies to each resource. (§4.2)

**tower cost constants** — The three constants of the tower cost function: C, which controls the investment scale; a, which controls the rate of height increase; and H_0, the initial height. Their values are open. (§4.2, §21)

**tower damage fraction** — The fraction of tower fire that a siege brute takes after its resistances apply: t = 0.1 (provisional). It applies whether the brute is attacking or standing as a ladder. Symbol t. (§5.7)

**tower engagement rule** — A tower can shoot at a glider only if the glider's altitude is equal to or lower than the elevation of the tower's top: Z_glider ≤ H_tower. (§14.1)

**tower fire** — The damage a tower deals. It has the damage type of the tower's garrison. (§5.7, §4.5)

**tower height** — The height of a tower in levels, measured from its foundation. It has no fixed maximum; resource cost limits it. Symbol H. (§3.4, §4.2)

**tower protection targets** — The two targets that the 10% tower damage fraction is set to meet. Breach: three brutes attacking the same wall segment survive the fire of the two towers at its ends long enough to destroy the segment. Ladder: a brute ladder survives long enough for many units to cross. (§5.7)

**tower range** — The distance a tower fires, equal to its sight radius: D = R_0 + h, where R_0 = 6 and h is the elevation of the tower's top in levels above the map's base ground level, terrain height plus tower height. It is the same whatever the size of the unit in the top position. The entry word is the title of the defining section; the GDD also writes "weapon range". (§4.3)

**tower specialization** — There are no tower classes. A player specializes a tower by its height, its top unit, and whether it carries a launchpad top. The roles that result are defensive firing tower, housing tower, glider launch tower, anti-air tower, and general-purpose fortification tower. (§4.6)

**tower weapon lockout** — A tower cannot fire while it builds a glider. Launching a stored glider does not stop the tower firing. Both players see when a tower is building a glider. (§13.8)

**tower's weapon** — The attacks of the unit in the tower's top position, with that unit's damage types and damage, fired at the tower's range. (§4.5)

**trade deal** — Any exchange of resources that two players who each have a market both agree to. It has no slippage. (§8.8)

**train** — Same concept as "recruit", the chosen word: a city center trains workers, and spies are trained at the university. The GDD does not define "recruit", so it has no entry; it is listed in "Terms used without definition". (§5.8, §12.1)

**tree growth rate** — The rate k of the Chapman–Richards curve: k = G F/30 per minute. A cell can be cut once k t ≥ 1. Symbol k. (§8.4, §23)

**triple** — A unit of three soldiers, one of ten mixes. It has triple the hit points of a single soldier, keeps the attacks of all three soldiers, and has every resistance its soldiers have, stacked per soldier. (§10.3)

**troops** — Same concept as "soldier", the chosen word. The GDD does not define "soldier", so it has no entry; it is listed in "Terms used without definition". (§5.1)

**tube** — A physical passage that connects a barracks to a face of the combining center and carries its units into the center. (§11.1)

**tunnel** — A passage that workers excavate. Its cost is the cubes dug to make it, length × width × height; its width is the number of units that can stand side by side in it, and its height limits which units can use it. (§6.1)

**type** — Short form of **base unit type**. (§10.1)

**type symbol** — The symbol that every soldier unit carries on the front and the back of its torso. Its colour and shape state the unit's make-up. Also written "torso symbol". (§18.2)

**under-attack state** — The state of a player while, within the last 10 seconds, any enemy unit has attacked any of that player's units or structures, or the player has seen an enemy ladder raised against one of its walls. An attack on a wall counts only if one of the player's units or a structure with sight sees it. (§5.5)

**under-attack window** — The 10 s since the last attack or seen ladder during which a player is in the under-attack state. (§5.5, §23)

**underground building** — An ordinary building in excavated space, allowed after the subterranean building research. The space must be open, its floor flat, and the building must fit under the ceiling. (§6.6)

**underground transport** — Movement through tunnels, which provide concealed movement and access routes. Its capacity depends on tunnel dimensions, and flooding can obstruct or disable it. (§17.3)

**underground wall** — A wall extended below ground, down to level −7 at most. It blocks underground movement and protects against tunneling and undermining; D levels of depth cost C(e^(D/a) − 1) on top of the surface cost. (§5.3)

**undermining** — Excavation beneath or near a building, which removes structural support. It can cause towers, walls, and other buildings to collapse without direct attacks. (§6.5)

**unit conversion** — A spy changing the allegiance of an enemy unit. It requires the spy to stay next to the target and takes time; the unit keeps its type and combat characteristics and stays converted until an enemy spy converts it back. (§12.3)

**unit height** — The height of a unit made of n combined soldiers: S(n) = 1 + ⌊n/3⌋. (§5.5)

**university** — The only research building. It stacks on top of the combining center, and spies are trained at it. (§11.3, §12.1)

**unwalled zone radius** — The 5 cells around a city center or time tower that no wall encloses, out to which it gives a zone. (§5.8, §23)

**victory** — In a match of two players, eliminating the enemy wins. In a match of more than two, the last player not eliminated wins. (§5.8)

**victory condition** — One of two rules offered at match setup: Standard and Annihilation. (§5.8)

**victory site** — The ruins of a time tower: an enemy who builds a time tower on them eliminates the player and wins the crystals in the ruins. (§15.7, §16)

**view** — The part of the world that a player sees, sent by the server to that player's client, with fogged cells as last seen and black cells empty. (§19.6)

**view (on screen)** — A way of showing the world to the player: the surface view or a level view. Every view obeys sight: it never shows a cell, unit or material that the player's map state hides. (§18.5)

**visible** — The map state of a cell in sight now. The player sees everything there. (§10.6)

**wall** — A straight segment connecting two existing nodes. Walls are the edges of the fortification network and cannot be built free-standing in open terrain. (§5.1)

**wall clearance** — The comparison of a glider's altitude Z with the elevation of a wall's top E_wall: above, it passes over; equal, it lands on the wall top; below, it hits the wall. (§13.5)

**wall cost** — The cost of a wall of height H: C_wall(H) = β C_tower(H), where 0 < β < 1. The value of β is open. (§5.2)

**wall cost fraction** — Same concept as **β**. (§21)

**wall hit points** — A wall segment has 1,400 hit points per level, provisional and set against soldiers of 100 hit points dealing 10 damage per second. (§5.7)

**wall segment** — One wall between two nodes. Its height is chosen per segment, independent of the towers or gates at its ends. Short form: "segment". (§5.1, §5.2)

**wall thickness** — The depth w of a gate opening, used in the closing time. Symbol w. (§5.5)

**wall top** — The top of a wall, along which units walk. It is one unit wide and fits a unit of any size. (§5.1)

**water channel** — Same concept as **channel**, the chosen word. The words "water channel" first occur in §7.1; §16 points to §7.2 for the concept. (§7.1, §7.2)

**water source** — A stream, spring, pond, or reservoir on the map. Springs and streams add water at a fixed inflow per second that the map sets; ponds and reservoirs hold only the water that flows into them. (§7.1)

**water speed** — The movement speed in a filled channel: v_water = 2 v_land. Carrying capacity is unchanged. (§7.3, §6.3)

**water transport** — Movement in water channels, which double movement speed; units and workers float in them without vessels. Opponents can use or drain the channels. (§17.2)

**water volume** — The amount of water that a cell holds at a level. (§3.2, §7.1)

**weapon range** — Same concept as **tower range**. The GDD writes "weapon range" only for towers: towers provide it, and tower height affects it. It is not the range of a unit; see **range**. (§4.1, §4.3, §4.6)

**wild forest** — The wild source of timber. It follows the same growth curve with G = 1, so old wild forest holds close to B_max. (§8.1, §8.4)

**wild source** — A source on the map from which workers gather with no building and no research: foraging (food), wild forest (timber), stone outcroppings, metal outcroppings, and time crystal outcroppings. (§8.1)

**work under disguise** — A spy working as a worker in enemy territory. It gathers twice as fast as a worker, and what it gathers goes to the enemy. (§12.2)

**worker** — A member of the population that performs the economic and construction tasks: gathering, transporting, constructing, repairing, excavating, moving spoil, depositing fill. (§9.1)

**world state** — The state of the world, split into two parts: reversible state and ledger. (§19.5)

**yield** — The food a farm produces: Y = Y_max m F, where Y_max is the yield of a standard farm on fresh land and m is the method's yield factor. (§8.2)

**yield factor** — The factor m of a farming method in the yield: 1 for standard, 2 for intensive, 0.6 for permaculture. Symbol m. (§8.2)

**Y_max** — The yield of a standard farm on fresh land. (§8.2)

**zone** — Short form of **zone of control**. (§5.8)

**zone of control** — The ground where a player can build and no enemy can build. It spreads outward from each of the player's city centers and its time tower and stops at the player's walls; an unwalled city center or time tower gives a zone out to 5 cells. Short form: "zone". (§5.8)

**β** — The fraction of the tower cost that a wall of the same height costs: C_wall(H) = β C_tower(H), where 0 < β < 1. Its value is open. §21 names it "wall cost fraction". (§5.2, §21)

**λ** — The rate that sets how fast nonplayer market prices move with the amount traded. Its value is open. §21 names it "price-movement rate". (§8.8, §21)

## Words the GDD uses for the same concept

The chosen word is the one the GDD uses most. The counts are the number of times each word occurs in `GDD.md`, in any letter case.

### Different words

| Chosen word | Other words | Counts | Sections |
|---|---|---|---|
| level | elevation level, terrain level | "elevation level" 2, "terrain level" 2; "level" alone is used in every chapter | §3.1, §5.3, §23 |
| nominal ground surface | reference surface | 1 and 1; the chosen word is the one used first | §3.1 |
| garrison | top unit | 17 and 4 | §4.5, §4.6, §10.4 |
| ladder | siege ladder, brute ladder | "ladder" 62 in all; "siege ladder" 2; "brute ladder" 4 | §5.6, §5.7 |
| pile | spoil heap, heap | "pile" 27; "heap" 5 in all, of which "spoil heap" 1 | §6.3, §18.4 |
| backfilling | refilling | 2 and 1 | §6.3, §6.5 |
| structural state | structural damage state | 3 and 1 | §6.5, §20 |
| channel | water channel | "channel" 60 in all; "water channel" 12 | §7.1 (first use of "water channel"), §7.2 (concept), §7.3, §7.4 |
| range | attack range | "attack range" 2; "range" alone is used most | §10.2 |
| tower range | weapon range | "tower range" 2, "tower's range" 2, "weapon range" 6. The entry word is the title of the defining section §4.3, not the word used most. | §4.1, §4.3, §4.6, §14.2, §14.4 |
| merging | combining | "merge" and its forms 44; "combine" and its forms as a verb for units about 8 | §5.5, §10.3 |
| combined unit | merged unit | 16 and 2 | §10.3, §22 |
| mixed dual | hybrid | 13 and 5 | §10.3 |
| hill speed | hill-climbing speed | 3 and 1 | §5.7, §6.4 (the term); §5.6, §10.5 (the rule) |
| map state | map knowledge | 4 and 2 | §10.6, §15.2, §19.5 |
| barracks | base production building | 25 and 3 | §11.1 |
| tech tree | research tree | 3 and 1 | §11.3, §20 |
| building conversion | building appropriation, take over | 6; "appropriation" and "appropriate" 3; "take over" 2 | §1.1, §12.5, §19.1, §22 |
| launchpad top | glider launchpad top, launch platform | "launchpad top" 9 in all, of which "glider launchpad top" 2; "launch platform" 3 | §13.6, §16, §17.4, §20, §22 |
| launch tower | launchpad tower, glider launch tower | "launch tower" 9 in all, of which "glider launch tower" 1; "launchpad tower" 1 | §4.6, §13.2, §13.6, §13.7 |
| counter (rewind) | counter-rewind, cancel | "counter-rewind" 1; "cancel" and its forms 5 | §15.4, §20 |
| attack alert | alert, alarm | "alert" 7 in all, of which "attack alert" 4; "alarm" 2 | §5.5, §5.7, §18.8 |
| godot-rust | gdext | 15 and 1 | §19.2 |
| enemy | opponent | 144 and 18 | throughout; "opponent" in §1.1, §1.2, §7.4, §15.4 |
| soldier | troops | 208 and 9 | §5.1, §10.6, §10.7, §12.4 |
| hit points | health | 69 and 1 | §15.2 |
| eliminated | defeated | "eliminate" and its forms 9; "defeated player" 2. The rule is under the entry "elimination". | §5.8 |
| recruit | train, produce | "recruit" 2, "train" 4; "produce" is also used for soldiers | §4.4, §5.8, §9.3, §11.1, §12.1 |
| population cap | population capacity | 9 and 2 | §4.1, §4.4, §9.3 |
| housing | housing capacity | "housing capacity" 2 | §4.4, §22 |
| crystal expenditure ledger | crystal expenditure record | 1 and 1; the chosen word is the one used first | §15.3, §19.5 |
| β | wall cost fraction | "wall cost fraction" 1; the symbol is used in §5.2, §21 and §23 | §5.2, §21 |
| Melee-magic-ranged | 1 Melee · 1 Magic · 1 Ranged, 1 · 1 · 1 | 22, 6 and 25. The entry word is the name that §10.3 gives the triple, not the word used most. | §5.6, §5.7, §10.3 |
| 2 Melee · 2 Magic · 2 Ranged | 2 · 2 · 2 | 16 and 21. The entry word is the full name, not the word used most. | §5.6, §5.7, §10.3 |
| single | single soldier | "single soldier" 11 | §10.3 |

"Enemy", "soldier", "hit points", and "recruit" are in "Terms used without definition" and have no entry. Their other words ("opponent", "troops", "health", "train", "produce") each have an entry that names the chosen word and says that the GDD does not define it. Every other word in this table has an entry.

### Short forms

The GDD defines the full name and then writes a short form. The full name holds the definition, and each short form has an entry that points to it. The short form is used more often than the full name in most cases; the counts show where it is not.

| Full name | Short form | Counts | Section |
|---|---|---|---|
| siege brute | brute | "siege brute" 35; "brute" 110 in all | §5.6, §5.7 |
| sluice gate | sluice | "sluice gate" 14; "sluice" 28 in all | §7.8 |
| Time Crystal | time crystal, crystal | "time crystal" in either letter case 30; "crystal" 112 in all | §15.1 |
| zone of control | zone | "zone of control" 14 | §5.8 |
| wall segment | segment | "segment" 45 in all, which includes altitude segments | §5.1 |
| altitude segment | segment | see above | §13.2 |
| sight radius | sight | "sight radius" 9 | §10.6 |
| type symbol | torso symbol, symbol | "type symbol" 1; "torso symbol" 4; "symbol" 20 in all | §18.2 |
| charge | spy charge | "charge" 14 in all; "spy charge" 2 | §6.5, §12.4 |
| count | intelligence count | "intelligence count" 6 | §10.7, §15.2 |
| reversible state | reversible world state | "reversible state" 7; "reversible world state" 3 | §15.2, §19.5 |
| base unit type | base type, type | "base unit type" 4; "base type" 4 | §10.1, §10.2 |
| complete Melee-Magic-Ranged set | complete set | 4 and 3 | §5.7, §10.8, §18.2 |

### One word for two concepts

These words each name two different things in the GDD. The entries above separate them with a word in brackets.

- **counter**: a unit that defeats another unit (§10.3), and the cancelling of rewind seconds (§15.4).
- **mine**: the metal building (§8.6), and a spy charge set as a timed mine or a proximity mine (§12.4).
- **segment**: a wall segment (§5.1), and an altitude segment of a glider flight (§13.2).
- **stack**: brutes stacked as a ladder (§5.6), and the university on the combining center (§11.2). The GDD also writes that resistance "stacks" (§10.2).
- **standard**: a farming method (§8.2), and a victory condition (§5.8).
- **gate**: a gate in a wall (§5.5). §7.8 also writes "gate" for a sluice gate.
- **slot**: a parallel research slot (§11.3), and a place for one barracks at the combining center (§11.2).
- **range**: the range of a unit (§10.2), and the range of a tower (§4.3). The entries are "range" and "tower range".
- **view**: the part of the world that the server sends to a client (§19.6), and a way of showing the world on screen (§18.5). The entries are "view" and "view (on screen)".
- **garrison**: the unit in a tower's top position (§4.5, §5.7, §10.4); in §12.2 the word can mean the units inside a tower. The entry states both.
- **cancel**: an opponent cancels requested seconds of a rewind, and a request that does not go ahead among simultaneous requests is cancelled (§15.4).
- **conversion**: a spy converting a unit (§12.3) or a building (§12.5), and a siege brute converting itself into a ladder (§5.6).
- **detection**: the detection of a ladder by the defender (§5.6), and the detection of spies by spies (§12.2).
- **blocking**: terrain and structures blocking sight (§10.6), and a unit blocking a breach (§5.7).
- **G**: gate height (§5.5), and the growth multiplier (§8.4). Other symbols with more than one meaning are in "Symbols".

## Terms used without definition

The GDD uses each of these terms as a fixed concept and gives no sentence that defines it. No definition is given here. The sections are those that use the term.

| Term | Sections that use it | Note |
|---|---|---|
| unit | throughout; §5.5, §10.3, §10.5 | |
| soldier | throughout; §4.4, §5.5, §9.2, §10.2 | "troops" has an entry that points here. |
| soldier unit | §10.6, §18.2 | |
| enemy; opponent | throughout | "opponent" has an entry that points here. |
| hit points | §5.6, §5.7, §7.6, §10.2, §10.3 | "health" (§15.2) has an entry that points here. |
| attack round | §10.3 | |
| recruit; train; produce (of workers, soldiers, spies) | §4.4, §5.8, §9.3, §11.1, §12.1 | "train" and "produce" have entries that point here. |
| foundation | §3.3, §3.4, §5.3, §6.5 | |
| footprint | §3.3, §6.5 | |
| structural support | §3.2, §5.4, §6.5 | The support model is open (§21). |
| structure weight | §6.5, §21 | |
| Stable, Compromised, Critical, Collapsing, Destroyed | §6.5, §12.4 | §6.5 names the five structural states and does not define each one. |
| excavation | §1.2, §6.1, §6.3, §6.5, §18.9 | The GDD defines digging and mining (§6.2) and does not state whether excavation includes mining. |
| earthworks | §3.3, §6.3, §7.2, §7.7, §16 | §16 lists "berms and ramps" as earthworks. |
| berm | §6.3, §7.7, §16 | |
| underground chamber | §3.1, §6.5, §16, §18.5 | |
| tunnel mouth | §6.3, §18.5, §18.9 | |
| map's base ground level | §4.3, §10.6 | §3.1 defines the nominal ground surface as level zero; the GDD does not state that the two are the same. |
| fog of war | §10.6 (title), §19.1, §20 | §10.6 defines the map state "fog". |
| black map | §19.1, §20 | §10.6 defines the map state "black". |
| territory | §1.1, §5.5, §12.2 | §5.8 defines the zone of control; the GDD does not state that the two are the same. |
| base | §5.1, §7.7, §9.2, §12.2 | |
| settlement | §7.2, §8.1, §9.2 | |
| infrastructure | §1.1, §5.8, §16 (title) | |
| stream; spring; pond; reservoir | §7.1, §7.2, §7.7, §16 | §7.1 lists them as water sources and states how each gets water. |
| bank; bank cell | §7.5, §7.8, §16 | |
| carrying capacity | §7.3, §17.1 | |
| foraging | §8.1 | |
| outcropping | §8.1, §15.5 | |
| depleted land | §8.2, §8.4, §18.4 | §8.2 defines fresh land and barren land. |
| ruin; ruins | §5.8, §8.7, §15.7 | |
| dismantled building | §8.6, §8.7 | |
| scavenge; scrap | §8.7, §12.2, §13.5, §13.6 | |
| counter army | §10.7, §22 | |
| composition; make-up | §10.7, §10.9, §18.2 | |
| research level | §12.5 | |
| solid | §12.2 | |
| projectile | §15.2 | |
| wormhole | §15.8 | |
| control group | §18.5, §21 | |
| worker queue | §18.9 | |
| production queue | §20 Phase 7 | |
| match setup | §3.2, §5.8 | |
| map generator; map generation | §3.2, §9.2, §21 | Map generation is open (§21). |
| match recording | §19.4 | |

## Symbols

Each row gives a symbol of a GDD formula, the quantity it stands for, the entry that explains it, and the section. A symbol that stands for different quantities in different sections has one row for each.

| Symbol | Quantity | Entry | Section |
|---|---|---|---|
| Z | terrain elevation, a level from −7 to +7 | terrain elevation | §3.1 |
| Z_i | elevation of each terrain cell beneath a building footprint | flat terrain | §3.3 |
| H | tower height | tower height | §4.2 |
| H_0 | initial height | initial height | §4.2 |
| R | resource investment | resource investment | §4.2 |
| a | constant that controls the rate of height increase | tower cost constants | §4.2 |
| C | constant that controls the investment scale | tower cost constants | §4.2 |
| D | tower range | tower range | §4.3 |
| R_0 | 6 for a tower; base sight radius of an observer's type | tower range; base sight radius | §4.3, §10.6 |
| h | elevation in levels above the map's base ground level | tower range; sight radius | §4.3, §10.6 |
| P_tower | population a tower houses, H + 1 | housing | §4.4 |
| C_wall(H), C_tower(H) | cost of a wall and of a tower of height H | wall cost | §5.2 |
| β | fraction of the tower cost that a wall costs | β | §5.2 |
| D | depth of an underground wall in levels | underground wall | §5.3 |
| G | gate height | gate height | §5.5 |
| T_close, T_open | closing time and opening time of a gate | closing time; opening time | §5.5 |
| w | depth of the gate opening, the wall thickness | wall thickness | §5.5 |
| d | spacing between consecutive units in a moving column | spacing (of units) | §5.5 |
| v_0 | normal speed | normal speed | §5.5 |
| R_gate(G) | cost of a gate of height G | gate cost | §5.5 |
| n | number of soldiers in a unit | size | §5.5 |
| S(n) | height of a unit of n soldiers | unit height | §5.5 |
| n_G | soldiers in the largest unit that passes a gate of height G at normal speed | n_G | §5.5 |
| k | soldiers more than n_G, or more than the breach size | ducking speed; breach size | §5.5, §5.7 |
| L | reach of a ladder in levels | reach | §5.6 |
| a, b | numbers of 1 · 1 · 1 and 2 · 2 · 2 brutes in a stack | reach | §5.6 |
| H_wall | height of the wall a ladder stands at | conversion (of a brute into a ladder) | §5.6 |
| T_s | survival time of a brute under fire from two towers | survival time | §5.7 |
| H_b | hit points of the brute | survival time | §5.7 |
| t | tower damage fraction, 0.1 | tower damage fraction | §5.7 |
| D_g | damage per second of one tower's garrison | survival time | §5.7 |
| D_b | one brute's damage per second against structures | survival time | §5.7 |
| k | number of brute soldiers resisting the garrison's damage type | survival time | §5.7 |
| m | breach size | breach size | §5.7 |
| N, L | workers on a route, and cells of the route | carrying | §6.2 |
| V_excavated, V_deposited, V_stored, V_used | volumes of the material balance | material balance | §6.3 |
| H | hydraulic head; z elevation, p pressure, ρ water density, g gravitational acceleration | hydraulic head | §7.1 |
| v_water, v_land, v_mud | movement speed in a filled channel, on land, and in mud | water speed; land speed; mud | §7.3, §7.5 |
| Q | flow rate through an open sluice | flow rate (of a sluice) | §7.8 |
| C_d | discharge coefficient, about 0.6 | discharge coefficient | §7.8 |
| A | open area of the sluice | orifice equation | §7.8 |
| Δh | difference between the upstream and downstream water levels | orifice equation | §7.8 |
| F | fertility | fertility | §8.2 |
| F_0 | fertility when a farming method starts | F_0 | §8.2 |
| Y | yield of a farm | yield | §8.2 |
| Y_max | yield of a standard farm on fresh land | Y_max | §8.2 |
| m | yield factor of a farming method | yield factor | §8.2 |
| B, B(t) | timber on a cell | timber stock; Chapman–Richards curve | §8.4 |
| B_max | most timber one cell can hold | B_max | §8.4 |
| k | tree growth rate, G F/30 per minute | tree growth rate | §8.4 |
| G | growth multiplier | growth multiplier | §8.4 |
| t | minutes since planting | Chapman–Richards curve | §8.4 |
| t_h | harvest age | harvest age | §8.4 |
| B_h | timber any cell holds at harvest age | B_h | §8.4 |
| F_burn | fertility after burning | burned fertility | §8.4 |
| S_0 | size of a deposit at the surface | S_0 | §8.5 |
| d | depth of a deposit, at level −d | deposit size | §8.5 |
| q | recycling fraction, 1 − 1/e | recycling fraction | §8.7 |
| p_i | price of resource i at the nonplayer market | price | §8.8 |
| λ | rate at which nonplayer market prices move | λ | §8.8 |
| r | resistance, 0.33 | resistance | §10.2 |
| k | number of soldiers that resist a damage type | resistance | §10.2 |
| d | damage of an attack | resistance | §10.2 |
| R_attack(n) | range of a unit of n soldiers | range | §10.2 |
| R_sight | sight radius | sight radius | §10.6 |
| n | number of spies in a combo spy | combo spy; conversion speed | §12.1 |
| t | seconds inside one solid | phasing | §12.2 |
| V_0 | explosive of a new spy, 343 blast cubes | explosive | §12.4 |
| v | blast cubes of a charge | blast size | §12.4 |
| A, T | cells of area and seconds of a stasis | stasis bomb | §12.4 |
| T | edge-to-edge flight duration | edge-to-edge flight duration | §13.2 |
| N_H | number of altitude segments | altitude segment | §13.2 |
| T_total | total flight time | total flight time | §13.2 |
| v_g | horizontal glider speed | horizontal glider speed | §13.3 |
| D_segment | horizontal distance covered in each segment | D_segment | §13.3 |
| D_map | larger of the map's width and height | D_map | §13.3 |
| Z(t) | glider altitude at time t | altitude function | §13.4 |
| Z_launch | elevation of the launch tower's top | altitude function | §13.4 |
| Z, E_wall | glider altitude and elevation of a wall's top | wall clearance | §13.5 |
| Z_glider, H_tower | glider altitude and elevation of a tower's top | tower engagement rule | §14.1 |
| X | seconds of a requested rewind | request | §15.4 |
| h(n) | drawn height of a unit of n soldiers | figure size | §18.2 |
| D(G) | drawn height of an opening of rated height G | opening (drawn) | §18.2 |
| m, g, r | numbers of Melee, Magic, and Ranged soldiers in a unit | light level | §18.2 |
| M | largest of m, g, and r | light level | §18.2 |
| k | number of complete Melee-Magic-Ranged sets | complete Melee-Magic-Ranged set | §18.2 |
| m', g', r' | soldiers left over after the complete sets are removed | leftover soldier | §18.2 |
| y | r'/(m' + r'), the height of the side points of the kite | kite | §18.2 |
| t | leftover Magic share, g'/(m' + g' + r') | rounding | §18.2 |
| h | share of soldiers in complete sets, 3k/(m + g + r) | hexagon (symbol step) | §18.2 |
| x, y, z | size and depth of an excavation volume | excavation volume | §18.9 |
| t | tick to which the server rewinds | replay | §19.5 |

## Statements of the GDD that disagree

Each row gives two statements of the GDD that cannot both hold as written. Nothing is resolved here; each pair is a question for `spec/questions.md`.

| # | First statement | Second statement | Entries |
|---|---|---|---|
| 1 | §8.2: permaculture "is the only way to bring depleted land back", and an unfarmed cell keeps its fertility "until permaculture restores it". | §8.4: "Forest restores land only when it is burned instead of cut"; a forest burned at harvest age gives fresh land. Burning is a second way to restore land. | permaculture; restoring land; slash and burn |
| 2 | §8.5: "S_0 and the ratio of 2 per level are provisional". | §23: the deposit size is provisional and "S_0 open"; §21 lists S_0 among the values not yet set. "Provisional" marks a decided number and "open" marks no value yet. | S_0; deposit size |
| 3 | §6.3: rubble is spoil and is "dug and moved as spoil". §6.2: only soil is dug, and spoil is soil. | §8.7: a worker ordered to rubble "mines it like a deposit" and recovers the fraction q of the stone and metal in it. | rubble; recycling |
| 4 | §3.2: the materials are "soil, stone, metal ore, time crystal, spoil, or open space", so spoil is a material beside soil. | §6.2: workers dig soil, which is "ordinary ground, farmland, spoil, and fill", so spoil is a kind of soil. | material; soil; spoil |
| 5 | §5.7: undermining and spy explosives "are two ways to damage a structure. Direct attack by units is the third." | "How to read this document", row "Damage to structures": also §6.3 burial, §6.6 flooding, and §10.10 mutants. | damage to structures; covered building; flooded underground building; mutant hit |
| 6 | §15.4: "Every crystal spent on a request or a counter stays spent, even when the counter cancels the whole request." | §15.4: of simultaneous requests, "the others are cancelled and their crystals refunded". | request; simultaneous requests |
| 7 | §15.7: "Each player has at most one time tower." | §5.8 and §15.7: a player eliminates an enemy by building a time tower on the ruins of the enemy's time tower; §5.8: a player captures by building a city center and a time tower inside the walls of another player. The GDD does not say that the builder must have no time tower; a builder who has one would then have two. | time tower; elimination; capture |
| 8 | §15.7: "Time crystals are stored only in the time tower, except while a player has none". | §12.2: each new spy costs one time crystal for each researched ability "and holds those crystals", and they drop where the spy dies. | crystal storage; crystal link; spy ability |
| 9 | §5.8: "A match has 2 to 8 players." | §2.5, §6.4, §13.8, and §15.2 write "both players", which fits a match of two players only. | match; player |
| 10 | §19.4: "A rewind replays up to 10 s of recorded game time from the nearest snapshot", which takes at most 0.5 s. | §19.5: "A rewind more than 10 minutes back replays up to 60 s of game time, at most 3 s at the required speed." | snapshot; replay; speed requirement |
