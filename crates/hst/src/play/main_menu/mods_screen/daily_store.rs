//! F59: what the Daily challenge asks of the Mods page: the store's listing (the day draws its computer players from
//! it), a drawn store character downloaded through the page's own queue, how each download is going, and whether the
//! Reload that brings it onto the roster is still going.

use super::super::{Effect, Menu};
use crate::modstore::Entry;

/// The store's listing once read (the store couldn't be reached: an empty one).
pub(in crate::play::main_menu) fn store_list(m: &Menu) -> Option<&[Entry]> {
    m.add.store.as_deref()
}

/// Store download `key`'s tag (Queued, Downloading, Installed, Error), since the game started.
pub(in crate::play::main_menu) fn store_job(m: &Menu, key: &str) -> Option<&'static str> {
    m.add.jobs.get(key).map(|j| j.0)
}

/// What store download `key` says of itself while it's going (how much has arrived).
pub(in crate::play::main_menu) fn store_job_words(m: &Menu, key: &str) -> Option<String> {
    m.add.jobs.get(key).filter(|j| matches!(j.0, "Queued" | "Downloading")).map(|j| j.1.clone())
}

/// A Reload is under way.
pub(in crate::play::main_menu) fn store_reloading(m: &Menu) -> bool {
    m.add.reloading.is_some()
}

impl Menu {
    /// The listed store mod `key` downloaded and installed (queued behind any under way; true: it's on its way, or
    /// already was), as Browse's ✕ does; false: the listing hasn't it.
    pub(in crate::play::main_menu) fn store_install_key(&mut self, key: &str, out: &mut Vec<Effect>) -> bool {
        let Some(e) = self.add.store.iter().flatten().find(|e| e.key() == key).cloned() else { return false };
        if !self.add.queue.iter().chain(&self.add.doing).any(|q| q.key() == key) {
            self.install(e, out);
        }
        true
    }
}

/// The tests' store: its listing in, a download's outcome, a Reload ended.
#[cfg(test)]
impl Menu {
    pub(in crate::play::main_menu) fn store_listed(&mut self, list: Vec<Entry>) {
        self.add.store = Some(list);
    }

    pub(in crate::play::main_menu) fn store_finished(&mut self, key: &str, r: Result<String, String>) {
        self.add.finish(key, &r);
    }

    pub(in crate::play::main_menu) fn store_reloaded(&mut self) {
        self.add.reloading = None;
    }
}

/// F59: whether the store's listing is being read (asked for, not in yet).
pub(in crate::play::main_menu) fn store_reading(m: &Menu) -> bool {
    m.add.store.is_none() && m.add.busy
}
