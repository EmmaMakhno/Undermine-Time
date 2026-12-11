//! The match server (GDD §19.3, §19.6, `N1-protocol-server-bridge.md`, system `N-SERVER`): the
//! library that holds the world state of a match, has the rules of `crates/sim` evaluated,
//! receives commands and hands each player its view. The headless server program and the
//! in-process server of `crates/godot-bridge` run this one library (N-SERVER.001).
//!
//! A transport hands the server what reaches it through an [`Inbox`] and takes the byte sequences
//! that the server sends with [`Server::take_sent`] (N-SERVER.002). [`Server::run`] goes on until
//! the server waits: it handles what reaches it at once, and computes each tick whose due time
//! the clock has reached, with the acts between two ticks (N-SERVER.012, N-SERVER.013).
//!
//! This is the first version (task PP1-13). The library `crates/sim` holds no command registry,
//! no event function and no match setup yet: the embedding program gives the server these through
//! [`Program`] and [`report_to_view`]. The pauses, a surrender, the direct requests, the server
//! started without clients (a match file) and the network transport are not built; the result
//! section of `docs/tasks/PP1-13.md` lists what is built.

pub use protocol;
pub use sim;

mod program;
mod server;
mod system;

pub use program::{CommandContent, CommandEntry, Form, MatchStart, Program, report_to_view};
pub use server::{Act, ConnectionId, Inbox, Incoming, Server, Waits, tick_duration};
pub use system::{
    Clock, RandomSource, SystemClock, SystemRandom, nanoseconds_per_second, reported_processors,
    thread_count,
};
