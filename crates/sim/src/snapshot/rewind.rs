//! The rewind: the reading of `snapshot.rewind_pending` after a tick (F-SNAP.009), the conditions
//! (F-SNAP.010), the record of the rewind (F-SNAP.018), the restoring of a snapshot (F-SNAP.011),
//! the removal of the later snapshots and commands (F-SNAP.012, F-SNAP.013, F-SNAP.019), the
//! replay (F-SNAP.014, F-SNAP.015, F-SNAP.022), and the commands that waited (F-SNAP.020,
//! F-SNAP.021).
//!
//! The server carries out a rewind in three parts, so that it can make its own acts between the
//! replayed ticks (N-SERVER.012): [`Snapshots::read_rewind`] after `step_snapshot` of a tick that
//! is not a replayed tick, [`Snapshots::replay_tick`] once for each replayed tick, and
//! [`Snapshots::end_rewind`]. It then takes the commands that waited with
//! [`RewindReading::receive_waiting`]. The server program holds the commands that reach it from
//! the reading to the end of the rewind, outside this library, and receives none of them before
//! the rewind has ended (F-SNAP.020): the tick loop receives a command only through
//! [`TickLoop::receive`].
//!
//! A rewind changes the values of the ledger that F-SNAP.017 lists and no other: the rules of a
//! rewind change `snapshot.rewind_pending`, `snapshot.rewinds`, `snapshot.stored`,
//! `command.stored`, `snapshot.discarded_commands` and `snapshot.replaying`, and in a replayed tick
//! the changes that the rules of the tick make to the ledger are left out (F-SNAP.015). The
//! reversible state after the rewind is the one that the tick of the target had (F-SNAP.016),
//! because the replayed ticks start from the restored snapshot with the same commands and rules.

use alloc::vec::Vec;

use crate::num::Whole;
use crate::state::{List, Owner, World, WorldInTick};
use crate::tick::{Arrival, Rejection, Schedule, TickLoop};

use super::replaying;
use super::stored::Snapshots;
use super::values::{
    DiscardedCommand, RecordedRewind, RecordedRewinds, Replaying, RewindPending, RewindTarget,
};

/// What the reading of F-SNAP.009 found and did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RewindReading {
    /// `snapshot.rewind_pending` was false: no state value changed.
    NotPending,
    /// `snapshot.rewind_pending` was true and a condition of F-SNAP.010 did not hold: the rewind
    /// was not carried out, and only `snapshot.rewind_pending` changed, to false.
    NotCarriedOut,
    /// The rewind to the tick number `target` was carried out to F-SNAP.019, with the rewind
    /// number `number` (F-SNAP.018); `snapshot.replaying` is true, and the replayed ticks follow
    /// (F-SNAP.014).
    CarriedOut { number: Whole, target: Whole },
}

/// Why the server rejects a command that waited.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WaitingRejection {
    /// A command of the client of a player that waited during a rewind that was carried out
    /// (part (a) of F-SNAP.021).
    RewindCarriedOut,
    /// The tick loop rejects the command when it receives it (F-TICK.007).
    Receiving(Rejection),
}

impl RewindReading {
    /// True if the rewind was carried out (F-SNAP.010).
    pub fn carried_out(&self) -> bool {
        matches!(self, RewindReading::CarriedOut { .. })
    }

    /// Takes the commands that waited, `waiting`, one after another in the order in which they
    /// reached the server, after the rewind has ended. (a) If the rewind was carried out, each
    /// command of the client of a player is rejected: it is not added to `command.stored`,
    /// `command.arrival_count` does not change, and no state value changes. (b) Otherwise each
    /// command of a client is received as F-TICK.033, F-TICK.006 and F-TICK.005 state. (c) Each
    /// command of a match recording is received as F-TICK.007 states, with the value of
    /// `sim.tick` after the rewind. Where no rewind was pending, every command is received as
    /// F-TICK.034 states. Returns the result of each command, in the same order.
    /// Rule: F-SNAP.021, F-SNAP.020, F-TICK.034
    pub fn receive_waiting<C>(
        &self,
        tick_loop: &mut TickLoop<C>,
        waiting: impl IntoIterator<Item = Arrival<C>>,
    ) -> Vec<Result<(), WaitingRejection>> {
        let carried_out = self.carried_out();
        waiting
            .into_iter()
            .map(|arrival| match arrival {
                Arrival::FromClient { .. } if carried_out => {
                    Err(WaitingRejection::RewindCarriedOut)
                }
                arrival => tick_loop
                    .receive(arrival)
                    .map_err(WaitingRejection::Receiving),
            })
            .collect()
    }
}

/// `snapshot.rewind_target` of `world`, the tick number t of the rewind; 0 if the world state
/// does not hold it.
/// Rule: F-SNAP.009
fn rewind_target(world: &World) -> Whole {
    world
        .get::<RewindTarget>(Owner::Match)
        .copied()
        .unwrap_or(Whole::ZERO)
}

/// Sets `snapshot.replaying` to `value`.
/// Rule: F-SNAP.014
fn set_replaying(world: &mut World, value: bool) {
    if let Some(replaying) = world.change_outside_step::<Replaying>(Owner::Match) {
        *replaying = value;
    }
}

impl<C> Snapshots<C> {
    /// The conditions of a rewind from `sim.tick` `tick` to the tick number `target`: (a) the
    /// target is not below 0; (b) it is not above `sim.tick`; (c) `sim.tick` minus the target is
    /// not above the window in ticks; (d) `snapshot.stored` holds a snapshot whose tick number is
    /// not above the target. Returns the position of the last such snapshot if all hold.
    /// Rule: F-SNAP.010
    fn conditions(&self, tick: Whole, target: Whole) -> Option<usize> {
        if target < Whole::ZERO || target > tick {
            return None;
        }
        if tick.minus(target) > self.parameters().window() {
            return None;
        }
        self.last_not_above(target)
    }

    /// The reading of F-SNAP.009, after `step_snapshot` of a tick that is not a replayed tick and
    /// before the server receives a waiting command; it is evaluated outside a step. If
    /// `snapshot.rewind_pending` is false, no state value changes. If it is true, it becomes
    /// false, and the rewind to the tick number t, the value of `snapshot.rewind_target`, is
    /// carried out, each rule completely before the next:
    ///
    /// - F-SNAP.010: if a condition does not hold, the rewind ends here.
    /// - F-SNAP.018: the pair of `sim.tick` and t is added to the end of `snapshot.rewinds`; the
    ///   rewind number is the count of pairs after the adding.
    /// - F-SNAP.011: the reversible state is set to the state of the last snapshot whose tick
    ///   number is not above t; `sim.tick` then equals its tick number. No value of the ledger
    ///   changes.
    /// - F-SNAP.012: every snapshot whose tick number is above t is removed.
    /// - F-SNAP.013: every command whose stamp is above t is removed from `command.stored`;
    ///   `command.arrival_count` does not change.
    /// - F-SNAP.019: the removed commands, with the rewind number, are added to the end of
    ///   `snapshot.discarded_commands` in their order.
    /// - F-SNAP.014: `snapshot.replaying` becomes true. The server then computes the replayed
    ///   ticks with [`Snapshots::replay_tick`] and ends the rewind with
    ///   [`Snapshots::end_rewind`].
    ///
    /// The state of the snapshot is formed before the pair is added; forming it reads
    /// `snapshot.stored` and changes nothing.
    /// Rule: F-SNAP.009, F-SNAP.010, F-SNAP.018, F-SNAP.011, F-SNAP.012, F-SNAP.013, F-SNAP.019, F-SNAP.014, F-STATE.001
    pub fn read_rewind(&mut self, world: &mut World, tick_loop: &mut TickLoop<C>) -> RewindReading {
        match world.change_outside_step::<RewindPending>(Owner::Match) {
            Some(pending) if *pending => *pending = false,
            _ => return RewindReading::NotPending,
        }
        let target = rewind_target(world);
        let tick = tick_loop.tick();
        let Some(index) = self.conditions(tick, target) else {
            return RewindReading::NotCarriedOut;
        };
        let Some(state) = self.state_of(index) else {
            return RewindReading::NotCarriedOut;
        };
        // F-SNAP.018
        let number = match world.change_outside_step::<RecordedRewinds>(Owner::Match) {
            Some(rewinds) => {
                rewinds.push(RecordedRewind {
                    tick_before: tick,
                    target,
                });
                count_of(rewinds)
            }
            None => Whole::ZERO,
        };
        // F-SNAP.011
        world.restore_reversible(state.columns());
        tick_loop.restore(state.tick_values());
        // F-SNAP.012
        self.keep_up_to(index, state);
        // F-SNAP.013 and F-SNAP.019
        let removed = tick_loop.remove_commands_after(target);
        self.discarded
            .extend(removed.into_iter().map(|command| DiscardedCommand {
                command,
                rewind: number,
            }));
        // F-SNAP.014
        set_replaying(world, true);
        RewindReading::CarriedOut { number, target }
    }

    /// Computes the next replayed tick of a rewind, the tick whose tick number is `sim.tick` plus
    /// 1, with the steps of F-TICK.009, if `snapshot.replaying` is true and `sim.tick` is below the
    /// target: in `step_commands` the commands of `command.stored` whose stamp is the tick number
    /// are applied; every change of a value of the ledger is left out (F-SNAP.015); events are
    /// reported, held and received as in every other tick (F-SNAP.022, F-STATE.018). Returns true
    /// if it computed a tick, false if no replayed tick remains.
    /// Rule: F-SNAP.014, F-SNAP.015, F-SNAP.022
    pub fn replay_tick(
        &mut self,
        world: &mut World,
        tick_loop: &mut TickLoop<C>,
        schedule: &Schedule<WorldInTick, C>,
    ) -> bool {
        if !replaying(world) || tick_loop.tick() >= rewind_target(world) {
            return false;
        }
        self.compute_tick(world, tick_loop, schedule);
        true
    }

    /// Ends a rewind: when `sim.tick` equals the target, `snapshot.replaying` becomes false, and
    /// the rewind has ended. Returns true if no rewind is in progress after the call, false if a
    /// replayed tick remains to be computed.
    /// Rule: F-SNAP.014
    pub fn end_rewind(&mut self, world: &mut World, tick_loop: &TickLoop<C>) -> bool {
        if !replaying(world) {
            return true;
        }
        if tick_loop.tick() < rewind_target(world) {
            return false;
        }
        set_replaying(world, false);
        true
    }
}

/// The count of pairs of `snapshot.rewinds` as a whole number: after the adding, the rewind
/// number of the rewind.
/// Rule: F-SNAP.018
fn count_of(rewinds: &List<RecordedRewind>) -> Whole {
    Whole::limited(rewinds.len() as i128)
}
