//! Prototype of task PP2-03: memory, snapshot size, and time to restore and
//! replay in a scripted match with digging and water (GDD §15.2, §15.4,
//! §19.4, §19.5; PLAN.md risk RT-03; spec/F2-state-snapshots.md).

pub mod fixed;
pub mod params;
pub mod run;
pub mod server;
pub mod snap;
pub mod soil;
pub mod state;
pub mod water;
pub mod world;
