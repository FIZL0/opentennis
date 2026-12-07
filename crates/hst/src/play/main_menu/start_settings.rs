//! B817: Start on the main menu (a pad's Start, the keyboard's N (B842); the legend shows it) opens Settings, and
//! back from Settings comes home on the tile that was highlighted. B966: on the keyboard Enter, Space and the bound
//! ✕ key (J) choose the tile there, as on every other menu.

use super::{Effect, Menu, Press, Screen};

/// B842: the keyboard's Start on the main menu: N, as everywhere else (B966: Enter is ✕ there, as on other menus).
pub(super) const START_KEYS: [bevy::prelude::KeyCode; 1] = [bevy::prelude::KeyCode::KeyN];

/// The keyboard's presses on the main menu (`step_sys`, while [`Menu::start_opens_settings`]): Start is [`START_KEYS`].
pub(super) fn main_menu_keys(keys: &bevy::prelude::ButtonInput<bevy::prelude::KeyCode>, k: &mut Press) {
    k.name = keys.any_just_pressed(START_KEYS);
    k.ok &= !k.name;
}

impl Menu {
    /// B968: on the main menu a pad's Start is Settings only, never ✕ too; and a keyboard ✕ in the same frame (a
    /// controller that also types a key for its Start, as a Steam Controller's keyboard mode does) gives way to it.
    /// `pad_start`: some controller's Start went down this frame; `on_main`: [`Menu::start_opens_settings`] as the
    /// frame began (before an earlier device's press opened Settings).
    pub(super) fn start_wins(on_main: bool, pad: bool, pad_start: bool, k: &mut Press) {
        if pad_start && on_main && (k.name || !pad) {
            k.ok = false;
        }
    }

    /// Whether Start opens Settings now: on the main menu with nothing open over it (the Continue screen, a popup).
    pub(super) fn start_opens_settings(&self) -> bool {
        self.screen == Screen::Main
            && !self.saved.open
            && self.stale.0.is_none()
            && self.update_ask.is_none()
            && !self.takeover_asking()
            && self.add.ask.is_none()
            && !self.mod_asking()
            && self.switch.is_none()
            && self.reset_ask.is_none()
            // F88: the name chip's Profile pop-up takes every press
            && self.club.profile.is_none()
    }

    /// Start on the main menu: Settings, back from it to the highlighted tile (`club_chose`). Whether it took the press.
    pub(super) fn start_settings_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        if !k.name || !self.start_opens_settings() {
            return false;
        }
        if let Some(&r) = self.main_rows().get(self.sel) {
            self.club_chose(r);
        }
        self.go(Screen::Display, out);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Dev, home::Row};
    use super::*;

    fn press(f: impl Fn(&mut Press)) -> Press {
        let mut p = Press::default();
        f(&mut p);
        p
    }

    /// Start → Settings → ○ comes home on the tile that was highlighted, not on the Settings pill.
    #[test]
    fn start_settings_back() {
        for (dev, start) in [
            // a pad's Start is ✕ too (`step_sys`): Start wins on the main menu
            (Dev::Pad(bevy::prelude::Entity::PLACEHOLDER), press(|p| (p.name, p.ok) = (true, true))),
            (Dev::Keys, press(|p| p.name = true)),
        ] {
            let mut m = Menu { screen: Screen::Main, ..Default::default() };
            let at = m.main_at(Row::Gauntlet);
            assert_ne!(at, m.main_at(Row::Settings));
            m.sel = at;
            m.step(dev, start);
            m.club_return();
            assert_eq!(m.screen, Screen::Display, "{dev:?}");
            m.step(dev, press(|p| p.back = true));
            m.club_return();
            assert_eq!((m.screen, m.main_rows()[m.sel]), (Screen::Main, Row::Gauntlet), "{dev:?}");
        }
    }

    /// The legend says Start opens Settings on the main menu; the Extras tile and its page are called Donate.
    #[test]
    fn legend_and_donate_name() {
        let m = Menu { screen: Screen::Main, ..Default::default() };
        let acts = super::super::legend::acts(&m, Dev::Keys);
        assert!(acts.contains(&(super::super::legend::Act::Name, "Settings".into())), "{acts:?}");
        assert_eq!(super::super::clubhouse::tile_name(Row::Extras), "Donate");
        assert_eq!(super::super::TITLES[10].0, "Donate");
    }

    /// B842: Start opens Settings from every row of the main menu (a pad's Start, which is ✕ too, and the
    /// keyboard's N; B966: not Enter).
    #[test]
    fn start_settings_every_row() {
        use bevy::prelude::KeyCode;
        assert!(START_KEYS.contains(&KeyCode::KeyN) && !START_KEYS.contains(&KeyCode::Enter) && !START_KEYS.contains(&KeyCode::NumpadEnter));
        let rows = Menu { screen: Screen::Main, ..Default::default() }.main_rows();
        assert!(rows.len() > 4, "{rows:?}");
        for (dev, start) in [
            (Dev::Pad(bevy::prelude::Entity::PLACEHOLDER), press(|p| (p.name, p.ok) = (true, true))),
            (Dev::Keys, press(|p| p.name = true)),
        ] {
            for (i, r) in rows.iter().enumerate() {
                let mut m = Menu { screen: Screen::Main, sel: i, ..Default::default() };
                m.step(dev, start);
                m.club_return();
                assert_eq!(m.screen, Screen::Display, "{dev:?} on {r:?}");
            }
        }
    }

    /// B966: on the keyboard Enter / NumpadEnter choose the highlighted tile on the main menu, N opens Settings.
    #[test]
    fn enter_chooses_tile() {
        use bevy::prelude::{ButtonInput, KeyCode};
        // the keyboard's base reading in `step_sys`: Enter, Space and the bound ✕ are ✕, N is Start
        let read = |key: KeyCode| {
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(key);
            let mut k = press(|p| (p.ok, p.name) = (matches!(key, KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space | KeyCode::KeyJ), key == KeyCode::KeyN));
            main_menu_keys(&keys, &mut k);
            k
        };
        for key in [KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space, KeyCode::KeyJ] {
            let mut m = Menu { screen: Screen::Main, ..Default::default() };
            m.sel = m.main_at(Row::Gauntlet);
            let k = read(key);
            assert!(k.ok && !k.name, "{key:?}: {k:?}");
            m.step(Dev::Keys, k);
            m.club_return();
            assert_eq!(m.screen, Screen::Gauntlet, "{key:?}");
        }
        let mut m = Menu { screen: Screen::Main, ..Default::default() };
        m.sel = m.main_at(Row::Gauntlet);
        let k = read(KeyCode::KeyN);
        assert!(k.name && !k.ok, "{k:?}");
        m.step(Dev::Keys, k);
        m.club_return();
        assert_eq!(m.screen, Screen::Display);
    }

    /// B968: a pad's Start on the main menu opens Settings and leaves the tile alone, even with a keyboard ✕ the
    /// controller typed in the same frame (the keyboard is stepped first); a pad's ✕ still chooses the tile.
    #[test]
    fn start_settings_pad_start_only() {
        let pad = Dev::Pad(bevy::prelude::Entity::PLACEHOLDER);
        // one frame as `step_sys` reads it: the keyboard's presses, then the pad's
        let frame = |keys: Press, pads: Press| {
            let mut m = Menu { screen: Screen::Main, ..Default::default() };
            m.sel = m.main_at(Row::Gauntlet);
            let (pad_start, on_main) = (pads.name, m.start_opens_settings());
            for (dev, mut k) in [(Dev::Keys, keys), (pad, pads)] {
                Menu::start_wins(on_main, dev != Dev::Keys, pad_start, &mut k);
                if k != Press::default() {
                    m.step(dev, k);
                }
                m.club_return();
            }
            m.screen
        };
        let start = press(|p| (p.name, p.ok) = (true, true));
        let cross = press(|p| p.ok = true);
        assert_eq!(frame(Press::default(), start), Screen::Display);
        assert_eq!(frame(cross, start), Screen::Display, "the keyboard ✕ typed with the pad's Start");
        assert_eq!(frame(Press::default(), cross), Screen::Gauntlet, "the pad's ✕");
        assert_eq!(frame(cross, Press::default()), Screen::Gauntlet, "the keyboard's ✕");
        // the keyboard's N and a pad's Start together: Settings, and the pad's ✕ doesn't reach it
        assert_eq!(frame(press(|p| p.name = true), start), Screen::Display, "N with the pad's Start");
        let mut k = start;
        Menu::start_wins(true, true, true, &mut k);
        assert!(k.name && !k.ok, "{k:?}");
    }

    /// Not while the Continue screen is open over the main menu: Start is its ✕ there.
    #[test]
    fn start_not_over_continue() {
        let mut m = Menu { screen: Screen::Main, ..Default::default() };
        m.saved.open = true;
        assert!(!m.start_opens_settings());
    }
}
