//! The world state of a match (`spec/F2-state-snapshots.md`, system `F-STATE`, GDD §15.2, §15.6,
//! §19.4 and §19.5).
//!
//! Every state value belongs to one of two parts: the reversible state, which a rewind restores,
//! and the ledger, which a rewind does not set back (F-STATE.001). The program holds a state
//! registry with one entry for each value that it keeps ([`registry`], [`RegistryEntry`]); the
//! build compares it with the rows of the sections "State" of the rule files and stops for an
//! entry that no row holds or that has another part (F-STATE.002), and for the values that
//! F-STATE.004, F-STATE.005 and F-STATE.017 place.
//!
//! The [`World`] of a match holds the two parts apart, each state value as a column of state
//! entries in ascending order of their owners. Collections are lists and ordered maps only
//! ([`List`], [`OrderedMap`], F-STATE.007, F-STATE.008), and every walk goes through the entries
//! that existed when it started (F-STATE.016). Things receive their identifiers from
//! `state.next_identifier` (F-STATE.010); a rule acts on cells row by row (F-STATE.009), on things
//! in ascending order of their identifiers (F-STATE.011) and on players in ascending order of
//! their player numbers (F-STATE.014).
//!
//! A rule receives an [`Access`] that gives it only the state values that its declaration names
//! (F-STATE.015, [`declaration!`](crate::declaration)); the build checks the declaration of every
//! rule of a step (F-STATE.006). The tick loop receives the world state as a [`WorldInTick`],
//! which only [`World::compute_tick`] makes and through which only an [`Access`] reaches a state
//! value. A kind of thing ([`ThingKind`]) lists the state values of its things, which a rule that
//! creates or removes such a thing names for changing. An event that a rule reports to another
//! system is held in the event list of the tick, which is no state value and is empty at the start
//! and at the end of every tick (F-STATE.003, F-STATE.018).
//!
//! Task PP1-09.

mod access;
mod collections;
mod declaration;
mod registry;
mod store;
mod thing;
mod value;
pub mod values;

pub use access::{
    Access, CellWalk, Changing, CommandRule, StepRule, ThingWalk, command_rule, step_rule,
};
pub use collections::{Key, List, ListWalk, MapWalk, OrderedMap};
pub use declaration::{
    Changes, Declaration, DeclarationFailure, Reads, check_declaration, require_declaration,
};
pub use registry::{
    LEDGER_BY_NAME, PROGRAM, REVERSIBLE_BY_NAME, ROWS, RegistryEntry, RegistryFailure, Row, check,
    registry, registry_with,
};
pub use store::{Column, Event, World, WorldInTick, value_in};
pub use thing::{ChangesAll, ThingKind, ThingValues};
pub use value::{Cell, Declared, Holder, Owner, OwnerKind, Part, StateData, StateValue, same_name};
