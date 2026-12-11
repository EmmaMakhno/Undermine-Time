//! `snapshot.stored`: the full snapshot of the start of a match (F-SNAP.005), the difference
//! snapshot of each snapshot tick (F-SNAP.006), the removal of old snapshots (F-SNAP.007), and the
//! state of a snapshot (F-SNAP.003).

use alloc::vec::Vec;

use crate::num::Whole;
use crate::state::{World, WorldInTick};
use crate::tick::{Schedule, TickLoop};

use super::parameters::SnapshotParameters;
use super::state::{Difference, EntryName, State};
use super::values::DiscardedCommand;

/// What a snapshot holds besides its tick number.
enum Content {
    /// Every state entry of the reversible state (F-SNAP.001).
    Full(State),
    /// The two lists of F-SNAP.002.
    Difference(Difference),
}

/// One snapshot of `snapshot.stored`: its tick number, and either every state entry of the
/// reversible state (a full snapshot, F-SNAP.001) or the two lists of a difference snapshot
/// (F-SNAP.002). A snapshot holds no value of the ledger.
pub struct Snapshot {
    tick: Whole,
    content: Content,
}

impl Snapshot {
    /// The tick number of the snapshot.
    pub fn tick(&self) -> Whole {
        self.tick
    }

    /// True for a full snapshot.
    pub fn is_full(&self) -> bool {
        matches!(self.content, Content::Full(_))
    }

    /// The names and owners of the state entries that the snapshot holds with their values, in
    /// ascending order of their keys: every state entry of a full snapshot, and list (a) of a
    /// difference snapshot.
    /// Rule: F-SNAP.001, F-SNAP.002, F-SNAP.023
    pub fn held(&self) -> Vec<EntryName> {
        match &self.content {
            Content::Full(state) => state.entries(),
            Content::Difference(difference) => difference.held(),
        }
    }

    /// The names and owners of the state entries of list (b) of a difference snapshot, in
    /// ascending order of their keys; none for a full snapshot.
    /// Rule: F-SNAP.002, F-SNAP.023
    pub fn named_as_removed(&self) -> Vec<EntryName> {
        match &self.content {
            Content::Full(_) => Vec::new(),
            Content::Difference(difference) => difference.removed().to_vec(),
        }
    }
}

/// The snapshots of one match and the commands that its rewinds discarded: the state values
/// `snapshot.stored` and `snapshot.discarded_commands` of the ledger, with the parameters of the
/// snapshots. `C` is the content of a command, as in [`TickLoop`].
///
/// The program also keeps the state of the last snapshot of `snapshot.stored` (F-SNAP.003), with
/// which F-SNAP.002 compares the reversible state; it is formed from `snapshot.stored` alone and
/// is part of the way in which the program holds that value.
pub struct Snapshots<C> {
    parameters: SnapshotParameters,
    stored: Vec<Snapshot>,
    last_state: State,
    pub(super) discarded: Vec<DiscardedCommand<C>>,
}

impl<C> Snapshots<C> {
    /// The snapshots at the end of match setup: `snapshot.stored` holds one full snapshot with
    /// the tick number 0, which holds every state entry of the reversible state of `world` and
    /// `tick_loop` (F-SNAP.001); `snapshot.discarded_commands` is the empty list. The server
    /// makes this as the last act of match setup, before the first tick is computed. The empty
    /// list is the cell "Start" of the row of `snapshot.discarded_commands`, which match setup
    /// gives (F-SETUP.035).
    /// Rule: F-SNAP.005, F-SNAP.001, F-SETUP.035
    pub fn at_match_setup(
        parameters: SnapshotParameters,
        world: &World,
        tick_loop: &TickLoop<C>,
    ) -> Snapshots<C> {
        let state = State::of_match(world, tick_loop);
        Snapshots {
            parameters,
            stored: alloc::vec![Snapshot {
                tick: Whole::ZERO,
                content: Content::Full(state.clone()),
            }],
            last_state: state,
            discarded: Vec::new(),
        }
    }

    /// The parameters of the snapshots.
    pub fn parameters(&self) -> &SnapshotParameters {
        &self.parameters
    }

    /// `snapshot.stored`, in ascending order of the tick numbers.
    pub fn stored(&self) -> &[Snapshot] {
        &self.stored
    }

    /// `snapshot.discarded_commands`, in the order in which F-SNAP.019 added them.
    pub fn discarded(&self) -> &[DiscardedCommand<C>] {
        &self.discarded
    }

    /// The kept ticks of F-SNAP.007 for the match of `tick_loop`.
    /// Rule: F-SNAP.007
    pub fn kept_ticks(&self, tick_loop: &TickLoop<C>) -> Whole {
        self.parameters.kept_ticks_of(tick_loop)
    }

    /// The state of the snapshot at the position `index` of `snapshot.stored`, counted from 0:
    /// for the full snapshot the state entries that it holds; for a difference snapshot the state
    /// of the snapshot directly before it, changed by its two lists. `None` for a position after
    /// the last snapshot.
    /// Rule: F-SNAP.003
    pub fn state_of(&self, index: usize) -> Option<State> {
        let mut state: Option<State> = None;
        for snapshot in self.stored.get(..=index)? {
            match &snapshot.content {
                Content::Full(full) => state = Some(full.clone()),
                // The first snapshot of `snapshot.stored` is a full snapshot (F-SNAP.005,
                // F-SNAP.007); a list without one has no state.
                Content::Difference(difference) => state.as_mut()?.apply(difference),
            }
        }
        state
    }

    /// The position of the last snapshot whose tick number is not above `tick`, if one exists:
    /// condition (d) of F-SNAP.010, and the snapshot that F-SNAP.011 restores.
    /// Rule: F-SNAP.010, F-SNAP.011
    pub(super) fn last_not_above(&self, tick: Whole) -> Option<usize> {
        self.stored
            .iter()
            .rposition(|snapshot| snapshot.tick <= tick)
    }

    /// Removes every snapshot after the position `index`, which is the position of the last
    /// snapshot whose tick number is not above the target of a rewind, so that every snapshot
    /// whose tick number is above the target is removed and a snapshot whose tick number equals
    /// it stays. The state of the snapshot at `index`, `state`, becomes the state of the last
    /// snapshot, with which the next difference snapshot is compared (F-SNAP.002).
    /// Rule: F-SNAP.012
    pub(super) fn keep_up_to(&mut self, index: usize, state: State) {
        self.stored.truncate(index + 1);
        self.last_state = state;
    }

    /// Computes one tick of `tick_loop` with the rules of `schedule` on `world`
    /// ([`World::compute_tick`]), and then the two rules of the snapshots in `step_snapshot`.
    /// F-SNAP.006: in a snapshot tick (F-SNAP.004), a difference snapshot with the tick number
    /// `sim.tick` is added to the end of `snapshot.stored`. F-SNAP.007: when a snapshot was added,
    /// the old snapshots are removed. In a replayed tick, which is computed while
    /// `snapshot.replaying` is true, the adding is a change of a value of the ledger and is left
    /// out (F-SNAP.015). Returns true if a snapshot was added.
    ///
    /// The two rules are evaluated after the last rule of `step_snapshot` of the schedule. No
    /// rule of `step_snapshot` changes a value of the reversible state (F-TICK.021), and no other
    /// rule reads `snapshot.stored`, so the snapshot is the same as one saved at any moment of
    /// `step_snapshot`.
    /// Rule: F-SNAP.006, F-SNAP.007, F-SNAP.015
    pub fn compute_tick(
        &mut self,
        world: &mut World,
        tick_loop: &mut TickLoop<C>,
        schedule: &Schedule<WorldInTick, C>,
    ) -> bool {
        let replayed = super::replaying(world);
        world.compute_tick(tick_loop, schedule);
        if replayed {
            return false;
        }
        self.save(world, tick_loop)
    }

    /// F-SNAP.006 and F-SNAP.007 in `step_snapshot` of a tick that is not a replayed tick, where
    /// `sim.tick` equals the tick number of the tick (F-TICK.001).
    /// Rule: F-SNAP.004, F-SNAP.006, F-SNAP.007
    fn save(&mut self, world: &World, tick_loop: &TickLoop<C>) -> bool {
        let tick = tick_loop.tick();
        if !self.parameters.is_snapshot_tick(tick) {
            return false;
        }
        let current = State::of_match(world, tick_loop);
        let difference = self.last_state.difference_to(&current);
        self.stored.push(Snapshot {
            tick,
            content: Content::Difference(difference),
        });
        self.last_state = current;
        self.remove_old(tick, self.kept_ticks(tick_loop));
        true
    }

    /// Removes every snapshot for which the snapshot directly after it has a tick number that is
    /// not above `tick` minus `kept`, the difference limited as F-FIX.018 states. Before the
    /// removal, the first snapshot that stays becomes a full snapshot that holds its state
    /// (F-SNAP.003), so that the state of every snapshot that stays is the same before and after.
    /// Rule: F-SNAP.007
    fn remove_old(&mut self, tick: Whole, kept: Whole) {
        let limit = tick.minus(kept);
        let mut first = 0;
        while first + 1 < self.stored.len() && self.stored[first + 1].tick <= limit {
            first += 1;
        }
        if first == 0 {
            return;
        }
        if let Some(state) = self.state_of(first) {
            self.stored[first].content = Content::Full(state);
            self.stored.drain(..first);
        }
    }
}
