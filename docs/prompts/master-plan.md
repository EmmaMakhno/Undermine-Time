# Prompt: write the Undermine Time master plan

Paste everything below the line into a new Claude Code session that has the `Undermine-Time` repository checked out.

---

Write the master plan for the video game Undermine Time. It covers all the work from the current design document to a released game and its support after release. Save it as `PLAN.md` at the repository root.

## The owner

The owner is one person who designs the game and has Claude models write all of its code. A Claude session (Fable 5.2 or Opus 5.5) carries out each task and the owner reviews it. Size every task so that one session can finish it and the owner can check the result. The owner's time, budget, deadline, and any other people involved are unknown. Ask about them before planning anything that depends on them (see "Questions").

## Read first

1. `CLAUDE.md`: git rules. Commit directly to `main` and push. Never open pull requests.
2. `GDD.md`, the game design document: all of it, every chapter from §1 to §23, without skimming. Its opening section, "How to read this document", explains:
   - **Rule language.** A present-tense or "must" sentence is a decided rule. "Open (§21)" is undecided. "Provisional" is a number that may change in playtesting.
   - **Section numbers.** They are permanent and can be cited.
   - **Topic index.** It lists rules that span several chapters.

   §22 states the game's identity and central premise. §21 lists every open item, and §23 every number with its status.
3. `docs/`: earlier decision forms and reference pages.

## What is fixed

Every rule the GDD states as decided is fixed for this plan. Do not reopen it; plan around it. In particular:
- **Engine, code layout, determinism, rewind, multiplayer authority, tests, and platforms** are set in §19.
- **Scale** is set in §3.2 (cubes and map size), §5.8 (2 to 8 players, match speed), and §9.2 (population limited by finite stone).

If planning exposes a contradiction or gap in the GDD, record it under "Questions for the owner". Do not resolve it yourself.

## Analysis before planning

Do these four analyses from your own reading of the whole GDD, and include them in `PLAN.md`. Do not limit them to the examples given here. The examples only check that nothing large is missed.

**1. System inventory.** List every system the game needs, drawn from every chapter, not only §19.1 and §20. For each system give:
- the GDD sections that define it;
- the systems it depends on;
- the systems that depend on it.

From these dependencies, derive the order in which systems can be specified and built.

**2. Gap audit.** List everything a shippable game needs that the GDD does not yet define, or defines only in outline. Check at least these categories:
- **Design:** every §21 item and every "open" number in §23. Also rules referred to but never given.
- **Whole-game features:** map generation and its setup screen; the full interface (selection, orders, minimap, resource display, notifications, camera, menus, lobby, settings, key bindings); computer players at several difficulty levels, which also take over disconnected players and play automated balance matches; the "AI for human players" the owner has asked for, whose meaning is undecided; saving, resuming, and rejoining multiplayer matches; tutorial; accessibility; localization.
- **Production:** art, animation, effects, sound and music, and how each is produced when Claude writes the code.
- **Operations:** match servers, matchmaking, accounts, updates and patches, crash reports, cheating, game statistics.
- **Release and business:** store pages and their timing, price, legal checks including the game's name, platform rules, console porting, community and playtester recruitment.
- **Project:** repository layout, automated builds, task tracking, backups, and the cost of the Claude usage that writes the code.

**3. Risk inventory.** List the risks to the project in four groups:
- **Technical:** for example, simulation speed and memory at the largest map, 8 players, and a 3-hour match; pathfinding through terrain that changes every tick; drawing diggable terrain with underground views (§18.5); per-player fog of war and network bandwidth.
- **Design:** for example, whether the core premise in §22 is fun, whether many interacting systems stay readable, whether balance is reachable, and whether computer players can use digging, water, spies, gliders, and rewinds competently.
- **Production:** for example, art and sound, the owner's review capacity, and Claude's limits on large codebases.
- **Business.**

For each risk, state how it is settled: the prototype, measurement, or playtest; the result that counts as a failure; and what changes in the plan if it fails.

**4. Approach comparison.** Compare these ways of ordering specification and building, and recommend one:
- **(A) Complete specification first.** The owner's stated intention: write a complete specification of every system with the strongest model, then start the build.
- **(B) Incremental.** Specify, build, and playtest one milestone at a time. Each milestone adds systems to the same codebase.
- **(C) Combined.** Specify every rule completely first, then build in increments, testing each with play before the next.

For each, state:
- what it costs;
- what it protects against;
- which code is kept and which is thrown away;
- how it handles a rule that playtesting proves wrong after code already depends on it.

Distinguish throwaway prototypes, which answer one question and are deleted, from early playable versions, which are built in the permanent codebase and kept. Present the comparison to the owner as a question before writing the rest of the plan.

## What `PLAN.md` must contain

1. The four analyses above.
2. **Stages from now to after release**, for example: pre-production, production, alpha, beta, release, and post-release support. For each stage give its goal and how the owner knows it is finished.
3. **Milestones within each stage.** For each milestone:
   - its goal;
   - what it produces, as files, crates, or playable builds;
   - entry conditions;
   - exit conditions the owner can check;
   - the milestones it depends on.
4. **Tasks within each milestone**, each one Claude session in size. For each task:
   - what it reads and what it writes;
   - how its result is checked: tests, a separate review session, or the owner playing it.
5. **The specification:**
   - its file structure;
   - rule identifiers that do not change when sections move;
   - one shared parameter file that the code reads;
   - a glossary;
   - the order of writing, which follows the system inventory;
   - how each file is reviewed for contradictions against the GDD and the other files.
6. **The first playable version.** Propose its contents. Justify each by the questions its playtest must answer about the core premise (§22) and the largest design risks. State what it leaves out and why.
7. **Every §21 item**, assigned to the milestone by which it must be decided, with the reason it must be decided then.
8. **Estimates of time and Claude usage** per stage, with the assumptions behind them.
9. **Working rules for Claude sessions:**
   - how a session starts, what it reads, and where it records results;
   - how the GDD, the specification, and the code stay consistent;
   - when the owner must review.
10. **Questions for the owner** that the plan could not settle.

## Questions

Ask the owner before writing the plan, and again whenever a choice is theirs. Write each question so it can be read on its own:
1. First state what the GDD or the analysis currently says, with its numbers.
2. Explain each option by its practical effect on the project or on play, not as a bare number.
3. Mark the option you recommend and say why.

The owner has rejected questions that assumed context they did not have, and numbers given without explanation.

Ask at least:
- the owner's time per week, budget, target release date, and whether anyone else will work on art, sound, or testing;
- the approach comparison (A, B, or C);
- what "AI for human players" should mean;
- whether the first playable version is played against the computer, by two humans online, or both;
- whether to release early, as Early Access or a public test, and when.

## Rules for writing

- Follow the writing style in the owner's preferences: literal statements, terms defined at first use, no filler.
- Check any claim about the outside world, such as engine features, store rules, costs, or other games' numbers, against a primary source before stating it. Mark anything unchecked as unverified.
- Cite GDD rules by section number (§x.y).
- Do not change the rules in `GDD.md`. Once the owner approves the plan, §20 may be updated to point to `PLAN.md`.
- Commit `PLAN.md` to `main` and push, following `CLAUDE.md`.
