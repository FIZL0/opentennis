//! B824: a custom character's or court's online wire worked out ahead, off the frame. Building one reads the mod's
//! files and hashes its whole pack (tens of MB), which took 50–80 ms on the frame a lobby opened and made its
//! slide-in stutter. Here it runs on a thread of its own; the result lands in `mods_online`'s per-run caches, so the
//! wire built on the frame after that is a cache hit. Until then the lobby sends its placeholder (the donor, the
//! court with no looks yet) and sends again once the wire is ready (`Menu::court_looks_out`, `mod_picks_out`,
//! `rush_picks`).

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;

use crate::mods::Mod;
use crate::mods_court::Court;
use crate::mods_online::{CourtWire, Wire};

/// What is being worked out (`running`) and what is done (`done`), by mod folder and costume (`None`: a court).
#[derive(Default)]
struct Warm {
    running: HashSet<Key>,
    done: HashSet<Key>,
}

type Key = (PathBuf, Option<usize>);

static WARM: Mutex<Option<Warm>> = Mutex::new(None);

/// Whether `key`'s wire is built already; if not, `work` starts building it (once) and this says false until it's done.
fn ready(key: Key, work: impl FnOnce() + Send + 'static) -> bool {
    {
        let mut g = WARM.lock().unwrap();
        let w = g.get_or_insert_with(Warm::default);
        if w.done.contains(&key) {
            return true;
        }
        if !w.running.insert(key.clone()) {
            return false;
        }
    }
    #[cfg(not(any(test, target_arch = "wasm32")))]
    let held = key.clone();
    let finish = move || {
        work();
        let mut g = WARM.lock().unwrap();
        let w = g.get_or_insert_with(Warm::default);
        w.running.remove(&key);
        w.done.insert(key);
    };
    // the browser has no threads to spare, and tests want the answer at once: built where it's asked
    #[cfg(any(test, target_arch = "wasm32"))]
    {
        finish();
        true
    }
    #[cfg(not(any(test, target_arch = "wasm32")))]
    {
        let failed = std::thread::Builder::new().name("wire".into()).spawn(finish).is_err();
        if failed {
            // no thread to be had: counted done, so the caller builds it on the frame, as before
            let mut g = WARM.lock().unwrap();
            let w = g.get_or_insert_with(Warm::default);
            w.running.remove(&held);
            w.done.insert(held);
        }
        failed
    }
}

/// Whether custom character `m`'s wire in `costume` is built (`Wire::of` answers at once); else it starts building.
pub(super) fn wire_ready(m: &Mod, costume: usize) -> bool {
    let costume = costume % m.costumes.len().max(1);
    let owned = m.clone();
    ready((m.dir.clone(), Some(costume)), move || drop(Wire::of(&owned, costume)))
}

/// Whether court mod `c`'s wire is built (`CourtWire::of` answers at once); else it starts building.
pub(super) fn court_ready(c: &Court) -> bool {
    let owned = c.clone();
    ready((c.dir.clone(), None), move || drop(CourtWire::of(&owned)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wire_is_built_once_and_then_ready() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static RUNS: AtomicUsize = AtomicUsize::new(0);
        let key = (PathBuf::from("b824-warm-test"), Some(1));
        assert!(ready(key.clone(), || drop(RUNS.fetch_add(1, Ordering::Relaxed))));
        // done: not built again
        assert!(ready(key, || drop(RUNS.fetch_add(1, Ordering::Relaxed))));
        assert_eq!(RUNS.load(Ordering::Relaxed), 1);
    }
}
