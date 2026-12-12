//! Parallel jobs (`spec/F1-numbers-time-jobs.md`, system `F-JOBS`, GDD §19.3 and §19.4).
//!
//! A rule whose statement says that its work is parallel divides its work into jobs, one job
//! for each region of the map (F-JOBS.001). [`Regions`] divides the map into regions of
//! `sim.job.region_size` columns and `sim.job.region_size` rows of hexagonal cells and numbers
//! them row by row (F-JOBS.001, F-JOBS.002). [`MapShape`] states which pairs of a column number
//! and a row number are cells of the map, the shorter odd rows of `terrain.short_odd_rows`
//! included (W-TERRAIN.005, W-TERRAIN.019, W-TERRAIN.024); a region holds only cells of the map.
//! [`MapShape::neighbouring_cells`] and [`CellWork::neighbouring_cells`] give the six
//! neighbouring cells of a cell, which depend on whether its row number is even or odd
//! (W-TERRAIN.021).
//!
//! A [`ParallelRule`] holds the work of one cell: a function that reads the world as it is when
//! the first job of the rule starts and the parameters of the rule and, for the cell that the
//! job is going through, writes values of that cell and makes reports (F-JOBS.003, F-JOBS.007).
//! A job goes through the cells of its region row by row. It receives the world for reading and
//! a [`CellWork`] for the cell, which gives the parameters for reading, and nothing else: no
//! `Pass` of the tick loop and no `random.state`, so it can make no draw (F-JOBS.006).
//!
//! The embedding program runs the jobs through a [`JobRunner`] on the thread count that it
//! chooses and in the order that it chooses (F-JOBS.005). When all jobs have ended, the values
//! written become state values region by region in ascending region number, and the reports of
//! all jobs form one list in the order of their cells (F-JOBS.004). The parallel rule then applies
//! the reports one after another in that order, in the same call and so in the same step, and
//! keeps none: no public function returns the list (F-JOBS.007). The state after the merge and
//! the merged list are the same for every thread count and every order of the jobs.
//!
//! Tasks PP1-11 and HX-16.

mod parallel;
mod regions;
mod runner;

pub use parallel::{CellWork, ParallelRule, Report};
pub use regions::{MapCell, MapShape, NEIGHBOURING_POSITIONS, Region, Regions};
pub use runner::{Job, JobRunner, OneThread};
