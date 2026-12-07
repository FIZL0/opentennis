//! T123: the heavy tests' turns. The tests that play whole matches (online matches, the 50 Hz recordings, the saved
//! match) each hold 0.5-1.2 GB while they run; overlapping freely they took the test binary to 3 GB and the merge's
//! memory watch ended the run. Each one takes a heavy turn of its own size before it builds anything big, and the
//! turns in use add up to at most a budget (1200 MB, `HST_HEAVY_MB` overrides it): two of the 500-600 MB tests at
//! once, the bigger ones alone.
//!
//! A turn belongs to the test's thread and is given back when the thread ends (pass, fail or panic): libtest runs each
//! test on a thread of its own. Lock order, so turns can't wait on each other in a ring: the European disc's lock
//! (`fifty_hz::EU_DISC`) before the heavy turn, the heavy turn before an online match turn.
//!
//! The turns alone don't do it: glibc gives each thread that allocates a heap of its own (up to 8 per core), and a
//! heavy test's freed memory stays in its threads' heaps, so the test binary still reached 3 GB on 5 test threads with
//! never more than one or two heavy tests at a time. So the test binary keeps to two heaps (as `MALLOC_ARENA_MAX=2`
//! would) and hands freed memory back to the system when a heavy turn ends.

use std::sync::{Condvar, Mutex};

/// The turns' budget in MB: the most the heavy tests running at once may hold together.
fn budget() -> u32 {
    std::env::var("HST_HEAVY_MB").ok().and_then(|v| v.parse().ok()).filter(|&n| n > 0).unwrap_or(1200)
}

/// The MB the heavy tests running now hold, and the wait for room.
static IN_USE: (Mutex<u32>, Condvar) = (Mutex::new(0), Condvar::new());

/// A heavy turn of `mb`, given back on drop.
struct Turn(u32);

impl Drop for Turn {
    fn drop(&mut self) {
        let (used, freed) = &IN_USE;
        *used.lock().unwrap_or_else(|e| e.into_inner()) -= self.0;
        freed.notify_all();
        give_back_freed();
    }
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
unsafe extern "C" {
    fn mallopt(param: i32, value: i32) -> i32;
    fn malloc_trim(pad: usize) -> i32;
}

/// glibc's `M_ARENA_MAX`: the most heaps its threads share.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
const M_ARENA_MAX: i32 = -8;

/// Two heaps for the whole test binary, set as it loads (before any test thread allocates).
#[cfg(all(target_os = "linux", target_env = "gnu"))]
extern "C" fn two_heaps() {
    // SAFETY: a glibc tuning call with a valid parameter, made before other threads exist.
    unsafe { mallopt(M_ARENA_MAX, 2) };
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[used]
#[unsafe(link_section = ".init_array")]
static TWO_HEAPS: extern "C" fn() = two_heaps;

/// Hands the heaps' free memory back to the system (a finished heavy test's), so the binary's size follows the heavy
/// tests running now.
fn give_back_freed() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: glibc's own call, safe from any thread.
    unsafe {
        malloc_trim(0);
    }
}

thread_local! {
    /// This test's heavy turn, once it has one.
    static HELD: std::cell::RefCell<Option<Turn>> = const { std::cell::RefCell::new(None) };
}

/// Waits for a heavy turn of `mb` (this test's peak when run alone, about) and keeps it to the end of the test. A test
/// that holds one already keeps the one it has, so call it with the test's biggest size first. A size over the budget
/// counts as the whole budget: that test runs with no other heavy one.
pub(super) fn take(mb: u32) {
    if HELD.with_borrow(Option::is_some) {
        return;
    }
    let mb = mb.min(budget());
    let (used, freed) = &IN_USE;
    let mut n = freed.wait_while(used.lock().unwrap_or_else(|e| e.into_inner()), |n| *n + mb > budget()).unwrap_or_else(|e| e.into_inner());
    *n += mb;
    drop(n);
    HELD.set(Some(Turn(mb)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Turns over the budget wait for room, and a thread's turn comes back when its thread ends (else the six
    /// threads' turns, never given back, would leave the binary's other heavy tests waiting).
    #[test]
    fn heavy_turns_stay_within_the_budget() {
        let peak = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let threads: Vec<_> = (0..6)
            .map(|_| {
                let peak = peak.clone();
                std::thread::spawn(move || {
                    take(1);
                    take(budget()); // already holds one: keeps it
                    let now = *IN_USE.0.lock().unwrap();
                    peak.fetch_max(now, std::sync::atomic::Ordering::Relaxed);
                    std::thread::sleep(std::time::Duration::from_millis(5));
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        assert!(peak.load(std::sync::atomic::Ordering::Relaxed) <= budget());
    }
}
