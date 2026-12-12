//! The state values that the program keeps today, with their entries of the state registry
//! (F-STATE.002). The tick loop of task PP1-08 holds the four values of `F1-numbers-time-jobs.md`;
//! the world state of the match ([`super::World`]) holds the others.

use crate::num::Whole;
use crate::tick::RandomState;

use super::registry::RegistryEntry;
use super::value::{Holder, OwnerKind, Part, StateValue};

/// `sim.tick`, the count of ticks that the simulation has computed (F-TICK.001). The tick loop
/// holds it; a rule reads it through [`super::Access::sim_tick`].
pub struct SimTick;

impl StateValue for SimTick {
    const NAME: &'static str = "sim.tick";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    const HOLDER: Holder = Holder::TickLoop;
    type Data = Whole;
}

/// `random.state`, the state of the random generator (F-TICK.024). The tick loop holds it; a
/// rule draws through [`super::Access::draw_below`] and [`super::Access::draw_fraction`].
pub struct RandomStateValue;

impl StateValue for RandomStateValue {
    const NAME: &'static str = "random.state";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    const HOLDER: Holder = Holder::TickLoop;
    type Data = RandomState;
}

/// `command.arrival_count`, one for each player (F-TICK.006). The tick loop holds it.
pub struct ArrivalCount;

impl StateValue for ArrivalCount {
    const NAME: &'static str = "command.arrival_count";
    const PART: Part = Part::Ledger;
    const OWNER: OwnerKind = OwnerKind::Player;
    const HOLDER: Holder = Holder::TickLoop;
    type Data = Whole;
}

/// `command.stored`, the commands that the server stored (F-TICK.005). The tick loop holds them
/// with the content type of its commands; a rule of a command receives its command (F-TICK.010,
/// F-STATE.006), so the value has no data of its own here.
pub struct CommandStored;

impl StateValue for CommandStored {
    const NAME: &'static str = "command.stored";
    const PART: Part = Part::Ledger;
    const OWNER: OwnerKind = OwnerKind::Match;
    const HOLDER: Holder = Holder::TickLoop;
    type Data = ();
}

/// `state.next_identifier`, the identifier that the next thing receives (F-STATE.010). It starts
/// at 1.
pub struct NextIdentifier;

impl StateValue for NextIdentifier {
    const NAME: &'static str = "state.next_identifier";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = Whole;

    /// Rule: F-SETUP.035
    fn start() -> Option<Whole> {
        Some(Whole::ONE)
    }
}

/// `setup.player_count`, the count of players of the match, which match setup sets
/// (`F3-parameters-match-setup.md`, F-SETUP.006). The players of the match are the player numbers
/// from 0 to the count minus 1 (F-STATE.014).
pub struct PlayerCount;

impl StateValue for PlayerCount {
    const NAME: &'static str = "setup.player_count";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = Whole;
}

/// `terrain.map_width`, the width of the map in cells (`W1-terrain.md`, W-TERRAIN.004). The
/// cells have the column numbers from 0 to the width minus 1 (F-STATE.009, F-JOBS.002).
pub struct MapWidth;

impl StateValue for MapWidth {
    const NAME: &'static str = "terrain.map_width";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = Whole;
}

/// `terrain.map_height`, the height of the map in cells (`W1-terrain.md`, W-TERRAIN.004). The
/// cells have the row numbers from 0 to the height minus 1 (F-STATE.009, F-JOBS.002).
pub struct MapHeight;

impl StateValue for MapHeight {
    const NAME: &'static str = "terrain.map_height";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = Whole;
}

/// `terrain.short_odd_rows`, true if every row with an odd row number holds one cell fewer than a
/// row with an even row number (`W1-terrain.md`, W-TERRAIN.024): while it is true, a row with an
/// odd row number has no cell with the column number `terrain.map_width` minus 1 (W-TERRAIN.005,
/// W-TERRAIN.019). [`crate::jobs::MapShape`] holds it beside the width and the height.
pub struct ShortOddRows;

impl StateValue for ShortOddRows {
    const NAME: &'static str = "terrain.short_odd_rows";
    const PART: Part = Part::Reversible;
    const OWNER: OwnerKind = OwnerKind::Match;
    type Data = bool;
}

/// The entries of these values in the state registry (F-STATE.002).
pub const ENTRIES: &[RegistryEntry] = &[
    RegistryEntry::of::<SimTick>(),
    RegistryEntry::of::<RandomStateValue>(),
    RegistryEntry::of::<ArrivalCount>(),
    RegistryEntry::of::<CommandStored>(),
    RegistryEntry::of::<NextIdentifier>(),
    RegistryEntry::of::<PlayerCount>(),
    RegistryEntry::of::<MapWidth>(),
    RegistryEntry::of::<MapHeight>(),
    RegistryEntry::of::<ShortOddRows>(),
];
