//! B817: Start on the main menu (a pad's Start, the keyboard's Enter or N (B842); the legend shows it) opens
//! Settings, and back from Settings comes home on the tile that was highlighted. On the keyboard Enter is Start there, so the bound ✕
//! key (J) and Space choose the tile, as on the Controllers screen.

use super::{Effect, Menu, Press, Screen};

/// B842: the keyboard's Start on the main menu: N (Start everywhere else) and Enter.
pub(super) const START_KEYS: [bevy::prelude::KeyCode; 3] =
    [bevy::prelude::KeyCode::KeyN, bevy::prelude::KeyCode::Enter, bevy::prelude::KeyCode::NumpadEnter];

impl Menu {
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
        assert!(acts.contains(&(super::super::legend::Act::Go, "Settings".into())), "{acts:?}");
        assert_eq!(super::super::clubhouse::tile_name(Row::Extras), "Donate");
        assert_eq!(super::super::TITLES[10].0, "Donate");
    }

    /// B842: Start opens Settings from every row of the main menu (a pad's Start, which is ✕ too, and the
    /// keyboard's N / Enter).
    #[test]
    fn start_settings_every_row() {
        use bevy::prelude::KeyCode;
        assert!(START_KEYS.contains(&KeyCode::KeyN) && START_KEYS.contains(&KeyCode::Enter));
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

    /// Not while the Continue screen is open over the main menu: Start is its ✕ there.
    #[test]
    fn start_not_over_continue() {
        let mut m = Menu { screen: Screen::Main, ..Default::default() };
        m.saved.open = true;
        assert!(!m.start_opens_settings());
    }
}
