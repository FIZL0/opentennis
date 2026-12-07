//! T123: the heavy tests' turns. The tests that play whole matches (online matches, the 50 Hz recordings, the saved
//! match) each hold 0.5-1.2 GB while they run; overlapping freely they took the test binary to 3 GB and the merge's
//! memory watch ended the run. Each one takes a heavy turn of its own size before it builds anything big, and the
//! turns in use add up to at most a budget ([`BUDGET_MB`]): two of the 500-600 MB tests at once, the bigger ones alone.
//!
//! A turn belongs to the test's thread and is given back when the thread ends (pass, fail or panic): libtest runs each
//! test on a thread of its own (a harness that ran tests one after another on one thread would hold the first turn to
//! the end). Lock order, so turns can't wait on each other in a ring: a test that takes the European disc's lock
//! (`fifty_hz::EU_DISC`) takes it before its heavy turn and never again after (the turn outlives the lock); the heavy
//! turn comes before an online match turn.
//!
//! The turns alone don't do it: glibc gives each thread that allocates a heap of its own (up to 8 per core), and a
//! heavy test's freed memory stays in its threads' heaps, so the test binary still reached 3 GB on 5 test threads with
//! never more than one or two heavy tests at a time. So the test binary keeps to two heaps (as `MALLOC_ARENA_MAX=2`
//! would) and hands freed memory back to the system when a heavy turn ends.
//!
//! T147: the budget only counts this binary. Under the merge gate other slots' builds and tests share the machine,
//! and when they took its free memory under the runner's floor (`[run] min_free_mem_gb`, 4 GB) its guard ended the
//! run's biggest process: this test binary at 1.2 GB (M213's merge, 2026-12-07), though no test misbehaved. So a heavy
//! turn also waits until the machine has its size free over that floor ([`machine_has_room`]), for at most
//! `HST_TEST_MEM_WAIT` s (300), and then goes anyway: a machine that never has the room still runs its tests.

use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

/// The turns' budget in MB: the most the heavy tests running at once may hold together.
const BUDGET_MB: u32 = 1200;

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
    let mb = mb.min(BUDGET_MB);
    let (used, freed) = &IN_USE;
    // The memory wait's clock starts once the turn first fits the budget, so the budget's queue doesn't use it up.
    let mut give_up = None;
    let mut n = used.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        n = freed.wait_while(n, |n| *n + mb > BUDGET_MB).unwrap_or_else(|e| e.into_inner());
        let give_up = *give_up.get_or_insert_with(|| Instant::now() + Duration::from_secs(env_u64("HST_TEST_MEM_WAIT", 300)));
        let just_given = JUST_GIVEN.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|(at, _)| at.elapsed() < SETTLE).map(|(_, mb)| mb).sum();
        if Instant::now() >= give_up || machine_has_room(available_mb(), floor_mb(), mb, just_given) {
            break;
        }
        // Lets go of the turns' lock while it waits, so a turn that ends (or a smaller one that fits) isn't held up.
        n = freed.wait_timeout(n, Duration::from_millis(250)).unwrap_or_else(|e| e.into_inner()).0;
    }
    *n += mb;
    drop(n);
    let mut given = JUST_GIVEN.lock().unwrap_or_else(|e| e.into_inner());
    given.retain(|(at, _)| at.elapsed() < SETTLE);
    given.push((Instant::now(), mb));
    drop(given);
    HELD.set(Some(Turn(mb)));
}

/// How long a new heavy test takes to build what it holds, about: until then the machine's free memory doesn't show
/// it yet, so the next turn counts it as taken.
const SETTLE: Duration = Duration::from_secs(5);

/// The turns given in the last [`SETTLE`]: when, and their MB.
static JUST_GIVEN: Mutex<Vec<(Instant, u32)>> = Mutex::new(Vec::new());

/// Whether a heavy turn of `mb` fits the machine: `available` MB free now, less the `just_given` MB of turns whose tests
/// haven't built their memory yet, keeps `floor` MB free after it. With no reading (`None`: not Linux) it fits.
fn machine_has_room(available: Option<u64>, floor: u64, mb: u32, just_given: u32) -> bool {
    available.is_none_or(|free| free >= floor + u64::from(mb) + u64::from(just_given))
}

/// The runner's free-memory floor in MB: `HST_CHECK_MEM_FLOOR` GB (`tools/slot.sh` sets it from `runner.toml`), else 4.
fn floor_mb() -> u64 {
    env_u64("HST_CHECK_MEM_FLOOR", 4) * 1024
}

fn env_u64(name: &str, default: u64) -> u64 {
    std::env::var(name).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(default)
}

/// The machine's free memory in MB (the kernel's `MemAvailable`), if it can be read.
fn available_mb() -> Option<u64> {
    meminfo_available_mb(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

/// `MemAvailable` in MB from the text of `/proc/meminfo` (which gives it in kB).
fn meminfo_available_mb(meminfo: &str) -> Option<u64> {
    let line = meminfo.lines().find_map(|l| l.strip_prefix("MemAvailable:"))?;
    Some(line.split_whitespace().next()?.parse::<u64>().ok()? / 1024)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Turns that don't fit the budget together wait for room, and a thread's turn comes back when its thread ends
    /// (else the six threads' turns, never given back, would leave the later ones and the binary's heavy tests waiting).
    #[test]
    fn heavy_turns_stay_within_the_budget() {
        static HERE: AtomicU32 = AtomicU32::new(0);
        static MOST: AtomicU32 = AtomicU32::new(0);
        let threads: Vec<_> = (0..6)
            .map(|_| {
                std::thread::spawn(|| {
                    take(BUDGET_MB / 2 + 1); // two never fit at once
                    take(1); // already holds one: keeps it
                    assert!(*IN_USE.0.lock().unwrap() <= BUDGET_MB);
                    MOST.fetch_max(HERE.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                    std::thread::sleep(std::time::Duration::from_millis(5));
                    HERE.fetch_sub(1, Ordering::SeqCst);
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        assert_eq!(MOST.load(Ordering::SeqCst), 1, "turns over half the budget one at a time");
    }

    /// T147: a turn fits the machine only with its own size and the turns just given free over the floor.
    #[test]
    fn heavy_turns_leave_the_floor_free() {
        assert!(machine_has_room(Some(4096 + 470), 4096, 470, 0));
        assert!(!machine_has_room(Some(4096 + 469), 4096, 470, 0));
        assert!(!machine_has_room(Some(4096 + 470), 4096, 470, 1), "a turn just given counts as taken");
        assert!(machine_has_room(None, 4096, 1200, 0), "no reading: no wait");
        let meminfo = "MemTotal:       31457280 kB\nMemFree:          524288 kB\nMemAvailable:   14680064 kB\n";
        assert_eq!(meminfo_available_mb(meminfo), Some(14336));
        assert_eq!(meminfo_available_mb("MemTotal: 1 kB\n"), None);
    }
}
