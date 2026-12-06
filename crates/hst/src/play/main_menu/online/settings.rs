//! F55 (concept K10, option 1): Settings › Online & Mods' Name and Relay rows. Both are `online.txt`'s, not
//! `Settings`' (they were the old Online menu's rows). Name's ✕ types it on the keyboard popup over the page. Relay's ✕
//! lists n0's public relays, Off (this network only) and Own relay... (its URL typed on the URL keys); ◀ ▶ step through
//! the ones there are, without the list. Neither changes while the pages are open over a lobby or a select: a relay
//! change stops the network under it.

use super::super::names::NameFrom;
use super::super::options::{self, Opt};
use super::super::{Effect, Menu, Press, Screen};
use super::{Fx, NAME_MAX};
use crate::net::{Online, Relay};

/// The Relay row's list, in order: n0's public relays, none, the player's own (✕ types its URL).
pub(in super::super) const RELAY_CHOICES: [&str; 3] = ["n0 (public)", "Off (LAN)", "Own relay..."];

/// A Relay choice's short hint in its list.
pub(in super::super) fn relay_hint(c: &str) -> &'static str {
    match RELAY_CHOICES.iter().position(|&r| r == c) {
        Some(0) => "for the internet",
        Some(1) => "this network only",
        Some(2) => "type its URL",
        _ => "",
    }
}

/// The relay's words on its row: n0's, Off, or the own relay's host (its start).
pub(super) fn relay_name(cfg: &Online) -> String {
    match &cfg.relay {
        Relay::N0 => RELAY_CHOICES[0].into(),
        Relay::Own(url) => url.trim_start_matches("https://").trim_start_matches("http://").chars().take(18).collect(),
        Relay::Off => RELAY_CHOICES[1].into(),
    }
}

/// `cfg`'s relay's place in [`RELAY_CHOICES`].
fn relay_at(cfg: &Online) -> usize {
    match cfg.relay {
        Relay::N0 => 0,
        Relay::Off => 1,
        Relay::Own(_) => 2,
    }
}

impl Menu {
    /// Whether Name and Relay can't change now: the pages are open over a lobby or a select (`Menu::over`), or a lobby
    /// is up or on its way.
    pub(in super::super) fn online_rows_locked(&self) -> bool {
        self.over.is_some() || self.net.room.is_some() || self.net.go.is_some()
    }

    /// Row `o`'s value on its pill: Name and Relay from `online.txt`, the rest `Settings`'.
    pub(in super::super) fn row_value(&self, o: Opt) -> String {
        let cfg = || self.net.cfg.clone().unwrap_or_default();
        match o {
            Opt::Name => cfg().name,
            Opt::Relay => relay_name(&cfg()),
            _ => self.settings.value(o),
        }
    }

    /// Row `o`'s value as one of its choices (the side panel's and the list's dot): Relay's own relay is "Own
    /// relay...".
    pub(in super::super) fn row_choice(&self, o: Opt) -> String {
        match o {
            Opt::Relay => RELAY_CHOICES[relay_at(&self.net.cfg.clone().unwrap_or_default())].into(),
            _ => self.row_value(o),
        }
    }

    /// Why Name and Relay won't change, under the side panel, while they can't.
    pub(in super::super) fn online_row_note(&self, o: Opt) -> Option<&'static str> {
        (matches!(o, Opt::Name | Opt::Relay) && self.online_rows_locked()).then_some("Change it from the main menu's Settings, outside a lobby or a match's setup.")
    }

    /// A press on the Name or Relay row (`o`); whether it was taken. Relay's list open: ↑ ↓ move (wrapping), ✕ picks,
    /// ○ closes it. Else ✕ on Name types it, ✕ on Relay opens its list, ◀ ▶ on Relay step it; refused (a buzz) while
    /// they can't change.
    pub(in super::super) fn online_row_step(&mut self, o: Opt, k: Press, out: &mut Vec<Effect>) -> bool {
        use Effect::Sound;
        if let Some(j) = self.listing {
            let n = RELAY_CHOICES.len();
            if k.up || k.down {
                self.listing = Some((j + if k.down { 1 } else { n - 1 }) % n);
                out.push(Sound(0));
            } else if k.ok {
                (self.listing, self.editing) = (None, None);
                self.relay_pick(j, out);
            } else if k.back {
                (self.listing, self.editing) = (None, None);
                out.push(Sound(1));
            }
            return true;
        }
        let name = o == Opt::Name;
        if !k.ok && !(k.left || k.right) || name && !k.ok {
            return false;
        }
        if self.online_rows_locked() {
            out.push(Sound(1));
            return true;
        }
        if name {
            self.name_keys_open(None, out);
            return true;
        }
        let cfg = self.net.cfg.get_or_insert_with(Online::default);
        if k.ok {
            (self.editing, self.listing) = (Some(self.settings), Some(relay_at(cfg)));
            out.push(Sound(2));
        } else {
            let mut all = vec![Relay::N0, Relay::Off];
            if !cfg.relay_url.is_empty() {
                all.push(Relay::Own(cfg.relay_url.clone()));
            }
            let at = all.iter().position(|r| *r == cfg.relay).unwrap_or(0) as isize;
            cfg.relay = all[(at + if k.left { -1 } else { 1 }).rem_euclid(all.len() as isize) as usize].clone();
            self.relay_changed(0, out);
        }
        true
    }

    /// Relay's list's choice `j`: that relay (the network restarts on it), or Own relay...'s URL keys.
    fn relay_pick(&mut self, j: usize, out: &mut Vec<Effect>) {
        let cfg = self.net.cfg.get_or_insert_with(Online::default);
        let to = match j {
            0 => Relay::N0,
            1 => Relay::Off,
            _ => {
                self.net.entry = if cfg.relay_url.is_empty() { "https://".into() } else { cfg.relay_url.clone() };
                return self.keys_open(true, out);
            }
        };
        if cfg.relay == to {
            return out.push(Effect::Sound(2));
        }
        cfg.relay = to;
        self.relay_changed(2, out);
    }

    /// The relay changed: the lobbies found go, `online.txt` keeps it, the network stops (it restarts on the new one).
    pub(super) fn relay_changed(&mut self, sound: u8, out: &mut Vec<Effect>) {
        (self.net.list, self.net.finding) = (vec![], 0);
        out.extend([Effect::Sound(sound), Effect::Online(Fx::SaveCfg), Effect::Online(Fx::Off)]);
    }

    /// The name's keyboard popup (`url`: the relay URL's keys) over the page, `entry` already set.
    fn keys_open(&mut self, url: bool, out: &mut Vec<Effect>) {
        (self.net.naming, self.net.url) = (true, url);
        self.net.status.clear();
        self.go(Screen::Code, out);
    }

    /// F85/F88: the online name's keys (Your name) over the page that opened them: Settings' Name row (`from` none),
    /// or the Daily challenge page. One name (`online.txt`'s) and one keyboard for all of them.
    pub(in super::super) fn name_keys_open(&mut self, from: Option<NameFrom>, out: &mut Vec<Effect>) {
        let cfg = self.net.cfg.get_or_insert_with(Online::default);
        self.net.entry = cfg.name.to_ascii_uppercase().chars().take(NAME_MAX).collect();
        self.names.edit_from = from;
        self.keys_open(false, out);
    }

    /// Out of the name's or the relay URL's keys: back on its row of Online & Mods (F85/F88: or on the page that
    /// opened the name's keys).
    pub(super) fn keys_to_settings(&mut self, out: &mut Vec<Effect>) {
        if let Some(from) = self.names.edit_from.take().filter(|_| !self.net.url) {
            (self.net.naming, self.net.url) = (false, false);
            self.net.status.clear();
            out.push(Effect::Sound(1));
            let NameFrom::Daily(was) = from;
            return self.daily_name_back(&was);
        }
        let row = if self.net.url { Opt::Relay } else { Opt::Name };
        (self.screen, self.sel) = (Screen::ModSettings, settings_row(row));
        (self.net.naming, self.net.url) = (false, false);
        self.net.status.clear();
        out.push(Effect::Sound(1));
    }

    /// The page the name's keys are drawn over: Online & Mods on the Name row (Relay's while its URL is typed).
    pub(in super::super) fn under_keys(&self) -> Menu {
        // F85: the Daily challenge page (still open under them)
        if let Some(NameFrom::Daily(_)) = &self.names.edit_from {
            return Menu { screen: Screen::Online, ..self.clone() };
        }
        let row = if self.net.url { Opt::Relay } else { Opt::Name };
        Menu { screen: Screen::ModSettings, sel: settings_row(row), editing: None, listing: None, ..self.clone() }
    }
}

impl Menu {
    /// The home screen Join by code's keys are drawn over: on the tile that opened them, else Match's (M210: Join by
    /// code is no home tile; opened from Find a lobby they're over its list, `under_find`).
    pub(in super::super) fn under_code(&self) -> Menu {
        let at = self.main_at(self.club.came.unwrap_or(super::super::home::Row::Local));
        Menu { screen: Screen::Main, sel: at, ..self.clone() }
    }
}

/// Row `o`'s place on Online & Mods.
fn settings_row(o: Opt) -> usize {
    options::page(Screen::ModSettings).iter().position(|&r| r == o).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::main_menu::Dev;

    fn press(f: impl Fn(&mut Press)) -> Press {
        let mut k = Press::default();
        f(&mut k);
        k
    }

    fn page(row: Opt) -> Menu {
        Menu { screen: Screen::ModSettings, sel: settings_row(row), net: super::super::View { cfg: Some(Online::default()), ..Default::default() }, ..Default::default() }
    }

    fn relay(m: &Menu) -> Relay {
        m.net.cfg.as_ref().unwrap().relay.clone()
    }

    /// Online & Mods opens on Name, then Relay; their values are online.txt's.
    #[test]
    fn name_and_relay_head_online_and_mods() {
        assert_eq!(&options::page(Screen::ModSettings)[..2], [Opt::Name, Opt::Relay]);
        let m = page(Opt::Name);
        assert_eq!((m.row_value(Opt::Name).as_str(), m.row_value(Opt::Relay).as_str(), m.row_choice(Opt::Relay).as_str()), ("Player", "n0 (public)", "n0 (public)"));
        let mut out = vec![];
        let mut t = Menu { screen: Screen::Display, ..Default::default() };
        t.go_tab(Screen::ModSettings, &mut out);
        assert!(out.contains(&Effect::Online(Fx::Cfg)), "{out:?}");
    }

    /// ✕ on Name types it on the keyboard popup; Save keeps it in online.txt and comes back on the Name row; ○ leaves it
    /// as it was.
    #[test]
    fn name_types_and_saves() {
        let mut m = page(Opt::Name);
        m.step(Dev::Keys, press(|k| k.ok = true));
        assert_eq!((m.screen, m.net.naming, m.net.url, m.net.entry.as_str()), (Screen::Code, true, false, "PLAYER"));
        m.net.entry = "SUNNY".into();
        m.sel = super::super::osk::DONE;
        let out = m.step(Dev::Keys, press(|k| k.ok = true));
        assert!(out.contains(&Effect::Online(Fx::SaveCfg)), "{out:?}");
        assert_eq!((m.screen, m.sel, m.net.naming, m.net.cfg.as_ref().unwrap().name.as_str()), (Screen::ModSettings, settings_row(Opt::Name), false, "SUNNY"));
        m.step(Dev::Keys, press(|k| k.ok = true));
        m.net.entry = "RAIN".into();
        m.step(Dev::Keys, press(|k| k.back = true));
        assert_eq!((m.screen, m.sel, m.net.cfg.as_ref().unwrap().name.as_str()), (Screen::ModSettings, settings_row(Opt::Name), "SUNNY"));
        assert_eq!(m.under_keys().screen, Screen::ModSettings);
    }

    /// ◀ ▶ on Relay step n0 → Off → n0 (the own relay only once its URL is set), each saved and the network stopped; ✕
    /// lists them, ✕ on Off picks it, ○ closes the list unchanged.
    #[test]
    fn relay_steps_and_lists() {
        let mut m = page(Opt::Relay);
        let out = m.step(Dev::Keys, press(|k| k.right = true));
        assert_eq!((relay(&m), out.contains(&Effect::Online(Fx::SaveCfg)), out.contains(&Effect::Online(Fx::Off))), (Relay::Off, true, true));
        m.step(Dev::Keys, press(|k| k.right = true));
        assert_eq!(relay(&m), Relay::N0);
        m.step(Dev::Keys, press(|k| k.ok = true));
        assert_eq!(m.listing, Some(0));
        m.step(Dev::Keys, press(|k| k.down = true));
        assert_eq!((m.listing, relay(&m)), (Some(1), Relay::N0));
        m.step(Dev::Keys, press(|k| k.back = true));
        assert_eq!((m.listing, m.editing, relay(&m)), (None, None, Relay::N0));
        m.step(Dev::Keys, press(|k| k.ok = true));
        m.step(Dev::Keys, press(|k| k.down = true));
        let out = m.step(Dev::Keys, press(|k| k.ok = true));
        assert_eq!((m.listing, relay(&m), out.contains(&Effect::Online(Fx::SaveCfg))), (None, Relay::Off, true));
        assert_eq!((m.screen, m.sel), (Screen::ModSettings, settings_row(Opt::Relay)));
    }

    /// Own relay... types a URL: one that parses is the relay from now on (saved, the network restarted), back on the
    /// Relay row; one that doesn't says why; Back leaves the relay as it was.
    #[test]
    fn own_relay_url() {
        let mut m = page(Opt::Relay);
        m.step(Dev::Keys, press(|k| k.left = true));
        assert_eq!(relay(&m), Relay::Off, "no URL yet: n0 and Off only");
        m.step(Dev::Keys, press(|k| k.ok = true));
        m.step(Dev::Keys, press(|k| k.down = true));
        m.step(Dev::Keys, press(|k| k.ok = true));
        assert_eq!((m.screen, m.net.url, m.net.entry.as_str()), (Screen::Code, true, "https://"));
        let save = m.keys().len() + 2;
        m.sel = save;
        m.net.entry = "not a url".into();
        let out = m.step(Dev::Keys, press(|k| k.ok = true));
        assert!(!out.contains(&Effect::Online(Fx::SaveCfg)) && m.screen == Screen::Code && !m.net.status.is_empty());
        m.net.entry = "https://relay.example.org".into();
        let out = m.step(Dev::Keys, press(|k| k.ok = true));
        assert!(out.contains(&Effect::Online(Fx::SaveCfg)) && out.contains(&Effect::Online(Fx::Off)), "{out:?}");
        let url = m.net.cfg.as_ref().unwrap().relay_url.clone();
        assert_eq!((m.screen, m.sel, m.net.url, relay(&m)), (Screen::ModSettings, settings_row(Opt::Relay), false, Relay::Own(url.clone())));
        assert_eq!((m.row_value(Opt::Relay).as_str(), m.row_choice(Opt::Relay).as_str()), ("relay.example.org/", "Own relay..."));
        // ◀ ▶ now reach it; Back from its keys changes nothing
        m.step(Dev::Keys, press(|k| k.right = true));
        assert_eq!(relay(&m), Relay::N0);
        m.step(Dev::Keys, press(|k| k.left = true));
        assert_eq!(relay(&m), Relay::Own(url.clone()));
        m.step(Dev::Keys, press(|k| k.right = true));
        m.step(Dev::Keys, press(|k| k.ok = true));
        m.step(Dev::Keys, press(|k| k.up = true));
        m.step(Dev::Keys, press(|k| k.ok = true));
        assert_eq!((m.screen, m.net.entry.as_str()), (Screen::Code, url.as_str()));
        let out = m.step(Dev::Keys, press(|k| k.back = true));
        assert_eq!((m.screen, relay(&m)), (Screen::ModSettings, Relay::N0));
        assert!(!out.contains(&Effect::Online(Fx::SaveCfg)), "{out:?}");
    }

    /// Settings opened over a lobby: Name and Relay don't change (a buzz), and the side panel says where they do.
    #[test]
    fn locked_over_a_lobby() {
        let mut m = page(Opt::Relay);
        m.over = Some((Screen::Lobby, 0));
        assert_eq!(m.step(Dev::Keys, press(|k| k.right = true)), [Effect::Sound(1)]);
        assert_eq!(m.step(Dev::Keys, press(|k| k.ok = true)), [Effect::Sound(1)]);
        assert_eq!((relay(&m), m.listing), (Relay::N0, None));
        m.sel = settings_row(Opt::Name);
        m.step(Dev::Keys, press(|k| k.ok = true));
        assert_eq!(m.screen, Screen::ModSettings);
        assert!(m.online_row_note(Opt::Name).is_some() && page(Opt::Name).online_row_note(Opt::Name).is_none());
    }
}
