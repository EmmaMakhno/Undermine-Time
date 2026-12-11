//! What the server reads from the operating system: a clock, the random source, and the count of
//! processors. A test build gives the server a test clock and a test random source instead
//! (section 9 of `N1-protocol-server-bridge.md`).

use std::io::Read;
use std::time::{Duration, Instant};

/// A clock that never goes backwards, read in whole nanoseconds (N-SERVER.013, F-SETUP.029).
pub trait Clock {
    /// The reading of the clock in nanoseconds.
    fn now(&self) -> i128;

    /// Waits until the reading is not below `due`. A clock whose reading is not below `due`
    /// already returns at once.
    fn wait_until(&mut self, due: i128);
}

/// The random source of the operating system: the interface through which the operating system
/// gives a program random bytes that are fit for cryptographic keys (N-SERVER.007).
pub trait RandomSource {
    /// Fills `bytes`, or reports a failure with `false`. A failure gives no byte.
    fn fill(&mut self, bytes: &mut [u8]) -> bool;
}

/// The clock of the operating system that never goes backwards, counted from the moment at which
/// the server program made it.
pub struct SystemClock {
    start: Instant,
}

impl SystemClock {
    /// A clock that reads 0 now.
    pub fn new() -> SystemClock {
        SystemClock {
            start: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> SystemClock {
        SystemClock::new()
    }
}

impl Clock for SystemClock {
    fn now(&self) -> i128 {
        i128::try_from(self.start.elapsed().as_nanos()).unwrap_or(i128::MAX)
    }

    fn wait_until(&mut self, due: i128) {
        let now = self.now();
        if now < due {
            let wait = u64::try_from(due - now).unwrap_or(u64::MAX);
            std::thread::sleep(Duration::from_nanos(wait));
        }
    }
}

/// The random source of the operating system. On a system of the family Unix it reads the device
/// `/dev/urandom`; on every other system it reports a failure, so that the server rejects a setup
/// of a client (act (b) of N-SERVER.007). The interface of Windows is a hand-off of this first
/// version (see `docs/tasks/PP1-13.md`).
pub struct SystemRandom;

impl RandomSource for SystemRandom {
    fn fill(&mut self, bytes: &mut [u8]) -> bool {
        if cfg!(unix) {
            std::fs::File::open("/dev/urandom")
                .and_then(|mut device| device.read_exact(bytes))
                .is_ok()
        } else {
            false
        }
    }
}

/// The thread count of the jobs of a parallel rule: the count of processors that the operating
/// system reports, and 1 if it reports no count or a count below 1.
/// Rule: N-SERVER.018
pub fn thread_count(reported: Option<usize>) -> usize {
    match reported {
        Some(count) if count >= 1 => count,
        _ => 1,
    }
}

/// The count of processors that the operating system reports, if it reports one.
pub fn reported_processors() -> Option<usize> {
    std::thread::available_parallelism()
        .ok()
        .map(std::num::NonZero::get)
}

/// The count of nanoseconds of one second.
pub fn nanoseconds_per_second() -> i128 {
    i128::try_from(Duration::from_secs(1).as_nanos()).unwrap_or(i128::MAX)
}
