//! M195 (concept, *Main menu and Continue*; ours, menus aren't 1:1): saved matches (`save_game`) on the main menu.
//! With a save, a tall Continue card heads the main list (`home.rs`); with one save it resumes it, with several it
//! opens this screen over the main one: a card per save in the lobby's player cards' style (a header in the mode's
//! colour with a chip, the faces, names, a mini board, the court and when it was saved), under them the navy bar of
//! the chosen save's court, umpire, length and server and the yellow Resume (an online save's Open lobby, greyed
//! Can't resume with the reason). △ / L / Del deletes the chosen save after a confirm. Laid out across the whole view
//! (`Grid::extra`), the cards in as many rows as the width needs and scaled as one, so any aspect ratio fits.

use super::frame::{self, Cell, Geo, Thumb};
use super::match_card;
use super::{CHAR_NAMES, COURTS, Dev, Draw, Effect, GRID, Menu, Player, Press, Screen, Tex, Text, UMPIRES, WHITE, Who, pointer};
use crate::play::save_game::{self, Head, MatchSave, Mode, Saves};
use crate::play::tournament::Cup;
use bevy::prelude::Entity;
use std::path::PathBuf;

/// The saved matches the menu shows, newest first; whether the Continue screen is open over the main one, and its
/// delete confirm (`Some(0)` Delete, `Some(1)` Keep).
#[derive(Clone, Debug, Default)]
pub(super) struct Saved {
    pub(super) list: Vec<Card>,
    /// Read since the menu came up (or back from a match).
    loaded: bool,
    pub(super) open: bool,
    pub(super) ask: Option<usize>,
    /// The flags of the save being resumed, from its choice to the match's start (`launch_flags`).
    launch: Option<Vec<String>>,
    /// B803: the saved tournament (none finished), its card after the matches' (`continue_cup.rs`), and the
    /// tournament save's version it was read at.
    pub(super) cup: Option<Cup>,
    cup_read: Option<u32>,
    /// F126: a save's controllers step is open (its seats on the controllers screen before the match): the menu as it
    /// was before it, put back by Back.
    resume_was: Option<ResumeWas>,
    /// F126: the step's seats still wait for today's guess, which needs the gamepads ([`resume_prefill`]).
    prefill: bool,
    /// F126: its Start pressed: the match plays the seats as the screen left them ([`launch_flags`]).
    picked: bool,
}

/// F126: what the controllers step of a resumed save changes on the menu: its mode, seats, computer players, picks and
/// the Continue screen's chosen card.
#[derive(Clone, Debug)]
struct ResumeWas {
    doubles: bool,
    seats: [Option<Dev>; 4],
    bots: [bool; 4],
    players: [Player; 4],
    sel: usize,
}

/// One save: its file, what it says about itself and, when it can't be resumed, why.
#[derive(Clone, Debug)]
pub(super) struct Card {
    pub(super) path: PathBuf,
    pub(super) head: Head,
    pub(super) refusal: Option<String>,
}

impl Card {
    pub(super) fn new(path: PathBuf, head: Head) -> Self {
        let refusal = match head.check() {
            Err(r) => Some(r.to_string()),
            // the menus' match start gives the flags; a save without them can't be set up again
            // M199: an online one is hosted again from its lobby
            Ok(()) if head.mode == Mode::Online && head.setup.lobby.is_none() => Some("Saved without its lobby".into()),
            Ok(()) if head.mode == Mode::Local && head.setup.flags.is_empty() => Some("Saved without its setup".into()),
            Ok(()) => None,
        };
        Card { path, head, refusal }
    }

    fn online(&self) -> bool {
        self.head.mode == Mode::Online
    }
}

/// The save waiting for its match to start (`started` hands it to the match).
static PENDING: std::sync::Mutex<Option<MatchSave>> = std::sync::Mutex::new(None);

impl Menu {
    /// Reads the saves folder once after the menu comes up or a match comes back (`after_result`, every frame).
    /// B803: the saved tournament too, again whenever it's written or cleared.
    pub(super) fn saved_refresh(&mut self) {
        if cfg!(test) {
            return;
        }
        let version = super::tour::saved_version();
        let cup_stale = self.saved.cup_read != Some(version);
        if self.saved.loaded && !cup_stale {
            return;
        }
        if cup_stale {
            (self.saved.cup_read, self.saved.cup) = (Some(version), super::tour::saved_cup());
        }
        if !self.saved.loaded {
            self.saved.loaded = true;
            self.saved.list = Saves::user().list().into_iter().map(|e| Card::new(e.path, e.head)).collect();
        }
        let n = self.continue_len();
        if self.saved.open && n < 2 {
            self.saved.open = false;
        }
        if self.screen == Screen::Main && !self.saved.open {
            self.sel = self.sel.min(self.main_rows().len() - 1);
        }
    }

    /// Back from a match: read the saves again (it may have saved or finished one).
    pub(super) fn saved_stale(&mut self) {
        (self.saved.loaded, self.saved.open, self.saved.ask, self.saved.launch, self.saved.resume_was, self.saved.picked) = (false, false, None, None, None, false);
    }

    /// The main list's Continue card chosen: B931: it always opens the screen, one save or several, Online on or off;
    /// the save is picked there.
    pub(super) fn continue_chosen(&mut self, _dev: Dev, out: &mut Vec<Effect>) {
        if self.continue_len() > 0 {
            (self.saved.open, self.saved.ask, self.sel) = (true, None, 0);
            out.push(Effect::Sound(2));
        }
    }

    /// Resume save `i`: a local one starts its match from its own setup (the players at today's devices), an online
    /// one goes to Online with Host chosen (it's hosted again from the lobby).
    fn resume(&mut self, i: usize, dev: Dev, out: &mut Vec<Effect>) {
        // B821: the last match's card plays it again
        if self.rematch_at(i) {
            return self.rematch_go(out);
        }
        if self.cup_at(i) {
            return self.resume_cup(out);
        }
        let Some(i) = self.save_index(i) else { return };
        let c = &self.saved.list[i];
        if c.refusal.is_some() {
            out.push(Effect::Sound(1));
            return;
        }
        if c.online() {
            // M199: its lobby goes with it, the next lobby hosted offers it (Resume / New match)
            let read = Saves::user().read(&c.path).inspect_err(|e| bevy::log::warn!("{}: {e}", c.path.display()));
            if !read.is_ok_and(crate::play::netplay::host_again) {
                self.saved.list[i].refusal = Some("Can't read it".into());
                out.push(Effect::Sound(1));
                return;
            }
            let doubles = !c.head.setup.singles;
            self.saved.open = false;
            // F55: no Online menu to pick Host on: its lobby hosted at once
            self.online_prep(dev, out);
            // B933: Back from its lobby goes home onto the Continue tile
            self.club.came = Some(super::home::Row::Continue);
            self.net.host_save = true;
            (self.net.go, self.net.fit, self.doubles) = (Some(super::online::Go::Host), 0, doubles);
            self.online_enter(out);
            return;
        }
        match Saves::user().read(&c.path) {
            Ok(save) => {
                self.saved.launch = Some(save.head.setup.flags.clone());
                let head = save.head.clone();
                *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(save);
                // F126: who plays which side is asked first
                self.resume_assign(&head, dev, out);
            }
            Err(e) => {
                bevy::log::warn!("{}: {e}", c.path.display());
                self.saved.list[i].refusal = Some("Can't read it".into());
                out.push(Effect::Sound(1));
            }
        }
    }

    /// One press while the Continue screen is open (it takes them all); returns whether it was.
    pub(super) fn continue_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        // a press on the main screen: no save is on its way into a match (its Rematch plays the menu's setup)
        (self.saved.launch, self.saved.resume_was, self.saved.picked) = (None, None, false);
        if !self.saved.open {
            return false;
        }
        let n = self.continue_len();
        if let Some(a) = self.saved.ask {
            // the confirm: any direction swaps Delete / Keep (the pointer's buttons press ← or → with ✕)
            let a = if k.left { 0 } else if k.right { 1 } else if k.up || k.down { 1 - a } else { a };
            if Some(a) != self.saved.ask {
                self.saved.ask = Some(a);
                out.push(Effect::Sound(0));
            }
            if k.ok && a == 0 {
                self.delete_save(self.sel.min(n.saturating_sub(1)));
                out.push(Effect::Sound(2));
            } else if k.ok || k.back {
                self.saved.ask = None;
                out.push(Effect::Sound(1));
            }
            return true;
        }
        if k.back {
            self.close_continue();
            out.push(Effect::Sound(1));
            return true;
        }
        if n == 0 {
            return true;
        }
        // the cards in reading order: ← ↑ the one before, → ↓ the next, round the ends
        let d = (k.right || k.down) as i32 - (k.left || k.up) as i32;
        if d != 0 && n > 1 {
            self.sel = (self.sel.min(n - 1) as i32 + d).rem_euclid(n as i32) as usize;
            out.push(Effect::Sound(0));
        }
        if k.card && self.rematch_at(self.sel.min(n - 1)) {
            // B821: the last match is no save: nothing to delete
            out.push(Effect::Sound(1));
        } else if k.card {
            self.saved.ask = Some(1);
            out.push(Effect::Sound(2));
        } else if k.ok {
            self.resume(self.sel.min(n - 1), dev, out);
        }
        true
    }

    /// The Continue screen closed: the main list's Continue card chosen.
    fn close_continue(&mut self) {
        self.saved.open = false;
        self.sel = self.main_at(super::home::Row::Continue);
    }

    /// Deletes save `i` (its file and card); none left, back to the main list.
    fn delete_save(&mut self, i: usize) {
        self.saved.ask = None;
        if self.cup_at(i) {
            self.delete_cup();
        } else if let Some(k) = self.save_index(i) {
            let c = self.saved.list.remove(k);
            if !cfg!(test) {
                Saves::user().delete(&c.path);
            }
        } else {
            return;
        }
        let n = self.continue_len();
        if n == 0 {
            self.saved.open = false;
            self.sel = self.main_at(super::home::Row::Local);
        } else {
            self.sel = i.min(n - 1);
        }
    }

    /// F126: save `h` chosen by `dev`: the controllers screen with its seats, its human seats on today's guess
    /// (`remap`, put on by [`resume_prefill`] once the gamepads are known) and its computer players fixed, its players
    /// on their picks.
    fn resume_assign(&mut self, h: &Head, dev: Dev, out: &mut Vec<Effect>) {
        self.saved.resume_was = Some(ResumeWas { doubles: self.doubles, seats: self.seats, bots: self.bots, players: self.players, sel: self.sel });
        self.doubles = !h.setup.singles;
        for p in 0..4 {
            self.players[p] = if p < self.players() { self.save_player(h, p) } else { Player::fresh() };
        }
        (self.saved.prefill, self.saved.picked) = (true, false);
        self.resume_seat(&[], dev);
        (self.assign_was, self.keep, self.held) = (None, None, false);
        self.sel = (0..self.players()).find(|&p| !self.bots[p]).unwrap_or(0);
        self.saved.open = false;
        self.screen = Screen::Assign;
        out.push(Effect::Sound(2));
    }

    /// F126: the step's seats on today's guess with gamepads `pads` (sorted), `dev` (the one that chose the save)
    /// driving the screen wherever it sits.
    fn resume_seat(&mut self, pads: &[Entity], dev: Dev) {
        let (Some(was), Some(flags)) = (&self.saved.resume_was, &self.saved.launch) else { return };
        let saved = flags.iter().position(|f| f == "--pads").and_then(|i| flags.get(i + 1)).map_or("", String::as_str);
        (self.seats, self.bots) = resume_seats(saved, &was.seats, pads);
        self.assign_lead = (self.seats[self.first_seat()] != Some(dev)).then_some(dev);
    }

    /// F126: save `h`'s match player `p` as a ready pick: its character (or mod) and costume.
    fn save_player(&self, h: &Head, p: usize) -> Player {
        let costume = h.setup.outfits.get(p).copied().unwrap_or(0);
        match self.save_who(h, p) {
            Who::Mod(i) => Player { modded: true, pick: i, costume, ready: true, ..Default::default() },
            Who::Disc(c) => Player { cursor: GRID.iter().position(|g| g.0 == c).unwrap_or(0), costume, ready: true, ..Default::default() },
        }
    }

    /// F126: a save's controllers step is open: its computer players stay where they are and stay computers.
    pub(super) fn resume_seats_fixed(&self) -> bool {
        self.saved.resume_was.is_some() && self.screen == Screen::Assign
    }

    /// F126: the controllers step of a resumed save left: `keep` (Start) starts its match with these seats, else
    /// (Back) the Continue screen again with the menu as it was. Returns whether it was that step.
    pub(super) fn resume_assign_leave(&mut self, keep: bool, out: &mut Vec<Effect>) -> bool {
        let Some(was) = self.saved.resume_was.take() else { return false };
        if keep {
            (self.screen, self.saved.picked) = (Screen::Playing, true);
            out.extend([Effect::Sound(2), Effect::Launch]);
            return true;
        }
        cancelled(self);
        (self.doubles, self.seats, self.bots, self.players, self.sel) = (was.doubles, was.seats, was.bots, was.players, was.sel);
        (self.screen, self.saved.open) = (Screen::Main, true);
        out.push(Effect::Sound(1));
        true
    }

    /// The main list's newest save (the Continue card's).
    pub(super) fn newest_save(&self) -> Option<&Card> {
        self.saved.list.first()
    }

    /// Save `c`'s match player `p` as the menus show it: a disc character or an installed mod.
    pub(super) fn save_who(&self, h: &Head, p: usize) -> Who {
        let pin = h.setup.mods.get(p).and_then(|m| m.as_ref());
        match pin.and_then(|pin| self.mods.iter().position(|m| m.dir == pin.dir)) {
            Some(i) => Who::Mod(i),
            None => Who::Disc(h.setup.chars.get(p).copied().unwrap_or(0).min(CHAR_NAMES.len() - 1)),
        }
    }

    /// B1070: save `h`'s match player `p` as drawn: its character and the costume it picked (a costume pack's past a
    /// disc character's own, as the select resolves it).
    pub(super) fn save_pick(&self, h: &Head, p: usize) -> (Who, usize) {
        self.resolve(self.save_who(h, p), h.setup.outfits.get(p).copied().unwrap_or(0))
    }

    /// B1070: every face in its costume the saves' cards show, for `previews.rs` to bake and read.
    pub(super) fn save_picks(&self) -> Vec<(Who, usize)> {
        let n = if self.saved.open { self.saved.list.len() } else { self.saved.list.len().min(1) };
        self.saved.list[..n].iter().flat_map(|c| (0..c.head.setup.chars.len()).map(|p| self.save_pick(&c.head, p))).collect()
    }

    /// Match player `p`'s name in save `h`.
    pub(super) fn save_name(&self, h: &Head, p: usize) -> String {
        let pin = h.setup.mods.get(p).and_then(|m| m.as_ref());
        match (self.save_who(h, p), pin) {
            (Who::Mod(i), _) => self.mods[i].name.clone(),
            (_, Some(pin)) => pin.folder.clone(),
            (Who::Disc(c), None) => CHAR_NAMES[c].to_string(),
        }
    }

    /// The match players of each side in save `h`: team 0 (1P's), team 1.
    pub(super) fn save_teams(h: &Head) -> [Vec<usize>; 2] {
        if h.setup.singles { [vec![0], vec![1]] } else { [vec![0, 2], vec![1, 3]] }
    }

    /// "Carol vs Will", "Carol & Kent vs Jun & Lola".
    pub(super) fn save_players(&self, h: &Head) -> String {
        let [a, b] = Self::save_teams(h).map(|t| t.iter().map(|&p| self.save_name(h, p)).collect::<Vec<_>>().join(" & "));
        format!("{a} vs {b}")
    }

    /// The serving player's name.
    pub(super) fn save_server(&self, h: &Head) -> String {
        self.save_name(h, h.summary.server.clamp(0, 3) as usize)
    }

    /// The save's court as a menu court value (a mod court's, else the disc's).
    pub(super) fn save_court(&self, h: &Head) -> usize {
        let m = h.setup.court_mod.as_ref().and_then(|pin| self.court_mods.iter().position(|c| c.dir == pin.dir));
        m.map_or(h.setup.court.saturating_sub(1).min(COURTS - 1), |i| COURTS + 1 + i)
    }

    /// The save's umpire as a menu umpire value.
    pub(super) fn save_umpire(&self, h: &Head) -> usize {
        let m = h.setup.umpire_mod.as_ref().and_then(|pin| self.umpire_mods.iter().position(|u| u.dir == pin.dir));
        m.map_or((h.setup.umpire as usize).min(UMPIRES - 1), |i| UMPIRES + 1 + i)
    }

    /// Every face the saves' cards show, for `previews.rs` to bake.
    pub(super) fn save_faces(&self) -> Vec<Who> {
        let n = if self.saved.open { self.saved.list.len() } else { self.saved.list.len().min(1) };
        self.saved.list[..n].iter().flat_map(|c| (0..c.head.setup.chars.len()).map(|p| self.save_who(&c.head, p))).collect()
    }
}

/// "Local, singles" / "Online, doubles".
pub(super) fn mode_words(h: &Head) -> String {
    format!("{}, {}", if h.mode == Mode::Online { "Online" } else { "Local" }, if h.setup.singles { "singles" } else { "doubles" })
}

/// "1 set, 6 games" / "Best of 3, 4 games" (the flags' sets are the sets to win).
pub(super) fn length_words(h: &Head) -> String {
    let sets = (2 * h.setup.sets.max(1) - 1) as usize;
    let s = if sets == 1 { "1 set".to_string() } else { format!("Best of {sets}") };
    format!("{s}, {} games", h.setup.games)
}

/// When `saved` was, seen at `now` (seconds since 1970): "Just now", "5 min ago", "3 hours ago", "Yesterday",
/// "4 days ago".
pub(super) fn ago(saved: u64, now: u64) -> String {
    let s = now.saturating_sub(saved);
    match s {
        0..60 => "Just now".into(),
        60..3600 => format!("{} min ago", s / 60),
        3600..7200 => "1 hour ago".into(),
        7200..86400 => format!("{} hours ago", s / 3600),
        86400..172800 => "Yesterday".into(),
        _ => format!("{} days ago", s / 86400),
    }
}

/// The clock now (seconds since 1970; M198: the browser's too, it has saves now).
pub(super) fn now() -> u64 {
    // T35: the bug recording's clock
    (crate::bug_record::unix_micros() / 1_000_000).max(0) as u64
}

/// The match's flags when a save is being resumed: its own setup's, with `--pads` given to today's devices (the menu's
/// seats where they're still human seats, then the keyboard and the pads in order; a human seat with no device left
/// plays as the computer).
pub(super) fn launch_flags(m: &Menu, pads: &[Entity]) -> Option<Vec<String>> {
    let mut a = m.saved.launch.clone()?;
    if let Some(i) = a.iter().position(|f| f == "--pads").filter(|i| i + 1 < a.len()) {
        let seats: Vec<Option<Dev>> = m.seats.to_vec();
        // F126: after its controllers step, the seats as it left them (a human seat left open plays as the computer)
        a[i + 1] = if m.saved.picked { picked(&a[i + 1], &seats, pads) } else { remap(&a[i + 1], &seats, pads) };
    }
    Some(a)
}

/// F126: today's guess at save `--pads` value `saved` ([`remap`] with the menu's `seats` and the sorted gamepads `pads`)
/// as the controllers screen's seats and computer players: a human seat with no device left stays open for a controller
/// to join; the rest are computers.
fn resume_seats(saved: &str, seats: &[Option<Dev>; 4], pads: &[Entity]) -> ([Option<Dev>; 4], [bool; 4]) {
    use super::controls::Seat;
    let human: Vec<bool> = saved.split(',').take(4).map(|s| Seat::parse(s).is_some()).collect();
    let guess: Vec<Option<Seat>> = remap(saved, seats, pads).split(',').map(Seat::parse).collect();
    let dev = |p: usize| match guess.get(p).copied().flatten() {
        Some(Seat::Keys) => Some(Dev::Keys),
        Some(Seat::Pad(i)) => pads.get(i).map(|&e| Dev::Pad(e)),
        None => None,
    };
    (std::array::from_fn(|p| dev(p).filter(|_| p < human.len() && human[p])), std::array::from_fn(|p| p < human.len() && !human[p]))
}

/// F126: `--pads` value `saved` with its human seats on the devices the controllers step left on them (`seats`), none
/// moved in; a seat with none plays as the computer.
fn picked(saved: &str, seats: &[Option<Dev>], pads: &[Entity]) -> String {
    use super::controls::Seat;
    let out: Vec<Option<Seat>> = saved
        .split(',')
        .enumerate()
        .map(|(p, s)| match (Seat::parse(s), seats.get(p).copied().flatten()) {
            (Some(_), Some(Dev::Keys)) => Some(Seat::Keys),
            (Some(_), Some(Dev::Pad(e))) => pads.iter().position(|x| *x == e).map(Seat::Pad),
            _ => None,
        })
        .collect();
    Seat::flag(&out)
}

/// F126: once a frame (`step_sys`, after the presses): a save's controllers step just opened takes today's guess at its
/// seats, now that the gamepads `pads` (sorted) are known.
pub(super) fn resume_prefill(m: &mut Menu, pads: &[Entity]) {
    if std::mem::take(&mut m.saved.prefill) && m.resume_seats_fixed() {
        let dev = m.assign_lead.or(m.seats[m.first_seat()]).unwrap_or(Dev::Keys);
        m.resume_seat(pads, dev);
    }
}

/// `--pads` value `saved` with its human seats on today's devices (`seats` the menu's, `pads` the sorted gamepads).
fn remap(saved: &str, seats: &[Option<Dev>], pads: &[Entity]) -> String {
    use super::controls::Seat;
    let human: Vec<bool> = saved.split(',').map(|s| Seat::parse(s).is_some()).collect();
    let as_seat = |d: Option<Dev>| match d {
        Some(Dev::Keys) => Some(Seat::Keys),
        Some(Dev::Pad(e)) => pads.iter().position(|x| *x == e).map(Seat::Pad),
        _ => None,
    };
    let mut free: Vec<Seat> = std::iter::once(Seat::Keys).chain((0..pads.len()).map(Seat::Pad)).collect();
    let mut out: Vec<Option<Seat>> = vec![None; human.len()];
    for (p, _) in human.iter().enumerate().filter(|(_, h)| **h) {
        if let Some(k) = as_seat(seats.get(p).copied().flatten()).and_then(|s| free.iter().position(|x| *x == s)) {
            out[p] = Some(free.remove(k));
        }
    }
    for (p, _) in human.iter().enumerate().filter(|(_, h)| **h) {
        if out[p].is_none() && !free.is_empty() {
            out[p] = Some(free.remove(0));
        }
    }
    Seat::flag(&out)
}

/// The match started from a save (after "starting the match"): it goes into the match once it's set up.
pub(super) fn started(m: &mut Menu) {
    m.saved.picked = false;
    if m.saved.launch.take().is_some()
        && let Some(save) = PENDING.lock().unwrap_or_else(|e| e.into_inner()).take()
    {
        save_game::resume_in_next(save);
    }
}

/// The match start called off before it began: nothing resumes.
pub(super) fn cancelled(m: &mut Menu) {
    (m.saved.launch, m.saved.picked) = (None, false);
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).take();
}

/// The most a card is scaled up (B805: the cards are sized as if the most saves kept were all there; B1082: up to
/// twice the card's own size, so a phone's cards are read at arm's length).
const MAX_SCALE: f32 = 2.0;
/// B1082: the fewest cards a sideways-scrolled row shows whole, so the list still reads as a list.
const MIN_SHOWN: usize = 2;
/// B1082: room left of the cards for the hand when the row is scrolled to its start.
const HAND_ROOM: f32 = 44.0;
/// The gap between two cards (as `match_card`'s grid).
const CARD_GAP: f32 = 8.0;
/// The foot: the navy bar's and Resume's height, Resume's width.
const FOOT_H: f32 = 40.0;
const START_W: f32 = 190.0;
/// B1071: the top of the bottom info line's bar (`Draw::info`), on the 448-unit screen.
const INFO_TOP: f32 = 404.0;

/// The Continue screen over the main one.
pub(super) fn layout(d: &mut Draw, m: &Menu, text: &Text, hand_x: f32) {
    let (top, _) = super::home::span(&m.grid);
    // B750: a tall view's room above the 4:3 screen too
    let top = top + m.grid.view[1].min(0.0);
    // B1071: the foot ends above the bottom info line (as the Find a lobby page's foot)
    let foot = INFO_TOP - m.grid.view[1] - 4.0;
    let e = m.grid.extra;
    // the wall and a gold band with the Continue tab (the tab is Back for the pointer; the main screen's draw puts
    // its "<" on it)
    d.wall(super::WALL);
    tab(d);
    let n = m.continue_len();
    let sel = m.sel.min(n.saturating_sub(1));
    let (l, r) = (-e + 16.0, 640.0 + e - 16.0);
    // B821: the last match played heads the list
    let saves = n - m.rematch_len();
    let sub = if m.rematch {
        format!("Last match · {saves} saved · newest first · keeps {}", save_game::KEEP)
    } else {
        format!("{n} saved · newest first · keeps {}", save_game::KEEP)
    };
    // B1071: in the bottom info line, as the mode menus' hint
    d.info(&sub);
    // the foot: the navy bar and Resume (Resume alone across on a narrow view, the bar over it)
    // B750: up to a 4:3 view's width, so the bar's court and length aren't cut short
    let narrow = r - l < 700.0;
    let fy = foot - FOOT_H - 2.0;
    let (bar, start, room_foot) = if narrow {
        ([l, fy - FOOT_H - 8.0, r - l, FOOT_H], [l, fy, r - l, FOOT_H], fy - FOOT_H - 8.0)
    } else {
        let sw = START_W.min((r - l) * 0.38);
        ([l, fy, r - l - sw - 10.0, FOOT_H], [r - sw, fy, sw, FOOT_H], fy)
    };
    // B1082: the cards take the room from just under the tab down to the bar, and scroll sideways when they don't fit
    let room = [l + HAND_ROOM, top + 6.0, r - l - HAND_ROOM, room_foot - 10.0 - (top + 6.0)];
    // F77: the shared match card, laid out for room for the most saves kept so the size doesn't change with the count
    let (s, spots) = card_spots_held(d, m, n, sel, room);
    let mut hand = spots.first().map_or([room[0] - 60.0, room[1]], |a| [a[0] - 60.0, a[1]]);
    for (i, &at) in spots.iter().enumerate() {
        let card = match (m.save_at(i), m.saved.cup.as_ref()) {
            _ if m.rematch_at(i) => match_card::of_rematch(m, text),
            (Some(c), _) => match_card::of_save(m, text, c),
            (None, Some(cup)) => match_card::of_cup(m, cup),
            (None, None) => continue,
        };
        let mark = d.mark();
        match_card::draw(d, m, &card, i == sel, at);
        d.scale_since(mark, at, s);
        // a tap picks it; on the chosen one, resumes it
        let press = if i == sel { pointer::OK } else { Press::default() };
        d.hit(match_card::tap([at[0], at[1], match_card::W * s, match_card::H * s], i == sel, s), pointer::Act::Row(i, press));
        if i == sel {
            hand = [at[0] - 56.0, at[1] + match_card::H * s / 2.0 - 16.0];
        }
    }
    // B1008: △'s Delete (the chosen save's) as a pill in the top band, for the mouse
    {
        use super::{legend, pad_pills};
        let acts = legend::acts(m, m.lead().unwrap_or(super::Dev::Keys));
        pad_pills::band(d, [l - 16.0, m.grid.view[1], r + 16.0, 0.0], &pad_pills::from_legend(&acts, &[legend::Act::Card]));
    }
    if m.rematch_at(sel) {
        super::continue_rematch::foot_bar(d, m, text, sel, bar, start);
    } else if let Some(c) = m.save_at(sel) {
        foot_bar(d, m, text, c, sel, bar, start);
    } else if let Some(cup) = m.saved.cup.as_ref().filter(|_| m.cup_at(sel)) {
        super::continue_cup::foot_bar(d, m, cup, sel, bar, start);
    }
    if hand[0] + hand_x > -e - 8.0 {
        d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [hand[0] + hand_x, hand[1], 64.0, 32.0], WHITE, 128.0);
    }
    if m.saved.ask.is_some() {
        ask_layout(d, m, hand_x);
    }
}

/// B1082: the scale and each card's corner for `n` cards in `room`, sized for `slots` (the most kept, B805) so the size
/// doesn't change with the count: as few rows as make them biggest, and at least [`MIN_SHOWN`] across; at the same size
/// the layout where every card shows wins. A row wider than the room scrolls sideways a whole card at a time, keeping
/// card `sel` in view (centred where it can, as the menu lists, B840).
fn card_spots(n: usize, slots: usize, sel: usize, [x, y, w, h]: [f32; 4]) -> (f32, Vec<[f32; 2]>) {
    use match_card::{H, W};
    let slots = n.max(slots).max(1);
    let size = |rows: usize| {
        let cols = slots.div_ceil(rows);
        let shown = cols.min(MIN_SHOWN) as f32;
        let s = ((h - CARD_GAP * (rows - 1) as f32) / rows as f32 / H).min((w - CARD_GAP * (shown - 1.0)) / shown / W).min(MAX_SCALE);
        let fits = cols as f32 * (W * s + CARD_GAP) - CARD_GAP <= w + 0.01;
        (rows, s, fits)
    };
    let (rows, s, _) = (2..=slots).map(size).fold(size(1), |best, c| if c.1 > best.1 + 0.001 || (c.1 >= best.1 - 0.001 && c.2 && !best.2) { c } else { best });
    let cols = slots.div_ceil(rows).min(n.max(1));
    let used_h = n.max(1).div_ceil(cols) as f32 * (H * s + CARD_GAP) - CARD_GAP;
    let step = W * s + CARD_GAP;
    let used_w = cols as f32 * step - CARD_GAP;
    let x0 = if used_w <= w + 0.01 { x + (w - used_w) / 2.0 } else { x - super::home::list_shift(&vec![step; cols], sel.min(n.saturating_sub(1)) % cols, w + CARD_GAP, None) };
    let y0 = y + (h - used_h) / 2.0;
    (s, (0..n).map(|i| [x0 + (i % cols) as f32 * step, y0 + (i / cols) as f32 * (H * s + CARD_GAP)]).collect())
}

/// B1113: [`card_spots`] for `m`'s cards, a row wider than the room standing where a finger's drag across left it
/// (pixel for pixel, `pointer::pull`), moved only to show card `sel` when the cursor moves.
fn card_spots_held(d: &Draw, m: &Menu, n: usize, sel: usize, room: [f32; 4]) -> (f32, Vec<[f32; 2]>) {
    let (s, mut spots) = card_spots(n, save_game::KEEP, sel, room);
    let Some(&first) = spots.first() else { return (s, spots) };
    let step = match_card::W * s + CARD_GAP;
    let cols = spots.iter().filter(|a| (a[1] - first[1]).abs() < 0.01).count();
    let used_w = cols as f32 * step - CARD_GAP;
    if used_w <= room[2] + 0.01 {
        return (s, spots);
    }
    let normal = room[0] - first[0];
    let c = (sel.min(n - 1) % cols) as f32;
    let l = pointer::pull::List { band: room, anchor: d.anchor, per: 1.0, end: used_w - room[2], room: room[2], sel: (sel, c * step, c * step + step - CARD_GAP) };
    let shift = pointer::pull::shift_across(Some(m.screen), &l, normal);
    spots.iter_mut().for_each(|a| a[0] += normal - shift);
    (s, spots)
}

/// The gold Continue tab and band, as `Draw::frame` draws a screen's.
fn tab(d: &mut Draw) {
    d.title_bar("Continue", [128.0, 105.0, 31.0]);
    d.anchor = super::Anchor::Centre;
}

/// `s` left-aligned from `x` in at most `max` across, shrunk as a whole (about its middle line) when it's wider: never
/// cut or squeezed (B750).
pub(super) fn fit(d: &mut Draw, s: &str, x: f32, y: f32, size: f32, max: f32, rgb: [f32; 3]) {
    let k = (max / d.width(s, size).max(1.0)).min(1.0);
    d.text(s, x, y + size * (1.0 - k) / 2.0, size * k, rgb);
}

/// As [`fit`], centred on `cx`.
pub(super) fn fit_centred(d: &mut Draw, s: &str, cx: f32, y: f32, size: f32, max: f32, rgb: [f32; 3]) {
    let k = (max / d.width(s, size).max(1.0)).min(1.0);
    d.centred(s, cx, y + size * (1.0 - k) / 2.0, size * k, rgb);
}

/// The chosen save's navy bar (court, umpire, length, server) in `bar` and its Resume button in `start`.
fn foot_bar(d: &mut Draw, m: &Menu, text: &Text, c: &Card, sel: usize, bar: [f32; 4], start: [f32; 4]) {
    let h = &c.head;
    let mut g: Geo = frame::foot(bar, true);
    let court = m.save_court(h);
    let umpire = m.save_umpire(h);
    let cells = [
        Cell { label: "COURT", value: m.court_short(text, court), arrows: false, sel: false, thumb: Thumb::Court(court) },
        Cell { label: "UMPIRE", value: m.umpire_name(text, umpire), arrows: false, sel: false, thumb: Thumb::Umpire(umpire) },
        Cell { label: "LENGTH", value: length_words(h), arrows: false, sel: false, thumb: Thumb::None },
        Cell { label: "SERVING", value: m.save_server(h), arrows: false, sel: false, thumb: Thumb::None },
    ];
    // the bar's own cells: Court and Umpire wider (their pictures)
    // B750: Length wider than Serving, so "Best of 3, 6 games" isn't cut short on a 4:3 or tall view
    let shares = [1.4, 1.1, 1.3, 0.9];
    let total: f32 = shares.iter().sum();
    let mut at = bar[0];
    g.cells = [[bar[0], bar[1], 0.0, bar[3]]; 6];
    for (k, sh) in shares.iter().enumerate() {
        let w = bar[2] * sh / total;
        g.cells[k] = [at, bar[1], w, bar[3]];
        at += w;
    }
    g.panels = vec![bar];
    g.strip = bar;
    g.start = start;
    g.k = bar[3] / (62.0 * super::roster::PY);
    // a narrow bar drops the pictures (the names keep their room)
    let cells: Vec<Cell> = cells.into_iter().map(|c| if bar[2] < 380.0 { Cell { thumb: Thumb::None, ..c } } else { c }).collect();
    frame::strip(d, m, &g, &cells);
    let (big, small) = match &c.refusal {
        Some(r) => ("Can't resume".to_string(), r.clone()),
        None if c.online() => ("Open lobby".into(), "host it again".into()),
        None => ("Resume".into(), format!("from {}, {} to serve", h.summary.points_line(), m.save_server(h))),
    };
    let mark = d.out.len();
    frame::start(d, &g, &big, &small, c.refusal.is_none(), c.refusal.is_none());
    if c.refusal.is_some() {
        // greyed: it can't be pressed
        d.out[mark..].iter_mut().for_each(|q| q.rgb = q.rgb.map(|v| v * 0.55 + 20.0));
    } else {
        d.hit(start, pointer::Act::Row(sel, pointer::OK));
    }
}

/// The delete confirm over the dimmed screen, in the newer-version popup's style.
fn ask_layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    use super::super::menu::{CHOSEN, PANEL, UNCHOSEN};
    let Some(a) = m.saved.ask else { return };
    if let Some(i) = d.out.iter().rposition(|q| q.tex == Tex::Cursor) {
        d.out.remove(i);
    }
    d.popup(Some(pointer::Act::Row(0, Press { ok: false, back: true, ..pointer::OK })));
    d.anchor = super::Anchor::Span;
    d.q(Tex::Solid, [0.0, 0.0, 1.0, 1.0], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 80.0);
    d.anchor = super::Anchor::Centre;
    let top = 156.0;
    d.box3([160.0, top, 320.0, 136.0], 16.0, [Some(super::INK), Some(WHITE), Some(PANEL)], 128.0);
    let cup = m.saved.cup.as_ref().filter(|_| m.cup_at(m.sel));
    let who = match cup {
        Some(c) => c.resume_line(),
        None => m.save_at(m.sel).map(|c| m.save_players(&c.head)).unwrap_or_default(),
    };
    let ask = if cup.is_some() { "Delete this saved tournament?" } else { "Delete this saved match?" };
    d.outlined(|d| d.label(ask, 320.0, top + 12.0, 22.0, 288.0, WHITE));
    d.outlined(|d| d.label(&who, 320.0, top + 38.0, 16.0, 288.0, WHITE));
    for (k, word) in ["Delete", "Keep"].into_iter().enumerate() {
        let r = [176.0 + 148.0 * k as f32, top + 84.0, 140.0, 32.0];
        let on = k == a;
        d.pill_at(r, [super::INK, WHITE, if on { CHOSEN } else { UNCHOSEN }], 128.0);
        let press = if k == 0 { Press { left: true, ..pointer::OK } } else { Press { right: true, ..pointer::OK } };
        d.hit(r, pointer::Act::Press(press));
        // B1072: ○ (Esc) keeps it too: that key before Keep
        let key = (k == 1).then_some(super::legend::BACK_GLYPH);
        super::look::keyed_words(d, [r[0] + 10.0, r[1] + 3.0, 120.0, 26.0], key, word, 20.0, if on { WHITE } else { UNCHOSEN.map(|c| c * 1.4) });
    }
    d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [116.0 + 148.0 * a as f32 + hand_x, top + 84.0, 64.0, 32.0], WHITE, 128.0);
}

/// `HST_MENU` shots: `continue` the main list with three saves (and a match played), `continue-one` one save,
/// `continue-screen` the Continue screen open, `continue-delete` its delete confirm, `continue-dead` its chosen save
/// unable to load.
pub(super) fn sample(m: &mut Menu, screen: &str) {
    use crate::play::save_game::{Setup, Summary};
    let t = now();
    let local = |chars: Vec<usize>, games, points, server, sets: Vec<[i32; 2]>, ago: u64, mode| {
        let singles = chars.len() == 2;
        let pads = if singles { "k,-" } else { "k,-,-,-" };
        let setup = Setup { singles, outfits: vec![0; chars.len()], chars, humans: [true, false, false, false], court: 4, umpire: 2, sets: 2, games: 6, flags: vec!["--play".into(), "--pads".into(), pads.into()], rules: crate::rules_choice::chosen(), hz: crate::match_speed::MatchHz::now().0, ..Default::default() };
        let summary = Summary { games, points, server, set_games: sets, ..Default::default() };
        // M199: an online save keeps its lobby
        let setup = Setup { lobby: (mode == Mode::Online).then(Default::default), ..setup };
        Head { build: crate::handshake::build().into(), mode, saved: t.saturating_sub(ago), setup, summary }
    };
    let mut heads = [
        local(vec![6, 11], [4, 2], [2, 1], 0, vec![[6, 4]], 300, Mode::Local),
        local(vec![0, 9, 4, 2], [3, 3], [3, 3], 1, vec![], 3 * 3600, Mode::Online),
        local(vec![7, 12], [5, 6], [0, 2], 1, vec![[3, 6], [7, 5]], 2 * 86400, Mode::Local),
        local(vec![1, 3], [1, 0], [0, 0], 0, vec![], 3 * 86400, Mode::Local),
        local(vec![2, 5, 8, 10], [2, 4], [1, 3], 0, vec![[6, 2]], 6 * 86400, Mode::Local),
    ];
    // B1070: the newest save's players in costumes other than their first
    heads[0].setup.outfits = vec![2, 1];
    // B805: `continue-screen-one` / `-five`: the screen open with one save and with the most kept
    // B803: `continue-cup` the main list with only a saved tournament, `continue-screen-cup` the screen with two saves
    // and the tournament chosen, `continue-mode-cup` the mode list with a tournament saved
    let n = match screen {
        "continue-cup" | "continue-mode-cup" => 0,
        "continue-screen-cup" => 2,
        "continue-one" | "continue-screen-one" => 1,
        "continue-screen-five" => 5,
        _ => 3,
    };
    m.saved.list = heads.into_iter().take(n).enumerate().map(|(i, h)| Card::new(PathBuf::from(format!("sample-{i}.save")), h)).collect();
    m.saved.loaded = true;
    // B803: the disc's saved tournament stays out of the shots
    (m.saved.cup, m.saved.cup_read) = (None, Some(super::tour::saved_version()));
    // B821: `continue-screen-rematch` the screen open with a match played this session (its card first, chosen)
    if screen == "continue" || screen == "continue-screen-rematch" {
        (m.rematch, m.seats[0]) = (true, Some(Dev::Keys));
        m.players[1].cursor = 9;
    }
    if screen == "continue-dead" {
        m.saved.list[0].refusal = Some("Mods changed".into());
    }
    m.saved.open = matches!(screen, "continue-screen" | "continue-screen-rematch" | "continue-screen-one" | "continue-screen-five" | "continue-delete" | "continue-dead" | "continue-screen-cup");
    m.saved.ask = (screen == "continue-delete").then_some(1);
    m.sel = 0;
    if screen.ends_with("-cup") {
        m.saved.cup = Some(sample_cup());
        m.sel = m.saved.list.len();
    }
    if screen == "continue-mode-cup" {
        // F55: the Clubhouse's Tournament tile (the list menu's Mode row)
        (m.screen, m.sel) = if super::clubhouse::on() { (Screen::Main, m.main_at(super::home::Row::Tournament)) } else { (Screen::Mode, 2) };
    }
}

/// B803: the shots' saved tournament: eight names, the first round played, the semifinals next.
fn sample_cup() -> Cup {
    use crate::play::tournament::{Entrant, Entry, Score};
    let names = ["Sam", "Ana", "Bo", "Jo", "Kim", "Lee", "Max", "Wren"];
    let entry = Entry { entrants: names.map(Entrant::person).to_vec(), size: 8, rules: Default::default() };
    let mut c = Cup::draw(entry, 11);
    while c.next().is_some_and(|(r, _)| r == 0) {
        let at = c.next().unwrap_or_default();
        c.record(at, Score { winner: 0, won: [1, 0], bye: false, games: [6, 3] });
    }
    c
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::play::save_game::{Setup, Summary};

    /// A save's head: Carol (6) vs Will (11), 6-4 4-2 30-15, Carol serving, saved at `saved`.
    pub(in crate::play) fn head(mode: Mode, saved: u64) -> Head {
        let setup = Setup { singles: true, chars: vec![6, 11], outfits: vec![0, 0], humans: [true, false, false, false], court: 3, umpire: 1, sets: 2, games: 6, flags: vec!["--play".into(), "--pads".into(), "k,-".into()], ..Default::default() };
        let summary = Summary { games: [4, 2], points: [2, 1], server: 0, set_games: vec![[6, 4]], ..Default::default() };
        Head { build: crate::handshake::build().into(), mode, saved, setup, summary }
    }

    /// T152: the online save a test hosts from Continue lands in the process-wide `netplay::SAVED`, which every test
    /// thread shares: a test that hosts one, reads it or clears it holds this for as long as it touches it, so one
    /// test clearing its save never empties another's in between. Starts each holder with it empty.
    pub(in crate::play) fn hosted_save_lock() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let held = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        *crate::play::netplay::SAVED.lock().unwrap_or_else(|e| e.into_inner()) = None;
        held
    }

    pub(in crate::play) fn with_saves(n: usize) -> Menu {
        let mut m = Menu { screen: Screen::Main, seats: [Some(Dev::Keys), None, None, None], ..Default::default() };
        m.saved.loaded = true;
        m.saved.list = (0..n).map(|i| Card { path: format!("/nonexistent/{i}.save").into(), head: head(if i == 2 { Mode::Online } else { Mode::Local }, 1000 - i as u64), refusal: None }).collect();
        m
    }

    #[test]
    fn lines() {
        let m = Menu::default();
        let h = head(Mode::Local, 0);
        assert_eq!(m.save_players(&h), "Carol vs Will");
        assert_eq!((m.save_server(&h), length_words(&h), mode_words(&h)), ("Carol".into(), "Best of 3, 6 games".into(), "Local, singles".into()));
        let mut d = h.clone();
        d.setup.singles = false;
        d.setup.chars = vec![6, 11, 0, 9];
        assert_eq!(m.save_players(&d), "Carol & Ashley vs Will & Kent");
        assert_eq!([ago(100, 130), ago(0, 300), ago(0, 3700), ago(0, 3 * 3600), ago(0, 90000), ago(0, 5 * 86400)], ["Just now", "5 min ago", "1 hour ago", "3 hours ago", "Yesterday", "5 days ago"]);
    }

    /// The menu's seats keep their devices on the save's human seats, the rest go to the keyboard then the pads in
    /// order; a human seat with nothing left plays as the computer.
    #[test]
    fn pads_follow_todays_devices() {
        let (p0, p1) = (Entity::from_raw_u32(5).unwrap(), Entity::from_raw_u32(7).unwrap());
        assert_eq!(remap("k,-", &[Some(Dev::Pad(p1)), None], &[p0, p1]), "1,-");
        assert_eq!(remap("0,-,k,-", &[None; 4], &[p0]), "k,-,0,-");
        assert_eq!(remap("k,1", &[Some(Dev::Keys), None], &[]), "k,-");
        assert_eq!(remap("-,-", &[Some(Dev::Keys), None], &[p0]), "-,-");
    }

    /// The main card opens the screen (B931: one save too), where ← → move round, △ asks and Delete deletes,
    /// Keep / ○ don't, ○ closes back onto the Continue card; an online save goes to Online with Host chosen.
    #[test]
    fn continue_screen_steps() {
        use super::super::home::Row;
        let _saved = hosted_save_lock();
        let mut m = with_saves(3);
        let mut fx = Vec::new();
        m.sel = m.main_at(Row::Continue);
        m.continue_chosen(Dev::Keys, &mut fx);
        assert!(m.saved.open && m.sel == 0);
        m.continue_step(Dev::Keys, Press { left: true, ..Default::default() }, &mut fx);
        assert_eq!(m.sel, 2);
        m.continue_step(Dev::Keys, Press { card: true, ..Default::default() }, &mut fx);
        assert_eq!(m.saved.ask, Some(1));
        m.continue_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut fx);
        assert_eq!((m.saved.ask, m.saved.list.len()), (None, 3));
        m.continue_step(Dev::Keys, Press { card: true, ..Default::default() }, &mut fx);
        m.continue_step(Dev::Keys, Press { left: true, ok: true, ..Default::default() }, &mut fx);
        assert_eq!((m.saved.ask, m.saved.list.len(), m.sel), (None, 2, 1));
        m.continue_step(Dev::Keys, Press { back: true, ..Default::default() }, &mut fx);
        assert_eq!((m.saved.open, m.main_rows()[m.sel]), (false, Row::Continue));
        // a save that can't be read can't be resumed
        m.continue_chosen(Dev::Keys, &mut fx);
        fx.clear();
        m.continue_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut fx);
        assert_eq!((m.screen, m.saved.list[0].refusal.as_deref()), (Screen::Main, Some("Can't read it")));
        // online, unreadable: it stays
        let mut m = with_saves(3);
        m.continue_chosen(Dev::Keys, &mut fx);
        m.sel = 2;
        m.continue_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut fx);
        assert_eq!((m.screen, m.saved.list[2].refusal.as_deref()), (Screen::Main, Some("Can't read it")));
        // M199: online with its lobby: Host, and the next lobby hosted offers it
        let dir = std::env::temp_dir().join(format!("hst-continue-online-{}", std::process::id()));
        let mut h = head(Mode::Online, 998);
        let mut room = crate::net::Room { doubles: false, seats: vec![None, None], ..Default::default() };
        room.ids.insert("g1".into(), "id-g".into());
        h.setup.lobby = Some(crate::play::save_game::Lobby::of(&room));
        let path = crate::play::save_game::Saves::new(&dir).write(&crate::play::save_game::MatchSave { head: h, state: vec![1, 2, 3] }).unwrap();
        let mut m = with_saves(3);
        m.saved.list[2].path = path;
        m.continue_chosen(Dev::Keys, &mut fx);
        m.sel = 2;
        m.continue_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut fx);
        // F55: hosted at once, the save's picks
        assert_eq!((m.screen, m.saved.open, m.doubles), (Screen::Lobby, false, false));
        let offer = crate::play::netplay::saved_offer().expect("offered");
        *crate::play::netplay::SAVED.lock().unwrap() = None;
        assert_eq!((offer.score.as_str(), offer.on, offer.saved.ids.get("g1").map(String::as_str)), ("4-2", true, Some("id-g")));
        assert!(m.net.host_save);
        assert!(fx.iter().any(|e| matches!(e, Effect::Online(super::super::online::Fx::Net(crate::net::Cmd::Host(_))))));
        let _ = std::fs::remove_dir_all(&dir);
        // B931: one save opens the screen too
        let mut m = with_saves(1);
        m.continue_chosen(Dev::Keys, &mut fx);
        assert!(m.saved.open && m.saved.list[0].refusal.is_none());
    }

    /// F126: a resumed 2-human doubles save opens the controllers screen with its 2 human seats on today's devices and
    /// its computers fixed; swapping the humans swaps the match's `--pads`, Back goes back to Continue as it was, Start
    /// starts the match.
    #[test]
    fn resuming_asks_who_plays_which_side() {
        let dir = std::env::temp_dir().join(format!("hst-continue-assign-{}", std::process::id()));
        let mut h = head(Mode::Local, 999);
        (h.setup.singles, h.setup.chars, h.setup.outfits) = (false, vec![6, 11, 0, 9], vec![2, 1, 0, 3]);
        h.setup.flags = vec!["--play".into(), "--pads".into(), "k,-,0,-".into()];
        let path = Saves::new(&dir).write(&MatchSave { head: h.clone(), state: vec![1, 2, 3] }).unwrap();
        let pad = bevy::prelude::World::new().spawn_empty().id();
        let mut m = with_saves(1);
        m.saved.list[0] = Card { path, head: h, refusal: None };
        // the pad isn't on a menu seat: today's guess puts it on the other human seat
        m.seats = [Some(Dev::Keys), None, None, None];
        let mut fx = Vec::new();
        m.continue_chosen(Dev::Keys, &mut fx);
        m.continue_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut fx);
        resume_prefill(&mut m, &[pad]);
        assert_eq!((m.screen, m.doubles, m.saved.open), (Screen::Assign, true, false));
        assert_eq!((m.seats, m.bots), ([Some(Dev::Keys), None, Some(Dev::Pad(pad)), None], [false, true, false, true]));
        assert_eq!((0..4).map(|p| m.pick(p)).collect::<Vec<_>>(), [(Who::Disc(6), 2), (Who::Disc(11), 1), (Who::Disc(0), 0), (Who::Disc(9), 3)]);
        assert_eq!(launch_flags(&m, &[pad]).unwrap()[2], "k,-,0,-");
        // the computers stay put and stay computers
        assert!(!m.can_bot(1) && !m.pickable(1) && !m.droppable(1) && m.swap_at(1, true).is_none());
        // ✕ picks up 1P's keyboard, → trades it with the other human (the computer's seat skipped)
        m.sel = 0;
        m.step(Dev::Keys, Press { ok: true, ..Default::default() });
        m.step(Dev::Keys, Press { right: true, ..Default::default() });
        assert_eq!((m.seats, m.bots), ([Some(Dev::Pad(pad)), None, Some(Dev::Keys), None], [false, true, false, true]));
        assert_eq!(launch_flags(&m, &[pad]).unwrap()[2], "0,-,k,-");
        // Back (put down, then leave): Continue again, the menu as it was, no save on its way
        m.step(Dev::Keys, Press { back: true, ..Default::default() });
        let fx = m.step(Dev::Keys, Press { back: true, ..Default::default() });
        assert!(!fx.iter().any(|e| matches!(e, Effect::Launch)));
        assert_eq!((m.screen, m.saved.open, m.doubles, m.sel), (Screen::Main, true, false, 0));
        assert_eq!(m.seats, [Some(Dev::Keys), None, None, None]);
        assert_eq!(launch_flags(&m, &[pad]), None);
        // again, and Start: the match
        m.continue_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut Vec::new());
        resume_prefill(&mut m, &[pad]);
        assert_eq!(m.screen, Screen::Assign);
        let fx = m.step(Dev::Keys, Press { name: true, ..Default::default() });
        assert!(fx.iter().any(|e| matches!(e, Effect::Launch)));
        assert_eq!((m.screen, launch_flags(&m, &[pad]).unwrap()[2].as_str()), (Screen::Playing, "k,-,0,-"));
        cancelled(&mut m);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// F126: the guess at a save's seats is `remap`'s: the menu's devices where they are, then the keyboard and the
    /// pads in order (one not on a menu seat too); a human seat with none left stays open, the rest are computers.
    #[test]
    fn resume_seats_guess() {
        let (e0, e1) = (Entity::from_raw_u32(5).unwrap(), Entity::from_raw_u32(7).unwrap());
        let (p0, p1) = (Dev::Pad(e0), Dev::Pad(e1));
        assert_eq!(resume_seats("k,-", &[Some(p1), None, None, None], &[e0, e1]), ([Some(p1), None, None, None], [false, true, false, false]));
        assert_eq!(resume_seats("-,k", &[Some(p0), None, None, None], &[e0]), ([None, Some(Dev::Keys), None, None], [true, false, false, false]));
        assert_eq!(resume_seats("0,1,k,-", &[Some(p0), None, None, Some(p1)], &[e0, e1]), ([Some(p0), Some(Dev::Keys), Some(p1), None], [false, false, false, true]));
        assert_eq!(resume_seats("0,1,k,2", &[Some(Dev::Keys), None, None, None], &[]), ([Some(Dev::Keys), None, None, None], [false; 4]));
        // after the step, the seats as it left them: an open human seat plays as the computer, no device moved in
        assert_eq!(picked("k,-,0,-", &[None, None, Some(p0), None], &[e0, e1]), "-,-,0,-");
    }

    /// The cards fit their room at every aspect ratio: as tall as it at most, scaled as one, the chosen card always
    /// whole inside it (B1082: a row too wide for the room scrolls sideways to it).
    #[test]
    fn cards_fit_each_aspect() {
        use super::match_card::{H, W};
        let extra = |a: f32| (640.0 / super::super::super::widescreen::share(a) - 640.0) / 2.0;
        for a in [9.0 / 19.5, 3.0 / 4.0, 4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 32.0 / 9.0] {
            let e = extra(a);
            for (n, room_h) in (1..=save_game::KEEP + 1).flat_map(|n| [300.0, 900.0].map(|rh| (n, rh))) {
                let room = [-e + 16.0, 66.0, 640.0 + 2.0 * e - 32.0, room_h];
                for sel in 0..n {
                    let (s, spots) = card_spots(n, save_game::KEEP, sel, room);
                    assert!(s <= MAX_SCALE && s > 0.4, "{a} {n}: {s}");
                    for &[_, y] in &spots {
                        assert!(y >= room[1] - 0.01 && y + H * s <= room[1] + room[3] + 0.01, "{a} {n}");
                    }
                    let [x, _] = spots[sel];
                    assert!(x >= room[0] - 0.01 && x + W * s <= room[0] + room[2] + 0.01, "{a} {n} {sel}: {x}");
                    // B805: one save's card is as big as one of five's
                    assert_eq!(s, card_spots(save_game::KEEP, save_game::KEEP, 0, room).0, "{a} {n}");
                }
            }
        }
    }

    /// B1082: on a phone held sideways (19.5:9) the cards fill the room under the tab in one row, much bigger than the
    /// two rows of small cards they were, and the row scrolls so the chosen card is always whole on screen; at 4:3 too.
    #[test]
    fn phone_cards_are_big_and_scroll() {
        let t = crate::play::main_menu::pointer::tests::text_with_mods(0);
        // B1079: a phone's Auto Menu Size is ~140%
        for (a, k, least) in [(19.5 / 9.0, 1.4, 0.9), (19.5 / 9.0, 1.0, 1.25), (4.0 / 3.0, 1.0, 1.1)] {
            let grid = || crate::play::main_menu::Grid::fit_at(a, k);
            let (l, r) = (-grid().extra, 640.0 + grid().extra);
            for sel in 0..5 {
                let mut m = with_saves(5);
                m.saved.open = true;
                m.grid = grid();
                m.sel = sel;
                let d = crate::play::main_menu::drawn(&m, &t, &Default::default(), &[], 0, 0.0);
                let cards: Vec<_> = d.hits.iter().filter(|h| matches!(h.act, pointer::Act::Row(..)) && (h.rect[3] / h.rect[2] - match_card::H / match_card::W).abs() < 1e-3).collect();
                assert_eq!(cards.len(), 5, "{a}");
                let s = cards[0].rect[2] / match_card::W;
                assert!(s >= least, "{a} {k}: cards at {s}");
                assert!(cards.iter().all(|h| (h.rect[1] - cards[0].rect[1]).abs() < 4.0 * s), "{a}: one row");
                let c = cards.iter().find(|h| matches!(h.act, pointer::Act::Row(i, _) if i == sel)).unwrap().rect;
                assert!(c[0] >= l && c[0] + c[2] <= r, "{a} {sel}: chosen card {c:?} off screen {l}..{r}");
            }
        }
    }

    /// B1071: the saved-count line is the bottom info line (as the mode menus' hint), not a line under the title tab,
    /// and the cards, the bar and Resume end above that line's bar at every aspect.
    #[test]
    fn count_line_is_the_info_line() {
        let t = crate::play::main_menu::pointer::tests::text_with_mods(0);
        for a in [9.0 / 19.5, 3.0 / 4.0, 4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 32.0 / 9.0] {
            let mut m = with_saves(3);
            m.saved.open = true;
            m.grid = crate::play::main_menu::Grid::fit(a);
            let d = crate::play::main_menu::drawn(&m, &t, &Default::default(), &[], 0, 0.0);
            assert_eq!(d.said, format!("3 saved · newest first · keeps {}", save_game::KEEP), "{a}");
            let line = INFO_TOP - m.grid.view[1];
            let rows: Vec<_> = d.hits.iter().filter(|h| matches!(h.act, pointer::Act::Row(..))).collect();
            assert!(rows.len() >= 4, "{a}: the cards and Resume");
            for h in rows {
                assert!(h.rect[1] + h.rect[3] <= line - 2.0, "{a}: {:?} under the info line at {line}", h.rect);
            }
        }
    }

    /// M207: the chosen card's tap area rises with the lifted card; the others' stay where they're drawn.
    #[test]
    fn a_chosen_cards_tap_area_rises_with_it() {
        let t = crate::play::main_menu::pointer::tests::text_with_mods(0);
        let hits = |sel| {
            let mut m = with_saves(3);
            m.saved.open = true;
            m.sel = sel;
            let d = crate::play::main_menu::drawn(&m, &t, &Default::default(), &[], 0, 0.0);
            (0..3).map(|i| d.hits.iter().find(|h| matches!(h.act, pointer::Act::Row(r, _) if r == i) && (h.rect[3] / h.rect[2] - match_card::H / match_card::W).abs() < 1e-4).map(|h| h.rect).expect("a card's hit")).collect::<Vec<_>>()
        };
        let (a, b) = (hits(0), hits(1));
        let s = a[0][2] / match_card::W;
        assert!((a[1][1] - a[0][1] - 3.0 * s).abs() < 1e-3 && (b[0][1] - b[1][1] - 3.0 * s).abs() < 1e-3, "{a:?} {b:?}");
        assert_eq!(a[2], b[2]);
    }
}

#[cfg(test)]
#[path = "continue_list_tests.rs"]
mod list_tests;
