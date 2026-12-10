//! The C interface over `crates/sim` (GDD §19.8, `N1-protocol-server-bridge.md`): a static
//! library without the standard library of Rust (N-FFI.001), for consoles whose Godot cannot load
//! a library at runtime. No program of the game for Windows, macOS or Linux holds it.
//!
//! This version holds what the static library needs to be built at all: the allocator of its
//! build, which takes memory through the caller table, and its panic handler, which ends the
//! program through `ut_abort` (N-FFI.003). The functions of N-FFI.002 and the header file are
//! built by task PP1-15.

#![no_std]

use core::alloc::{GlobalAlloc, Layout};
use core::ffi::c_void;
use core::ptr;
use core::sync::atomic::{AtomicPtr, Ordering};

// The library depends on crates/sim (N-FFI.001).
use sim as _;

/// The function that `run_jobs` calls once for each job (N-FFI.010).
#[allow(non_camel_case_types)]
pub type ut_job_function = Option<unsafe extern "C" fn(context: *mut c_void, job_number: i64)>;

type AllocateFunction = unsafe extern "C" fn(byte_count: i64, alignment: i64) -> *mut c_void;
type ReleaseFunction = unsafe extern "C" fn(pointer: *mut c_void, byte_count: i64, alignment: i64);
type RunJobsFunction =
    unsafe extern "C" fn(job_count: i64, job: ut_job_function, context: *mut c_void);

/// The caller table: the three function pointers that the calling program supplies (N-FFI.003),
/// with the members of N-FFI.010 in their order.
#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ut_caller_table {
    pub allocate: Option<AllocateFunction>,
    pub release: Option<ReleaseFunction>,
    pub run_jobs: Option<RunJobsFunction>,
}

/// The copies of the three pointers of the caller table that all matches of the library use
/// (N-FFI.003, N-FFI.004). Each is the null pointer until a caller table is kept. They are values
/// of the library `crates/sim-ffi`, outside the library `crates/sim` (N-SERVER.022).
static ALLOCATE: AtomicPtr<()> = AtomicPtr::new(ptr::null_mut());
static RELEASE: AtomicPtr<()> = AtomicPtr::new(ptr::null_mut());
static RUN_JOBS: AtomicPtr<()> = AtomicPtr::new(ptr::null_mut());

/// Keeps copies of the three pointers of a caller table; the library does not read the table
/// afterwards.
/// Rule: N-FFI.003
#[cfg_attr(not(test), allow(dead_code))]
fn keep_caller_table(table: &ut_caller_table) {
    let address = |pointer: Option<*mut ()>| pointer.unwrap_or(ptr::null_mut());
    ALLOCATE.store(
        address(table.allocate.map(|function| function as *mut ())),
        Ordering::Release,
    );
    RELEASE.store(
        address(table.release.map(|function| function as *mut ())),
        Ordering::Release,
    );
    RUN_JOBS.store(
        address(table.run_jobs.map(|function| function as *mut ())),
        Ordering::Release,
    );
}

/// The allocator of the build of the library (N-FFI.003): it takes every byte of memory through
/// `allocate` of the caller table and gives it back through `release`. Without a caller table it
/// takes no memory. An allocation that returns the null pointer ends in the panic handler.
struct CallerTableAllocator;

unsafe impl GlobalAlloc for CallerTableAllocator {
    /// Takes the memory of `layout` through `allocate`, with its count of bytes and its alignment.
    /// Rule: N-FFI.003
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let function = ALLOCATE.load(Ordering::Acquire);
        let (Ok(byte_count), Ok(alignment)) =
            (i64::try_from(layout.size()), i64::try_from(layout.align()))
        else {
            return ptr::null_mut();
        };
        if function.is_null() {
            return ptr::null_mut();
        }
        // SAFETY: a non-null value of ALLOCATE is the pointer of an `AllocateFunction` that
        // `keep_caller_table` stored.
        let allocate = unsafe { core::mem::transmute::<*mut (), AllocateFunction>(function) };
        // SAFETY: the calling program supplies `allocate` for this use (N-FFI.003).
        unsafe { allocate(byte_count, alignment) }.cast()
    }

    /// Gives memory back through `release`, with the same count of bytes and the same alignment
    /// with which it was taken.
    /// Rule: N-FFI.003
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        let function = RELEASE.load(Ordering::Acquire);
        let (Ok(byte_count), Ok(alignment)) =
            (i64::try_from(layout.size()), i64::try_from(layout.align()))
        else {
            return;
        };
        if function.is_null() {
            return;
        }
        // SAFETY: a non-null value of RELEASE is the pointer of a `ReleaseFunction` that
        // `keep_caller_table` stored.
        let release = unsafe { core::mem::transmute::<*mut (), ReleaseFunction>(function) };
        // SAFETY: `pointer` was returned by `allocate` with the same count and alignment.
        unsafe { release(pointer.cast(), byte_count, alignment) }
    }
}

// The test harness supplies an allocator and a panic handler of its own.
#[cfg(not(test))]
#[global_allocator]
static ALLOCATOR: CallerTableAllocator = CallerTableAllocator;

#[cfg(not(test))]
unsafe extern "C" {
    /// The function that the calling program defines and that does not return to the library
    /// (N-FFI.010).
    fn ut_abort() -> !;
}

/// The panic handler of the library ends the program through `ut_abort`.
/// Rule: N-FFI.003
#[cfg(not(test))]
#[panic_handler]
fn panic(_information: &core::panic::PanicInfo) -> ! {
    // SAFETY: the calling program defines `ut_abort` (N-FFI.010).
    unsafe { ut_abort() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::{AtomicI64, AtomicU8};

    static BLOCK: AtomicU8 = AtomicU8::new(0);
    static ALLOCATED_BYTES: AtomicI64 = AtomicI64::new(0);
    static ALLOCATED_ALIGNMENT: AtomicI64 = AtomicI64::new(0);
    static RELEASED_BYTES: AtomicI64 = AtomicI64::new(0);
    static RELEASED_ALIGNMENT: AtomicI64 = AtomicI64::new(0);
    static RELEASED_POINTER: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

    fn block() -> *mut c_void {
        ptr::from_ref(&BLOCK).cast_mut().cast()
    }

    unsafe extern "C" fn test_allocate(byte_count: i64, alignment: i64) -> *mut c_void {
        ALLOCATED_BYTES.store(byte_count, Ordering::SeqCst);
        ALLOCATED_ALIGNMENT.store(alignment, Ordering::SeqCst);
        block()
    }

    unsafe extern "C" fn test_release(pointer: *mut c_void, byte_count: i64, alignment: i64) {
        RELEASED_POINTER.store(pointer, Ordering::SeqCst);
        RELEASED_BYTES.store(byte_count, Ordering::SeqCst);
        RELEASED_ALIGNMENT.store(alignment, Ordering::SeqCst);
    }

    // Rule: N-FFI.003
    #[test]
    fn the_allocator_takes_and_gives_back_memory_through_the_caller_table() {
        let layout = Layout::from_size_align(24, 8).unwrap();
        // Without a caller table the allocator takes no memory.
        assert!(unsafe { CallerTableAllocator.alloc(layout) }.is_null());

        keep_caller_table(&ut_caller_table {
            allocate: Some(test_allocate),
            release: Some(test_release),
            run_jobs: None,
        });
        let pointer = unsafe { CallerTableAllocator.alloc(layout) };
        assert_eq!(pointer.cast::<c_void>(), block());
        assert_eq!(ALLOCATED_BYTES.load(Ordering::SeqCst), 24);
        assert_eq!(ALLOCATED_ALIGNMENT.load(Ordering::SeqCst), 8);

        unsafe { CallerTableAllocator.dealloc(pointer, layout) };
        assert_eq!(RELEASED_POINTER.load(Ordering::SeqCst), block());
        assert_eq!(RELEASED_BYTES.load(Ordering::SeqCst), 24);
        assert_eq!(RELEASED_ALIGNMENT.load(Ordering::SeqCst), 8);
        assert!(RUN_JOBS.load(Ordering::SeqCst).is_null());
    }
}
