//! Snapshots, the command log and the replay to a tick (`spec/F2-state-snapshots.md`, system
//! `F-SNAP`, GDD §15.2, §19.4 and §19.7).
//!
//! The server keeps a list of snapshots of the reversible state of a match, `snapshot.stored`
//! ([`Snapshots`]): a full snapshot at the end of match setup (F-SNAP.005), a difference snapshot
//! in each snapshot tick (F-SNAP.004, F-SNAP.006), and no snapshot older than the kept ticks
//! (F-SNAP.007). A rule that orders a rewind sets `snapshot.rewind_pending` and
//! `snapshot.rewind_target`; after the tick, the server restores the last snapshot at or before
//! the target, removes the later snapshots and commands, and computes the ticks up to the target
//! again from the stored commands (F-SNAP.009 to F-SNAP.019). The rewinds and the commands that
//! they discarded stay in the ledger (F-SNAP.017 to F-SNAP.019). The parameters of the snapshots
//! are read from `spec/params.toml` while the program is built ([`SnapshotParameters`],
//! F-SNAP.008).
//!
//! A tick of a match with snapshots is computed by [`Snapshots::compute_tick`], which also
//! evaluates the two rules of the snapshots in `step_snapshot`. The state of a snapshot
//! (F-SNAP.003) is a [`State`]; it compares as F-SNAP.023 states.
//!
//! Task PP1-10.

mod parameters;
mod rewind;
mod state;
mod stored;
mod values;

pub use parameters::{
    ALLOWANCE, INTERVAL, SnapshotParameterFailure, SnapshotParameterTexts, SnapshotParameters,
    WINDOW, ticks_of_allowance, ticks_of_interval, ticks_of_window,
};
pub use rewind::{RewindReading, WaitingRejection};
pub use state::{EntryName, State};
pub use stored::{Snapshot, Snapshots};
pub use values::{
    DiscardedCommand, DiscardedCommands, ENTRIES, RecordedRewind, RecordedRewinds, Replaying,
    RewindPending, RewindTarget, SnapshotsStored,
};

use crate::state::{Owner, World};

/// True while the ticks of a rewind are replayed: the value of `snapshot.replaying` in `world`,
/// false if the world state does not hold it. The rules of a replayed tick leave out every change
/// of a value of the ledger (F-SNAP.015).
/// Rule: F-SNAP.014, F-SNAP.015
pub fn replaying(world: &World) -> bool {
    world
        .get::<Replaying>(Owner::Match)
        .copied()
        .unwrap_or(false)
}
