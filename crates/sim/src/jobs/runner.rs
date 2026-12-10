//! The jobs of a parallel rule as the embedding program sees them, and the way in which it runs
//! them (F-JOBS.005).
//!
//! The simulation has no threads of its own: it is written without the standard library, which
//! is the part of Rust that starts threads (GDD §19.3). The embedding program, which embeds the
//! library, implements [`JobRunner`] and runs the jobs of each parallel rule on the thread count
//! that it chooses. N-SERVER.018 states the thread count of the server programs, and N-FFI.003
//! and N-FFI.010 the function `run_jobs` of the caller table of the C interface, through which a
//! program that embeds the library through C runs them: it calls a job function once for each
//! job number, which is the place of the job in the list that [`JobRunner::run_jobs`] receives.

/// One job of a parallel rule (F-JOBS.001), as the embedding program sees it: a piece of work
/// that can be sent to another thread and run there. Its result stays in the job until the
/// parallel rule merges it (F-JOBS.004).
pub trait Job: Send {
    /// Goes through the cells of the region of the job (F-JOBS.003). A job that has ended does
    /// nothing when it is run again, so that it ends with the same result however often it runs.
    /// Rule: F-JOBS.003, F-JOBS.005
    fn run(&mut self);
}

/// The way in which the embedding program runs the jobs of a parallel rule (F-JOBS.005).
pub trait JobRunner {
    /// Runs each job of `jobs` on the threads and in the order that the embedding program
    /// chooses, and returns when every job that it started has ended. The jobs stand in `jobs` in
    /// ascending region number; nothing that the result of the parallel rule depends on is
    /// taken from the order in which they start or end. A job that the runner does not run is
    /// run by the parallel rule on the calling thread after the runner has returned, and a job
    /// that the runner runs twice ends the first time, so that the result is the same whatever
    /// the runner does.
    /// Rule: F-JOBS.005
    fn run_jobs(&self, jobs: &mut [&mut dyn Job]);
}

/// A runner of one thread: the calling thread runs the jobs one after another, in ascending
/// region number. It starts no thread of the operating system, so that a program without one,
/// and a test, can use it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct OneThread;

impl JobRunner for OneThread {
    /// Rule: F-JOBS.005
    fn run_jobs(&self, jobs: &mut [&mut dyn Job]) {
        for job in jobs.iter_mut() {
            job.run();
        }
    }
}
