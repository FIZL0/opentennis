//! M14: the main menus' button legend rows: what each screen takes and from whom (`acts`, `groups`, `fill`). The
//! legend's types and drawing are the match's (`play/legend.rs`, P61).

use bevy::prelude::*;
use std::sync::atomic::Ordering;

use super::super::controls::Bindings;
use super::{CONFIRM_ROWS, Dev, Menu, Screen, options};
pub(crate) use super::super::legend::*;
// over bevy's `Last` schedule (both globs)
pub(crate) use super::super::legend::Last;

// ---------------------------------------------------------------- the main menus' entries

/// What `dev`'s presses do on `m`'s screen as it stands (`Menu::step`): the legend lists exactly these (the test
/// probes `step` for them).
/// F25: what the select's player card shows on its own pills for `dev` (Costume, Hand, Leave), which the footer leaves
/// out: the same presses still work.
#[cfg(test)]
pub(super) fn card_pills(m: &Menu, dev: Dev) -> Vec<Act> {
    // the prompts `acts` answers first take the presses instead
    let asking = m.takeover_asking() || m.add.ask.is_some() || m.mod_asking() || m.switch.is_some() || m.reset_ask.is_some();
    // F31b / B828a: 1P up on the player cards: the cards take its presses, not its pills
    let up = m.card_hover.is_some() && m.select_cards(dev);
    let Some(p) = m.driven(dev).filter(|_| m.screen == Screen::Chars && !asking && !up) else { return vec![] };
    // B799: a computer player's pills say the cursor picking for it while that is off its card's face
    let view = m.cursor_view(p);
    let m = view.as_ref().unwrap_or(m);
    let me = m.players[p];
    if me.ready || (0..m.players()).any(|q| m.seats[q] == Some(dev) && m.naming(q)) {
        return vec![];
    }
    let mut v = vec![];
    if m.contest_costume_hint(p).unwrap_or(me.random || m.costumes(m.who(p)) > 1) {
        v.push(Act::Costume);
    }
    v.push(Act::Hand);
    let backs = m.online() && m.net.edit == Some(p) || m.seats[p].is_none() && m.players.iter().take(m.players()).any(|q| q.ready);
    if !backs && m.seats[p] == Some(dev) && m.droppable(p) {
        v.push(Act::Back);
    }
    v
}

pub(super) fn acts(m: &Menu, dev: Dev) -> Vec<(Act, String)> {
    let mut v: Vec<(Act, &str)> = Vec::new();
    let host = if m.screen == Screen::Confirm { m.drives_foot(dev) } else { m.hosts(dev) };
    let s = m.sel;
    // F105b: the handicap sheet's keys while it's open
    if let Some(sheet) = super::handicap::legend(m) {
        return sheet.into_iter().map(|(a, l)| (a, l.to_string())).collect();
    }
    match m.screen {
        // B516: the splash's one press (none once 1P is taken)
        // B581: and △ for the New version card's button
        Screen::Press if m.update_ask.is_some() => v.extend([(Act::UpDown, "Move"), (Act::Ok, "Choose"), (Act::Back, "No")]),
        Screen::Press if m.quit.is_some() => v.extend([(Act::Move, "Move"), (Act::Ok, "Choose"), (Act::Back, "Stay")]),
        Screen::Press if m.p1.is_none() => {
            v.push((Act::Ok, "Start"));
            if crate::update::latest().is_some() {
                v.push((Act::Card, crate::update::button()));
            }
            // ○ asks to quit
            if super::splash::QUITS {
                v.push((Act::Back, if cfg!(target_arch = "wasm32") { "Launcher" } else { "Quit" }));
            }
        }
        Screen::Press => {}
        // M127: the pad takeover prompt: the asked pad or the keyboard answers
        _ if m.takeover_asking() && (m.takeover_asked(dev) || m.on_keys(Some(dev))) => v.extend([(Act::Move, "Move"), (Act::Ok, "Choose"), (Act::Back, if super::touch_page() { "Keep touch" } else { "Keep keyboard" })]),
        _ if m.takeover_asking() => {}
        _ if m.add.ask.is_some() => v.extend([(Act::Move, "Move"), (Act::Ok, "Choose")]),
        // M195: the Continue screen's delete confirm, then the screen (✕ only on a save that can be resumed)
        Screen::Main if m.saved.open && m.saved.ask.is_some() => v.extend([(Act::Move, "Move"), (Act::Ok, "Choose"), (Act::Back, "Cancel")]),
        Screen::Main if m.saved.open => {
            let n = m.continue_len();
            let s = s.min(n.saturating_sub(1));
            // B821: the last match played is the first card (no save: played again, never deleted)
            let c = m.save_at(s);
            if n > 1 {
                v.push((Act::Move, "Move"));
            }
            match c {
                None if m.rematch_at(s) => v.push((Act::Ok, "Rematch")),
                Some(c) if c.refusal.is_none() => v.push((Act::Ok, if c.head.mode == crate::play::save_game::Mode::Online { "Open lobby" } else { "Resume" })),
                // B803: the saved tournament's card
                None if m.cup_at(s) => v.push((Act::Ok, "Resume")),
                _ => {}
            }
            if c.is_some() || m.cup_at(s) {
                v.push((Act::Card, "Delete"));
            }
            v.push((Act::Back, "Back"));
        }
        Screen::Main if m.stale.0.is_some() => v.extend([(Act::Move, "Move"), (Act::Ok, "Choose"), (Act::Back, "Back")]),
        // F88: the name chip's Profile pop-up
        Screen::Main if m.club.profile.is_some() => v.extend(m.profile_legend().unwrap_or_default()),
        // B929: the Online toggle switched off with others in the kept lobby: Leave / Cancel
        Screen::Main if m.club.off_ask.is_some() => v.extend([(Act::UpDown, "Move"), (Act::Ok, "Choose"), (Act::Back, "Cancel")]),
        Screen::Main if m.update_ask.is_some() => v.extend([(Act::UpDown, "Move"), (Act::Ok, "Choose"), (Act::Back, "No")]),
        _ if m.mod_asking() => v.extend([(Act::UpDown, "Move"), (Act::Ok, "Choose"), (Act::Back, "Stand-in")]),
        _ if m.switch.is_some() || m.reset_ask.is_some() => v.extend([(Act::Move, "Move"), (Act::Ok, "Choose"), (Act::Back, "Cancel")]),
        Screen::Main if m.main_rows().get(s) == Some(&super::home::Row::ModUpdates) => v.extend([(if super::clubhouse::moves(m) { Act::Move } else { Act::UpDown }, "Move"), (Act::Ok, "Update all"), (Act::Back, "Back")]),
        Screen::Main if m.main_rows().get(s) == Some(&super::home::Row::Update) => v.extend([(if super::clubhouse::moves(m) { Act::Move } else { Act::UpDown }, "Move"), (Act::Ok, crate::update::button()), (Act::Back, "Later")]),
        Screen::Main => {
            v.extend([(if super::clubhouse::moves(m) { Act::Move } else { Act::UpDown }, "Move"), (Act::Ok, if m.main_rows().get(s) == Some(&super::home::Row::Quit) { if cfg!(target_arch = "wasm32") { "Launcher" } else { "Quit" } } else { "Choose" }), (Act::Back, "Back")]);
            // F77: L1 / R1 (Q / E) flip the Online toggle
            if super::clubhouse::card_flips(m) {
                v.push((Act::Costume, "Online on/off"));
            }
        }
        Screen::Display | Screen::Graphics | Screen::Advanced | Screen::Sound | Screen::ModSettings | Screen::TouchControls | Screen::Gameplay => {
            let open = options::page(m.screen).get(s).is_some_and(|o| !options::locked(*o));
            let listed = open && options::page(m.screen).get(s).is_some_and(|o| options::listed(*o));
            let online = options::page(m.screen).get(s).copied().filter(|o| matches!(o, options::Opt::Name | options::Opt::Relay));
            if let Some(o) = online.filter(|_| m.listing.is_none()) {
                // F55: Name opens the keys, Relay its list (◀ ▶ step it); neither while online
                v.push((Act::UpDown, "Option"));
                if !m.online_rows_locked() {
                    if o == options::Opt::Relay {
                        v.push((Act::LeftRight, "Change"));
                    }
                    v.push((Act::Ok, if o == options::Opt::Name { "Change" } else { "Open list" }));
                }
                v.extend([(Act::Costume, "Page"), (Act::Back, "Back")]);
            } else if m.listing.is_some() && listed {
                // B498: a dropdown open: ↑ ↓ move, ✕ picks, ○ closes it unchanged
                v.extend([(Act::UpDown, "Move"), (Act::Ok, "Select"), (Act::Back, "Close")]);
            } else if m.editing.is_some() && open && m.listing.is_none() && options::page(m.screen).get(s) != Some(&options::Opt::Advanced) {
                // B326: the row picked: ◀ ▶ change it, ✕ sets it, ○ puts it back
                // (added3: not ◀ ▶ on a row with nothing to change to)
                if !options::page(m.screen).get(s).is_some_and(|o| options::fixed(*o)) {
                    v.push((Act::LeftRight, "Change"));
                }
                v.extend([(Act::Ok, "Select"), (Act::Back, "Cancel")]);
            } else {
                v.push((Act::UpDown, "Option"));
                if listed {
                    // B498: ✕ opens a dropdown; B877: ◀ ▶ do nothing
                    v.push((Act::Ok, "Open list"));
                } else if open {
                    // B411: Graphics' Advanced row opens its page
                    v.push((Act::Ok, match options::page(m.screen).get(s) {
                        Some(&options::Opt::Advanced) => "Open",
                        // M165: Add Voices opens the file picker
                        Some(&options::Opt::AddVoices) => "Add disc",
                        // T35: Save Bug Report writes the file
                        Some(&options::Opt::SaveBugReport) => "Save",
                        // F146: Share Log shares the log (a computer opens its folder)
                        Some(&options::Opt::ShareLog) if cfg!(any(target_os = "ios", target_os = "android")) => "Share",
                        Some(&options::Opt::ShareLog) => "Open",
                        _ => "Change",
                    }));
                }
                v.extend([(Act::Costume, "Page"), (Act::Back, "Back")]);
            }
        }
        // B291: the Keyboard & mouse column waits for a key, the Controller column for a button (no keycap: any pad's)
        Screen::Controls if m.rebinding.is_some() && m.keys_tab => v.extend([(Act::Type, "Press the new key"), (Act::Cancel, "Cancel")]),
        Screen::Controls if m.rebinding.is_some() => v.extend([(Act::Key, "Press the new button"), (Act::Cancel, "Cancel")]),
        // M164: the Swap pill beside Reset on the strip
        Screen::Controls if m.sel == super::super::controls::action_names().count() + 1 => v.extend([(Act::Move, "Choose"), (Act::Ok, "Swap"), (Act::Card, "Reset to defaults"), (Act::Costume, "Page"), (Act::Back, "Back")]),
        // B609: Reset is the banner's square, over the table's rows (M164: ← the Swap pill)
        Screen::Controls if m.sel >= super::super::controls::action_names().count() => v.extend([(Act::Move, "Choose"), (Act::Ok, "Reset to defaults"), (Act::Card, "Reset to defaults"), (Act::Costume, "Page"), (Act::Back, "Back")]),
        Screen::Controls => v.extend([(Act::Move, "Choose"), (Act::Ok, "Rebind"), (Act::Card, "Reset to defaults"), (Act::Costume, "Page"), (Act::Back, "Back")]),
        Screen::Mode if !m.online() => v.extend([(Act::UpDown, "Move"), (Act::Ok, "Choose"), (Act::Back, "Back")]),
        Screen::Mode if host => v.extend([(Act::Move, "Singles / Doubles"), (Act::Ok, "Choose"), (Act::Back, "Back")]),
        Screen::Assign if host && m.keep.is_some() => v.extend([(Act::Move, "Move"), (Act::Ok, "Choose"), (Act::Back, "Cancel")]),
        Screen::Assign if host && m.held => v.extend([(Act::LeftRight, "Move controller"), (Act::Select, "Put down"), (Act::Back, "Put down")]),
        Screen::Assign if host => {
            v.push((if m.assign_per() < m.players() { Act::Move } else { Act::LeftRight }, "Move"));
            let p = m.sel.min(m.players() - 1);
            if m.pickable(p) {
                v.push((Act::Select, "Select"));
            }
            if m.droppable(m.sel.min(m.players() - 1)) {
                v.push((Act::Page, "Remove"));
            }
            if m.can_bot(m.sel.min(m.players() - 1)) {
                let p = m.sel.min(m.players() - 1);
                // a computer player's seat empties with Remove
                if !m.bots[p] {
                    v.push((Act::Card, "Add COM"));
                }
            }
            // F75: over a paused match, a seat that may change hands
            if m.drop_in_open()[m.sel.min(m.players() - 1)] {
                v.push((Act::Card, if m.bots[m.sel.min(m.players() - 1)] { "Open Seat" } else { "To COM" }));
            }
            v.extend([(Act::Go, if m.paused { "Done" } else { "Start" }), (Act::Back, "Back")]);
        }
        Screen::Assign => {
            let n = m.players();
            let room = |q: usize| m.seats[q].is_none() && !(m.online() && q >= m.local_max());
            match m.seats[..n].iter().position(|d| *d == Some(dev)) {
                None if (0..if m.online() { m.local_max() } else { n }).any(|p| m.seats[p].is_none() && !m.bots[p]) => v.push((Act::Ok, "Join")),
                // F75: over a paused match, a computer player's seat
                None if (0..n).any(|p| m.drop_in_open()[p] && m.bots[p] && m.seats[p].is_none()) => v.push((Act::Ok, "Join")),
                // B437: the device the driver moved onto 1P waits for it to leave
                None | Some(0) => {}
                Some(p) => {
                    if (1..n).any(|q| q != p && room(q)) {
                        v.push((Act::Move, "Seat"));
                    }
                    v.push((Act::Back, if m.drop_in_open()[p] { "To COM" } else { "Leave" }));
                }
            }
        }
        // F81: the local Mode menu over the Match roster: 1P's, its choices across and down
        Screen::Chars if m.mode_local.is_some() && m.match_roster() => {
            if m.lead() == Some(dev) {
                v.extend([(Act::Move, "Move"), (Act::Ok, "Choose"), (Act::Back, "Cancel")]);
            }
        }
        // F31b: 1P up on the select's player cards, carrying one or not
        Screen::Chars if m.card_hover.is_some() && m.select_cards(dev) => {
            let at = m.card_hover.unwrap_or(0);
            v.push((Act::Move, "Move"));
            match m.carry {
                // B828a: an open card takes a computer player
                None if m.add_com_slot(at) => v.push((Act::Ok, "Add CPU")),
                // F124: ✕ on a card opens that player's pick
                None if m.card_repicks(dev, at) => v.push((Act::Ok, "Change")),
                _ => {}
            }
            // F33: □ takes another player off
            if m.remove_target(dev).is_some() {
                v.push((Act::Page, "Remove"));
            }
            v.push((Act::Back, "Back"));
        }
        Screen::Chars => {
            let Some(p) = m.driven(dev) else {
                return if can_take_seat(m, dev) { vec![(Act::Ok, "Join".into())] } else { vec![] };
            };
            // B371: a name picker open takes the device's presses
            let np = (0..m.players()).find(|&q| m.seats[q] == Some(dev) && m.naming(q)).unwrap_or(p);
            if let Some(v) = m.name_acts(np, dev) {
                return v.into_iter().map(|(a, l)| (a, l.to_string())).collect();
            }
            if m.added_com_target(dev).is_some() {
                // B881: □ takes off the computer player it just added (Remove is □ on every screen)
                v.push((Act::Page, "Remove"));
            } else if m.quick_flips(dev) {
                // B906: a quick match still looking: □ flips the mode it looks for
                v.push((Act::Page, "Mode"));
            } else if m.can_swap(dev) {
                v.push((Act::Page, "Singles / Doubles"));
            }
            // F81: the Mode menu: the online host's L3 (keyboard: M), and 1P's on a local Match roster
            if !m.quick_flips(dev) && m.online_can_swap(dev) || m.mode_local_opens(dev) && m.driven(dev).is_some() {
                v.push((Act::Mode, "Mode"));
            }
            if m.team_switch(dev).is_some() {
                v.push((Act::Page, "Switch team"));
            }
            // B522: online, a guest's □ moves its player to the other team
            if m.online_team(dev).is_some() {
                v.push((Act::Page, "Swap team"));
            }
            // F71f: B / L3 picks a computer player's brain
            if m.brain_open(p) {
                v.push((Act::Brain, "Human-like CPU"));
            }
            let me = m.players[p];
            if !me.ready {
                // a tile alone in its row (nothing open beside it): ↑↓ only
                // F31b: 1P's ↑ off the grid's top row goes up onto the player cards
                let label = if m.up_to_cards(dev) { "Character / Players" } else { "Character" };
                v.push((if m.row_open(p) { Act::Move } else { Act::UpDown }, label));
                // F25: Costume and Hand are on the card's own pills (`card_pills`), not down here
                // B382: L2 / R2 jump between the grid's sections (with more than one)
                if m.sections().len() > 1 {
                    v.push((Act::Kind, "Section"));
                }
            } else if m.up_to_cards(dev) {
                // F31b: 1P's pick in: ↑ to the player cards, ↓ to the court and umpire strip
                v.push((Act::UpDown, "Players / Court"));
            }
            // B422 / B463 / B475: the device's own preview plays its win / loss (a pad's right stick up / down,
            // `previews::buttons`) and the match's emotes (`plate_emote.rs`), one hint (Random has no figure)
            if m.seats[p] == Some(dev) && !me.random {
                v.push((Act::Emote, "Emote"));
            }
            // B369 / B375: △ in or out of the favorites (not Random); F147: not before a face is tapped
            if !me.ready && m.grid_cell(p).is_some() && !m.face_hidden(p) {
                v.push((Act::Card, "Favorite"));
            }
            // B371 / B375: Start names the player on the device's own seat (Stats / Picture is the card's pill); B927: "Change name", so the Start glyph never reads as starting the match
            if m.name_hint() && (0..m.players()).any(|q| m.seats[q] == Some(dev)) {
                v.push((Act::Name, "Change name"));
            }
            if !me.ready && !m.blocked(p) && !m.contest_barred(p, m.cell(p)) {
                v.push((Act::Ok, "Ready"));
            }
            if me.ready {
                v.push((Act::Back, "Cancel"));
            } else if m.adds_for(p, dev) {
                // B828a: ○ backs out of adding the computer player (B881: Remove is its □, above)
                v.push((Act::Back, "Back"));
            } else if m.online() && m.net.edit == Some(p) || m.seats[p].is_none() && m.players.iter().take(m.players()).any(|q| q.ready) {
                v.push((Act::Back, "Back"));
            } else if m.seats[p] == Some(dev) && m.droppable(p) {
                // F25: Leave is the card's pill (`card_pills`)
            } else if p == 0 && m.seats[p].is_some() {
                v.push((Act::Back, "Back"));
            }
        }
        // B450: the court picker's rows
        Screen::Confirm if host && m.picking.is_some() && s == 1 => {
            let (rows, page) = super::court_picker::axes(m);
            v.push((Act::LeftRight, "Choose"));
            if rows {
                v.push((Act::UpDown, "Row"));
            }
            if page {
                v.push((Act::Costume, "Scroll"));
            }
            v.extend([(Act::Ok, "OK"), (Act::Back, "Cancel")]);
        }
        Screen::Confirm if host && m.picking.is_some() => {
            if s == 4 {
                // B451: the umpire picker's rows; △ only for an umpire with a voice to preview (B431)
                let (rows, page, voice) = super::umpire_picker::axes(m);
                v.push((Act::LeftRight, "Choose"));
                if rows {
                    v.push((Act::UpDown, "Row"));
                }
                if page {
                    v.push((Act::Costume, "Scroll"));
                }
                if voice {
                    v.push((Act::Card, "Hear voice"));
                }
                v.extend([(Act::Ok, "OK"), (Act::Back, "Cancel")]);
            } else {
                v.push((Act::LeftRight, ["", "Court", "Sets", "Games", "Umpire"].get(s).copied().unwrap_or("Change")));
                v.extend([(Act::Ok, "Select"), (Act::Back, "Cancel")]);
            }
        }
        // B40g2 (concept): the Offbeat Rules box
        Screen::Confirm if host && m.rules.is_some() => {
            v.extend([(Act::UpDown, "Rule"), (Act::Ok, "On / Off"), (Act::Back, "Close")]);
        }
        // B616: the Match cell's panel
        Screen::Confirm if host && m.match_panel => {
            v.extend([(Act::UpDown, "Choose"), (Act::LeftRight, "Change"), (Act::Ok, "Done"), (Act::Back, "Close")]);
        }
        Screen::Confirm if host => {
            // B449: about the screen; ✕ on a plate sends that player back to the select
            moves(&mut v, m.confirm_axes());
            // B828a: the computer slots not picked yet fill at Start
            let all = m.online() || (0..m.players()).all(|p| m.players[p].ready) || m.coms_fill_at_start();
            let theirs = s >= CONFIRM_ROWS && s < m.rules_row() && !m.online() && !(m.seats[s - CONFIRM_ROWS] == Some(dev) || m.seats[s - CONFIRM_ROWS].is_none());
            // B828a: an open slot's plate takes a computer player
            let add = s >= CONFIRM_ROWS && s < m.rules_row() && m.add_com_slot(s - CONFIRM_ROWS) && m.lead() == Some(dev) && m.carry.is_none();
            if add {
                v.push((Act::Ok, "Add CPU"));
            } else if (s != 0 || all) && !theirs {
                v.push((Act::Ok, if s == 0 { "Start" } else if s < CONFIRM_ROWS || !m.online() { "Change" } else { "Back" }));
            }
            if m.confirm_swap() {
                v.push((Act::Page, "Singles / Doubles"));
            }
            // F33: □ takes another player off
            if m.remove_target(dev).is_some() {
                v.push((Act::Page, "Remove"));
            }
            if m.can_handicap(dev) {
                v.push((Act::Card, "Handicap"));
            }
            if let Some(words) = m.rules_label() {
                v.push((Act::Hand, words));
            }
            // the name picker, for the device's own seat
            if m.name_hint() && (0..m.players()).any(|p| m.seats[p] == Some(dev)) {
                v.push((Act::Name, "Change name"));
            }
            v.push((Act::Back, "Back"));
        }
        // F55: no Online menu (○ goes home)
        // F58: the Daily challenge's page
        Screen::Online if m.net.daily.open => v.extend(m.daily_legend()),
        Screen::Online => v.push((Act::Back, "Back")),
        Screen::Lobbies => {
            let n = m.net.list.len();
            // B496: □ Join by Code from anywhere on the list
            v.extend([(Act::Move, "Move"), (Act::Ok, if s < n { "Join" } else if s == n { "Refresh" } else if s == n + 1 { "Join by Code" } else { "Back" }), (Act::Page, "Join by Code"), (Act::Back, "Back")]);
        }
        // B441: the name's and the code's popup (the Mods page's keyboard)
        Screen::Code if m.net.naming && !m.net.url => v.extend(super::osk::legend(s, (!m.net.entry.trim().is_empty()).then_some("Save"))),
        Screen::Code if !m.net.url => v.extend(super::osk::legend(s, crate::net::is_short(&m.net.entry).then_some("Join"))),
        Screen::Code => {
            let keys = m.keys().len();
            let ok = match s.checked_sub(keys) {
                None => Some("Type"),
                Some(0) => Some("Delete"),
                Some(1) => Some("Paste"),
                // B323: Save a relay URL that parses
                Some(2) => crate::net::relay_url(&m.net.entry).is_ok().then_some("Save"),
                _ => Some("Back"),
            };
            // B207: typing on the phone's keyboard: no grid to move on or type from
            let grid = !super::online::touch_typing();
            if grid {
                v.push((Act::Move, "Move"));
            }
            v.extend(ok.map(|ok| (Act::Ok, ok)));
            // B239: □ deletes, ○ leaves
            v.extend([(Act::Type, "Type"), (Act::Page, "Delete"), (Act::Back, "Back")].into_iter().filter(|a| grid || a.0 == Act::Back));
        }
        // B938: the host's Mode menu, its choices across and down
        Screen::Lobby if m.net.team.ask && m.net.ask.is_none() && m.net.keep.is_empty() => v.extend([(Act::Move, "Move"), (Act::Ok, "Choose"), (Act::Back, "Cancel")]),
        Screen::Lobby if m.net.ask.is_none() && !m.net.keep.is_empty() => v.extend([(Act::UpDown, "Move"), (Act::Ok, "Choose"), (Act::Back, "Not this time")]),
        Screen::Lobby if m.net.ask.is_some() => v.extend([(Act::UpDown, "Move"), (Act::Ok, "Choose"), (Act::Back, "Leave")]),
        // B523: the host's kick prompt; a card carried to another
        Screen::Lobby if m.net.kick.is_some() || m.net.leave.is_some() => v.extend([(Act::UpDown, "Move"), (Act::Ok, "Choose"), (Act::Back, "Cancel")]),
        Screen::Lobby if let Some(from) = m.carrying() => {
            moves(&mut v, (true, true));
            v.extend([(Act::Ok, if m.target_seat() == Some(from) { "Put Back" } else { "Drop" }), (Act::Back, "Cancel")]);
        }
        // F58: the host's team Daily challenge page over the lobby
        Screen::Lobby if m.net.daily.team => v.extend(m.daily_legend()),
        Screen::Lobby => {
            moves(&mut v, m.pill_axes());
            if m.lobby_bot() {
                v.extend([(Act::Costume, "Costume"), (Act::Page, "Remove")]);
            }
            if m.kickable().is_some() {
                v.push((Act::Page, "Kick"));
            }
            // B396: this machine's own card: its costume and hand right there
            if m.lobby_own() {
                v.extend([(Act::Costume, "Costume"), (Act::Hand, "Hand")]);
            }
            // B40g3 / F105b: the host's △ on any player's card opens its handicap sheet
            if m.lobby_handicap_seat().is_some() {
                v.push((Act::Card, "Handicap"));
            }
            if let Some(ok) = m.lobby_ok() {
                v.push((Act::Ok, ok));
            }
            // F81: the host's L3 (keyboard: M; B880: □ is Remove, as on every screen) and Start, from anywhere
            if m.lobby_mode() {
                v.push((Act::Mode, "Mode"));
            }
            if m.lobby_team().is_some() {
                v.push((Act::Card, "Swap team"));
            }
            if m.net.hosting && m.net.room.is_some() && m.counting() == 0 {
                v.push((Act::Name, "Start"));
            }
            // B929: ○ keeps a lobby that can be kept (home, still in it)
            v.push((Act::Back, if m.keepable() { "Back" } else { "Leave" }));
        }
        // B373: a kind the store doesn't carry yet has nothing to move to or choose
        // (B383: the kind switch only while the row shows more than one kind)
        Screen::Mods if m.add.empty_kind() => v.extend(m.add.kind_switch().into_iter().chain([(Act::Back, "Back")])),
        // B372: Browse's grid says what its tiles' buttons do
        Screen::Mods if let Some(l) = super::mods_screen::browse_legend(m) => v.extend(l),
        Screen::Mods => {
            moves(&mut v, (true, m.add.sideways(m.sel)));
            v.push((Act::Ok, "Choose"));
            if super::mods_screen::show_keys(m) {
                v.push((Act::Costume, "Show"));
            }
            v.extend(m.add.kind_switch().into_iter().chain([(Act::Back, "Back")]));
        }
        Screen::Extras => v.extend([(Act::UpDown, "Move"), (Act::Ok, "Open Ko-fi"), (Act::Back, "Back")]),
        Screen::Tournament => v.extend(m.tour_legend()),
        Screen::Gauntlet => v.extend(m.gauntlet_legend()),
        Screen::Challenge => v.extend(m.challenge_legend()),
        _ => {}
    }
    // B817: Start on the main menu opens Settings (the keyboard's N; B966: Enter is ✕ there, as on other menus)
    if m.start_opens_settings() {
        v.push((Act::Name, "Settings"));
    }
    // B558: the Settings pages over the select and the lobby
    if m.settings_here(dev) {
        v.push((Act::Settings, "Settings"));
    }
    v.into_iter().map(|(a, l)| (a, l.to_string())).collect()
}

/// "Move" on whichever of ↑↓ and ←→ go somewhere.
fn moves(v: &mut Vec<(Act, &str)>, axes: (bool, bool)) {
    match axes {
        (true, true) => v.push((Act::Move, "Move")),
        (true, false) => v.push((Act::UpDown, "Move")),
        (false, true) => v.push((Act::LeftRight, "Move")),
        _ => {}
    }
}

/// B1174: whether unseated `dev`'s ✕ on the select takes a seat. In a Challenge, Gauntlet or Daily pick only a doubles
/// partner's card is open (the opponents are fixed), a Challenge's only with Friends here on (`contest_step`).
fn can_take_seat(m: &Menu, dev: Dev) -> bool {
    use super::contest::Contest;
    let partner = m.doubles && m.seats[1].is_none();
    m.can_join()
        && match m.contest {
            None => true,
            Some(Contest::Challenge) => partner && m.co_op_joins(dev),
            Some(Contest::Daily) => partner && (!m.co_op() || m.co_op_joins(dev)),
            Some(Contest::Gauntlet) => partner,
        }
}

/// The devices driving `m`'s screen and each one's player (None: not seated): the seated humans on the select and
/// seat assignment (and the last-used one there if it isn't seated: it can join), the host on Mode and Confirm, else
/// the last used.
fn drivers(m: &Menu, last: Dev) -> Vec<(Dev, Option<usize>)> {
    let seated = |m: &Menu| (0..m.players()).filter_map(|p| m.seats[p].map(|d| (d, Some(p)))).collect::<Vec<_>>();
    let seat = |d: Dev| (0..m.players()).find(|&p| m.seats[p] == Some(d));
    match m.screen {
        Screen::Chars | Screen::Assign => {
            let mut v = seated(m);
            // B437: the assignment's driver, taken off every seat until it leaves, still drives it
            if let Some(d) = m.lead().filter(|d| m.screen == Screen::Assign && !v.iter().any(|x| x.0 == *d)) {
                v.insert(0, (d, None));
            }
            v.dedup_by_key(|x| x.0);
            if (m.screen == Screen::Assign || can_take_seat(m, last)) && !v.iter().any(|x| x.0 == last) {
                v.push((last, None));
            }
            v
        }
        Screen::Mode | Screen::Confirm if m.seats[0].is_some() => vec![(m.seats[0].unwrap(), Some(0))],
        _ => vec![(last, seat(last))],
    }
}

/// The main menus' legend: each driving device's entries, devices with the same ones in one group.
pub(super) fn groups(m: &Menu, last: Dev, bind: &Bindings) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    let mut seen = Vec::new();
    for (dev, p) in drivers(m, last) {
        if dev == Dev::Open || seen.contains(&dev) {
            continue;
        }
        seen.push(dev);
        let items: Vec<Item> =
            acts(m, dev).into_iter().map(|(act, label)| Item { act, keys: menu_keys(act, bind, m.screen == Screen::Chars), label, dim: kind_ends(m, act, p) }).collect();
        let id = match dev {
            Dev::Keys => None,
            Dev::Pad(e) => Some(e),
            Dev::Open => unreachable!(),
        };
        match out.iter_mut().find(|g| g.items == items) {
            Some(g) => g.devs.push(id),
            None => out.push(Group { tag: p.map(|p| format!("{}P", p + 1)), devs: vec![id], items }),
        }
    }
    out.retain(|g| !g.items.is_empty());
    if m.screen == Screen::Chars {
        out = shared(out);
    }
    if out.len() == 1 {
        out[0].tag = None;
    }
    out
}

/// B462: which half of the L2 / R2 hint (`act` [`Act::Kind`]) does nothing for player `p` on `m`'s screen: the
/// select's first section's first tile (L2) and last section (R2), the Mods page's first and last kind tab; B471:
/// L1 / R1's on the Mods page's first and last Show tab.
fn kind_ends(m: &Menu, act: Act, p: Option<usize>) -> [bool; 2] {
    match (act, m.screen, p) {
        (Act::Kind, Screen::Chars, Some(p)) => m.section_ends(p),
        (Act::Kind, Screen::Mods, _) => super::mods_kind::ends(m.add.kind, &m.add.kinds_shown()),
        (Act::Costume, Screen::Mods, _) => super::mods_screen::show_ends(&m.add),
        _ => [false; 2],
    }
}

/// B348: the select's players all do the same things, so its legend is one bar for every device instead of a tagged
/// group per player: each action once, in the select's order, its labels where players differ joined ("Cancel /
/// Leave").
fn shared(groups: Vec<Group>) -> Vec<Group> {
    const ORDER: [Act; 6] = [Act::Move, Act::Costume, Act::Hand, Act::Page, Act::Ok, Act::Back];
    let rank = |a: Act| ORDER.iter().position(|&o| o == a).unwrap_or(ORDER.len());
    if groups.is_empty() {
        return groups;
    }
    let mut one = Group { tag: None, devs: Vec::new(), items: Vec::new() };
    let mut labels: Vec<Vec<String>> = Vec::new();
    for g in groups {
        one.devs.extend(g.devs);
        for it in g.items {
            match one.items.iter().position(|x| x.act == it.act) {
                Some(i) => {
                    // B462: a half dims only where it does nothing for every player
                    let d = &mut one.items[i].dim;
                    *d = [d[0] && it.dim[0], d[1] && it.dim[1]];
                    if !labels[i].contains(&it.label) {
                        labels[i].push(it.label);
                    }
                }
                None => {
                    labels.push(vec![it.label.clone()]);
                    one.items.push(it);
                }
            }
        }
    }
    for (it, l) in one.items.iter_mut().zip(labels) {
        it.label = l.join(" / ");
    }
    one.items.sort_by_key(|it| rank(it.act));
    vec![one]
}

/// Fills the legend from the main menu (and its Settings screens over a paused match).
pub(super) fn fill(menu: Res<Menu>, last: Res<Last>, bind: Res<Bindings>, mut legend: ResMut<Legend>) {
    let dev = match *last {
        Last::Pad(e) => Dev::Pad(e),
        _ => Dev::Keys,
    };
    let style = dev_style(last.dev());
    LAST_STYLE.store(Style::ALL.iter().position(|s| *s == style).unwrap_or(0) as u8, Ordering::Relaxed);
    legend.0 = groups(&menu, dev, &bind);
    // F110: Edit Touch Layout over the menus takes every touch: no menu's buttons to name under it
    if super::super::touch_pad::editing() {
        legend.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Effect, Press, online};
    use super::*;

    const DIRS: [fn(&mut Press) -> &mut bool; 4] = [|p| &mut p.up, |p| &mut p.down, |p| &mut p.left, |p| &mut p.right];

    fn press(f: fn(&mut Press) -> &mut bool) -> Press {
        let mut p = Press::default();
        *f(&mut p) = true;
        p
    }

    /// Whether `dev`'s press does anything on `m`: the menu ends up unlike a step with nothing pressed (which fills
    /// in what a screen sets up lazily), or it asks for more than the refusal sound.
    fn handled(m: &Menu, dev: Dev, f: fn(&mut Press) -> &mut bool) -> bool {
        let (mut idle, mut n) = (m.clone(), m.clone());
        idle.step(dev, Press::default());
        let fx = n.step(dev, press(f));
        format!("{n:?}") != format!("{idle:?}") || fx.iter().any(|e| *e != Effect::Sound(1))
    }

    /// Every screen's legend (each state reachable with the d-pad from a start, on that screen) lists exactly the
    /// presses `Menu::step` takes there: a direction axis, ✕, ○, △, L1/R1, □, Select.
    #[test]
    fn legend_lists_what_each_screen_handles() {
        let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
        let base = |screen| {
            let mut m = Menu { screen, doubles: true, seats: [Some(Dev::Keys), None, None, None], ..default() };
            m.players[0].cursor = 6;
            m
        };
        let online = |screen| {
            let mut m = base(screen);
            online::sample(&mut m);
            m
        };
        let mut starts: Vec<(Menu, Dev)> = vec![(Menu::default(), Dev::Keys)];
        for s in [Screen::Display, Screen::Graphics, Screen::Advanced, Screen::Sound, Screen::ModSettings, Screen::Controls, Screen::Mode, Screen::Assign, Screen::Chars, Screen::Confirm, Screen::Online, Screen::Mods, Screen::Extras] {
            starts.push((base(s), Dev::Keys));
        }
        let mut m = base(Screen::Main);
        m.add.ask = Some(0);
        starts.push((m, Dev::Keys));
        // M195: the main list with saves, the Continue screen open over it, its delete confirm, a save that can't load
        let mut m = super::super::continue_screen::tests::with_saves(3);
        starts.push((m.clone(), Dev::Keys));
        m.saved.open = true;
        starts.push((m.clone(), Dev::Keys));
        m.saved.ask = Some(1);
        starts.push((m.clone(), Dev::Keys));
        m.saved.ask = None;
        m.saved.list[0].refusal = Some("Mods changed".into());
        starts.push((m, Dev::Keys));
        // B373: a Mods kind tab the store doesn't carry yet
        let mut m = base(Screen::Mods);
        m.add.kind = crate::modstore::Kind::Umpire;
        starts.push((m, Dev::Keys));
        // B326: a Settings row picked, on every row of every page (B411: Advanced, which opens its page, never is)
        for s in [Screen::Display, Screen::Graphics, Screen::Advanced, Screen::Sound, Screen::ModSettings] {
            // (M165: nor Add Voices, which opens the file picker)
            // (F55: nor Name and Relay, which open the keys or their list)
            for sel in (0..options::page(s).len()).filter(|&i| !matches!(options::page(s)[i], options::Opt::Advanced | options::Opt::AddVoices | options::Opt::SaveBugReport | options::Opt::ShareLog | options::Opt::Name | options::Opt::Relay)) {
                let mut m = base(s);
                (m.sel, m.editing) = (sel, Some(m.settings));
                starts.push((m.clone(), Dev::Keys));
                // B498: its dropdown open
                if options::listed(options::page(s)[sel]) {
                    m.listing = Some(1);
                    starts.push((m, Dev::Keys));
                }
            }
        }
        // F55: Relay's list open
        let mut m = base(Screen::ModSettings);
        m.sel = options::page(Screen::ModSettings).iter().position(|o| *o == options::Opt::Relay).unwrap();
        (m.editing, m.listing) = (Some(m.settings), Some(1));
        starts.push((m, Dev::Keys));
        let mut m = base(Screen::Controls);
        m.rebinding = Some(0);
        starts.push((m, Dev::Keys));
        // seat assignment: a pad not yet in, and in
        starts.push((base(Screen::Assign), pad));
        let mut m = base(Screen::Assign);
        m.seats[1] = Some(pad);
        starts.push((m.clone(), pad));
        // the select: two humans, one or both ready; the court / umpire pickers
        m.screen = Screen::Chars;
        starts.push((m.clone(), pad));
        m.players[1].ready = true;
        starts.push((m.clone(), pad));
        m.players[0].ready = true;
        starts.push((m, pad));
        // B371: 2P's name picker: the list (a saved name, New name, No name), then typing one
        let mut m = base(Screen::Assign);
        (m.screen, m.seats[1]) = (Screen::Chars, Some(pad));
        m.names.saved = vec!["ANNA".into()];
        m.names.open[1] = Some(super::super::names::Picker::List(0));
        starts.push((m.clone(), pad));
        m.names.open[1] = Some(super::super::names::Picker::Typing("AB".into(), 0));
        starts.push((m, pad));
        for sel in [1, 4] {
            let mut m = base(Screen::Confirm);
            (m.sel, m.picking) = (sel, Some(0));
            starts.push((m, Dev::Keys));
        }
        for s in [Screen::Lobbies, Screen::Lobby, Screen::Code] {
            starts.push((online(s), Dev::Keys));
        }
        let mut m = online(Screen::Lobby);
        m.net.ask = Some(7);
        starts.push((m, Dev::Keys));
        // B484: the prompt over the select and the confirm
        for s in [Screen::Chars, Screen::Confirm] {
            let mut m = online(s);
            m.net.ask = Some(7);
            starts.push((m, Dev::Keys));
        }
        let mut m = online(Screen::Lobby);
        m.net.hosting = false;
        starts.push((m, Dev::Keys));
        let mut m = online(Screen::Code);
        (m.net.naming, m.net.entry) = (true, String::new());
        starts.push((m, Dev::Keys));

        // B794: a Challenge pick (greyed tiles: no costume owned), singles; a doubles partner on its Random card
        let mut m = base(Screen::Main);
        super::super::contest::challenge_sample(&mut m, false);
        // one costume owned on a character not owned (costume 9 alone)
        m.challenge.progress.as_mut().unwrap().owned[hst_data::challenge::Item::Costume9(7).number()] = true;
        starts.push((m, Dev::Keys));
        let mut m = base(Screen::Main);
        super::super::contest::challenge_sample(&mut m, true);
        // (the partner's card is the one the detail panel follows, as after 1P's ✕)
        (m.players[0].ready, m.focus) = (true, 1);
        starts.push((m, Dev::Keys));

        let mut checked = 0;
        for (mut start, last) in starts {
            // as every step leaves it: nobody not ready on a taken costume
            start.skip_taken();
            let screen = start.screen;
            let mut seen = std::collections::HashSet::new();
            let mut todo = vec![start];
            while let Some(m) = todo.pop() {
                if !seen.insert(format!("{m:?}")) || seen.len() > 400 {
                    continue;
                }
                for f in DIRS {
                    let mut n = m.clone();
                    n.step(last, press(f));
                    if n.screen == screen {
                        todo.push(n);
                    }
                }
                for (dev, _) in drivers(&m, last) {
                    let acts = acts(&m, dev);
                    let pills = card_pills(&m, dev);
                    let has = |a: &[Act]| acts.iter().any(|(x, _)| a.contains(x)) || pills.iter().any(|x| a.contains(x));
                    let h = |f| handled(&m, dev, f);
                    // ✕ there reloads the game, opens a file picker or reaches the store: taken as handled
                    let ok = matches!(m.screen, Screen::Mods) && !m.add.empty_kind() || m.add.ask.is_some() || m.screen == Screen::Main && m.stale.0 == Some(0) || h(|p| &mut p.ok);
                    let got = [
                        h(|p| &mut p.up) || h(|p| &mut p.down),
                        h(|p| &mut p.left) || h(|p| &mut p.right),
                        ok,
                        h(|p| &mut p.back),
                        h(|p| &mut p.card),
                        h(|p| &mut p.prev) || h(|p| &mut p.next),
                        h(|p| &mut p.page),
                        h(|p| &mut p.hand),
                        h(|p| &mut p.kind_prev) || h(|p| &mut p.kind_next),
                        h(|p| &mut p.name),
                        h(|p| &mut p.settings),
                        h(|p| &mut p.mode),
                    ];
                    let want = [
                        has(&[Act::Move, Act::UpDown]),
                        has(&[Act::Move, Act::LeftRight]),
                        has(&[Act::Ok, Act::Select]),
                        has(&[Act::Back]),
                        has(&[Act::Card]),
                        has(&[Act::Costume]),
                        has(&[Act::Page]),
                        has(&[Act::Hand]),
                        has(&[Act::Kind]),
                        has(&[Act::Name, Act::Go]),
                        has(&[Act::Settings]),
                        has(&[Act::Mode]),
                    ];
                    assert_eq!(got, want, "{:?} sel {} {dev:?}: [↕ ↔ ✕ ○ △ L1R1 □ Select L2R2 Start R3 L3] handled vs legend {acts:?}", m.screen, m.sel);
                    checked += 1;
                }
            }
        }
        assert!(checked > 200, "{checked}");
    }

    /// B463: the select's keyboard caps: Q / E the sections (as Settings' tabs), Z / X the costume, 1-4 the emotes (a
    /// pad's right stick, B475: one hint for its four ways); the Mods page's kind tabs stay 1 / 3.
    #[test]
    fn select_keys() {
        let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], ..default() };
        m.players[0].cursor = 1;
        let bind = Bindings::default();
        let g = groups(&m, Dev::Keys, &bind);
        let keys = |a: Act| g[0].items.iter().find(|it| it.act == a).map(|it| it.keys.clone());
        assert_eq!(menu_keys(Act::Kind, &bind, true), ["Q", "E"]);
        // F25: the costume is the card's pill (its caps there: `button_names` below), not in the footer
        assert_eq!(keys(Act::Costume), None);
        assert_eq!(card_pills(&m, Dev::Keys), [Act::Costume, Act::Hand, Act::Back]);
        assert_eq!(keys(Act::Emote), Some(vec!["1-4".into()]));
        // B475: one Emote hint for the right stick's four ways and the emote keys, no R / F
        assert_eq!(g[0].items.iter().filter(|it| it.label.contains("Emote") || it.label.contains("Win")).count(), 1);
        assert_eq!(button_names(None, Act::Costume, &bind), ["Z", "X"]);
        assert_eq!(glyphs(Style::Xbox, &item(Act::Emote, "", &[])), [Glyph::Stick]);
        assert_eq!(menu_keys(Act::Kind, &bind, false), ["1", "3"]);
    }

    /// B348: the select's legend is one untagged bar for every player's device, each action once.
    #[test]
    fn select_legend_is_one_shared_bar() {
        let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
        let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
        m.players[0].cursor = 6;
        let bind = Bindings::default();
        for ready in [false, true] {
            m.players[1].ready = ready;
            let g = groups(&m, Dev::Keys, &bind);
            assert_eq!(g.len(), 1, "{g:?}");
            assert_eq!(g[0].tag, None);
            assert_eq!(g[0].devs.len(), 2);
            let shown: Vec<Act> = g[0].items.iter().map(|it| it.act).collect();
            let mut once = shown.clone();
            once.dedup();
            assert_eq!(shown, once, "{shown:?}");
            for dev in [Dev::Keys, pad] {
                for (a, l) in acts(&m, dev) {
                    let it = g[0].items.iter().find(|it| it.act == a).expect("every player's action");
                    assert!(it.label.contains(&l), "{l} in {}", it.label);
                }
            }
        }
    }

    /// B927: on the select and the Ready to play? screen a pad's Start opens the name picker, so its legend entry
    /// says it changes the name, never a bare "Name" or "Start" that reads as starting the match.
    #[test]
    fn select_start_says_change_name() {
        let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
        for screen in [Screen::Chars, Screen::Confirm] {
            let mut m = Menu { screen, doubles: true, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
            m.players[0].cursor = 6;
            if screen == Screen::Confirm {
                (m.players[0].ready, m.players[1].ready) = (true, true);
            }
            for dev in [Dev::Keys, pad] {
                let names: Vec<String> = acts(&m, dev).into_iter().filter(|(a, _)| *a == Act::Name).map(|(_, l)| l).collect();
                // Ready to play?'s foot hints are the host's (the keyboard here) alone
                let want: &[&str] = if screen == Screen::Chars || dev == Dev::Keys { &["Change name"] } else { &[] };
                assert_eq!(names, want, "{screen:?} {dev:?}");
            }
        }
    }
}

#[cfg(test)]
#[path = "touch_reach_tests.rs"]
mod touch_reach_tests;

#[cfg(test)]
#[path = "legend_join_tests.rs"]
mod legend_join_tests;
