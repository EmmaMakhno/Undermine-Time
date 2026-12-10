# Changes to accepted rules

This file records every change to a rule of an accepted specification file. A specification file is accepted when the owner has accepted it; its header then shows the status "accepted". A change to an accepted rule is made only by the change procedure of `PLAN.md` Part 9.4: the owner decides, the decision is recorded in `docs/decisions/`, and then a session corrects the rule and adds one line here.

Changes to a file with the status "draft" or "reviewed" are not recorded here. They are recorded in the section "Change history" of that file.

## Format

One line of the table is one change to one rule. New lines are added at the end, so the table is in order of date.

| Column | Content |
|---|---|
| Date | The date of the change, as YYYY-MM-DD |
| Rule | The rule identifier. The identifier stays the same when the rule changes |
| File and version | The specification file and its new version number |
| Kind | `changed`, `withdrawn`, `split` or `moved` |
| Change | What the rule stated before and what it states now, in one sentence. For `split`, the identifier of the new second rule. For `moved`, the old file and the new file |
| Decision | The decision file in `docs/decisions/` |

## Changes

| Date | Rule | File and version | Kind | Change | Decision |
|---|---|---|---|---|---|
| 2026-12-10 | F-TICK.029 | `F1-numbers-time-jobs.md`, 15 | changed | Before: soil slides are processed in every tick and are no terrain settling. Now: a soil slide is terrain settling and is processed only in update ticks | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-FIX.017 | `F1-numbers-time-jobs.md`, 15 | withdrawn | Before: stated the whole cube root. Now: no rule of the GDD uses a cube root (`Q-F1-004`) | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-TICK.030 | `F1-numbers-time-jobs.md`, 15 | changed | The rule carries the mark of the open question `Q-A1-002`; its statement is unchanged | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SNAP.009 | `F2-state-snapshots.md`, 10 | changed | Before: the reading of a pending rewind was the first act after a tick. Now: the reading of the pause and every pause come first | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SNAP.014 | `F2-state-snapshots.md`, 10 | changed | Now also defines the shown replay of a rewind | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SNAP.020 | `F2-state-snapshots.md`, 10 | changed | Before: every command waits during a rewind. Now: a command `pause` during the shown replay does not wait | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SNAP.022 | `F2-state-snapshots.md`, 10 | changed | Before: no event is reported to the view in a replayed tick. Now: events to the view are reported in replayed ticks as in other ticks | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-STATE.004 | `F2-state-snapshots.md`, 10 | changed | The kinds of the reversible state name the cooperation levels and the player played by the computer | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-STATE.005 | `F2-state-snapshots.md`, 10 | changed | The ledger names the pause player, the pause queue and `match.departed` | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | A-CI.030 | `A1-automated-build.md`, 6 | changed | The rule carries the mark of the open question `Q-A1-002`; its statement is unchanged | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | A-CI.042 | `A1-automated-build.md`, 6 | changed | The rule carries the mark of the open question `Q-A1-002`; its statement is unchanged | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.001 | `F3-parameters-match-setup.md`, 5 | changed | Before: eleven setup values with `victory_condition`. Now: thirteen, without it and with `pause_orders`, `recorded_messages` and `surrendered_player` | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.002 | `F3-parameters-match-setup.md`, 5 | changed | Act (g) of match setup also evaluates F-SETUP.042 and F-SETUP.043 and no longer F-SETUP.016 | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.008 | `F3-parameters-match-setup.md`, 5 | changed | `setup.team` states the teams of the start, from which F-SETUP.043 sets the cooperation levels | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.009 | `F3-parameters-match-setup.md`, 5 | changed | Before: teammates are players with equal team numbers. Now: teammates are players between whom the level alliance or shared ground is in force | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.016 | `F3-parameters-match-setup.md`, 5 | withdrawn | Before: set the victory condition of the match. Now: a match has one rule of victory (`Q-GEN-033`) | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.018 | `F3-parameters-match-setup.md`, 5 | changed | The scaled durations also name the elimination countdown, the drying of mud and the times of the market | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.022 | `F3-parameters-match-setup.md`, 5 | changed | The durations that no match speed scales name the strike time and the time between hits | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.023 | `F3-parameters-match-setup.md`, 5 | changed | Before: a surrender always sets `match.surrendered`. Now: with the choice computer it sets `match.computer_played` | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.024 | `F3-parameters-match-setup.md`, 5 | changed | The rejections of a command `pause` name the player played by the computer and the second pause command of one tick | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.025 | `F3-parameters-match-setup.md`, 5 | changed | Before: a second pause command of a tick did nothing. Now: it queues a pause | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.026 | `F3-parameters-match-setup.md`, 5 | changed | A queued pause is counted from the moment at which it is queued | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.028 | `F3-parameters-match-setup.md`, 5 | changed | Before: the pause was read after the rewind. Now: it is read first, the rewind follows the last pause, and no pause follows the rewind | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.029 | `F3-parameters-match-setup.md`, 5 | changed | Before: a pause ends by any resume or after the pause time. Now: by a resume that ends it, after the pause time, or when the connection of the pause player ends | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.030 | `F3-parameters-match-setup.md`, 5 | changed | Before: every command during a pause is rejected. Now: a `pause` is queued, and the other commands are rejected or wait, as `setup.pause_orders` states | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.032 | `F3-parameters-match-setup.md`, 5 | changed | Before: two direct requests. Now: four, with `block` and `unblock`, and further times in which a direct request waits | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.033 | `F3-parameters-match-setup.md`, 5 | changed | Before: the resume of any player ends the pause. Now: the resume of the pause player ends it, and the other waiting human players end it by agreeing | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.034 | `F3-parameters-match-setup.md`, 5 | changed | A player that blocks the sender is no recipient; an eliminated player sends and receives messages | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.036 | `F3-parameters-match-setup.md`, 5 | changed | A server without clients ends every pause, queued pauses included, at its start | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.037 | `F3-parameters-match-setup.md`, 5 | changed | The rejected direct requests name `block` and `unblock` | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.038 | `F3-parameters-match-setup.md`, 5 | changed | Before: the server keeps no message. Now: it keeps none, all or the messages to all players, as `setup.recorded_messages` states | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | N-PROTO.010 | `N1-protocol-server-bridge.md`, 6 | changed | The named values of a setup follow F-SETUP.001 | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | N-SERVER.011 | `N1-protocol-server-bridge.md`, 6 | changed | States the value type of the argument `player` of a `block` and of an `unblock` | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | N-SERVER.012 | `N1-protocol-server-bridge.md`, 6 | changed | Before: rewind, commands, views, reading of the pause, other byte sequences, waits. Now: views, reading of the pause, other byte sequences, pauses, rewind with the views of its replayed ticks, commands, wait | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | N-SERVER.013 | `N1-protocol-server-bridge.md`, 6 | changed | The server waits for the due time between the replayed ticks of a shown replay | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | N-SERVER.014 | `N1-protocol-server-bridge.md`, 6 | changed | Before: no view for a replayed tick. Now: a server with clients sends the views after every replayed tick | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | N-SERVER.016 | `N1-protocol-server-bridge.md`, 6 | changed | Before: no event is handed over in a replayed tick. Now: the events of a replayed tick are handed over | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | N-SERVER.017 | `N1-protocol-server-bridge.md`, 6 | changed | A waiting removal of the match is carried out at the end of act (f) | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | N-SERVER.020 | `N1-protocol-server-bridge.md`, 6 | changed | The view after a rewind of a server without clients holds the events of the replayed ticks | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | N-SERVER.021 | `N1-protocol-server-bridge.md`, 6 | changed | The end of a connection sets `match.departed` and can end a pause | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | N-SERVER.022 | `N1-protocol-server-bridge.md`, 6 | changed | The values outside `crates/sim` name the agreement set, the block sets and the kept messages | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | N-SERVER.024 | `N1-protocol-server-bridge.md`, 6 | changed | The acts after the tick in which the match ended follow the new order of N-SERVER.012 | `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | N-BRIDGE.008 | `N1-protocol-server-bridge.md`, 6 | changed | A waiting removal of the match is carried out at the end of act (f) | `docs/decisions/2026-12-10-form-answers.md` |
