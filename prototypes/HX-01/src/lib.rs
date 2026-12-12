//! Measurement prototype of task HX-01: the same scenarios on a square grid and on a hexagonal
//! grid with the same number of cells. The library uses whole numbers only, ordered collections
//! only and no standard library, as `crates/sim` must (GDD §19.4). Only the binary `src/main.rs`
//! uses the standard library, to read the clock and print.
#![no_std]
extern crate alloc;

pub mod grid;
pub mod params;
pub mod path;
pub mod rng;
pub mod sight;
pub mod sight2;
pub mod path2;
pub mod hpa;
pub mod terrain;
pub mod water;
pub mod units;
pub mod targets;
pub mod fog;
pub mod sight3;
pub mod targets2;
pub mod targets_keep;
pub mod sight_tree;
pub mod sight_line;
pub mod crp;
pub mod lgraph;
pub mod alt;
pub mod alt_par;
pub mod water3;
pub mod sight_obs;
pub mod sight_keep;
pub mod tick_exact;
pub mod water_keep;
pub mod route_ref;
