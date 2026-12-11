# Changes to reviewed and accepted rules

This file records every change to a rule of a specification file that has had the status "reviewed" or "accepted" (`spec/README.md`, section 2). The build tasks program from the rule files as they stand (`docs/decisions/2026-12-10-faster-procedure.md`, section 1), so a session that compares code with its rules finds here every rule that changed after a review had passed it.

A change to such a rule is made by the change procedure of `PLAN.md` Part 9.4: the owner decides, the decision is recorded in `docs/decisions/`, and then a session corrects the rule and adds one line here (step 3 of the procedure). The task that corrects the file after the review of that change adds one line for each rule that its corrections change or add. A file with the status "accepted" changes only by the change procedure.

A change that the steps of `spec/README.md` section 13 make to a file before the file first has the status "reviewed" is not recorded here. It is recorded in the section "Change history" of that file, as every change is.

## Format

One line of the table is one change to one rule. New lines are added at the end, so the table is in order of date.

| Column | Content |
|---|---|
| Date | The date of the change, as YYYY-MM-DD |
| Rule | The rule identifier. The identifier stays the same when the rule changes |
| File and version | The specification file and its new version number |
| Kind | `changed`, `added`, `withdrawn`, `split` or `moved` |
| Change | What the rule stated before and what it states now, in one sentence. For `added`, what the new rule states. For `split`, the identifier of the new second rule. For `moved`, the old file and the new file |
| Decision | The decision file in `docs/decisions/` that the change follows. For a correction of a difference that a review found, the review report in `docs/tasks/` with the number of the difference, and the decision file if the correction follows one |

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
| 2026-12-10 | F-STATE.004 | `F2-state-snapshots.md`, 10 | changed | The kinds of the reversible state follow the list of §15.2: amounts delivered, crystals in ruins, cooperation levels and surrenders, trade offers and trade embargoes; the kinds (s) to (y) have new letters (corrected by `PP1-21d`, difference 10 of `docs/tasks/PP1-21c-review.md`) | `docs/decisions/2026-12-10-form-answers.md` |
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
| 2026-12-10 | F-TICK.022 | `F1-numbers-time-jobs.md`, 16 | changed | Before: three exceptions to the rule that no state value changes outside a step. Now: a fourth, the acts of the server that F-SETUP.045, F-SETUP.046, F-SETUP.047, F-SETUP.049 and F-SETUP.051 state | `docs/tasks/PP1-21c-review.md`, difference 3 |
| 2026-12-10 | F-SETUP.029 | `F3-parameters-match-setup.md`, 6 | changed | The rule carries the mark of the open question `Q-F3-023`; its statement is unchanged | `docs/tasks/PP1-21b-review.md`, difference 12; `docs/decisions/2026-12-10-form-answers.md` |
| 2026-12-10 | F-SETUP.036 | `F3-parameters-match-setup.md`, 6 | changed | Before: on a server without clients every pause ends at its start. Now: a pause at the place of a recorded act ends directly after the last recorded act of that place (F-SETUP.051) | `docs/tasks/PP1-21c-review.md`, difference 5 |
| 2026-12-10 | F-SETUP.050 | `F3-parameters-match-setup.md`, 6 | added | A match recording holds each end of a connection of F-SETUP.045 and each `pause` of F-SETUP.046 and F-SETUP.047 with its place | `docs/tasks/PP1-21c-review.md`, difference 5 |
| 2026-12-10 | F-SETUP.051 | `F3-parameters-match-setup.md`, 6 | added | A server that is started without clients makes each recorded act of F-SETUP.050 at its place, with the changes of state values that the server with clients made | `docs/tasks/PP1-21c-review.md`, difference 5 |
| 2026-12-10 | N-SERVER.024 | `N1-protocol-server-bridge.md`, 7 | changed | Before: after the tick in which a rule ended the match, the views and then the reading of F-SNAP.009, without the reading of the pause. Now: the views, the reading of F-SETUP.028, the waiting direct requests and reports of an ended connection, the wait for the pause, and then the reading of F-SNAP.009 | `docs/tasks/PP1-21c-review.md`, difference 7 |

## Rules whose meaning changed, by task

One line for each task that corrects files after the review of a change: the rules of the table above whose meaning the task changed or that it added. A change of wording, of a mark or of a citation alone is not listed. A build task that implemented one of these rules before the change compares its code with the rule (`docs/decisions/2026-12-10-faster-procedure.md`, section 1).

| Date | Task | Rules |
|---|---|---|
| 2026-12-10 | `PP1-21d` | F-TICK.022, F-SETUP.036, F-SETUP.050, F-SETUP.051, N-SERVER.024 |
