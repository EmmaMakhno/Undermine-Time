# Prompt: write the Undermine Time master plan

Paste everything below the line into a new Claude Code session that has the `Undermine-Time` repository checked out.

---

Write the master plan for the video game Undermine Time: the ordered work that takes the project from its current design document to a working build, and from there to release. Save it as `PLAN.md` at the repository root.

## Who you are working for

The owner is one person who designs the game and has Claude models write all of the code. Every task in the plan is therefore carried out by a Claude session (Fable 5.2 or Opus 5.5) and reviewed by the owner. Size each task so that one session can finish it and the owner can check the result.

The owner's team size, budget, deadline, and release platforms beyond PC are unknown. Ask about them before you write anything that depends on them (see "Questions").

## Read first

1. `CLAUDE.md`: git rules. Commit directly to `main` and push. Never open pull requests.
2. `GDD.md`, all 2,900 lines, in full. Do not skim. Start with "How to read this document" at the top. It defines:
   - **Rule language.** Present tense or "must" is a decided rule. "Open (§21)" marks something undecided. "Provisional" marks a number that may change in playtesting.
   - **Permanent section numbers.** Section numbers never change, so code and documents can cite them.
   - **Topic index.** It lists rules that span several chapters.

   The sections the plan depends on most:
   - **§19 Technical architecture:** engine, code layout, determinism, rewind, multiplayer, tests, platforms.
   - **§20 Development roadmap:** Phases 0 to 12, which list the systems to implement.
   - **§21 Open decisions:** every undecided design rule, playtesting value, and technical choice.
   - **§23 Parameter table:** every number, marked settled, provisional, or open.
3. `docs/`: earlier decision forms and reference pages, such as `docs/matchups.html` for the fight model.

## Decisions already made

Do not reopen these. Plan around them.

**Engine and code (§19).**
- Godot 4.6 draws the game and takes input.
- Every rule lives in Rust and reaches Godot through godot-rust 0.5. Godot, godot-rust, and the Rust compiler versions are pinned and upgraded together.
- The workspace has six parts:
  - `crates/sim`: every rule. It uses no Rust standard library (`no_std` plus allocation), so it can be ported to consoles.
  - `crates/protocol`: the messages between server and clients.
  - `crates/server`: the headless match server.
  - `crates/godot-bridge`: connects Godot to the server.
  - `crates/sim-ffi`: a C interface, kept for console ports.
  - `godot/`: the Godot project.
- The simulation is deterministic:
  - 20 ticks per second.
  - Fixed-point numbers.
  - Ordered collections only.
  - Commands stamped with the tick they apply in.
  - Parallel jobs that write separate data.
- Rewind restores the last snapshot before the target and replays the recorded commands. Snapshots are kept every 10 s for the last 10 minutes and every 60 s before that. The crystal ledger and match clock are kept outside the rewound state.
- The server is the only authority. Each client receives only what its player sees.
- Tests come from the GDD's stated results. A build check compiles `crates/sim` for `aarch64-unknown-none`, a processor with no operating system.
- Target platforms: Windows, macOS, Linux. Consoles later, through a Godot porting company. Web, Android, and iOS are not targets.

**Scale (§3.2, §5.8, §9.2).**
- 2 to 8 players per match.
- The default match lasts 1.5 to 3 hours. A match-speed setting divides every economic and construction timer by a fixed factor, for shorter matches.
- Units move 2 cells per second.
- A cube is a cell one level tall, and cells are as wide as a level is tall, about 1.4 m.
- Map width and height are each set independently, in steps of one cell. The largest size is whatever the server can simulate, which is still to be measured.
- There is no fixed population cap. Population is limited by tower housing. Towers, walls, and gates are built from stone, which is finite, so the map's total stone limits population.

**Process.** The owner chose this order of work:
1. **Specify one system at a time.** Write a specification for each system in `spec/`, one file per system. Each file holds:
   - rules with fixed identifiers, such as `DIG-004`, that never change when sections move;
   - the tests that check each rule;
   - its numbers, kept in one shared parameter file that the Rust code reads.

   A glossary fixes the meaning of every term. `GDD.md` stays as the record of design intent and reasons.
2. **Write and review in separate sessions.** One Claude session writes each system's specification and lists contradictions and gaps as questions for the owner. A second, fresh session then checks it against the GDD and the other specification files.
3. **Prototype the largest technical risks early**, before the systems that depend on them:
   - water simulation speed on the largest map;
   - rewind snapshot memory over a 3-hour, 8-player match;
   - whether the underground views (§18.5) are readable to a player.
4. **Build a vertical slice:** the first small playable version. It is Phase 0 plus enough of the game to play one match: a map, workers, digging and spoil, walls, towers, one soldier type, and a simple computer opponent. Play it and have others play it.
5. **Repeat for each later phase:** specify, build, playtest, then update the GDD and specifications with what play showed. Use automated matches between computer players to check balance.

## Work the GDD has not designed yet

The plan must schedule design work for each of these, at the point where later work first needs it:

- **Map generation:** terrain, elevation, water sources, wild forest, stone, ore, and crystal deposits; starting positions for 2 to 8 players; the map's total stone, which sets the largest population. Also the setup screen where players choose map size, seed, and settings.
- **The interface outside what §18.5 and §18.9 cover:**
  - selection and orders;
  - the minimap;
  - resource and population display;
  - notifications;
  - camera controls;
  - menus, lobby, and settings;
  - key bindings (control groups need new default keys, §21).
- **Computer players:** opponents at several difficulty levels for single-player and playtesting. They also play automated balance matches, and take over a player who disconnects.
- **AI help for human players.** What this means is undecided. Ask the owner (see "Questions").
- **Saving:** multiplayer save and resume, autosave, and rejoining after a disconnect.
- **Audio** beyond the attack alert (§18.8).
- **Tutorial, accessibility, performance budgets, the art production pipeline, and release business:** price, store, and a check that the name is free to use.
- **Open items:** every entry in §21, each placed at the point in the plan where it must be decided.

## What `PLAN.md` must contain

1. **Milestones in order.** For each milestone:
   - its goal;
   - what it produces, as files, crates, or playable builds;
   - entry conditions;
   - exit conditions the owner can check;
   - the milestones it depends on.
2. **Tasks within each milestone**, each one Claude session in size. For each task:
   - what it reads and what it writes;
   - how its result is checked: tests, a review session, or the owner playing it.
3. **The specification files** to write, in dependency order, with the GDD sections each one covers.
4. **Risks.** For each technical and design risk:
   - the prototype or test that settles it;
   - the measurement that decides it;
   - what changes in the plan if the result is bad.
5. **Every §21 item**, with the milestone by which it must be decided, and why at that point.
6. **The vertical slice**, defined exactly: every system it includes and leaves out, and the questions its playtest must answer.
7. **Working rules for Claude sessions:**
   - how each session starts: which files it reads and where it records results;
   - how specification, code, and the GDD stay consistent;
   - when the owner must review.
8. **Questions for the owner** that the plan could not settle.

## Questions

Ask the owner before writing the plan. Phrase each question so it can be read on its own:

1. Start with what the GDD currently says, with its numbers.
2. Explain each option by its practical effect on the project or on play, not as a bare number.
3. Mark the option you recommend and say why.

The owner has rejected questions that assumed context they did not have, and questions that gave numbers without explanation.

Ask at least:
- the owner's available time per week, budget, target release date, and whether anyone else will work on art, sound, or testing;
- what "AI for human players" should mean;
- whether the vertical slice should be single-player against the computer, two humans online, or both;
- whether to release early as Early Access or a public test, and when.

## Rules for writing

- Follow the writing style in the owner's preferences: literal statements, terms defined at first use, no filler.
- Check any claim about the outside world, such as engine features, store rules, or other games' numbers, against a primary source before stating it. Mark anything unchecked as unverified.
- Cite GDD rules by section number (§x.y).
- Do not change the rules in `GDD.md`. If the plan exposes a contradiction or a gap in it, list it under "Questions for the owner". You may update §20 to point to `PLAN.md` once the owner approves the plan.
- Commit `PLAN.md` to `main` and push, following `CLAUDE.md`.
