//! The match server (GDD §19.3, §19.6): the library that holds the world state of a match, has
//! the rules of `crates/sim` evaluated, receives commands and hands each player its view.
//! The headless server program and the in-process server of `crates/godot-bridge` run this one
//! library (N-SERVER.001). Task PP1-13 builds its first version.

pub use protocol;
pub use sim;
