//! F8: Tournament mode in the menus (concept K2, option A, the person's mockup v3): the third row of Local's mode list,
//! the Who's playing? page (names only), the draw, the Standings between matches (the bracket, a W/L/games table, the
//! last result), matches one after another, and the champion. F10: before each match its people pick their characters
//! on the usual select (any controller, their names on the cards), a computer player's side picked at random.
//! The cup itself (draw, bracket, save text) is `play::tournament`; the pages' layout is `tour_screen.rs`.


use bevy::prelude::*;
use web_time::{Duration, Instant};

use super::{CONFIRM_ROWS, COURTS, Dev, Effect, GAMES, GRID, LEAVE_SOUND, Menu, Player, Press, SETS, Screen, UMPIRES, dice, osk};
use crate::play::save_game;
use crate::play::tournament::{CpuMatches, Cup, Entry, NAME_MAX, Score, Side};

/// The Standings' count before the next match starts on its own.
pub(super) const COUNT: Duration = Duration::from_secs(10);
/// The draw reveal: a name drops into its line every this long.
pub(super) const DROP: f32 = 0.15;
/// A new name being typed (not an entrant's line).
pub(super) const NEW: usize = usize::MAX;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Page {
    #[default]
    Setup,
    Standings,
    Champion,
}

/// A line of the Who's playing? page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Line {
    /// Person `i` of the people list (B859a: one per person, in singles and doubles alike).
    Name(usize),
    Add,
    /// The `i`th saved name not in the cup yet ([`Menu::tour_saved`]), picked with Enter.
    Saved(usize),
    /// F61: Singles or Doubles (each entrant a team of two).
    Format,
    Courts,
    Final,
    Sets,
    Games,
    Cpu,
    Draw,
}

/// The computer-match pop-up's choices.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Pill {
    /// The person plays it after all.
    Plays,
    /// Shown, every side played by the computer.
    Watch,
    /// Played out in full, unseen.
    Skip,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Tour {
    pub page: Page,
    /// The Who's playing? page's entry (the cup's own once drawn).
    pub entry: Entry,
    pub cup: Option<Cup>,
    /// A name being typed: its line ([`NEW`]: a new one), the text so far, on the on-screen keys.
    pub typing: Option<(usize, String, bool)>,
    /// The page's line while the on-screen keys have the cursor.
    pub row_back: usize,
    /// The computer-match pop-up is up for this match, its pill.
    pub ask: Option<(usize, usize)>,
    pub ask_sel: usize,
    /// The match out on court now, and the one being played out unseen.
    pub playing: Option<(usize, usize)>,
    pub skipping: Option<(usize, usize)>,
    /// When the draw reveal started, and when the next match starts on its own (none: on Enter only).
    pub revealed: Option<Instant>,
    pub start_at: Option<Instant>,
    /// F9: the cup is an online lobby's (`online/cup.rs`), never saved here.
    pub online: bool,
    /// F9: the cup's text last sent to the lobby (the host) or taken from it (a guest).
    pub wire: String,
    /// F9: the host's lobby line-up before the cup (singles or doubles, its seats), put back when the cup ends.
    pub lobby: Option<(bool, Vec<Option<crate::net::Seat>>)>,
    /// F9: the host's next match whose line-up went out, and the lobby's version then (its picks are awaited).
    pub lined: Option<((usize, usize), u32)>,
    /// F9: this machine is on the select for its player in the cup's next match.
    pub picking: bool,
    /// F10: the select is up for this match's people to pick their characters (offline).
    pub pick: Option<(usize, usize)>,
    /// F38: the standings table is up over the bracket (Tab).
    pub table: bool,
    /// F60: the Quit the cup? pop-up is up with this choice chosen ([`QUIT_CHOICES`]).
    pub quit: Option<usize>,
    /// B825: Who's playing? stands for the online lobby until its first draw: the host opened it on the Tournament
    /// tile (Back leaves the lobby), or a guest joined a Tournament lobby and sees the page read-only.
    pub lobby_page: bool,
    /// B855: a doubles cup's teams' people, seated together on their team's side from its second match on.
    pub pairs: super::roster::pairs::Pairs,
    /// B859a: the cup just drawn, shown with its teams and first matches before it starts (Start, Re-draw, or back to
    /// the people list); the page stays Who's playing? under it.
    pub preview: Option<Cup>,
}

/// F60: the Quit the cup? pop-up's choices, as the in-match quit's: keep the cup for Continue, end it and delete its
/// save, or back to the Standings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum QuitChoice {
    Save,
    Drop,
    Cancel,
}

pub(super) const QUIT_CHOICES: [QuitChoice; 3] = [QuitChoice::Save, QuitChoice::Drop, QuitChoice::Cancel];

/// The saved cup's text, read at start and kept as written (the main menu's Continue line reads it every frame).
#[cfg(not(test))]
static SAVED: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// T41: the saved cup's text, changed or read in `f`. In tests each test (its own thread) keeps its own copy, so one
/// test saving a cup never shows up in another's Tournament screen.
#[cfg(not(test))]
fn with_saved<R>(f: impl FnOnce(&mut Option<String>) -> R) -> R {
    f(&mut SAVED.lock().unwrap_or_else(|e| e.into_inner()))
}

#[cfg(test)]
fn with_saved<R>(f: impl FnOnce(&mut Option<String>) -> R) -> R {
    thread_local!(static SAVED: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) });
    SAVED.with_borrow_mut(f)
}

fn saved() -> Option<Cup> {
    with_saved(|s| s.as_deref().and_then(Cup::from_text))
}

/// The saved cup's next match for Local's Tournament row ("Semifinals: Sam vs Ana"), if one is under way.
pub(super) fn resume_line() -> Option<String> {
    saved().filter(|c| c.champion().is_none()).map(|c| c.resume_line())
}

/// B803: bumped whenever the saved cup is read, written or cleared, so the Continue screen reads it again.
static VERSION: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The saved cup's version ([`VERSION`]).
pub(super) fn saved_version() -> u32 {
    VERSION.load(std::sync::atomic::Ordering::Relaxed)
}

fn changed() {
    VERSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// B803: the saved cup still under way (its Continue card), if there is one.
pub(super) fn saved_cup() -> Option<Cup> {
    saved().filter(|c| c.champion().is_none())
}

/// B803: the saved cup deleted (the Continue screen's Delete).
pub(super) fn forget() {
    save_game::cup::clear();
    with_saved(|s| *s = None);
    changed();
}

/// Startup: the saved cup read once.
pub(super) fn load() {
    with_saved(|s| *s = save_game::cup::read());
    changed();
}

/// `Effect::TourSave`: the cup written between matches; a finished one (or none) cleared.
pub(super) fn save(m: &Menu) {
    if m.tour.online {
        return;
    }
    with_saved(|s| match m.tour.cup.as_ref().filter(|c| c.champion().is_none()) {
        Some(c) => {
            let t = c.to_text();
            if let Err(e) = save_game::cup::write(&t) {
                warn!("tournament.cup: {e}");
            }
            *s = Some(t);
        }
        None => {
            save_game::cup::clear();
            *s = None;
        }
    });
    changed();
}

/// A typed name kept: the font's characters, no commas (the match's `--names` splits on them), trimmed, at most
/// [`NAME_MAX`].
pub(super) fn clean(s: &str) -> String {
    let s: String = s.chars().filter(|&c| c != ',' && (c == ' ' || super::FONT.iter().any(|r| r.contains(c)))).collect();
    s.trim().chars().take(NAME_MAX).collect()
}

/// The offline Mode list's rows: Singles, Doubles, and Tournament in the list menu only (F55: the Clubhouse has a
/// Tournament tile).
pub(super) fn mode_rows() -> usize {
    if super::clubhouse::on() { 2 } else { 3 }
}

/// A letter typed: capitalised at a word's start.
fn typed(text: &mut String, c: char) {
    if text.chars().count() >= NAME_MAX {
        return;
    }
    let c = if text.is_empty() || text.ends_with(' ') { c.to_ascii_uppercase() } else { c };
    text.push(c);
}

impl Menu {
    /// Local's mode list offline: Singles, Doubles, and in the list menu Tournament (F55: the Clubhouse has its own
    /// tile).
    pub(super) fn local_mode_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) {
        super::step_rows(k, mode_rows(), &mut self.sel, out);
        let dev = self.p1.unwrap_or(dev);
        if k.ok {
            match self.sel {
                0 => self.local_start(dev, out),
                1 => {
                    self.local_start(dev, out);
                    self.doubles = true;
                }
                _ => self.tour_open(out),
            }
        } else if k.back {
            (self.screen, self.sel) = (Screen::Main, self.main_at(super::home::Row::Local));
            out.push(Effect::Sound(1));
        }
    }

    /// Tournament chosen: the saved cup's Standings, else Who's playing?.
    pub(super) fn tour_open(&mut self, out: &mut Vec<Effect>) {
        if std::mem::take(&mut self.tour.online) {
            self.tour.cup = None;
        }
        if self.tour.cup.is_none() {
            self.tour.cup = saved().filter(|c| c.champion().is_none());
        }
        self.tour.page = if self.tour.cup.is_some() { Page::Standings } else { Page::Setup };
        (self.tour.typing, self.tour.ask, self.tour.start_at, self.tour.revealed, self.tour.preview) = (None, None, None, None, None);
        self.go(Screen::Tournament, out);
    }

    /// The Who's playing? page's lines.
    pub(super) fn tour_lines(&self) -> Vec<Line> {
        let e = &self.tour.entry;
        // B859a: one line per person (the computer players aren't listed: the count says how many)
        let mut v: Vec<Line> = (0..e.people_names().len()).map(Line::Name).collect();
        // B825: a guest watches the host's names (the rules are the host's to set)
        if self.tour.online && !self.net.hosting {
            return v;
        }
        if e.room() {
            v.extend((0..self.tour_saved().len()).map(Line::Saved));
            v.push(Line::Add);
        }
        // F61: online cups stay singles
        if !self.tour.online {
            v.push(Line::Format);
        }
        v.extend([Line::Courts, Line::Final, Line::Sets, Line::Games, Line::Cpu, Line::Draw]);
        v
    }

    /// The saved names (as on the player card and in Settings) not in the cup yet, listed ready to pick.
    pub(super) fn tour_saved(&self) -> Vec<String> {
        self.names.unpicked(self.tour.entry.entrants.iter().flat_map(|e| [e.name.as_str(), e.mate.as_str()]))
    }

    /// A saved name picked into the cup (onto the first Computer line), kept at the top of the saved names.
    fn tour_pick_saved(&mut self, j: usize, out: &mut Vec<Effect>) {
        let Some(name) = self.tour_saved().into_iter().nth(j) else { return };
        if self.tour.entry.add_person(&name).is_none() {
            out.push(Effect::Sound(3));
            return;
        }
        self.names.remember(&name);
        out.push(Effect::Sound(0));
        let lines = self.tour_lines();
        // the cursor stays on the saved names (the next one slides up, or the last one left), else on + Add name
        let at = lines.iter().rposition(|l| matches!(l, Line::Saved(x) if *x <= j)).or_else(|| lines.iter().position(|l| *l == Line::Add));
        self.sel = at.unwrap_or(self.sel).min(lines.len() - 1);
    }

    /// The cursor the pointer's row moves on this screen (`pointer::choose`).
    pub(super) fn tour_cursor(&mut self) -> &mut usize {
        let format = self.tour.quit.is_none() && self.net.team.format_page.is_some() && self.cup_page();
        if let Some(q) = self.tour.quit.as_mut() {
            q
        } else if format {
            // F76/B938: the Mode menu over the online cup's Who's playing?
            self.net.team.format_page.as_mut().unwrap()
        } else if self.tour.ask.is_some() {
            &mut self.tour.ask_sel
        } else {
            &mut self.sel
        }
    }

    pub(super) fn tour_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) {
        if self.tour.quit.is_some() {
            return self.tour_quit_step(k, out);
        }
        if self.tour.ask.is_some() {
            return self.tour_ask_step(k, out);
        }
        if self.tour_table_step(k, out) {
            return;
        }
        if self.tour.online && self.cup_step(k, out) {
            return;
        }
        match self.tour.page {
            Page::Setup => self.tour_setup_step(dev, k, out),
            Page::Standings => self.tour_standings_step(k, out),
            Page::Champion => {
                super::step_rows(k, 2, &mut self.sel, out);
                if k.ok && self.sel == 0 {
                    // same names, new draw: back to the names with everyone kept
                    if let Some(c) = self.tour.cup.take() {
                        self.tour.entry = c.entry;
                        // F68: a cup saved with computer players comes back sized to its people
                        self.tour.entry.fill();
                    }
                    self.tour.page = Page::Setup;
                    self.go(Screen::Tournament, out);
                } else if k.ok || k.back {
                    self.tour.cup = None;
                    (self.screen, self.sel) = (Screen::Main, self.main_at(super::home::Row::Local));
                    out.push(Effect::Sound(if k.ok { 2 } else { 1 }));
                }
            }
        }
    }

    fn tour_setup_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) {
        use Effect::Sound;
        if self.tour.preview.is_some() {
            return self.tour_preview_step(k, out);
        }
        if let Some((_, _, true)) = self.tour.typing {
            let mut at = self.sel;
            let did = osk::step(&mut at, k, out);
            self.sel = at;
            let Some((_, text, _)) = self.tour.typing.as_mut() else { return };
            match did {
                osk::Did::Type(c) => typed(text, c),
                osk::Did::Space => typed(text, ' '),
                osk::Did::Delete => _ = text.pop(),
                osk::Did::Clear => text.clear(),
                osk::Did::Done => self.tour_commit(true, out),
                osk::Did::Close => {
                    self.tour.typing = None;
                    self.sel = self.tour.row_back;
                }
                osk::Did::Nothing => {}
            }
            return;
        }
        let lines = self.tour_lines();
        if self.tour.typing.is_some() {
            // typed on the keyboard (`typing`): Enter keeps it and starts the next, Esc drops it, ↑↓ keep it and move
            if k.ok {
                self.tour_commit(true, out);
            } else if k.back {
                self.tour.typing = None;
                out.push(Sound(1));
            } else if k.up || k.down {
                self.tour_commit(false, out);
                let n = self.tour_lines().len();
                super::step_rows(k, n, &mut self.sel, out);
            }
            return;
        }
        // F67: a rule's open dropdown takes every press
        if let Some(j) = self.listing {
            return self.tour_list_step(j, k, out);
        }
        // F64: wide, → from the people list to the panel and ← from Draw back, to the row nearest in height
        if (k.left || k.right) && !(k.up || k.down) && let Some(to) = super::tour_screen::across(self, k.right) {
            self.sel = to;
            out.push(Sound(0));
            return;
        }
        super::step_rows(k, lines.len(), &mut self.sel, out);
        self.sel = self.sel.min(lines.len() - 1);
        let line = lines[self.sel];
        // B825: Who's playing? standing for an online lobby, and a guest's line on it
        let (lobby_page, guest_line) = (self.cup_page(), matches!(line, Line::Name(i) if self.cup_guest_person(i)));
        // F67: ✕ on a rule opens its dropdown on the value it has (B877: ← → don't step it)
        if k.ok && let Some((now, _)) = self.tour_rule_at(line) {
            self.listing = Some(now);
            out.push(Sound(2));
            return;
        }
        let e = &mut self.tour.entry;
        if k.name {
            return self.tour_draw(out);
        }
        if k.back && lobby_page {
            return self.cup_leave(out);
        }
        if k.back && self.tour.online {
            return self.cup_end(out);
        }
        if k.back {
            // F55: back to the Clubhouse's Tournament tile (the list menu's Mode list, on Tournament)
            if super::clubhouse::on() {
                (self.screen, self.sel) = (Screen::Main, self.main_at(super::home::Row::Tournament));
            } else {
                (self.screen, self.sel) = (Screen::Mode, 2);
            }
            out.push(Sound(1));
            return;
        }
        match line {
            Line::Name(_) if (k.ok || k.page) && guest_line => out.push(Sound(3)),
            Line::Name(i) if k.ok => {
                let name = e.people_names().get(i).cloned().unwrap_or_default();
                self.tour_type(dev, i, name, out);
            }
            Line::Name(i) if k.page => {
                out.push(Sound(if e.remove_person(i) { 1 } else { 3 }));
                self.sel = self.sel.min(self.tour_lines().len() - 1);
            }
            Line::Add if k.ok => self.tour_type(dev, NEW, String::new(), out),
            Line::Saved(j) if k.ok => self.tour_pick_saved(j, out),
            Line::Draw if k.ok => self.tour_draw(out),
            _ => {}
        }
    }

    /// F67: rule line `l`'s choice now and how many it has, in its dropdown's order (`tour_screen::rule_choices`):
    /// Courts and Final On Random then each court, Matches Singles then Doubles, Sets, Games, Computer Matches as
    /// listed. `None` for a line that isn't a rule.
    pub(super) fn tour_rule_at(&self, l: Line) -> Option<(usize, usize)> {
        let r = &self.tour.entry.rules;
        let court = |c: Option<usize>| (c.map_or(0, |c| c + 1), COURTS + 1);
        Some(match l {
            Line::Format => (r.doubles as usize, 2),
            Line::Courts => court(r.court),
            Line::Final => court(r.final_court),
            Line::Sets => (SETS.iter().position(|&s| s == r.sets).unwrap_or(0), SETS.len()),
            Line::Games => (GAMES.iter().position(|&g| g == r.games).unwrap_or(1), GAMES.len()),
            Line::Cpu => (CpuMatches::ALL.iter().position(|&c| c == r.cpu).unwrap_or(0), CpuMatches::ALL.len()),
            _ => return None,
        })
    }

    /// F67: one press while the cursor's rule has its dropdown open on choice `j`: ↑ ↓ move (wrapping), ✕ picks it
    /// (applied) and closes the list, ○ closes it unchanged; the cursor stays on the rule's row.
    fn tour_list_step(&mut self, j: usize, k: Press, out: &mut Vec<Effect>) {
        use Effect::Sound;
        let line = self.tour_lines().get(self.sel).copied();
        let Some((l, (_, n))) = line.and_then(|l| Some((l, self.tour_rule_at(l)?))) else {
            self.listing = None;
            return;
        };
        if k.up || k.down {
            self.listing = Some((j + if k.down { 1 } else { n - 1 }) % n);
            out.push(Sound(0));
        } else if k.ok {
            self.listing = None;
            let j = j.min(n - 1);
            let r = &mut self.tour.entry.rules;
            let court = |j: usize| j.checked_sub(1);
            let ok = match l {
                // B859a: the people list stays; they're paired into teams at the draw (refused: Doubles won't fit)
                Line::Format => r.doubles == (j == 1) || self.tour.entry.toggle_doubles(),
                Line::Courts => {
                    r.court = court(j);
                    true
                }
                Line::Final => {
                    r.final_court = court(j);
                    true
                }
                Line::Sets => {
                    r.sets = SETS[j];
                    true
                }
                Line::Games => {
                    r.games = GAMES[j];
                    true
                }
                Line::Cpu => {
                    r.cpu = CpuMatches::ALL[j];
                    true
                }
                _ => true,
            };
            out.push(Sound(if ok { 2 } else { 3 }));
        } else if k.back {
            self.listing = None;
            out.push(Sound(1));
        }
    }

    /// Typing a name starts: a pad (or a touch screen) on the on-screen keys, the keyboard in its line.
    fn tour_type(&mut self, dev: Dev, at: usize, text: String, out: &mut Vec<Effect>) {
        let keys = matches!(dev, Dev::Pad(_)) || super::touch_page();
        self.tour.typing = Some((at, text, keys));
        if keys {
            self.tour.row_back = self.sel;
            self.sel = osk::START;
        }
        out.push(Effect::Sound(2));
    }

    /// The name typed kept: renames its person, or adds one to the people list (B859a: one name per person, in singles
    /// and doubles alike; the draw pairs them). `next`: and the next name starts at once, on the same keys.
    pub(super) fn tour_commit(&mut self, next: bool, out: &mut Vec<Effect>) {
        let Some((at, text, keys)) = self.tour.typing.take() else { return };
        if keys {
            self.sel = self.tour.row_back;
        }
        let name = clean(&text);
        let e = &mut self.tour.entry;
        if name.is_empty() {
            out.push(Effect::Sound(1));
            return;
        }
        let kept = if at != NEW && at < e.people_names().len() { e.rename_person(at, &name) } else { e.add_person(&name).is_some() };
        if !kept {
            out.push(Effect::Sound(3));
            return;
        }
        self.names.remember(&name);
        out.push(Effect::Sound(0));
        self.tour_type_next(next && at == NEW, keys);
    }

    /// After a name is kept: the next new one typed at once (`next`), else the cursor back on the page.
    fn tour_type_next(&mut self, next: bool, keys: bool) {
        let lines = self.tour_lines();
        if next && let Some(i) = lines.iter().position(|l| *l == Line::Add) {
            if keys {
                (self.tour.row_back, self.sel) = (i, osk::START);
            } else {
                self.sel = i;
            }
            self.tour.typing = Some((NEW, String::new(), keys));
        } else if !keys {
            self.sel = self.sel.min(lines.len() - 1);
        }
    }

    /// Draw ▶: the cup drawn with a seed of its own (the menu's dice, never a match's); offline (B859a) it's shown
    /// first, for Start or Re-draw ([`Menu::tour_preview_step`]); online it starts at once.
    fn tour_draw(&mut self, out: &mut Vec<Effect>) {
        if !self.tour.entry.ready() {
            out.push(Effect::Sound(3));
            return;
        }
        let cup = self.tour_drawn_cup();
        if !self.tour.online {
            (self.tour.preview, self.sel) = (Some(cup), 0);
            out.push(Effect::Sound(2));
            return;
        }
        self.tour_start(cup, out);
    }

    /// B859a: the people list drawn into a cup with the menu's dice; B859b: in doubles paired into teams at random first.
    fn tour_drawn_cup(&self) -> Cup {
        Cup::draw(self.tour.entry.paired(dice()), dice())
    }

    /// B859a: the drawn cup's buttons, left to right.
    pub(super) const PREVIEW: [&'static str; 3] = ["Start", "Re-draw", "Change players"];

    /// B859a: a press on the drawn cup: ← → (↑ ↓) choose Start, Re-draw or Change players; Start (or △, Draw again)
    /// as chosen; ○ back to the people list, the draw dropped.
    pub(super) fn tour_preview_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        let n = Self::PREVIEW.len();
        if k.left || k.up || k.right || k.down {
            self.sel = if k.right || k.down { (self.sel + 1) % n } else { (self.sel + n - 1) % n };
            out.push(Effect::Sound(0));
            return;
        }
        let choice = if k.name { 1 } else if k.back { 2 } else if k.ok { self.sel.min(n - 1) } else { return };
        match choice {
            0 => {
                let cup = self.tour.preview.take().expect("checked");
                self.tour_start(cup, out);
            }
            1 => {
                self.tour.preview = Some(self.tour_drawn_cup());
                out.push(Effect::Sound(2));
            }
            _ => {
                self.tour.preview = None;
                self.sel = self.tour_lines().iter().position(|l| *l == Line::Draw).unwrap_or(0);
                out.push(Effect::Sound(1));
            }
        }
    }

    /// The drawn cup starts: the reveal, then the first match after the count.
    fn tour_start(&mut self, cup: Cup, out: &mut Vec<Effect>) {
        self.cup_drawn();
        self.tour.cup = Some(cup);
        self.tour.page = Page::Standings;
        let now = crate::bug_record::instant();
        self.tour.revealed = Some(now);
        self.tour.start_at = Some(now + self.reveal_len() + COUNT);
        self.sel = 0;
        out.extend([Effect::Sound(2), Effect::TourSave]);
    }

    /// How long the draw reveal runs.
    pub(super) fn reveal_len(&self) -> Duration {
        Duration::from_secs_f32(self.tour.cup.as_ref().map_or(0, |c| c.lines.len()) as f32 * DROP + 0.5)
    }

    fn tour_standings_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        if self.tour.skipping.is_some() {
            // Back while a computer match is played out: the quit pop-up (F60); quitting drops that match, played again
            // when the cup goes on
            if k.back {
                self.tour_quit_open(out);
            }
            return;
        }
        if k.ok {
            self.tour_play(out);
        } else if k.card {
            // △: the next match's person isn't here: the pop-up
            if let Some(at) = self.tour.cup.as_ref().and_then(Cup::next) {
                (self.tour.ask, self.tour.ask_sel, self.tour.start_at) = (Some(at), 0, None);
                out.push(Effect::Sound(2));
            }
        } else if k.back {
            // F60: the quit pop-up (the cup is saved after every match: Save & quit keeps it)
            self.tour_quit_open(out);
        }
    }

    /// F60: Save & quit on the Standings: the Quit the cup? pop-up, on its first choice; the count waits under it
    /// (`tour_frame`) and starts again on Cancel.
    fn tour_quit_open(&mut self, out: &mut Vec<Effect>) {
        self.tour.quit = Some(0);
        out.push(Effect::Sound(2));
    }

    /// F60: the Quit the cup? pop-up: Save and Quit keeps the cup to continue later (it's saved after every match);
    /// Quit without Saving ends it and deletes its save (Continue no longer lists it); Cancel (or Back) puts the
    /// pop-up away. Quitting drops a computer match being played out unseen.
    fn tour_quit_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        let Some(q) = self.tour.quit else { return };
        let n = QUIT_CHOICES.len();
        if k.up || k.down || k.left || k.right {
            self.tour.quit = Some(if k.down || k.right { (q + 1) % n } else { (q + n - 1) % n });
            out.push(Effect::Sound(0));
            return;
        }
        let choice = if k.back {
            QuitChoice::Cancel
        } else if k.ok {
            QUIT_CHOICES[q.min(n - 1)]
        } else {
            return;
        };
        self.tour.quit = None;
        match choice {
            QuitChoice::Cancel => {
                if self.tour.start_at.is_some() {
                    self.tour.start_at = Some(crate::bug_record::instant() + COUNT);
                }
                out.push(Effect::Sound(1));
            }
            QuitChoice::Save | QuitChoice::Drop => {
                self.tour.start_at = None;
                if choice == QuitChoice::Drop {
                    // no cup: TourSave clears the saved one
                    self.tour.cup = None;
                    out.push(Effect::TourSave);
                }
                self.tour.skipping = None;
                (self.screen, self.sel) = (Screen::Main, self.main_at(super::home::Row::Local));
                out.push(Effect::Sound(2));
            }
        }
    }

    /// F38: Tab on the bracket shows the standings table over it, and again (or Back) puts it away. `true`: the press
    /// was the table's, or came while it was up (online too, before Back can end the cup).
    fn tour_table_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        if self.tour.page != Page::Standings {
            return false;
        }
        if !(k.page || k.back && self.tour.table) {
            // with the table up, the bracket's own buttons wait (no Play from under it)
            return self.tour.table;
        }
        self.tour.table = !self.tour.table;
        out.push(Effect::Sound(if self.tour.table { 0 } else { 1 }));
        true
    }

    /// The next match's two entrants, and who plays it.
    pub(super) fn tour_next(&self) -> Option<((usize, usize), [usize; 2])> {
        let c = self.tour.cup.as_ref()?;
        let at = c.next()?;
        match c.sides(at.0, at.1) {
            [Side::In(a), Side::In(b)] => Some((at, [a, b])),
            _ => None,
        }
    }

    /// Enter (or the count) on the Standings: the next match: the people in it play it; two computer players' goes as
    /// Computer matches says (the pop-up, shown, or played out unseen); none left: the champion.
    pub(super) fn tour_play(&mut self, out: &mut Vec<Effect>) {
        self.tour.start_at = None;
        // F9: online, the host starts each match for everyone
        if self.tour.online && !self.net.hosting {
            return;
        }
        let Some((at, sides)) = self.tour_next() else {
            if self.tour.cup.as_ref().is_some_and(|c| c.champion().is_some()) {
                self.tour.page = Page::Champion;
                self.sel = 0;
            }
            return;
        };
        let c = self.tour.cup.as_ref().expect("a next match has its cup");
        if sides.iter().any(|&e| c.entry.entrants[e].human()) {
            return self.tour_launch(at, false, out);
        }
        match c.entry.rules.cpu {
            CpuMatches::Ask => {
                (self.tour.ask, self.tour.ask_sel) = (Some(at), 0);
                out.push(Effect::Sound(2));
            }
            CpuMatches::Watch => self.tour_launch(at, true, out),
            CpuMatches::Skip => self.tour.skipping = Some(at),
        }
    }

    /// The pop-up's pills: someone plays it (on the select), watch it, or skip to the result.
    pub(super) fn ask_pills(&self) -> Vec<Pill> {
        // F90: two computer players' match too: someone may play it, taking a computer's seat on the select
        vec![Pill::Plays, Pill::Watch, Pill::Skip]
    }

    fn tour_ask_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        let pills = self.ask_pills();
        let n = pills.len();
        if k.left || k.right || k.up || k.down {
            self.tour.ask_sel = if k.right || k.down { (self.tour.ask_sel + 1) % n } else { (self.tour.ask_sel + n - 1) % n };
            out.push(Effect::Sound(0));
        }
        let Some(at) = self.tour.ask else { return };
        if k.back {
            self.tour.ask = None;
            out.push(Effect::Sound(1));
        } else if k.ok {
            self.tour.ask = None;
            match pills[self.tour.ask_sel.min(n - 1)] {
                Pill::Plays => self.tour_launch(at, false, out),
                Pill::Watch => self.tour_launch(at, true, out),
                Pill::Skip => {
                    self.tour.skipping = Some(at);
                    out.push(Effect::Sound(2));
                }
            }
        }
    }

    /// Match `at`: the cup's court and length, its two entrants' sides picked at random (a computer player keeps its
    /// own); with `cpu` it starts at once, every side the computer's; else (F10) the select opens for its people (F90:
    /// a computer player's card on its random pick, still to be picked).
    fn tour_launch(&mut self, at: (usize, usize), cpu: bool, out: &mut Vec<Effect>) {
        if self.tour.online {
            return self.cup_match(at, cpu, out);
        }
        let Some(c) = self.tour.cup.as_ref() else { return };
        let [Side::In(a), Side::In(b)] = c.sides(at.0, at.1) else { return };
        let doubles = c.doubles();
        let picks = if doubles {
            crate::play::tournament::random_picks4(dice()).to_vec()
        } else {
            crate::play::tournament::random_picks(dice()).to_vec()
        };
        let human = [a, b].map(|e| !cpu && c.entry.entrants[e].human());
        let (court, sets, games) = (c.court(at).unwrap_or(COURTS), c.entry.rules.sets, c.entry.rules.games);
        (self.doubles, self.rematch, self.bots) = (doubles, false, [false; 4]);
        self.players = [Player::default(); 4];
        for (p, &(ch, costume)) in picks.iter().enumerate() {
            let cursor = GRID.iter().position(|g| g.0 == ch).unwrap_or(0);
            self.players[p] = Player { cursor, costume, ready: !human[self.tour_side(p)], ..default() };
        }
        self.court = court;
        self.sets = SETS.iter().position(|&s| s == sets).unwrap_or(0);
        self.games = games;
        if self.umpire as usize > UMPIRES {
            self.umpire = UMPIRES as u8;
        }
        if cpu {
            self.seats = [None; 4];
            return self.tour_go(at, out);
        }
        if doubles {
            return self.tour_launch_pairs(at, human, out);
        }
        // F10: a person's seat waits for any controller's ✕, on the Random card; a computer player's is ready on its
        // random pick
        for p in (0..2).filter(|&p| human[p]) {
            self.players[p] = Player::fresh();
        }
        // F90: a computer player's card waits on its random pick for anyone ready to pick it (✕ keeps it)
        for p in (0..2).filter(|&p| !human[p]) {
            self.players[p].ready = false;
        }
        self.seats = [human[0].then_some(Dev::Open), human[1].then_some(Dev::Open), None, None];
        self.bots = [!human[0], !human[1], false, false];
        self.tour_roster_fresh();
        (self.scroll, self.followed, self.focus, self.foot, self.picking) = ([0; 4], [None; 4], 0, None, None);
        self.tour.pick = Some(at);
        self.go(Screen::Chars, out);
    }

    /// Match `at` starts on the menu's picks: each entrant's character kept for the cup's pages, every person seated
    /// on the select keeps their controller (`tour_seats` hands one to a seat still open).
    fn tour_go(&mut self, at: (usize, usize), out: &mut Vec<Effect>) {
        self.tour_keep_pairs(at);
        let pick = |p: usize| (self.players[p].char(), self.players[p].costume);
        let (first, second) = if self.doubles { ([pick(0), pick(2)], Some([pick(1), pick(3)])) } else { ([pick(0), pick(1)], None) };
        if let Some(c) = self.tour.cup.as_mut()
            && let [Side::In(a), Side::In(b)] = c.sides(at.0, at.1)
        {
            c.set_played(a, first[0]);
            c.set_played(b, first[1]);
            if let Some([pa, pb]) = second {
                c.set_partner(a, pa);
                c.set_partner(b, pb);
            }
        }
        self.roll = dice();
        self.tour.pick = None;
        self.tour.playing = Some(at);
        self.rematch = false;
        self.screen = Screen::Playing;
        out.extend([Effect::Sound(2), Effect::TourSave, Effect::Launch]);
    }

    /// F10: entrant `e`'s name on seat `p`'s card while the cup's select is up (`None`: not a cup's pick; a computer
    /// player's card gets none). B856: a doubles cup's card has its own person's name (1P and 3P a team's first, 2P
    /// and 4P its second; the team's label is over the pair, `tour_team_names`).
    pub(super) fn tour_card_name(&self, p: usize) -> Option<Option<String>> {
        let at = self.tour.pick.filter(|_| !self.tour.online && matches!(self.screen, Screen::Chars | Screen::Confirm))?;
        let c = self.tour.cup.as_ref()?;
        let e = match c.side(at.0, at.1, self.tour_side(p).min(1)) {
            Side::In(e) if p < self.players() => e,
            _ => return Some(None),
        };
        let person = if self.doubles { p % 2 } else { 0 };
        // F90: a computer player's card says so while the computer plays it; a person who took it, their own name
        if !c.entry.entrants[e].human() {
            return Some(match self.seats[p] {
                None => Some("Computer".to_string()),
                Some(Dev::Open) => None,
                Some(d) => self.own_name(d, false),
            });
        }
        Some(c.entry.entrants[e].person_name(person).map(str::to_string))
    }

    /// B854: a doubles cup's select's two team labels: the first side's (over 1P and 2P), then the other's (3P and 4P).
    /// B856: a team of people's is its number (Team 1), its people's names being on their cards.
    pub(super) fn tour_team_names(&self) -> Option<[String; 2]> {
        // the select stays up under the match's zoom-out (`Playing`, the match chosen): the names stay with it
        let at = match self.screen {
            Screen::Chars | Screen::Confirm => self.tour.pick,
            Screen::Playing => self.tour.playing,
            _ => None,
        };
        let at = at.filter(|_| self.doubles && !self.tour.online)?;
        let c = self.tour.cup.as_ref()?;
        let [Side::In(a), Side::In(b)] = c.sides(at.0, at.1) else { return None };
        Some([c.team(a), c.team(b)])
    }

    /// F10: a press on the cup's select (`true`: taken). Its two seats only: any controller's ✕ takes a person's seat
    /// still open, then (F90) a computer player's; 1P moves and switches cards as on a normal roster (`tour_roster.rs`); no Singles ↔ Doubles, no name picker (the entrant's is on the card),
    /// the court and length are the cup's; Start begins the match, ○ with nobody seated goes back to the Standings.
    pub(super) fn tour_pick_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        if self.tour.pick.is_none() || self.tour.online || !matches!(self.screen, Screen::Chars | Screen::Confirm) {
            return false;
        }
        if k.page && self.tour_partner_move(dev, out) {
            return true;
        }
        let k = Press { page: false, name: false, ..k };
        let n = self.players();
        let own = (0..n).find(|&p| self.seats[p] == Some(dev));
        let strip = self.screen == Screen::Confirm && self.drives_foot(dev);
        // F90: 1P's ✕ up on an entrant's card: the computer plays it this match, or a person again
        if self.tour_card_toggle(dev, k, out) {
            return true;
        }
        let Some(p) = own else {
            // F61: a team's first seat first; in doubles then a person's partner seat (the second person on the team);
            // F90: then a computer player's, whose entrant this device plays this match
            if k.ok && let Some(p) = (0..n).find(|&p| self.seats[p] == Some(Dev::Open)).or_else(|| self.tour_partner_free()).or_else(|| self.tour_free_com()) {
                self.seats[p] = Some(dev);
                self.bots[p] = false;
                self.players[p].ready = false;
                out.push(Effect::Sound(1));
            } else if k.back && self.humans() == 0 {
                self.tour_pick_cancel(out);
            }
            return true;
        };
        if strip && self.picking.is_none() {
            let all = (0..n).all(|q| self.players[q].ready);
            if k.ok && self.sel == 0 && all {
                let at = self.tour.pick.expect("checked");
                self.tour_go(at, out);
            } else if k.ok && (1..4).contains(&self.sel) || k.ok && self.sel >= CONFIRM_ROWS && self.bot(self.sel - CONFIRM_ROWS) {
                // the cup's court, sets and games; a computer player's random pick
                out.push(Effect::Sound(1));
            } else if k.back {
                // off the strip: this person picks again (never the computer player)
                self.unready(p);
                (self.screen, self.sel, self.foot) = (Screen::Chars, 0, None);
                out.push(Effect::Sound(1));
            } else {
                self.confirm_rows_step(dev, k, out);
            }
            return true;
        }
        if self.screen == Screen::Confirm && self.picking.is_some() {
            return false;
        }
        // the select: a person's ↓ once ready works the strip (1P's seat may be the computer player's)
        if self.players[p].ready && k.down && self.card_hover.is_none() && self.names.open[p].is_none() && self.tour_mate_picking(p).is_none() {
            (self.screen, self.sel, self.foot) = (Screen::Confirm, 1, Some(dev));
            self.throw_serve_dice();
            out.push(Effect::Sound(0));
            return true;
        }
        if k.back && !self.players[p].ready && self.card_hover.is_none() && self.names.open[p].is_none() {
            // off the seat, open for another controller (F61: a partner's seat goes back to its teammate's pick)
            self.seats[p] = if self.tour_partner_seat(p) { None } else { Some(Dev::Open) };
            out.push(Effect::Sound(LEAVE_SOUND));
            return true;
        }
        self.tour_chars_step(dev, p, k, out);
        if self.screen == Screen::Confirm && !self.drives_foot(dev) {
            self.foot = Some(dev);
        }
        true
    }

    /// F61: the side of the cup's match seat `p` plays for: in doubles seats 0–1 are the first side's team, 2–3 the
    /// other's.
    pub(super) fn tour_side(&self, p: usize) -> usize {
        if self.doubles { p / 2 } else { p }
    }

    /// F61: a doubles cup's match on the select: a team of people has its first seat waiting for any controller's ✕
    /// and its second on the Random card, picked by that person once they're ready, or taken by a second person on
    /// the team with ✕; a computer team's two seats are ready on their random picks.
    fn tour_launch_pairs(&mut self, at: (usize, usize), human: [bool; 2], out: &mut Vec<Effect>) {
        for s in (0..2).filter(|&s| human[s]) {
            self.players[2 * s] = Player::fresh();
            self.players[2 * s + 1] = Player::fresh();
        }
        self.seats = [0, 1, 2, 3].map(|p| (human[p / 2] && p % 2 == 0).then_some(Dev::Open));
        self.bots = [0, 1, 2, 3].map(|p| !human[p / 2] || p % 2 == 1);
        // F90: a computer team's cards wait on their picks too
        for p in (0..4).filter(|&p| !human[p / 2]) {
            self.players[p].ready = false;
        }
        self.tour_roster_fresh();
        self.tour_seat_pairs(at);
        (self.scroll, self.followed, self.focus, self.foot, self.picking) = ([0; 4], [None; 4], 0, None, None);
        self.tour.pick = Some(at);
        self.go(Screen::Chars, out);
    }

    /// F61: seat `p` is a team of people's second seat on a doubles cup's select (its teammate picks for it unless a
    /// second person takes it).
    pub(super) fn tour_partner_seat(&self, p: usize) -> bool {
        let Some(c) = self.tour.cup.as_ref().filter(|_| self.doubles && p % 2 == 1 && p < 4) else { return false };
        let Some(at) = self.tour.pick else { return false };
        matches!(c.side(at.0, at.1, p / 2), Side::In(e) if c.entry.entrants[e].human())
    }

    /// F61: a team of people's second seat nobody holds yet (a second person's ✕ takes it).
    fn tour_partner_free(&self) -> Option<usize> {
        [1, 3].into_iter().find(|&p| self.tour_partner_seat(p) && self.seats[p].is_none())
    }

    /// F61: □ / Tab from a person on a team's second seat, not ready yet: onto the other team of people's second seat if
    /// nobody holds it (the second person on a team joins the first free one). `true`: moved.
    fn tour_partner_move(&mut self, dev: Dev, out: &mut Vec<Effect>) -> bool {
        let Some(p) = [1, 3].into_iter().find(|&p| self.seats[p] == Some(dev) && self.tour_partner_seat(p) && !self.players[p].ready) else { return false };
        let q = 4 - p;
        if !self.tour_partner_seat(q) || self.seats[q].is_some() {
            return false;
        }
        (self.seats[q], self.seats[p]) = (Some(dev), None);
        (self.players[q].ready, self.players[p].ready) = (false, false);
        out.push(Effect::Sound(0));
        true
    }

    /// F61: seat `p`'s teammate on a doubles cup's select while it's still to be picked by `p`'s person.
    fn tour_mate_picking(&self, p: usize) -> Option<usize> {
        let mate = p ^ 1;
        (self.doubles && mate < 4 && self.bot(mate) && !self.players[mate].ready).then_some(mate)
    }

    /// F61: the select's own press for seat `p`'s person. In doubles the other team's seats still to pick are held
    /// for this press, so a person who is ready picks for their own teammate, never the other team's.
    fn tour_chars_step(&mut self, dev: Dev, p: usize, k: Press, out: &mut Vec<Effect>) {
        // F90: a computer team's seats are anyone's to pick; only another team of people's second seat is held
        let held: Vec<usize> = if self.doubles { (0..4).filter(|&q| q / 2 != p / 2 && self.bot(q) && self.tour_partner_seat(q) && !self.players[q].ready).collect() } else { vec![] };
        for &q in &held {
            self.seats[q] = Some(Dev::Open);
        }
        self.chars_step(dev, k, out);
        for &q in &held {
            if self.seats[q] == Some(Dev::Open) {
                self.seats[q] = None;
            }
        }
    }

    /// F10: ○ off the cup's select: the Standings again, the match still next.
    fn tour_pick_cancel(&mut self, out: &mut Vec<Effect>) {
        self.tour.pick = None;
        self.seats = [None; 4];
        self.bots = [false; 4];
        self.foot = None;
        (self.screen, self.tour.page, self.tour.start_at, self.sel) = (Screen::Tournament, Page::Standings, None, 0);
        out.push(Effect::Sound(1));
    }

    /// At the launch: each person's seat gets a controller: the first 1P's, the second the next one plugged in (the
    /// keyboard, then the pads). One short: that side is the computer's.
    pub(super) fn tour_seats(&mut self, pads: &[Entity]) {
        if self.tour.playing.is_none() {
            return;
        }
        let first = self.p1.unwrap_or(Dev::Keys);
        let mut free = std::iter::once(first).chain(std::iter::once(Dev::Keys)).chain(pads.iter().map(|&e| Dev::Pad(e))).filter(|&d| d != Dev::Open).collect::<Vec<_>>();
        free.dedup();
        let mut free = free.into_iter();
        for p in 0..self.players() {
            if self.seats[p] == Some(Dev::Open) {
                self.seats[p] = free.next();
            }
        }
    }

    /// The launch's flags with the entrants' names on their characters (a computer player's blank).
    pub(super) fn tour_flags(&self, mut a: Vec<String>) -> Vec<String> {
        let (Some(at), Some(c)) = (self.tour.playing, self.tour.cup.as_ref()) else { return a };
        let [Side::In(x), Side::In(y)] = c.sides(at.0, at.1) else { return a };
        if let Some(i) = a.iter().position(|s| s == "--names") {
            a.drain(i..(i + 2).min(a.len()));
        }
        let name = |e: usize| if c.entry.entrants[e].human() { c.entry.entrants[e].name.clone() } else { String::new() };
        if self.doubles {
            // F61: match order (a side's first players, then their partners). B856: each seat's own person's name (a
            // computer team's, or a person not named yet, blank)
            let seat = |p: usize| {
                let e = if p < 2 { x } else { y };
                c.entry.entrants[e].person_name(p % 2).unwrap_or_default().to_string()
            };
            a.extend(["--names".into(), [0, 2, 1, 3].map(seat).join(",")]);
        } else {
            a.extend(["--names".into(), format!("{},{}", name(x), name(y))]);
        }
        save_game::clear_result();
        a
    }

    /// Match `at` won: its result into the cup (side 0 the upper line's), saved, and the next match counted down.
    pub(super) fn tour_record(&mut self, at: (usize, usize), winner: usize, sets: [i32; 2], games: [[i32; 5]; 2], out: &mut Vec<Effect>) {
        let Some(c) = self.tour.cup.as_mut() else { return };
        let won = crate::play::tournament::won(c.entry.rules.sets, sets, games);
        let total = [games[0].iter().sum(), games[1].iter().sum()];
        c.record(at, Score { winner, won, bye: false, games: total });
        // the Standings after every match, the final's too: the champion's page follows on the count or Enter
        self.tour.page = Page::Standings;
        self.tour.start_at = Some(crate::bug_record::instant() + COUNT);
        self.sel = 0;
        out.push(Effect::TourSave);
    }

    /// Every frame (`after_result`): back from a cup's match, its result recorded and the Standings up (a match quit
    /// before its end isn't: it's played again); the count's end starts the next match. `true`: it was a cup's match.
    pub(super) fn tour_frame(&mut self, out: &mut Vec<Effect>) -> bool {
        if self.screen == Screen::Tournament && self.tour.page == Page::Standings && self.tour.ask.is_none() && self.tour.quit.is_none() && self.tour.skipping.is_none() && self.tour.start_at.is_some_and(|t| crate::bug_record::instant() >= t) {
            self.tour_play(out);
        }
        if self.tour.playing.is_none() || matches!(self.screen, Screen::Playing | Screen::Tournament) {
            return false;
        }
        let at = self.tour.playing.take().expect("checked");
        // the result screen's choice: the cup goes on from the Standings whatever it was
        crate::play::match_stats::next::take();
        self.screen = Screen::Tournament;
        (self.tour.page, self.tour.revealed, self.tour.start_at, self.sel) = (Page::Standings, None, None, 0);
        if let Some(r) = save_game::take_result() {
            self.tour_record(at, r.winner, r.sets, r.games, out);
        }
        true
    }

    /// The legend while the tournament's page is up.
    pub(super) fn tour_legend(&self) -> Vec<(super::legend::Act, &'static str)> {
        use super::legend::Act as L;
        if self.tour.quit.is_some() {
            return vec![(L::UpDown, "Move"), (L::Ok, "Choose"), (L::Back, "Cancel")];
        }
        if self.tour.ask.is_some() {
            return vec![(L::LeftRight, "Move"), (L::Ok, "Choose"), (L::Back, "Back")];
        }
        if self.net.team.format_page.is_some() && self.cup_page() {
            // F76/B938: the online lobby's Mode menu over Who's playing?
            return vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Cancel")];
        }
        if self.tour.page == Page::Standings && self.tour.table {
            return vec![(L::Page, "Bracket"), (L::Back, "Close")];
        }
        if let Some(v) = self.cup_legend() {
            return v;
        }
        match self.tour.page {
            Page::Setup if self.tour.typing.as_ref().is_some_and(|t| t.2) => osk::legend(self.sel, Some("Next name")),
            Page::Setup if self.tour.typing.is_some() => vec![(L::Type, "Type name"), (L::Ok, "Next name"), (L::Back, "Cancel")],
            Page::Setup if self.listing.is_some() => vec![(L::UpDown, "Move"), (L::Ok, "Select"), (L::Back, "Close")],
            Page::Setup if self.tour.preview.is_some() => vec![(L::LeftRight, "Move"), (L::Ok, "Choose"), (L::Name, "Re-draw"), (L::Back, "Change players")],
            Page::Setup => vec![(L::UpDown, "Move"), (L::Ok, "Choose"), (L::Page, "Remove"), (L::Name, "Draw"), (L::Back, "Back")],
            Page::Standings if self.tour.skipping.is_some() => vec![(L::Page, "Standings"), (L::Back, "Quit")],
            Page::Standings => vec![(L::Ok, "Play"), (L::Card, "Not here?"), (L::Page, "Standings"), (L::Back, "Quit")],
            Page::Champion => vec![(L::UpDown, "Move"), (L::Ok, "Choose"), (L::Back, "Main menu")],
        }
    }
}

/// The keyboard typing a name: letters, Space and Backspace go in (taken from the menu's keys), in its line or into the
/// on-screen keys' field (a phone's own keyboard types there; its Return, or Enter, is the keys' Next name). Off the
/// typing, Delete takes the line's entrant out.
pub(super) fn typing(mut menu: ResMut<Menu>, mut keys: ResMut<ButtonInput<KeyCode>>, mut typed_keys: MessageReader<bevy::input::keyboard::KeyboardInput>) {
    use bevy::input::keyboard::Key;
    if menu.screen != Screen::Tournament || menu.tour.page != Page::Setup || menu.tour.ask.is_some() || menu.net.team.format_page.is_some() {
        typed_keys.clear();
        return;
    }
    if menu.tour.typing.is_none() {
        if keys.just_pressed(KeyCode::Delete) {
            let lines = menu.tour_lines();
            if let Some(Line::Name(i)) = lines.get(menu.sel).copied().filter(|l| menu.tour.preview.is_none() && !matches!(*l, Line::Name(i) if menu.cup_guest_person(i))) {
                menu.tour.entry.remove_person(i);
                let n = menu.tour_lines().len();
                menu.sel = menu.sel.min(n - 1);
            }
        }
        typed_keys.clear();
        return;
    }
    let on_keys = menu.tour.typing.as_ref().is_some_and(|t| t.2);
    for e in typed_keys.read().filter(|e| e.state.is_pressed()) {
        let enter = matches!(&e.logical_key, Key::Enter) || matches!(&e.logical_key, Key::Character(c) if c.contains(['\n', '\r']));
        if enter && on_keys {
            // the menu's OK then takes the keys' Next name
            menu.sel = osk::DONE;
            continue;
        }
        let Some((_, text, _)) = menu.tour.typing.as_mut() else { break };
        match &e.logical_key {
            Key::Character(c) if !enter => {
                if !e.repeat {
                    c.chars().filter(|&c| c != ',' && super::FONT.iter().any(|r| r.contains(c))).for_each(|c| typed(text, c));
                }
                keys.clear_just_pressed(e.key_code);
            }
            Key::Space => {
                typed(text, ' ');
                keys.clear_just_pressed(e.key_code);
            }
            Key::Backspace => {
                text.pop();
                keys.clear_just_pressed(e.key_code);
            }
            _ => {}
        }
    }
}

/// A computer-only match being played out unseen (`Skip to result`); kept off the menu (a Bevy app isn't `Send`).
#[derive(Default)]
pub(super) struct Skipper(Option<crate::play::play_out::PlayOut>);

/// Each frame: the match being played out ticked for a slice (the menu keeps drawing), its result into the cup once
/// it's over.
pub(super) fn skip(mut menu: ResMut<Menu>, mut job: NonSendMut<Skipper>, args: Res<crate::Args>) {
    let Some(at) = menu.tour.skipping else {
        job.0 = None;
        return;
    };
    let Some(c) = menu.tour.cup.as_ref() else {
        menu.tour.skipping = None;
        return;
    };
    let Some(p) = job.0.as_mut() else {
        let [Side::In(a), Side::In(b)] = c.sides(at.0, at.1) else {
            menu.tour.skipping = None;
            return;
        };
        let roll = dice();
        // F61: a doubles cup's four picks by seat (each side's two); the sides' first players are the setup's
        let four = c.doubles().then(|| crate::play::tournament::random_picks4(dice()));
        let picks = four.map_or_else(|| crate::play::tournament::random_picks(dice()), |f| [f[0], f[2]]);
        let s = crate::play::play_out::Setup {
            iso: args.iso.clone(),
            chars: picks.map(|p| p.0),
            outfits: picks.map(|p| p.1),
            court: c.court(at).unwrap_or((roll % COURTS as u64) as usize),
            umpire: ((roll >> 8) % UMPIRES as u64) as u8,
            sets: (c.entry.rules.sets + 1) / 2,
            games: c.entry.rules.games,
            seed: (roll >> 16) as u32,
        };
        job.0 = Some(crate::play::play_out::PlayOut::with_partners(&s, four.map(|f| [f[1], f[3]])));
        // F10: the computer players' random picks, for the cup's faces
        if let Some(c) = menu.tour.cup.as_mut() {
            c.set_played(a, picks[0]);
            c.set_played(b, picks[1]);
            if let Some(f) = four {
                c.set_partner(a, f[1]);
                c.set_partner(b, f[3]);
            }
        }
        return;
    };
    let mut out = Vec::new();
    if let Some(o) = p.run_for(0.008) {
        menu.tour_record(at, o.winner, o.sets, o.games, &mut out);
    } else if p.stuck() {
        // ponytail: never seen; given up on, a coin toss sends one side through
        warn!("a played-out tournament match never ended");
        let w = (dice() & 1) as usize;
        menu.tour_record(at, w, [0; 2], [[0; 5]; 2], &mut out);
    } else {
        return;
    }
    job.0 = None;
    menu.tour.skipping = None;
    if out.contains(&Effect::TourSave) {
        save(&menu);
    }
}

/// The faces the tournament's pages show: the next match's two characters and the champion's first, then (F38: a face
/// on every name in the bracket) everyone else's.
pub(super) fn faces(m: &Menu) -> Vec<super::Who> {
    let Some(c) = m.tour.cup.as_ref() else { return vec![] };
    let mut v: Vec<usize> = m.tour_next().map(|(_, [a, b])| [a, b].iter().flat_map(|&e| c.faces(e)).map(|p| p.0).collect()).unwrap_or_default();
    v.extend(c.champion().map(|e| c.faces(e)).unwrap_or_default().into_iter().map(|p| p.0));
    for ch in c.played.iter().chain(&c.partners).flatten().map(|p| p.0) {
        if !v.contains(&ch) {
            v.push(ch);
        }
    }
    v.into_iter().map(super::Who::Disc).collect()
}

/// `HST_MENU=tour-…` shots: a sample cup at each page (`tour-setup`, `-type`, `-keys`, `-standings`, `-ask`,
/// `-champion`; F10: `-pick`, the select for the Standings' next match, the keyboard on its first person's seat; F38:
/// `-table`, the standings table up over the bracket, `-big`, a 16-player cup's bracket; F61: `tour-doubles-…` the same
/// pages of a doubles cup, its names teams).
pub(super) fn sample(m: &mut Menu, screen: &str) {
    let doubles = screen.starts_with("tour-doubles");
    let owned = screen.replacen("tour-doubles", "tour", 1);
    let screen = owned.as_str();
    let mut e = Entry::default();
    e.rules.doubles = doubles;
    // B859a: the people list empty, six people, and those six drawn (`tour-doubles-drawn`: paired into teams)
    // F65/F68: `tour-drawn-N`, the drawn page with N people in the cup (2 to 16)
    let drawn_size = screen.strip_prefix("tour-drawn-").and_then(|n| n.parse::<usize>().ok());
    let screen = if drawn_size.is_some() { "tour-drawn" } else { screen };
    let list = matches!(screen, "tour-empty" | "tour-six" | "tour-drawn");
    const SIXTEEN: [&str; 16] = ["Dad", "Mum", "Sam", "Ana", "Grandpa", "Kim", "Robin", "Jo", "Mo", "Alex", "Pat", "Lee", "Bo", "Nana", "Max", "Ivy"];
    let people: &[&str] = match screen {
        "tour-empty" => &[],
        "tour-drawn" if let Some(n) = drawn_size => &SIXTEEN[..n.clamp(2, 16)],
        "tour-six" | "tour-drawn" => &["Dad", "Mum", "Sam", "Ana", "Grandpa", "Kim"],
        _ => &["Dad", "Sam", "Ana", "Grandpa", "Lee"],
    };
    for n in people {
        if list {
            e.add_person(n);
        } else {
            e.add(n);
        }
    }
    // B856: a doubles cup's teams are two people each
    if doubles && !list {
        for (t, mate) in e.entrants.iter_mut().zip(["Mum", "Kim", "Bo", "Nana", "Max"]) {
            t.mate = mate.into();
        }
    }
    if screen == "tour-big" {
        for n in ["Kim", "Robin", "Jo", "Mo", "Alex", "Pat"] {
            e.add(n);
        }
    }
    m.tour.entry = e.clone();
    m.tour.page = Page::Setup;
    m.names.saved = ["Dad", "Kim", "Robin", "Jo"].map(String::from).to_vec();
    match screen {
        "tour-type" | "tour-keys" => {
            let keys = screen == "tour-keys";
            m.sel = m.tour_lines().iter().position(|l| *l == Line::Add).unwrap_or(0);
            m.tour.row_back = m.sel;
            if keys {
                m.sel = osk::START;
            }
            m.tour.typing = Some((NEW, "Mo".into(), keys));
        }
        "tour-setup" | "tour-empty" | "tour-six" => {}
        // F67: Courts' dropdown open (`HST_MENU=tour-doubles-list`: `setup.rs` takes any `tour-doubles-…`, made `tour-list` above)
        "tour-list" => {
            m.sel = m.tour_lines().iter().position(|l| *l == Line::Courts).unwrap_or(0);
            m.listing = m.tour_rule_at(Line::Courts).map(|(now, _)| now);
        }
        "tour-drawn" => {
            m.tour.preview = Some(Cup::draw(e, 7));
            m.sel = 0;
        }
        // B825: the online Who's playing?, the host's and a guest's
        "tour-online" | "tour-online-guest" => m.cup_sample(screen == "tour-online-guest"),
        _ => {
            let mut c = Cup::draw(e, 7);
            // the first round played but its last match, Dad's next
            let played = if screen == "tour-big" { 9 } else { 3 };
            for k in 0..played {
                let Some(at) = c.next() else { break };
                // F38: the ones who played on a character each (faces in the bracket)
                for (s, side) in c.sides(at.0, at.1).into_iter().enumerate() {
                    if let Side::In(x) = side {
                        c.set_played(x, ((5 * x + 3 * k + s) % super::CHARS, 0));
                        c.set_partner(x, ((5 * x + 3 * k + s + 7) % super::CHARS, 1));
                    }
                }
                c.record(at, Score { winner: 0, won: [4, 2], bye: false, games: [4, 2] });
            }
            if screen == "tour-champion" {
                while let Some(at) = c.next() {
                    c.record(at, Score { winner: 1, won: [3, 4], bye: false, games: [3, 4] });
                }
                m.tour.page = Page::Champion;
            } else {
                m.tour.page = Page::Standings;
                m.tour.start_at = Some(crate::bug_record::instant() + COUNT);
            }
            m.tour.cup = Some(c);
            if screen == "tour-ask" {
                m.tour.ask = m.tour.cup.as_ref().and_then(Cup::next);
            }
            if screen == "tour-quit" {
                m.tour.quit = Some(1);
            }
            m.tour.table = screen == "tour-table";
            if screen == "tour-pick" && let Some((at, _)) = m.tour_next() {
                m.screen = Screen::Tournament;
                m.tour_launch(at, false, &mut vec![]);
                if let Some(p) = (0..m.players()).find(|&p| m.seats[p] == Some(Dev::Open)) {
                    m.seats[p] = Some(Dev::Keys);
                }
            }
        }
    }
}

pub(super) fn plugin(app: &mut App) {
    app.insert_non_send(Skipper::default());
    app.add_systems(Startup, load);
    app.add_systems(Update, (typing.before(super::step), skip.after(super::step)));
}

impl Menu {
    /// B866: person `k` of the people list is a lobby person on the host's Who's playing? (their line's first; a typed
    /// partner on it is the host's to edit).
    pub(super) fn cup_guest_person(&self, k: usize) -> bool {
        self.tour.entry.person_line(k).is_some_and(|(i, mate)| !mate && self.cup_guest_line(i))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(f: impl FnOnce(&mut Press)) -> Press {
        let mut p = Press::default();
        f(&mut p);
        p
    }

    /// Tournament (F55: the Clubhouse's tile; the Mode list is Singles and Doubles) → names typed → Draw: the cup drawn,
    /// its Standings up and saved. Back from its names goes home on the Tournament tile.
    #[test]
    fn local_mode_list_to_a_drawn_cup() {
        let (ok, down) = (press(|p| p.ok = true), press(|p| p.down = true));
        let mut m = Menu::default();
        m.step(Dev::Keys, ok);
        assert_eq!(m.screen, Screen::Mode);
        m.step(Dev::Keys, down);
        m.step(Dev::Keys, down);
        assert_eq!(m.sel, 0, "two rows: Singles, Doubles, round again");
        m.tour_open(&mut Vec::new());
        assert_eq!((m.screen, m.tour.page), (Screen::Tournament, Page::Setup));
        m.step(Dev::Keys, press(|p| p.back = true));
        assert_eq!((m.screen, m.sel), (Screen::Main, m.main_at(super::super::home::Row::Tournament)));
        m.tour_open(&mut Vec::new());
        // + Add name, typed on the keyboard, Enter, the next name, an empty Enter ends it
        m.sel = m.tour_lines().iter().position(|l| *l == Line::Add).unwrap();
        m.step(Dev::Keys, ok);
        for name in ["dad", "sam"] {
            name.chars().for_each(|c| typed(&mut m.tour.typing.as_mut().unwrap().1, c));
            m.step(Dev::Keys, ok);
        }
        m.step(Dev::Keys, ok);
        assert!(m.tour.typing.is_none());
        let e = &m.tour.entry;
        // F68: the cup sized to the two of them, no computer players: just a final
        assert_eq!((e.people(), e.computers(), e.size), (2, 0, 2));
        assert_eq!(e.entrants[0].name, "Dad");
        // B859a: the drawn cup shown first (nothing saved yet); Start begins it
        let out = m.step(Dev::Keys, press(|p| p.name = true));
        assert!(m.tour.preview.is_some() && m.tour.cup.is_none() && !out.contains(&Effect::TourSave));
        let out = m.step(Dev::Keys, ok);
        assert!(out.contains(&Effect::TourSave));
        let c = m.tour.cup.as_ref().unwrap();
        assert_eq!((m.tour.page, c.lines.len(), c.entry.people()), (Page::Standings, 2, 2));
        assert!(m.tour.start_at.is_some(), "the first match counts down");
    }

    /// A cup saved before F68: Dad and three computer players.
    fn dad_and_computers() -> Entry {
        use crate::play::tournament::Entrant;
        Entry { entrants: vec![Entrant::person("Dad"), Entrant::computer(), Entrant::computer(), Entrant::computer()], size: 4, rules: Default::default() }
    }

    /// A cup with Dad in it on the Standings (one saved before F68, with computer players), the computer players'
    /// matches before his recorded.
    fn dads_match() -> (Menu, (usize, usize), [usize; 2]) {
        let mut m = Menu::default();
        let mut e = dad_and_computers();
        e.rules.sets = 3;
        e.rules.games = 6;
        m.tour.cup = Some(Cup::draw(e, 42));
        (m.screen, m.tour.page) = (Screen::Tournament, Page::Standings);
        while let Some((at, sides)) = m.tour_next() {
            let c = m.tour.cup.as_ref().unwrap();
            if sides.iter().any(|&x| c.entry.entrants[x].human()) {
                break;
            }
            m.tour_record(at, 0, [1, 0], [[4, 0, 0, 0, 0], [1, 0, 0, 0, 0]], &mut vec![]);
        }
        let (at, sides) = m.tour_next().unwrap();
        (m, at, sides)
    }

    /// F10: Play on the Standings opens the select for the match's two entrants: the person's seat open to any
    /// controller and named on the card, the computer player's ready on a random pick; the person picks, Start plays
    /// it with the cup's rules and names, the characters kept for the cup's pages; its result goes into the cup.
    #[test]
    fn a_match_starts_after_its_person_picks() {
        let (mut m, at, sides) = dads_match();
        let dad = sides.iter().position(|&x| m.tour.cup.as_ref().unwrap().entry.entrants[x].human()).unwrap();
        let out = m.step(Dev::Keys, press(|p| p.ok = true));
        assert!(!out.contains(&Effect::Launch));
        assert_eq!((m.screen, m.tour.pick, m.doubles), (Screen::Chars, Some(at), false));
        assert_eq!(m.seats[dad], Some(Dev::Open));
        // F90: the computer player's card waits on its random pick, named as the computer
        assert_eq!((m.seats[1 - dad], m.players[1 - dad].ready), (None, false), "the computer player's random pick");
        assert_eq!((m.player_name(dad), m.player_name(1 - dad)), (Some("Dad".into()), Some("Computer".into())));
        // a pad's ✕ takes Dad's seat
        let pad = Entity::from_raw_u32(7).unwrap();
        m.step(Dev::Pad(pad), press(|p| p.ok = true));
        assert_eq!(m.seats[dad], Some(Dev::Pad(pad)));
        // off Random onto a character, ready; then the computer player's pick (✕ keeps it): the strip, Start
        m.step(Dev::Pad(pad), press(|p| p.right = true));
        m.step(Dev::Pad(pad), press(|p| p.ok = true));
        assert!(m.players[dad].ready);
        assert_eq!((m.screen, m.driven(Dev::Pad(pad))), (Screen::Chars, Some(1 - dad)));
        m.step(Dev::Pad(pad), press(|p| p.ok = true));
        assert!(m.players[1 - dad].ready && !m.doubles);
        assert_eq!(m.screen, Screen::Confirm);
        // the cup's length can't be changed here
        m.sel = 2;
        m.step(Dev::Pad(pad), press(|p| p.ok = true));
        assert!(m.picking.is_none());
        m.sel = 0;
        let out = m.step(Dev::Pad(pad), press(|p| p.ok = true));
        assert!(out.contains(&Effect::Launch) && out.contains(&Effect::TourSave), "{out:?}");
        assert_eq!((m.screen, m.tour.playing, m.tour.pick), (Screen::Playing, Some(at), None));
        let picks = [0, 1].map(|p| (m.players[p].char(), m.players[p].costume));
        let c = m.tour.cup.as_ref().unwrap();
        assert_eq!([c.played[sides[0]], c.played[sides[1]]], picks.map(Some));
        m.tour_seats(&[pad]);
        let a = m.tour_flags(m.args(&[pad]));
        let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].clone();
        assert_eq!(flag("--chars"), format!("{},{}", picks[0].0, picks[1].0));
        assert_eq!((flag("--sets"), flag("--games")), ("2".into(), "6".into()));
        assert_eq!(flag("--names"), if dad == 0 { "Dad," } else { ",Dad" });
        // back from it (the result screen's choice ignored): the result in, the Standings counting down
        m.screen = Screen::Main;
        assert!(m.tour_frame(&mut vec![]));
        assert_eq!((m.screen, m.tour.page, m.tour.playing), (Screen::Tournament, Page::Standings, None));
        m.tour_record(at, dad, [2, 1], [[6, 3, 6, 0, 0], [4, 6, 2, 0, 0]], &mut vec![]);
        let c = m.tour.cup.as_ref().unwrap();
        assert_eq!(c.last, Some(at));
        assert!(m.tour.start_at.is_some());
    }

    /// F10: ○ on the cup's select with nobody seated goes back to the Standings, the match still next.
    #[test]
    fn back_off_the_select() {
        let (mut m, at, sides) = dads_match();
        let dad = sides.iter().position(|&x| m.tour.cup.as_ref().unwrap().entry.entrants[x].human()).unwrap();
        m.step(Dev::Keys, press(|p| p.ok = true));
        assert!(m.players[dad].random, "the person starts on the Random card");
        m.step(Dev::Keys, press(|p| p.ok = true));
        assert_eq!(m.seats[dad], Some(Dev::Keys));
        // ○: off the seat, then off the select
        m.step(Dev::Keys, press(|p| p.back = true));
        assert_eq!((m.seats[dad], m.screen), (Some(Dev::Open), Screen::Chars));
        m.step(Dev::Keys, press(|p| p.back = true));
        assert_eq!((m.screen, m.tour.page, m.tour.pick, m.tour.playing), (Screen::Tournament, Page::Standings, None, None));
        assert_eq!(m.tour_next().map(|n| n.0), Some(at));
    }

    /// B804: the cup's select shows no change-name hint (its entrants are named); a plain select does.
    #[test]
    fn no_name_hint_on_the_cups_select() {
        use super::super::legend::{Act, acts};
        let (mut m, _, _) = dads_match();
        m.step(Dev::Keys, press(|p| p.ok = true));
        m.step(Dev::Keys, press(|p| p.ok = true));
        assert_eq!(m.screen, Screen::Chars);
        assert!(!m.name_hint());
        assert!(!acts(&m, Dev::Keys).iter().any(|(a, _)| *a == Act::Name), "{:?}", acts(&m, Dev::Keys));
        m.tour.pick = None;
        assert!(m.name_hint());
        assert!(acts(&m, Dev::Keys).iter().any(|(a, _)| *a == Act::Name), "a plain select keeps it");
    }

    /// Watch: a match of computer players (a cup saved before F68) starts at once, both sides on random picks.
    #[test]
    fn a_watched_match_starts_at_once() {
        let mut m = Menu::default();
        let mut e = Entry { entrants: vec![crate::play::tournament::Entrant::computer(); 8], size: 8, rules: Default::default() };
        e.rules.cpu = CpuMatches::Watch;
        m.tour.cup = Some(Cup::draw(e, 1));
        (m.screen, m.tour.page) = (Screen::Tournament, Page::Standings);
        let out = m.step(Dev::Keys, press(|p| p.ok = true));
        assert!(out.contains(&Effect::Launch));
        assert_eq!((m.screen, m.seats), (Screen::Playing, [None; 4]));
        assert!(m.players[0].ready && m.players[1].ready);
    }

    /// Two computer players' match on Skip (a cup saved before F68): played out, never launched.
    #[test]
    fn a_computer_match_on_skip_is_not_launched() {
        let mut m = Menu::default();
        let mut e = Entry { entrants: vec![crate::play::tournament::Entrant::computer(); 8], size: 8, rules: Default::default() };
        e.rules.cpu = CpuMatches::Skip;
        m.tour.cup = Some(Cup::draw(e, 1));
        (m.screen, m.tour.page) = (Screen::Tournament, Page::Standings);
        let out = m.step(Dev::Keys, press(|p| p.ok = true));
        assert!(!out.contains(&Effect::Launch));
        assert!(m.tour.skipping.is_some() && m.screen == Screen::Tournament);
    }

    /// F38: Tab puts the standings table over the bracket and takes it away again; Back with it up only closes it.
    #[test]
    fn tab_shows_the_standings_table() {
        let (mut m, _, _) = dads_match();
        m.step(Dev::Keys, press(|p| p.page = true));
        assert!(m.tour.table);
        assert!(m.tour_legend().iter().any(|l| l.1 == "Bracket"));
        m.step(Dev::Keys, press(|p| p.page = true));
        assert!(!m.tour.table);
        m.step(Dev::Keys, press(|p| p.page = true));
        m.step(Dev::Keys, press(|p| p.ok = true));
        assert_eq!((m.tour.pick, m.tour.table), (None, true), "no Play from under the table");
        m.step(Dev::Keys, press(|p| p.back = true));
        assert_eq!((m.screen, m.tour.page, m.tour.table), (Screen::Tournament, Page::Standings, false));
        m.step(Dev::Keys, press(|p| p.back = true));
        assert_eq!((m.screen, m.tour.quit), (Screen::Tournament, Some(0)), "Back asks first (F60)");
        m.step(Dev::Keys, press(|p| p.ok = true));
        assert_eq!(m.screen, Screen::Main);
    }

    /// F60: Save & quit on the Standings opens the quit pop-up; Cancel goes back, Save and Quit keeps the saved cup,
    /// Quit without Saving deletes it (Continue no longer lists it).
    #[test]
    fn quit_without_saving_removes_the_saved_cup() {
        let back = press(|p| p.back = true);
        let (mut m, _, _) = dads_match();
        save(&m);
        assert!(saved_cup().is_some());
        // Back: the pop-up, the count waiting under it; Back again (Cancel) puts it away, the count going again
        m.tour.start_at = Some(Instant::now());
        m.step(Dev::Keys, back);
        assert_eq!(m.tour.quit, Some(0));
        assert!(!m.tour_frame(&mut vec![]) && m.tour.pick.is_none(), "no match starts under the pop-up");
        assert!(m.tour_legend().iter().any(|l| l.1 == "Cancel"));
        m.step(Dev::Keys, back);
        assert_eq!((m.screen, m.tour.quit), (Screen::Tournament, None));
        assert!(m.tour.start_at.is_some_and(|t| t > Instant::now()), "the count starts again");
        // Save and Quit: home, the cup kept
        m.step(Dev::Keys, back);
        let out = m.step(Dev::Keys, press(|p| p.ok = true));
        assert!(!out.contains(&Effect::TourSave));
        assert!(m.screen == Screen::Main && m.tour.cup.is_some() && saved_cup().is_some());
        // Quit without Saving: home, the cup and its save gone
        (m.screen, m.tour.page) = (Screen::Tournament, Page::Standings);
        m.step(Dev::Keys, back);
        m.step(Dev::Keys, press(|p| p.down = true));
        let out = m.step(Dev::Keys, press(|p| p.ok = true));
        assert!(out.contains(&Effect::TourSave), "{out:?}");
        save(&m);
        assert!(m.screen == Screen::Main && m.tour.cup.is_none());
        assert!(saved_cup().is_none() && save_game::cup::read().is_none() && resume_line().is_none());
    }

    /// The final's result shows on the Standings too; Enter (or the count) then opens the champion's page.
    #[test]
    fn the_final_goes_through_the_standings() {
        let mut m = Menu::default();
        m.tour.cup = Some(Cup::draw(dad_and_computers(), 3));
        (m.screen, m.tour.page) = (Screen::Tournament, Page::Standings);
        while let Some((at, _)) = m.tour_next() {
            m.tour_record(at, 0, [1, 0], [[4, 0, 0, 0, 0], [2, 0, 0, 0, 0]], &mut vec![]);
            assert_eq!(m.tour.page, Page::Standings);
        }
        m.step(Dev::Keys, press(|p| p.ok = true));
        assert_eq!(m.tour.page, Page::Champion);
    }

    /// Typed names keep the font's characters, never a comma (the match's names flag splits on it).
    #[test]
    fn names_are_cleaned() {
        assert_eq!(clean("  Ann, Lee  "), "Ann Lee");
        assert_eq!(clean("abcdefghijklmnop"), "abcdefghijkl");
    }
}
