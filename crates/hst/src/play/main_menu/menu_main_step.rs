//! The main menu's and the Controls page's presses.
use super::*;

impl Menu {
    /// The main menu's rows.
    pub(super) fn main_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) {
        use Effect::*;
        // M195: the Continue screen open over it takes every press
        if self.continue_step(dev, k, out) {
            return;
        }
        // B817: Start opens Settings (`start_settings.rs`)
        if self.start_settings_step(k, out) {
            return;
        }
        let main = self.main_rows();
        // F22: the Clubhouse's tiles: a pressed tile squashes before it opens; F53: L1 / R1 flip who's playing
        if self.club_step(dev, k, out) {
            return;
        }
        step_rows(k, main.len(), &mut self.sel, out);
        // B374: ○ on the update notice: not again this run (the row above takes the hand)
        if k.back && main.get(self.sel) == Some(&home::Row::Update) {
            crate::update::later();
            if crate::update::latest().is_none() {
                self.sel = self.sel.saturating_sub(1);
                out.push(Sound(1));
            }
        } else if k.back {
            // B533: back to the splash, which gives 1P up to the next press
            self.splash_back();
            out.push(Sound(1));
            return;
        }
        if k.ok {
            use home::Row;
            // B815: back from the page it opens comes home on this row
            if let Some(&r) = main.get(self.sel) {
                self.club_chose(r);
            }
            match main.get(self.sel).copied().unwrap_or(Row::Local) {
                // M141: new mods waiting and the Reload popup put off: asks first
                Row::Local | Row::Online if mods_screen::play_ask(self, dev) => out.push(Sound(2)),
                // F53: the Clubhouse's other ways into a match ask too
                Row::Tournament | Row::Daily | Row::FindLobby | Row::JoinCode if mods_screen::play_ask(self, dev) => {
                    out.push(Sound(2))
                }
                Row::Challenge | Row::Gauntlet if self.party() == clubhouse::Party::Online && mods_screen::play_ask(self, dev) => {
                    out.push(Sound(2))
                }
                // F53: the switch, the new tiles and pills, and every mode tile online
                r if self.club_opens(r) => self.club_open(dev, r, out),
                Row::Continue => self.continue_chosen(dev, out),
                Row::Rematch => {
                    // the same setup; a random court or umpire is drawn again, as Start does
                    self.roll = std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), 0u8);
                    out.extend([Sound(2), Launch]);
                    self.screen = Screen::Playing;
                }
                // B516: whoever chose it, 1P is the splash's
                // F8: Local's mode list (Singles, Doubles, Tournament)
                Row::Local => self.go(Screen::Mode, out),
                Row::Gauntlet => self.gauntlet_open(out),
                Row::Challenge => self.challenge_open(out),
                Row::Online if !self.stale.1 && crate::update::latest().is_some() => {
                    self.stale = (Some(0), true);
                    out.push(Effect::Sound(2));
                }
                Row::Online => self.go_online(dev, out),
                Row::Settings => self.go(Screen::Display, out),
                Row::Mods => self.mods_open(out),
                Row::Extras => self.go(Screen::Extras, out),
                Row::Update => crate::update::act(),
                Row::ModUpdates => self.update_all(out),
                #[cfg(target_arch = "wasm32")]
                Row::Quit => crate::web::launcher(),
                #[cfg(not(target_arch = "wasm32"))]
                Row::Quit => out.push(Quit),
                // the list menu has none of these (the Clubhouse's own, `club_opens`)
                Row::Tournament | Row::Daily | Row::Switch | Row::FindLobby | Row::JoinCode => {}
            }
        }
    }

    /// The Controls page: a binding's rows, Reset, the tabs.
    pub(super) fn controls_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        use Effect::*;
        if self.rebinding.is_some() {
            return;
        }
        // B609: ↑↓ walk the table's rows with the banner's Reset over the first (`sel` past the actions: it
        // resets every binding, as a stick on a phone's pad can't be bound back), ←→ the row's two cells
        let n = controls::action_names().count();
        // M164: the strip holds the Swap pill (`sel` n + 1, left) beside Reset (n): ←→ between them
        let strip = self.sel >= n;
        let mut at = if strip { 0 } else { self.sel + 1 };
        step_rows(k, n + 1, &mut at, out);
        self.sel = if at > 0 { at - 1 } else if strip { self.sel } else { n };
        let pill = if k.left { n + 1 } else { n };
        if (k.left || k.right) && self.sel >= n && self.sel != pill {
            self.sel = pill;
            out.push(Sound(0));
        } else if k.ok && self.sel == n + 1 {
            out.extend([SwapCrossCircle, Sound(2)]);
        } else if (k.left || k.right) && self.sel < n && self.keys_tab != k.right {
            self.keys_tab = k.right;
            out.push(Sound(0));
        } else if k.card || k.ok && self.sel == n {
            out.extend([AskResetControls, Sound(2)]);
        } else if k.ok {
            self.rebinding = Some(self.sel);
            out.push(Sound(2));
        } else {
            self.step_tabs(k, out);
        }
        self.rows_top = options::controls_top(self);
    }

}
