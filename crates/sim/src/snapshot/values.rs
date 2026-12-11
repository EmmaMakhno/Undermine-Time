//! The six state values of the table "State" of `F2-state-snapshots.md` that belong to the
//! snapshots, all of the ledger (F-STATE.005), with their entries of the state registry
//! (F-STATE.002). The world state of the match holds the four that a rule or the server reads
//! between two ticks; [`super::Snapshots`] holds `snapshot.stored` and
//! `snapshot.discarded_commands`.

use crate::num::Whole;
use crate::state::{Holder, List, OwnerKind, Part, RegistryEntry, StateValue};
use crate::tick::StoredCommand;

/// `snapshot.stored`: the list of snapshots (F-SNAP.001 to F-SNAP.007). [`super::Snapshots`]
/// holds it, so the value has no data of its own in the world state.
pub struct SnapshotsStored;

impl StateValue for SnapshotsStored {
    const NAME: &'static str = "snapshot.stored";
    const PART: Part = Part::Ledger;
    const OWNER: OwnerKind = OwnerKind::Match;
    const HOLDER: Holder = Holder::Snapshots;
    type Data = ();
}

/// `snapshot.rewind_pending`: true from the moment at which a rule orders a rewind, in
/// `step_commands`, to the moment at which F-SNAP.009 reads it. It starts false.
pub struct RewindPending;

impl StateValue for RewindPending {
    const NAME: &'static str = "snapshot.rewind_pending";
    const PART: Part = Part::Ledger;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = bool;

    /// The cell "Start" of the row, which match setup gives (F-SETUP.035).
    /// Rule: F-SETUP.035
    fn start() -> Option<bool> {
        Some(false)
    }
}

/// `snapshot.rewind_target`: the tick number to which the pending rewind goes. The rule that
/// orders a rewind sets it; it starts at 0.
pub struct RewindTarget;

impl StateValue for RewindTarget {
    const NAME: &'static str = "snapshot.rewind_target";
    const PART: Part = Part::Ledger;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = Whole;

    /// The cell "Start" of the row, which match setup gives (F-SETUP.035).
    /// Rule: F-SETUP.035
    fn start() -> Option<Whole> {
        Some(Whole::ZERO)
    }
}

/// `snapshot.replaying`: true while the ticks of a rewind are replayed (F-SNAP.014). It starts
/// false.
pub struct Replaying;

impl StateValue for Replaying {
    const NAME: &'static str = "snapshot.replaying";
    const PART: Part = Part::Ledger;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = bool;

    /// The cell "Start" of the row, which match setup gives (F-SETUP.035).
    /// Rule: F-SETUP.035
    fn start() -> Option<bool> {
        Some(false)
    }
}

/// One pair of `snapshot.rewinds` (F-SNAP.018): the value of `sim.tick` before the rewind, and
/// the tick number to which the rewind went.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RecordedRewind {
    pub tick_before: Whole,
    pub target: Whole,
}

/// `snapshot.rewinds`: the pairs of the rewinds, in the order in which they were carried out. It
/// starts as the empty list.
pub struct RecordedRewinds;

impl StateValue for RecordedRewinds {
    const NAME: &'static str = "snapshot.rewinds";
    const PART: Part = Part::Ledger;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = List<RecordedRewind>;

    /// The cell "Start" of the row, which match setup gives (F-SETUP.035).
    /// Rule: F-SETUP.035
    fn start() -> Option<List<RecordedRewind>> {
        Some(List::new())
    }
}

/// One command of `snapshot.discarded_commands` (F-SNAP.019): the command with its content, its
/// stamp, its player number and its arrival number, and the rewind number of the rewind that
/// discarded it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DiscardedCommand<C> {
    pub command: StoredCommand<C>,
    pub rewind: Whole,
}

/// `snapshot.discarded_commands`: the commands that the rewinds discarded, in the order in which
/// F-SNAP.019 added them. [`super::Snapshots`] holds it with the content type of the commands.
pub struct DiscardedCommands;

impl StateValue for DiscardedCommands {
    const NAME: &'static str = "snapshot.discarded_commands";
    const PART: Part = Part::Ledger;
    const OWNER: OwnerKind = OwnerKind::Match;
    const HOLDER: Holder = Holder::Snapshots;
    type Data = ();
}

/// The entries of the six values in the state registry (F-STATE.002).
pub const ENTRIES: &[RegistryEntry] = &[
    RegistryEntry::of::<SnapshotsStored>(),
    RegistryEntry::of::<RewindPending>(),
    RegistryEntry::of::<RewindTarget>(),
    RegistryEntry::of::<Replaying>(),
    RegistryEntry::of::<RecordedRewinds>(),
    RegistryEntry::of::<DiscardedCommands>(),
];
