//! F114: the menu's side of the account's cloud save (`net::cloud_save`): what goes in it (Challenge mode's progress
//! and Gauntlet's run and best: the campaign; the career stats), read from the saves now and again while the menu is
//! up, and a newer copy from another install written over them, the menu's kept copies read again.

use super::Menu;
use crate::net::cloud_save::{self, Files};
use crate::play::save_game;

/// The saves that go in the cloud save, by the name they have there, with how each is read and written.
const SAVES: [(&str, fn() -> Option<String>, fn(&str) -> Result<(), String>); 3] = [
    ("challenge", save_game::challenge::read, save_game::challenge::write),
    ("gauntlet", save_game::gauntlet::read, save_game::gauntlet::write),
    ("career", save_game::career::read, save_game::career::write),
];

/// The saves as they are on this install (those not made yet left out).
fn local() -> Files {
    SAVES.iter().filter_map(|(name, read, _)| Some((name.to_string(), read()?))).collect()
}

/// Each save's text in `f`: empty (nothing saved) for one it doesn't hold.
fn texts(f: &Files) -> impl Iterator<Item = (&'static str, String)> + '_ {
    SAVES.iter().map(|(name, _, _)| (*name, f.get(*name).cloned().unwrap_or_default()))
}

/// A newer copy's saves written over this install's, and the menu's kept copies read again.
fn apply(m: &mut Menu, f: &Files) {
    for ((name, text), (_, _, write)) in texts(f).zip(SAVES.iter()) {
        if let Err(e) = write(&text) {
            bevy::log::warn!("cloud save: {name}: {e}");
        }
    }
    super::challenge_screen::reread(m);
    super::gauntlet::reread();
    crate::play::player_stats::reread();
    bevy::log::info!("cloud save: a newer copy from another install is in use");
}

/// Every frame the menu is up (`Menu::profile_due`): the cloud save kept up to date (it looks at the saves every few
/// seconds and talks to the server only at launch and after a change; nothing without an account code).
pub(super) fn due(m: &mut Menu) {
    // the tests never reach the network or the player's account
    if cfg!(test) {
        return;
    }
    if let Some(f) = cloud_save::sync(local) {
        apply(m, &f);
    }
}

#[cfg(test)]
#[path = "cloud_save_tests.rs"]
mod tests;
