//! # Allocations
//!
//! What a run on a catalogue of the time module allocates, counted per
//! thread by a global allocator: nothing, the clock and the sleeps of the
//! OS included, interruptible or not. Alone in its binary, the allocator
//! being process-wide.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    sync::{Arc, atomic::AtomicBool},
    time::Duration,
};

use io_free::{app, io::Io, run::Run};
use io_time::{TimeAsk, TimeInterrupted, TimeIo};
use io_time_std::TimeHostStd;

app! {
    time: io_time_std;
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Counts the allocations and reallocations of the current thread.
struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|n| n.set(n.get() + 1));
        // SAFETY: forwarded as is.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwarded as is.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let _ = REALLOCS.try_with(|n| n.set(n.get() + 1));
        // SAFETY: forwarded as is.
        unsafe { System.realloc(ptr, layout, size) }
    }
}

thread_local! {
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
    static REALLOCS: Cell<usize> = const { Cell::new(0) };
}

/// What `f` did to the heap of this thread: its allocations and
/// reallocations.
fn count<T>(f: impl FnOnce() -> T) -> (T, (usize, usize)) {
    let (allocs, reallocs) = (ALLOCS.get(), REALLOCS.get());
    let out = f();
    (out, (ALLOCS.get() - allocs, REALLOCS.get() - reallocs))
}

/// Reads the clock, sleeps, reads it again.
async fn nap<V: TimeIo>(io: Io<V>) -> Result<Duration, TimeInterrupted> {
    let before = io.now().await;
    io.sleep(Duration::from_millis(2)).await?;
    Ok(io.now().await - before)
}

/// A run on the catalogue allocates nothing of its own, the OS's clock
/// and sleep included.
#[test]
fn a_catalogue_run_allocates_nothing() {
    let mut app = App::new(&());

    let (slept, heap) = count(|| app.run(nap));

    assert!(slept.unwrap() >= Duration::from_millis(2));
    assert_eq!(heap, (0, 0));
}

/// The same with the module replaced by an interruptible one, its sleep
/// stepping to a deadline.
#[test]
fn an_interruptible_sleep_allocates_nothing() {
    let flag = Arc::new(AtomicBool::new(false));
    let mut app = App::new(&());
    app.modules.time = TimeHostStd::interruptible(flag, Duration::from_millis(1));

    let (slept, heap) = count(|| app.run(nap));

    assert!(slept.unwrap() >= Duration::from_millis(2));
    assert_eq!(heap, (0, 0));
}
