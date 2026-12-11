//! The commands that the server stores, with their stamps, player numbers and arrival numbers
//! (F-TICK.005 to F-TICK.007, F-TICK.033), and the order in which the commands of one tick are
//! applied (F-TICK.008).
//!
//! The two state values `command.arrival_count` and `command.stored` belong to the ledger
//! (`F1-numbers-time-jobs.md`, section 4): no snapshot holds them, and restoring the reversible
//! state does not change them.

use alloc::vec;
use alloc::vec::Vec;

use crate::num::Whole;

/// A command that the server stores: its stamp, which is the tick number of the tick in which
/// the command is applied; the player number of the player who gave it; its arrival number; and
/// its content, which the rules of the command read.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct StoredCommand<C> {
    pub stamp: Whole,
    pub player: Whole,
    pub arrival: Whole,
    pub content: C,
}

/// A command that reaches the server.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Arrival<C> {
    /// A command from the client of the player with this player number: the server gives it its
    /// stamp, its player number and its arrival number (F-TICK.033, F-TICK.006).
    FromClient { player: Whole, content: C },
    /// A command of a match recording, which carries its three numbers (F-TICK.007).
    FromRecording(StoredCommand<C>),
}

/// Why the server rejects a command. A rejected command is not added to `command.stored`, the
/// simulation does not apply it, and no state value changes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rejection {
    /// The stamp of a command of a match recording is not above `sim.tick` (F-TICK.007).
    StampNotAboveTick,
    /// The player number is not a player number of the match (F-TICK.007). For a command of a
    /// client the server knows the player; the program rejects a number outside the match
    /// instead of storing a command that no player gave.
    UnknownPlayer,
}

/// The ledger of the commands: `command.arrival_count`, one count for each player number from 0
/// to the count of players minus 1, and `command.stored`, the stored commands in the order in
/// which the server stored them.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct CommandLedger<C> {
    arrival_counts: Vec<Whole>,
    stored: Vec<StoredCommand<C>>,
}

impl<C> CommandLedger<C> {
    /// The starting values of match setup (F-SETUP.035): each arrival count 0, no stored
    /// command. A count of players below 0 counts as 0 players.
    /// Rule: F-SETUP.035
    pub(super) fn new(player_count: Whole) -> CommandLedger<C> {
        let players = usize::try_from(player_count.get()).unwrap_or(0);
        CommandLedger {
            arrival_counts: vec![Whole::ZERO; players],
            stored: Vec::new(),
        }
    }

    /// The count of players of the match.
    pub(super) fn player_count(&self) -> Whole {
        Whole::new(self.arrival_counts.len() as i64)
    }

    /// The index of `player` among the players of the match, if it is a player number of the
    /// match.
    fn player_index(&self, player: Whole) -> Option<usize> {
        usize::try_from(player.get())
            .ok()
            .filter(|index| *index < self.arrival_counts.len())
    }

    /// `command.arrival_count` of `player`; `None` for a number that is no player number of the
    /// match.
    pub(super) fn arrival_count(&self, player: Whole) -> Option<Whole> {
        self.player_index(player)
            .map(|index| self.arrival_counts[index])
    }

    /// `command.stored`.
    pub(super) fn stored(&self) -> &[StoredCommand<C>] {
        &self.stored
    }

    /// Receives a command from the client of `player` while `sim.tick` has the value `tick`: the
    /// stamp is `tick` plus 1, limited; the player number is that of the player; the arrival
    /// number is the arrival count of the player, which then rises by 1, limited. The command is
    /// added to the end of `command.stored`. The server compares it with no earlier command.
    /// Rule: F-TICK.005, F-TICK.006, F-TICK.033
    pub(super) fn receive_from_client(
        &mut self,
        tick: Whole,
        player: Whole,
        content: C,
    ) -> Result<(), Rejection> {
        let index = self.player_index(player).ok_or(Rejection::UnknownPlayer)?;
        let arrival = self.arrival_counts[index];
        self.arrival_counts[index] = arrival + Whole::ONE;
        self.stored.push(StoredCommand {
            stamp: tick + Whole::ONE,
            player,
            arrival,
            content,
        });
        Ok(())
    }

    /// Receives a command of a match recording while `sim.tick` has the value `tick`. The server
    /// changes none of its three numbers and no arrival count. It rejects the command if its
    /// stamp is not above `tick` or its player number is not a player number of the match.
    /// Rule: F-TICK.005, F-TICK.007
    pub(super) fn receive_from_recording(
        &mut self,
        tick: Whole,
        command: StoredCommand<C>,
    ) -> Result<(), Rejection> {
        if command.stamp <= tick {
            return Err(Rejection::StampNotAboveTick);
        }
        self.player_index(command.player)
            .ok_or(Rejection::UnknownPlayer)?;
        self.stored.push(command);
        Ok(())
    }

    /// Removes from `command.stored` every command whose stamp is above `tick`, and returns them
    /// in the order that they had in `command.stored`. The commands whose stamp is not above
    /// `tick` stay in their order, and no arrival count changes.
    /// Rule: F-SNAP.013
    pub(super) fn remove_after(&mut self, tick: Whole) -> Vec<StoredCommand<C>> {
        let (kept, removed) = core::mem::take(&mut self.stored)
            .into_iter()
            .partition(|command| command.stamp <= tick);
        self.stored = kept;
        removed
    }

    /// The indexes in `command.stored` of the commands whose stamp equals `tick_number`, in the
    /// order in which they are applied. First by player: the first player is the player whose
    /// player number is the remainder of the tick number divided by the count of players
    /// (F-FIX.008), the others follow in ascending player number, and player 0 follows the player
    /// with the highest number. Then, for one player, in ascending arrival number. Two commands
    /// of one player with the same arrival number, which only a changed match recording holds,
    /// keep the order of `command.stored` (`Q-F1-007`, recommended option 1).
    /// Rule: F-TICK.008
    pub(super) fn order_of_tick(&self, tick_number: Whole) -> Vec<usize> {
        let player_count = self.player_count();
        let first = tick_number.remainder(player_count);
        let mut order: Vec<usize> = (0..self.stored.len())
            .filter(|index| self.stored[*index].stamp == tick_number)
            .collect();
        // The place of a player in the order of the tick: its distance after the first player,
        // counted around the player numbers.
        let place = |player: Whole| (player - first).remainder(player_count);
        // A stable sort keeps the order of `command.stored` for equal keys.
        order.sort_by_key(|index| {
            let command = &self.stored[*index];
            (place(command.player), command.arrival)
        });
        order
    }
}
