//! F13: Challenge mode's screens (R15 spec, sections 2, 8 and 10; ours, menus aren't 1:1). A row of its own on the
//! main menu opens the match list: one class at a time (tabs for the classes reached), each match with its number,
//! its computer players and whether it is new, cleared or still locked; beside it the highlighted match's conditions
//! (format, sets and games, court, umpire, rules, opponents, reward) and its help line from the disc. ✕ on a playable
//! match opens the character pick (the match's grade limit and the costumes owned), Start launches it
//! (`challenge_match`), and back from the match the result page shows the win or loss, the class-up or "n more wins"
//! message and what was unlocked. Run flow as Gauntlet's: `challenge_frame` takes the result after the match, the
//! progress is one save (`challenge::save`).

use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use hst_data::challenge::{Item, Match};

use super::challenge_match::{Pick, challenge_rules};
use super::home::{self, MUTED, OFF, ON, PAPER, fit_text, para};
use super::look;
use super::{Anchor, CHAR_NAMES, CHARS, Draw, Effect, GOLD, INK, Menu, Press, RANK_NAMES, Screen, Tex, WHITE, Who, dice, face_frame, pointer};
use crate::play::challenge::{self, Outcome, Progress, Setup, State, grade_allows};
use crate::play::save_game;
use crate::play::tournament::Dice;

mod next;
#[cfg(test)]
mod team_next_tests;
#[cfg(test)]
mod next_time_tests;
#[cfg(test)]
mod team_next_time_tests;

/// The class the ladder ends on (its matches only unlock costumes).
const LAST_CLASS: u8 = 6;
/// The menu's message list: each match's help line is this message plus the match's number.
const HELP_MSG: usize = 198;

/// The disc's match table, read with the menu's text (`read_text`).
static TABLE: Mutex<Option<Arc<Vec<Match>>>> = Mutex::new(None);

pub(super) fn set_table(t: Vec<Match>) {
    *TABLE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(t));
}

pub(super) fn table() -> Arc<Vec<Match>> {
    TABLE.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}

/// The progress as last written (the main menu's card reads it every frame).
static SAVED: Mutex<Option<Progress>> = Mutex::new(None);

/// The kept progress: as last written, else read from the save (a new profile when there's none).
pub(super) fn saved(t: &[Match]) -> Progress {
    let mut s = SAVED.lock().unwrap_or_else(|e| e.into_inner());
    s.get_or_insert_with(|| challenge::load(t)).clone()
}

/// F114: the progress read again from the save (the cloud save wrote a newer copy); a challenge screen that's up
/// shows it.
pub(super) fn reread(m: &mut Menu) {
    *SAVED.lock().unwrap_or_else(|e| e.into_inner()) = None;
    if m.challenge.progress.is_some() {
        m.challenge.progress = Some(saved(&table()));
    }
}

/// `Effect::ChallengeSave`: the progress written.
pub(super) fn save(m: &Menu) {
    let Some(p) = m.challenge.progress.as_ref() else { return };
    challenge::save(p);
    *SAVED.lock().unwrap_or_else(|e| e.into_inner()) = Some(p.clone());
}

/// A class's name: "Class 1".."Class 6", the last "Special Class".
pub(super) fn class_name(rank: u8) -> String {
    if rank >= LAST_CLASS { "Special Class".into() } else { format!("Class {}", rank + 1) }
}

/// A tier's name ("Tennis Lv 5" .. "Tennis Superstar").
fn tier_name(tier: u8) -> &'static str {
    RANK_NAMES.get(tier as usize).copied().unwrap_or(RANK_NAMES[0])
}

/// The main menu card's facts: the class reached, the matches cleared, the tier.
pub(super) fn card() -> Vec<(&'static str, String)> {
    let t = table();
    let p = saved(&t);
    let cleared = p.states.iter().filter(|s| **s == State::Cleared).count();
    vec![("Class", class_name(p.rank)), ("Cleared", format!("{cleared} of {}", p.states.len())), ("Tier", tier_name(p.tier).trim_start_matches("Tennis ").to_string())]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Page {
    /// The match list and the highlighted match's conditions.
    #[default]
    List,
    /// The character pick for the chosen match.
    Pick,
    /// F24b: a Special Class card's Singles / Doubles choice.
    Choice,
    /// Back from a match: what it changed.
    Result,
}

/// A match played to its end, for the result page.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Done {
    pub id: usize,
    pub won: bool,
    /// Each set's games, yours first.
    pub sets: Vec<[i32; 2]>,
    /// What a win changed (empty on a loss).
    pub outcome: Outcome,
    /// The match's losses after it, and whether it counts them (the last class's don't).
    pub losses: u8,
    pub counts_losses: bool,
    /// F34: a team-up guest's match left its own save alone (a loss, or a match not open there yet).
    pub uncounted: bool,
    /// F142: a counted loss Make it easier would change: the page asks Next time (Make it easier / Keep it as set)
    /// before its usual buttons.
    pub ask: bool,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Challenge {
    pub page: Page,
    pub table: Arc<Vec<Match>>,
    /// Read when the list opens; written by `Effect::ChallengeSave`.
    pub progress: Option<Progress>,
    /// The class shown and the highlighted match (its number).
    pub class: u8,
    pub at: usize,
    /// Matches opened since the list was last shown (marked new).
    pub fresh: Vec<usize>,
    /// Your character pick and, in doubles, your partner's.
    pub you: Pick,
    pub partner: Pick,
    /// B794: each pick's hand swap (Select on the roster: you, the partner), and whether a partner was ever picked
    /// (else the partner's card starts on the Random card).
    pub swaps: [bool; 2],
    pub partner_picked: bool,
    /// The match out on court and what its start recorded.
    pub setup: Option<Setup>,
    pub playing: bool,
    pub done: Option<Done>,
    /// F34: the pages serve an online team-up lobby (its doubles matches only); `guest`: this machine isn't its host
    /// (only a win on a match already open here counts).
    pub team: bool,
    pub guest: bool,
    /// F27: the team-up lobby was opened to online from these pages: the host's own progress, its singles matches too
    /// (played as doubles), a guest's save left alone.
    pub own: bool,
    /// F142: the end-of-match menu's pick held while the result page asks Next time, done once it is answered.
    pub after_ask: Option<crate::play::match_stats::next::Next>,
}

impl Challenge {
    fn prog(&self) -> Option<&Progress> {
        self.progress.as_ref()
    }

    /// The matches of class `class`, by number.
    fn matches(&self, class: u8) -> Vec<usize> {
        self.table.iter().filter(|m| m.rank == class).map(|m| m.id as usize).collect()
    }

    /// The classes the tabs open: up to the class reached.
    fn top_class(&self) -> u8 {
        self.prog().map_or(0, |p| p.rank.min(LAST_CLASS))
    }

    /// Whether match `id` can be played now.
    pub(super) fn playable(&self, id: usize) -> bool {
        self.prog().is_some_and(|p| p.playable(id)) && (!self.team || self.own || self.table.get(id).is_some_and(|t| t.doubles))
    }

    /// The grade limit match `id` is played under now (none once it has been lost).
    fn grade(&self, id: usize) -> Option<u8> {
        let p = self.prog()?;
        self.table.get(id)?.grade.filter(|_| p.help_level(id) == 0)
    }

    /// The characters you can pick for match `id`: owned and inside its grade limit.
    fn characters(&self, id: usize) -> Vec<usize> {
        let Some(p) = self.prog() else { return vec![] };
        let g = self.grade(id);
        (0..CHARS).filter(|&c| p.owns_character(c as u8) && grade_allows(g, c as u8)).collect()
    }

    /// Character `ch`'s costumes owned, in the select's order.
    fn costumes(&self, ch: usize) -> Vec<usize> {
        self.prog().map(|p| p.costumes(ch as u8).into_iter().map(usize::from).collect()).unwrap_or_default()
    }

    /// The picks made valid for match `id`: a character it allows and a costume owned (the partner another character
    /// where there is one).
    pub(super) fn fit_picks(&mut self, id: usize) {
        let chars = self.characters(id);
        let Some(&first) = chars.first() else { return };
        if !chars.contains(&self.you.0) {
            self.you = (first, 0);
        }
        if !chars.contains(&self.partner.0) || self.partner.0 == self.you.0 && chars.len() > 1 {
            self.partner = (chars.iter().copied().find(|&c| c != self.you.0).unwrap_or(first), 0);
        }
        self.fit_costumes();
    }

    /// Each pick's costume kept if its character owns it, else the last the select lists (costume 3, owned with the
    /// character).
    fn fit_costumes(&mut self) {
        for k in 0..2 {
            let p = if k == 0 { self.you } else { self.partner };
            let own = self.prog().map(|g| g.costumes(p.0 as u8)).unwrap_or_default();
            if !own.contains(&(p.1 as u8)) {
                let fixed = (p.0, own.last().map_or(0, |&c| c as usize));
                if k == 0 { self.you = fixed } else { self.partner = fixed }
            }
        }
    }

    /// F22: whether character `ch` may play the highlighted match (owned, inside its grade limit).
    pub(super) fn allowed(&self, ch: usize) -> bool {
        self.characters(self.at).contains(&ch)
    }

    /// F22: character `ch`'s costumes this save owns, in the select's order.
    pub(super) fn owned_costumes(&self, ch: usize) -> Vec<usize> {
        self.costumes(ch)
    }

    /// F22: the roster's title for the highlighted match ("Challenge No. 7 vs Cody").
    pub(super) fn title(&self) -> String {
        self.table.get(self.at).map_or("Challenge".into(), |t| format!("Challenge No. {} vs {}", self.at + 1, opponents(t)))
    }

    /// F22: the roster strip's cells for the highlighted match.
    pub(super) fn strip_rows(&self, m: &Menu, text: &super::Text) -> Vec<(&'static str, String)> {
        let Some(t) = self.table.get(self.at) else { return vec![] };
        let Some(p) = self.prog() else { return vec![] };
        let court = t.court.map_or("Random Court".to_string(), |k| m.court_short(text, k as usize));
        let umpire = match t.reward {
            Some(Item::Umpire(u)) if !p.owns(Item::Umpire(u)) => m.umpire_name(text, u as usize),
            _ => "Random".into(),
        };
        let reward = match t.reward {
            Some(i) if p.owns(i) => format!("{} (yours)", item_words(m, text, i)),
            Some(i) => item_words(m, text, i),
            None => "None".into(),
        };
        vec![
            ("FORMAT", format!("{} - {}", if t.doubles || m.co_op() { "Doubles" } else { "Singles" }, class_name(t.rank))),
            ("LENGTH", length(t)),
            ("COURT", court),
            ("UMPIRE", umpire),
            ("RULES", rules(t, p.help_level(self.at) > 0).join(", ")),
            ("REWARD", reward),
        ]
    }

    /// The pick page's rows: Character, Costume, (Partner, Partner's costume,) Start.
    fn pick_rows(&self) -> usize {
        if self.table.get(self.at).is_some_and(|m| m.doubles) { 5 } else { 3 }
    }
}

impl Menu {
    /// The main menu's Challenge: the match list on the class reached, the progress read and refreshed (matches that
    /// opened since are marked new).
    pub(super) fn challenge_open(&mut self, out: &mut Vec<Effect>) {
        let c = &mut self.challenge;
        if c.table.is_empty() {
            c.table = table();
        }
        if c.progress.is_none() {
            c.progress = Some(saved(&c.table));
        }
        c.class = c.top_class();
        c.page = Page::List;
        self.challenge_show_list(out);
        // the first match of the class not cleared yet
        let c = &mut self.challenge;
        let ids = c.matches(c.class);
        c.at = ids.iter().copied().find(|&i| c.playable(i) && c.prog().is_some_and(|p| p.states[i] != State::Cleared)).or(ids.first().copied()).unwrap_or(0);
        c.at = c.list_row_of(c.at);
        self.go(Screen::Challenge, out);
        self.sel = self.challenge_row();
    }

    /// The list shown: the playable matches refreshed, new ones marked.
    fn challenge_show_list(&mut self, out: &mut Vec<Effect>) {
        let c = &mut self.challenge;
        c.page = Page::List;
        let t = c.table.clone();
        if let Some(p) = c.progress.as_mut() {
            let fresh = p.refresh(&t, true);
            c.fresh.extend(fresh);
            out.push(Effect::ChallengeSave);
        }
    }

    /// The highlighted match's place in its class's list.
    pub(super) fn challenge_row(&self) -> usize {
        let c = &self.challenge;
        let at = c.list_row_of(c.at);
        c.rows(c.class).iter().position(|&i| i == at).unwrap_or(0)
    }

    fn challenge_home(&mut self, out: &mut Vec<Effect>) {
        self.challenge.fresh.clear();
        (self.screen, self.sel) = (Screen::Main, self.main_at(home::Row::Challenge));
        out.push(Effect::Sound(1));
    }

    pub(super) fn challenge_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        // B837: a team-up host's Next Match after a win: the team's next match
        let c = &self.challenge;
        if c.team && !c.guest && c.page == Page::Result && k.ok && self.sel == 0
            && let Some(id) = c.done.as_ref().filter(|d| d.won).map(|d| d.id)
        {
            self.challenge.at = self.challenge_next_id(id);
        }
        // F34: a team-up lobby's pages: the host's ✕ starts the match for the whole team
        if self.challenge.team && self.team_challenge_step(k, out) {
            return;
        }
        match self.challenge.page {
            Page::List => self.challenge_list_step(k, out),
            Page::Pick => self.challenge_pick_step(k, out),
            Page::Choice => self.challenge_choice_step(k, out),
            Page::Result if self.challenge.done.as_ref().is_some_and(|d| d.ask) => self.challenge_next_time_step(k, out),
            Page::Result => {
                super::step_rows(Press { up: k.up || k.left, down: k.down || k.right, ..default() }, 2, &mut self.sel, out);
                if k.back || k.ok && self.sel == 1 {
                    self.challenge.done = None;
                    self.challenge_show_list(out);
                    self.sel = self.challenge_row();
                    out.push(Effect::Sound(if k.ok { 2 } else { 1 }));
                } else if k.ok {
                    // B837: Next Match after a win, Try Again after a loss: B865: the roster for it
                    self.challenge_go_on(out);
                }
            }
        }
    }

    fn challenge_list_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        if k.back {
            return self.challenge_home(out);
        }
        // F27: △ Open to online: a buddy who joins is your partner
        if k.card && !self.challenge.team {
            return self.open_to_online(crate::net::TEAM_CHALLENGE, out);
        }
        // M201: □ Friends here on or off (every match doubles, player 2 your partner)
        if k.page && !self.challenge.team {
            return self.challenge_friends_flip(out);
        }
        let c = &mut self.challenge;
        if k.left || k.right {
            let top = c.top_class();
            let to = if k.left { c.class.checked_sub(1).unwrap_or(top) } else if c.class >= top { 0 } else { c.class + 1 };
            if to != c.class {
                c.class = to;
                c.at = c.matches(to).first().copied().unwrap_or(0);
                out.push(Effect::Sound(0));
            }
            self.sel = self.challenge_row();
            return;
        }
        let ids = c.rows(c.class);
        if ids.is_empty() {
            return;
        }
        self.sel = self.sel.min(ids.len() - 1);
        super::step_rows(k, ids.len(), &mut self.sel, out);
        let c = &mut self.challenge;
        c.at = ids[self.sel];
        // F24b: a Special Class card opens its Singles / Doubles choice
        if k.ok && self.challenge_card_open(out) {
            return;
        }
        let c = &mut self.challenge;
        if k.ok && c.team {
            self.team_challenge_pick(out);
        } else if k.ok {
            if c.playable(c.at) {
                c.fit_picks(c.at);
                // F22: the picks on the normal roster, the conditions in its strip
                self.contest_challenge(out);
            } else {
                out.push(Effect::Sound(1));
            }
        }
    }

    fn challenge_pick_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        let n = self.challenge.pick_rows();
        super::step_rows(k, n, &mut self.sel, out);
        if k.back {
            self.challenge.page = Page::List;
            self.sel = self.challenge_row();
            return out.push(Effect::Sound(1));
        }
        let step: i64 = if k.left { -1 } else if k.right || k.ok && self.sel + 1 < n { 1 } else { 0 };
        if step == 0 {
            if k.ok {
                self.challenge_start(out);
            }
            return;
        }
        if self.sel + 1 == n {
            return;
        }
        let c = &mut self.challenge;
        let turn = |list: &[usize], v: usize| -> usize {
            let at = list.iter().position(|&x| x == v).unwrap_or(0) as i64;
            list.get((at + step).rem_euclid(list.len().max(1) as i64) as usize).copied().unwrap_or(v)
        };
        let chars = c.characters(c.at);
        match self.sel {
            0 => c.you.0 = turn(&chars, c.you.0),
            1 => c.you.1 = turn(&c.costumes(c.you.0), c.you.1),
            2 => c.partner.0 = turn(&chars, c.partner.0),
            _ => c.partner.1 = turn(&c.costumes(c.partner.0), c.partner.1),
        }
        // a new character keeps its costume if owned, else takes one it owns
        c.fit_costumes();
        out.push(Effect::Sound(0));
    }

    /// The highlighted match launched with the picks: its setup built (the court and umpire drawn from Challenge's
    /// bags), the progress written (the draws mark the bags).
    fn challenge_start(&mut self, out: &mut Vec<Effect>) {
        let c = &mut self.challenge;
        let (id, t) = (c.at, c.table.clone());
        if !c.playable(id) {
            return out.push(Effect::Sound(1));
        }
        c.fit_picks(id);
        let Some(p) = c.progress.as_mut() else { return };
        let mut d = Dice::new(dice());
        let mut s = p.setup(&t, id, |n| d.below(n));
        // F54: Friends here: a singles match played as doubles, player 2 your partner
        let co_op = self.co_op();
        if co_op {
            super::online::as_doubles(&mut s);
        }
        let c = &mut self.challenge;
        let (you, partner) = (clear_of(c.you, &s, &c.costumes(c.you.0)), clear_of(c.partner, &s, &c.costumes(c.partner.0)));
        (c.setup, c.playing, c.done) = (Some(s.clone()), true, None);
        let swaps = c.swaps;
        self.challenge_launch(&s, you, partner, out);
        // B794: the hands picked on the roster (the partner's in doubles)
        self.players[0].swap = swaps[0];
        if s.doubles {
            self.players[1].swap = swaps[1];
        }
        if co_op {
            self.seats[1] = self.co_op_mate();
        }
        out.push(Effect::ChallengeSave);
    }

    pub(super) fn challenge_start_picked(&mut self, out: &mut Vec<Effect>) {
        self.challenge_start(out);
    }

    pub(super) fn challenge_back_to_list(&mut self) {
        // F24b: back to the card's choice page when the match was picked there
        if self.challenge_card_back() {
            return;
        }
        self.challenge.page = Page::List;
        self.sel = self.challenge_row();
    }

    /// At the launch: a Challenge match starts with no earlier result waiting and its own rules flags.
    pub(super) fn challenge_flags(&self, a: Vec<String>) -> Vec<String> {
        // B837: an offline Challenge match ends on Next Match / Try Again and Return to the Menu (a team-up's online
        // match has its own, B849: `team_kept`)
        crate::play::match_stats::next::set_challenge(self.challenge.setup.is_some() && self.challenge.playing && !self.challenge.team);
        crate::play::match_stats::next::set_team_challenge(None);
        match (&self.challenge.setup, self.challenge.playing) {
            (Some(s), true) => {
                save_game::clear_result();
                challenge_rules(a, s)
            }
            _ => a,
        }
    }

    /// At the launch, before the loading screen is built: a Challenge match's loading hint picked for it (doubles, the
    /// third-loss flag, the class), and the third-loss flag lowered once its "don't give up" hint is the one shown.
    pub(super) fn challenge_hint(&mut self, iso: &str) {
        let c = &mut self.challenge;
        let (Some(s), true) = (&c.setup, c.playing) else { return };
        let Some(p) = c.progress.as_mut() else { return };
        let mode = crate::loading::HintMode::Challenge { doubles: s.doubles, third_loss: p.give_up_hint, rank: p.rank };
        if crate::loading::choose(iso, mode) == crate::loading::DONT_GIVE_UP && p.give_up_hint {
            p.give_up_hint = false;
            challenge::save(p);
            *SAVED.lock().unwrap_or_else(|e| e.into_inner()) = Some(p.clone());
        }
    }

    /// Every frame (`after_result`): back from a Challenge match, its result taken: a win or a loss counted and the
    /// result page; a match left before its end counts nothing (back to the list). `true`: it was a Challenge match.
    pub(super) fn challenge_frame(&mut self, out: &mut Vec<Effect>) -> bool {
        self.challenge_follow_row();
        if !self.challenge.playing || matches!(self.screen, Screen::Playing | Screen::Challenge) {
            return false;
        }
        self.challenge.playing = false;
        crate::play::match_stats::next::set_challenge(false);
        crate::play::match_stats::next::set_team_challenge(None);
        let pick = crate::play::match_stats::next::take();
        let result = save_game::take_result();
        // F24: your side's Match Rating kept as the match's best
        if let (Some(id), Some(r)) = (self.challenge.setup.as_ref().map(|s| s.entry.id), result.and_then(|r| r.rating))
            && let Some(p) = self.challenge.progress.as_mut()
        {
            p.note_rating(id, r[0]);
        }
        let r = result.map(|r| {
            let played = (r.sets[0] + r.sets[1]).clamp(1, 5) as usize;
            (r.winner, (0..played).map(|i| [r.games[0][i], r.games[1][i]]).collect())
        });
        self.challenge_record(r, out);
        // F142: a loss that asks Next time does the pick once it is answered
        if self.challenge.done.as_ref().is_some_and(|d| d.ask) {
            self.challenge.after_ask = pick;
            return true;
        }
        // B837: the end-of-match menu's Next Match, Try Again or Return to the Menu
        self.challenge_after_menu(pick, out);
        true
    }

    /// F142: the loss screen's Next time: Make it easier (row 0) or Keep it as set (row 1, where the hand starts),
    /// saved for the match; then the page's usual buttons, or the end-of-match menu's pick held for it. Back leaves
    /// the match's choice as it was: the held pick done, else the list.
    fn challenge_next_time_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        super::step_rows(Press { up: k.up || k.left, down: k.down || k.right, ..default() }, 2, &mut self.sel, out);
        let c = &mut self.challenge;
        if k.back && let Some(pick) = c.after_ask.take() {
            if let Some(d) = c.done.as_mut() {
                d.ask = false;
            }
            self.challenge_after_menu(Some(pick), out);
            return;
        }
        if k.back {
            c.done = None;
            self.challenge_show_list(out);
            self.sel = self.challenge_row();
            out.push(Effect::Sound(1));
            return;
        }
        if !k.ok {
            return;
        }
        let (Some(d), Some(p)) = (c.done.as_mut(), c.progress.as_mut()) else { return };
        p.choose_kept(d.id, self.sel == 1);
        d.ask = false;
        self.sel = 0;
        out.extend([Effect::Sound(2), Effect::ChallengeSave]);
        if let Some(pick) = self.challenge.after_ask.take() {
            self.challenge_after_menu(Some(pick), out);
        }
    }

    /// B814: the list page's highlighted match (its conditions panel, its 3D card) follows the highlighted row, whatever
    /// moved it: a pointer's hover moves the row only. A team-up guest's comes from the host.
    pub(super) fn challenge_follow_row(&mut self) {
        let c = &self.challenge;
        if self.screen != Screen::Challenge || c.page != Page::List || c.guest {
            return;
        }
        if let Some(&id) = c.rows(c.class).get(self.sel)
            && id != c.at
        {
            self.challenge.at = id;
        }
    }

    /// The Challenge match ended: `r` its winning side (0: yours) and each set's games, or `None` (left unfinished).
    pub(super) fn challenge_record(&mut self, r: Option<(usize, Vec<[i32; 2]>)>, out: &mut Vec<Effect>) {
        self.screen = Screen::Challenge;
        let c = &mut self.challenge;
        let (Some(s), Some((winner, sets))) = (c.setup.take(), r) else {
            self.challenge_show_list(out);
            self.sel = self.challenge_row();
            return;
        };
        let Some(p) = c.progress.as_mut() else { return };
        let e = s.entry;
        let won = winner == 0;
        // F34: a team-up guest's save takes only a win on a match already open on it
        // F27: opened to online, the progress is the host's alone
        let uncounted = c.team && c.guest && (c.own || !(won && p.playable(e.id)));
        let outcome = if uncounted {
            Outcome::default()
        } else if won {
            p.win(&e)
        } else {
            p.lose(&e);
            Outcome::default()
        };
        p.refresh(&c.table, false);
        // F142: a counted loss that Make it easier would change asks Next time, on Keep it as set; F143: a team-up's
        // host too (its own save sets the team's next try), never a guest
        let ask = !uncounted && !won && !(c.team && c.guest) && c.table.get(e.id).is_some_and(|t| p.could_ease(t, e.id));
        c.done = Some(Done { id: e.id, won, sets, outcome, losses: p.losses[e.id], counts_losses: e.rank < LAST_CLASS, uncounted, ask });
        if let Some(Done { outcome: Outcome { rank_up: Some(r), .. }, .. }) = c.done {
            c.class = r.min(LAST_CLASS);
        }
        c.after_ask = None;
        (c.page, self.sel) = (Page::Result, ask as usize);
        out.extend([Effect::Sound(2), Effect::ChallengeSave]);
    }

    pub(super) fn challenge_legend(&self) -> Vec<(super::legend::Act, &'static str)> {
        use super::legend::Act as L;
        match self.challenge.page {
            Page::List if self.challenge.team => vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Back")],
            Page::List => {
                let mut v = vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Card, super::online::OPEN_TO_ONLINE)];
                // M201: □ Friends here / Just me
                v.extend(self.challenge_friends_word().map(|w| (L::Page, w)));
                v.push((L::Back, "Back"));
                v
            }
            Page::Pick if self.sel + 1 < self.challenge.pick_rows() => vec![(L::UpDown, "Move"), (L::LeftRight, "Change"), (L::Back, "Match list")],
            Page::Pick => vec![(L::UpDown, "Move"), (L::Ok, "Start"), (L::Back, "Match list")],
            Page::Choice => vec![(L::UpDown, "Move"), (L::Ok, "Choose"), (L::Back, "Match list")],
            Page::Result => vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Match list")],
        }
    }
}

/// F54: match `t` as a Friends here co-op shows it on the select: a singles match's computer player twice, the second
/// in its next costume (as the launch's `as_doubles` plays it).
pub(super) fn co_op_match(mut t: Match) -> Match {
    if t.doubles {
        return t;
    }
    let Some(&first) = t.opponents.first() else { return t };
    t.doubles = true;
    let costume = first.costume.map_or(1, |c| (usize::from(c) + 1) % super::COSTUMES) as u8;
    t.opponents.push(hst_data::challenge::Opponent { costume: Some(costume), ..first });
    t
}

/// A pick moved off a computer player's own character and costume (the next costume owned that clashes with none).
fn clear_of(p: Pick, s: &Setup, own: &[usize]) -> Pick {
    let clash = |k: usize| s.cpus.iter().any(|c| c.character as usize == p.0 && c.costume == Some(k as u8));
    if !clash(p.1) {
        return p;
    }
    own.iter().copied().find(|&k| !clash(k)).map_or(p, |k| (p.0, k))
}

/// The faces Challenge's pages show: the highlighted match's computer players, and your side's picks.
pub(super) fn faces(m: &Menu) -> Vec<Who> {
    let c = &m.challenge;
    let mut v: Vec<usize> = Vec::new();
    if let Some(t) = c.table.get(c.at)
        && c.playable(c.at)
    {
        v.extend(t.opponents.iter().map(|o| o.character() as usize));
    }
    // F24b: the card's character on its choice page
    if let Some((_, card)) = c.card_of(c.at) {
        v.push(card.character);
    }
    if c.page == Page::Pick {
        v.push(c.you.0);
        if c.pick_rows() == 5 {
            v.push(c.partner.0);
        }
    }
    v.into_iter().map(Who::Disc).collect()
}

/// What an item is, in words: "New character: Jun", "Jun: a new costume".
fn item_words(m: &Menu, text: &super::Text, i: Item) -> String {
    let name = |c: u8| CHAR_NAMES.get(c as usize).copied().unwrap_or("?");
    match i {
        Item::Character(c) => format!("New character: {}", name(c)),
        Item::Costumes5To8(c) => format!("{}: four new costumes", name(c)),
        Item::Costume4(c) | Item::Costume9(c) => format!("{}: a new costume", name(c)),
        Item::Umpire(u) => format!("New umpire: {}", m.umpire_name(text, u as usize)),
        Item::Court(k) => format!("New court: {}", m.court_short(text, k as usize)),
    }
}

/// The match's rules in words ("None" when it has none), as it is played now (a lost match's are lifted).
fn rules(t: &Match, lifted: bool) -> Vec<String> {
    let mut v = Vec::new();
    if !lifted {
        v.extend(t.grade.map(|g| ["Beginners only", "Up to intermediate", "Experts only"].get(g as usize).copied().unwrap_or("Experts only").to_string()));
        v.extend(t.handicap.map(|h| format!("Handicap x{}", h + 1)));
        if t.fixed_camera {
            v.push("Camera stays on your side".into());
        }
        if t.markers_off {
            v.push("Shot markers off".into());
        }
    }
    if v.is_empty() {
        v.push("None".into());
    }
    v
}

/// "1 set, 4 games" / "3 sets, 6 games".
fn length(t: &Match) -> String {
    format!("{} set{}, {} games", t.sets, if t.sets == 1 { "" } else { "s" }, t.games)
}

/// The computer players' names: "Jun" / "Lola & Kent".
fn opponents(t: &Match) -> String {
    t.opponents.iter().map(|o| CHAR_NAMES.get(o.character() as usize).copied().unwrap_or("?")).collect::<Vec<_>>().join(" & ")
}

/// Why a locked match is locked: the class it needs, or the matches to clear first.
fn locked_why(c: &Challenge, t: &Match) -> String {
    if c.team && !c.own && !t.doubles {
        return "Play it on your own".into();
    }
    if c.prog().is_some_and(|p| t.rank > p.rank) {
        return format!("Reach {} first", class_name(t.rank));
    }
    let waits = if t.wins_needed == 0 { &t.needs[..1] } else { &t.needs[..] };
    let open: Vec<String> = waits.iter().flatten().filter(|&&n| c.prog().is_some_and(|p| p.states[n as usize] != State::Cleared)).map(|n| format!("No. {}", n + 1)).collect();
    if open.is_empty() { "Locked".into() } else { format!("Clear {} first", open.join(" and ")) }
}

/// The class's progress line: "3 of 4 wins to class up" / "Class cleared".
fn class_line(c: &Challenge, class: u8) -> String {
    let Some(p) = c.prog() else { return String::new() };
    let ids = c.matches(class);
    let cleared = ids.iter().filter(|&&i| p.states[i] == State::Cleared).count();
    let need = ids.first().and_then(|&i| c.table.get(i)).map_or(0, |t| t.wins_needed as usize);
    if need == 0 {
        format!("{cleared} of {} cleared", ids.len())
    } else if p.rank > class {
        format!("Class cleared - {cleared} of {} won", ids.len())
    } else {
        format!("{cleared} of {need} wins to class up")
    }
}

/// `HST_MENU=challenge-…` shots: `-list` (Class 2 reached, a few cleared, one lost twice), `-pick`, `-win` (a class
/// up and an unlock), `-loss`.
pub(super) fn sample(m: &mut Menu, screen: &str) {
    let t = table();
    if t.is_empty() {
        return;
    }
    // F24b: the Special Class's cards and a card's choice page
    if screen == "challenge-special" || screen == "challenge-choice" {
        return super::challenge_cards::sample(m, screen);
    }
    let mut p = Progress::new(&t);
    for id in [0, 1, 2, 3, 4, 5] {
        if let Some(i) = t.get(id) {
            let e = p.entry(&t, i.id as usize);
            p.win(&e);
            p.refresh(&t, false);
        }
    }
    p.tier = 3;
    let c = &mut m.challenge;
    (c.table, c.progress) = (t.clone(), Some(p));
    let mut out = Vec::new();
    m.challenge_open(&mut out);
    let c = &mut m.challenge;
    let open: Vec<usize> = c.matches(c.class).into_iter().filter(|&i| c.playable(i) && c.prog().is_some_and(|p| p.states[i] != State::Cleared)).collect();
    if let (Some(&lost), Some(p)) = (open.get(1), c.progress.as_mut()) {
        p.losses[lost] = 2;
    }
    m.sel = m.challenge_row();
    if screen == "challenge-list" {
        return;
    }
    let c = &mut m.challenge;
    c.you = (1, 0);
    c.partner = (0, 0);
    if screen.starts_with("challenge-roster") {
        // F22: a doubles match (the first one the table has) or the list's highlighted singles one
        if screen == "challenge-roster-doubles"
            && let Some(t) = c.table.iter().find(|t| t.doubles && t.opponents.len() == 2)
        {
            c.at = t.id as usize;
        }
        c.fit_picks(c.at);
        m.contest_challenge(&mut out);
        return;
    }
    c.fit_picks(c.at);
    if screen == "challenge-pick" {
        c.page = Page::Pick;
        m.sel = c.pick_rows() - 1;
        return;
    }
    let mut s = c.progress.clone().unwrap_or_default().setup(&t, c.at, |_| 0);
    if screen == "challenge-win" {
        // the class's last win: a class up and the match's reward
        s.entry.cleared_count = s.entry.wins_needed.saturating_sub(1) as usize;
        if s.entry.reward.is_none() {
            s.entry.reward = Some(Item::Costume4(2));
        }
        (c.setup, c.playing) = (Some(s), true);
        m.challenge_record(Some((0, vec![[4, 2]])), &mut out);
    } else {
        if let Some(p) = c.progress.as_mut() {
            p.losses[c.at] = 1;
        }
        (c.setup, c.playing) = (Some(s), true);
        m.challenge_record(Some((1, vec![[3, 4]])), &mut out);
    }
}

pub(super) fn plugin(_app: &mut App) {}

// ---- the pages laid out: wide, the list beside its panel; narrow, the list (or rows) alone ----

/// A cleared match's fill, a new one's tag.
pub(super) const DONE_FILL: [f32; 3] = [70.0, 100.0, 70.0];
pub(super) const LOCKED: [f32; 3] = [36.0, 36.0, 42.0];

pub(super) fn layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    // B1049: the stage and its photo out to the window's edges (past the safe area and margin), the page inside the view
    super::arena::over_wall(d, m.grid.reach.out_to_window(m.grid.view), 0.0, &super::arena::ORBIT, |d| d.frame(13, super::WALL));
    let (top, foot) = home::span(&m.grid);
    let mut area = [m.grid.view[0] + 20.0, top, m.grid.view[2] - m.grid.view[0] - 40.0, foot - top];
    // F25: the classes as medals up the right edge under the trophy, as the original stacks them
    if area[2] > 480.0 && !m.challenge.table.is_empty() {
        let c = &m.challenge;
        let labels: Vec<String> = (0..=LAST_CLASS).map(|k| if k == LAST_CLASS { "SP".into() } else { (k + 1).to_string() }).collect();
        super::arena::medals(d, [area[0] + area[2] - 52.0, area[1] + 4.0, 52.0, area[3] - 8.0], "CLASSES", &labels, c.top_class() as usize, c.class as usize);
        area[2] -= 66.0;
    }
    if m.challenge.table.is_empty() {
        let [x, y, w, _] = area;
        d.outlined(|d| d.label("The match table couldn't be read from the disc.", x + w / 2.0, y + 60.0, 16.0, w - 40.0, WHITE));
        return;
    }
    // B1008: △'s and □'s legend entries (the match list's Open to online, Friends here) as pills in the top band
    {
        use super::{legend::Act as L, pad_pills};
        pad_pills::band(d, m.grid.view, &pad_pills::from_legend(&m.challenge_legend(), &[L::Card, L::Page]));
    }
    let [l, t, r, b] = m.grid.view;
    let portrait = b - t > r - l;
    let page = m.challenge.page;
    if page == Page::Result {
        return result_page(d, m, area, hand_x);
    }
    let [x, y, w, h] = area;
    if w < WIDE || portrait {
        // the column, the conditions panel under it, in the window's whole height (a tall view's letterbox too)
        let room = [x, t + home::TOP, w, b - (432.0 - home::FOOT) - (t + home::TOP)];
        if let Some((col, panel)) = stacked(m, room) {
            column(d, m, page, col, false, hand_x);
            conditions(d, m, m.challenge.at, panel);
            return;
        }
    }
    // too narrow (and too short to stack) or too short for the panel beside the column: the wide page drawn smaller,
    // laid out at least `WIDE_VIEW` across and `TALL_VIEW` down, about the area's top centre
    let z = (w / WIDE_VIEW).min(h / TALL_VIEW).min(1.0);
    if w >= WIDE && z >= 1.0 {
        return column(d, m, page, area, true, hand_x);
    }
    let zoom = look::Zoom { c: [x + w / 2.0, y], z };
    let inner = [x + w / 2.0 - w / z / 2.0, y, w / z, h / z];
    let (n0, h0) = (d.out.len(), d.hits.len());
    // (B1113: a list scrolled by a finger knows where it lands on the screen)
    pointer::pull::zoomed(zoom.c, zoom.z, || column(d, m, page, inner, true, hand_x));
    for q in d.out[n0..].iter_mut().filter(|q| q.anchor == Anchor::Centre) {
        q.dst = zoom.at(q.dst);
        q.round = q.round.map(|r| r * zoom.z);
    }
    for hit in d.hits[h0..].iter_mut().filter(|hit| hit.anchor == Anchor::Centre) {
        hit.rect = zoom.at(hit.rect);
    }
}

/// The narrowest area the list or pick page sets its conditions panel beside the column in.
const WIDE: f32 = 560.0;
/// The least width and height the list or pick page lays itself out on with the panel beside the column; a smaller
/// area draws it smaller.
const WIDE_VIEW: f32 = 600.0;
const TALL_VIEW: f32 = PANEL_H + 10.0;
/// The conditions panel's height under the column: room for every row, an eased match's note and four help lines.
const PANEL_H: f32 = 330.0;
const STACK_GAP: f32 = 16.0;

/// The list or pick page in `area`: with the conditions panel beside it if `beside` (an area `WIDE` or wider), else
/// the column alone, centred.
fn column(d: &mut Draw, m: &Menu, page: Page, area: [f32; 4], beside: bool, hand_x: f32) {
    match page {
        Page::Pick => pick_page(d, m, area, beside, hand_x),
        Page::Choice => super::challenge_cards::choice_page(d, m, area, beside, hand_x),
        _ => list_page(d, m, area, beside, hand_x),
    }
}

/// The column's height that shows all its rows: the list page's matches of the class, or the pick page's rows.
fn column_h(m: &Menu, page: Page) -> f32 {
    let c = &m.challenge;
    match page {
        Page::Pick => 70.0 + 44.0 * c.pick_rows().saturating_sub(1) as f32 + 48.0 + 8.0,
        Page::Choice => super::challenge_cards::CHOICE_H,
        _ => 110.0 + 30.0 * c.rows(c.class).len().max(1) as f32 + 50.0,
    }
}

/// A narrow or tall view's column over the conditions panel in `room`, both as wide as the column and centred down
/// the room; `None` when the room is too short for the panel under the column's rows (the list's first three).
fn stacked(m: &Menu, [x, y, w, h]: [f32; 4]) -> Option<([f32; 4], [f32; 4])> {
    let page = m.challenge.page;
    let natural = column_h(m, page);
    let least = if matches!(page, Page::Pick | Page::Choice) { natural } else { natural.min(110.0 + 30.0 * 3.0 + 50.0) };
    let col_h = natural.min(h - STACK_GAP - PANEL_H);
    if col_h < least {
        return None;
    }
    let panel_h = PANEL_H;
    let top = y + (h - col_h - STACK_GAP - panel_h) / 2.0;
    // the column as the pages lay it out on a narrow area
    let lw = w.min(420.0) - 40.0;
    let lx = x + (w - lw) / 2.0 + 20.0;
    Some(([x, top, w, col_h], [lx, top + col_h + STACK_GAP, lw, panel_h]))
}

/// The main menu's Challenge picture: seven steps of classes, the one reached lit.
pub(super) fn picture(d: &mut Draw, [x, y, w, h]: [f32; 4]) {
    let t = table();
    let rank = saved(&t).rank.min(LAST_CLASS) as usize;
    let n = 7.0;
    let room = h - 37.0 - 14.0;
    let sw = ((w - 40.0) / n).min(70.0);
    let x0 = x + (w - sw * n) / 2.0;
    for k in 0..7 {
        let sh = room * (k as f32 + 1.0) / n;
        let r = [x0 + sw * k as f32, y + 10.0 + room - sh, sw - 5.0, sh];
        let fill = if k == rank { ON } else if k < rank { DONE_FILL } else { OFF };
        d.box3(r, 6.0, [Some(INK), Some(WHITE), Some(fill)], 128.0);
        let words = if k == 6 { "SP".to_string() } else { (k + 1).to_string() };
        d.label(&words, r[0] + r[2] / 2.0, r[1] + 5.0, 13.0, r[2] - 4.0, if k == rank { INK } else { WHITE });
    }
}

/// The hand by a chosen row.
fn hand(d: &mut Draw, x: f32, y: f32, h: f32, hand_x: f32) {
    d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [x - 56.0 + hand_x, y + h / 2.0 - 16.0, 64.0, 32.0], WHITE, 128.0);
}

/// A pill with its words, chosen or not; its hit row `i`.
pub(super) fn pill(d: &mut Draw, rect: [f32; 4], words: &str, on: bool, i: usize, hand_x: f32) {
    d.pill_at(rect, [INK, if on { WHITE } else { [80.0; 3] }, if on { ON } else { OFF }], 128.0);
    d.label(words, rect[0] + rect[2] / 2.0, rect[1] + (rect[3] - 15.0) / 2.0, 15.0, rect[2] - 14.0, if on { INK } else { WHITE });
    d.hit(rect, pointer::Act::Row(i, pointer::OK));
    if on {
        hand(d, rect[0], rect[1], rect[3], hand_x);
    }
}

/// The class tabs over the list: every class, those not reached dim; a tap on a reached one shows it.
fn tabs(d: &mut Draw, m: &Menu, [x, y, w, h]: [f32; 4]) {
    let c = &m.challenge;
    let tw = w / 7.0;
    for k in 0..=LAST_CLASS {
        let r = [x + tw * k as f32 + 1.0, y, tw - 2.0, h];
        let open = k <= c.top_class();
        let on = k == c.class;
        let fill = if on { ON } else if open { OFF } else { LOCKED };
        d.box3(r, 6.0, [Some(INK), Some(if on { WHITE } else { [70.0; 3] }), Some(fill)], 128.0);
        let words = if k == LAST_CLASS { "SP".to_string() } else { (k + 1).to_string() };
        d.label(&words, r[0] + r[2] / 2.0, r[1] + (h - 13.0) / 2.0, 13.0, r[2] - 4.0, if on { INK } else if open { WHITE } else { [70.0; 3] });
        if open && !on {
            let press = if k < c.class { pointer::press(|p| p.left = true) } else { pointer::press(|p| p.right = true) };
            if k + 1 == c.class || k == c.class + 1 {
                d.hit(r, press);
            }
        }
    }
}

/// The match list: the title and our welcome line, the class tabs, the class's matches (scrolled to the highlighted
/// one), the class and tier lines; beside it (wide) the conditions panel.
fn list_page(d: &mut Draw, m: &Menu, [x, y, w, h]: [f32; 4], wide: bool, hand_x: f32) {
    let c = &m.challenge;
    let lw = if wide { (w * 0.46).min(330.0) } else { w.min(420.0) - 40.0 };
    let lx = if wide { x + 50.0 } else { x + (w - lw) / 2.0 + 20.0 };
    d.outlined(|d| d.text("Select a match", lx, y, 22.0, WHITE));
    para(d, "Win matches to climb the classes and unlock characters, costumes, courts and umpires.", lx, y + 28.0, lw, 12.0, 2, WHITE);
    tabs(d, m, [lx, y + 62.0, lw, 22.0]);
    d.outlined(|d| fit_text(d, &format!("{}: {}", class_name(c.class), class_line(c, c.class)), lx, y + 90.0, 13.0, lw, GOLD));
    let ids = c.rows(c.class);
    let (ly, lh) = (y + 110.0, h - 110.0 - 44.0);
    let pitch = 30.0;
    let shown = ((lh / pitch).floor() as usize).max(1);
    // B1113: the rows where a finger's drag left them (pixel for pixel, `pointer::pull`), else the cursor's centred
    let centred = m.sel.saturating_sub(shown / 2).min(ids.len().saturating_sub(shown));
    let up = if ids.len() > shown {
        let sel = m.sel.min(ids.len() - 1);
        let l = pointer::pull::List { band: [lx, ly, lw, pitch * shown as f32], anchor: d.anchor, per: 1.0 / pitch, end: (ids.len() - shown) as f32, room: shown as f32, sel: (sel, sel as f32, sel as f32 + 1.0) };
        pointer::pull::shift(Some(m.screen), &l, centred as f32)
    } else {
        0.0
    };
    // (a row only partly in the list's room is hidden: the menus draw with no clipping)
    let on_view = |k: usize| k as f32 - up >= -1e-3 && k as f32 - up + 1.0 <= shown as f32 + 1e-3;
    let first = (0..ids.len()).find(|&k| on_view(k)).unwrap_or(0);
    for (k, &id) in ids.iter().enumerate().filter(|&(k, _)| on_view(k)) {
        let ry = ly + pitch * (k as f32 - up);
        let rect = [lx, ry, lw, pitch - 4.0];
        let on = k == m.sel;
        let Some(t) = c.table.get(id) else { continue };
        // F24b: a Special Class card: cleared once both its matches are
        let card = c.card_of(id).filter(|_| c.class == super::challenge_cards::SPECIAL);
        let st = card.map_or_else(|| c.prog().map_or(State::Locked, |p| p.states[id]), |(_, k)| c.card_state(k));
        let fill = match st {
            _ if on => ON,
            State::Cleared => DONE_FILL,
            State::Locked => LOCKED,
            _ => OFF,
        };
        d.box3(rect, (pitch - 4.0) / 2.0, [Some(INK), Some(if on { WHITE } else { [70.0; 3] }), Some(fill)], 128.0);
        let ink = if on { INK } else if st == State::Locked { [80.0; 3] } else { WHITE };
        let number = card.map_or(format!("No. {}", id + 1), |(n, _)| format!("Card {}", n + 1));
        d.text(&number, lx + 12.0, ry + 6.0, 13.0, ink);
        let who = if st == State::Locked { "???".to_string() } else { format!("vs {}", opponents(t)) };
        fit_text(d, &who, lx + 66.0, ry + 6.0, 13.0, lw - 66.0 - 84.0, ink);
        let tag = match st {
            State::Cleared => "CLEARED",
            State::Locked => "LOCKED",
            _ if c.fresh.contains(&id) => "NEW",
            _ => "",
        };
        if let Some((_, k)) = card.filter(|_| st != State::Locked) {
            super::challenge_cards::row_ratings(d, c, k, [lx, ry, lw, pitch - 4.0], ink);
        } else if !tag.is_empty() {
            let tw = d.width(tag, 11.0);
            let rgb = if tag == "NEW" && !on { GOLD } else { ink };
            d.text(tag, lx + lw - 12.0 - tw, ry + 8.0, 11.0, rgb);
        }
        d.hit(rect, pointer::Act::Row(k, pointer::OK));
        if on {
            hand(d, lx, ry, pitch - 4.0, hand_x);
        }
    }
    // more above / below: a tap moves a page
    if first > 0 {
        d.label("more above", lx + lw / 2.0, ly - 12.0 + 2.0, 10.0, lw, MUTED.map(|v| v * 2.5));
        d.hit([lx, ly - 14.0, lw, 12.0], pointer::Act::Row(first.saturating_sub(shown), Press::default()));
    }
    // (the rows on view now: fewer than a page while a drag leaves one half out; a tap still moves a whole page)
    let seen = (first..ids.len()).take_while(|&k| on_view(k)).count();
    if first + seen < ids.len() {
        let by = ly + pitch * ((first + seen) as f32 - up);
        d.label("more below", lx + lw / 2.0, by, 10.0, lw, MUTED.map(|v| v * 2.5));
        d.hit([lx, by - 2.0, lw, 14.0], pointer::Act::Row((first + seen - 1 + shown).min(ids.len() - 1), Press::default()));
    }
    if let Some(p) = c.prog() {
        d.outlined(|d| {
            fit_text(d, &format!("Current class: {}", class_name(p.rank)), lx, y + h - 36.0, 13.0, lw, WHITE);
            fit_text(d, &format!("Current tier: {}", tier_name(p.tier)), lx, y + h - 18.0, 13.0, lw, WHITE);
        });
    }
    if wide {
        let px = lx + lw + 30.0;
        let pw = (x + w - px).min(340.0);
        if pw >= 200.0 {
            conditions(d, m, c.at, [px, y, pw, h - 10.0]);
        }
    }
}

/// The conditions panel of match `id`: number and class, format, sets and games, court, umpire, rules, the computer
/// players' faces, the reward, an eased match's note, and its help line from the disc.
pub(super) fn conditions(d: &mut Draw, m: &Menu, id: usize, [x, y, w, h]: [f32; 4]) {
    let c = &m.challenge;
    let Some(t) = c.table.get(id) else { return };
    let Some(p) = c.prog() else { return };
    d.box3([x, y, w, h], 14.0, [Some(INK), Some(GOLD), Some(PAPER)], 122.0);
    let mid = x + w / 2.0;
    d.label("MATCH CONDITIONS", mid, y + 10.0, 11.0, w - 30.0, MUTED);
    d.label(&format!("No. {} - {}", id + 1, class_name(t.rank)), mid, y + 26.0, 18.0, w - 30.0, INK);
    let playable = c.playable(id);
    let mut ly = y + 54.0;
    if !playable {
        d.label(&locked_why(c, t), mid, ly + 30.0, 15.0, w - 30.0, INK);
        let note = if c.team && !c.own && !t.doubles { "A singles match: no seat for your teammate." } else { "Its opponents stay hidden until it opens." };
        d.label(note, mid, ly + 54.0, 12.0, w - 30.0, MUTED);
        return;
    }
    let help = p.help_level(id);
    let court = t.court.map_or("Random Court".to_string(), |k| m.court_short(d.text, k as usize));
    let umpire = match t.reward {
        Some(Item::Umpire(u)) if !p.owns(Item::Umpire(u)) => m.umpire_name(d.text, u as usize),
        _ => "Random".into(),
    };
    let rows: [(&str, String); 5] = [
        ("Format", if t.doubles { "Doubles".into() } else { "Singles".into() }),
        ("Length", length(t)),
        ("Court", court),
        ("Umpire", umpire),
        ("Rules", rules(t, help > 0).join(", ")),
    ];
    let kx = x + 16.0;
    let vx = x + 86.0;
    for (k, v) in rows {
        d.text(k, kx, ly, 12.0, MUTED);
        fit_text(d, &v, vx, ly - 1.0, 13.0, x + w - 14.0 - vx, INK);
        ly += 19.0;
    }
    // F25: the computer players big in 3D with their grades, the room under them kept for the reward
    let n = t.opponents.len().max(1) as f32;
    let card_h = y + h - 64.0 - ly;
    let cw = (w - 24.0 - 10.0 * (n - 1.0)) / n;
    for (k, o) in t.opponents.iter().enumerate() {
        let ch = o.character() as usize;
        if card_h >= 90.0 {
            super::clubhouse::big_card(d, k, Who::Disc(ch), "COM", [x + 12.0 + (cw + 10.0) * k as f32, ly, cw, card_h]);
        } else {
            // a short panel: the faces
            let (size, fx) = (40.0f32.min(w / 6.0), x + w * (k as f32 + 0.5) / n);
            face_frame(d, (Tex::Face(Who::Disc(ch)), [0.0, 0.0, 64.0, 64.0]), fx, ly + 6.0 + size / 2.0, size, WHITE);
            d.label(CHAR_NAMES.get(ch).copied().unwrap_or("?"), fx, ly + 10.0 + size, 13.0, w / n - 10.0, INK);
        }
    }
    ly += if card_h >= 90.0 { card_h + 6.0 } else { 40.0f32.min(w / 6.0) + 32.0 };
    let reward = match t.reward {
        Some(i) if p.owns(i) => format!("Reward: {} (yours)", item_words(m, d.text, i)),
        Some(i) => format!("Reward: {}", item_words(m, d.text, i)),
        None => "Reward: none".into(),
    };
    fit_text(d, &reward, kx, ly, 12.0, w - 32.0, INK);
    ly += 18.0;
    let st = p.states[id];
    let note = match (st, help) {
        (State::Cleared, _) => "Cleared: a replay wins nothing new".to_string(),
        (_, 0) if p.kept(id) && p.could_ease(t, id) => "Kept as set after a loss: full strength".into(),
        (_, 2) if t.opponents.iter().any(|o| o.weak_row.is_some_and(|r| r != o.ai_row)) => "Lost twice: a weaker opponent, no rules".into(),
        (_, 1..) if rules(t, false) != ["None"] => format!("Lost {}: the rules are lifted", if help == 1 { "once" } else { "twice" }),
        _ => String::new(),
    };
    if !note.is_empty() {
        fit_text(d, &note, kx, ly, 12.0, w - 32.0, MUTED);
        ly += 18.0;
    }
    let words = d.text.msg(HELP_MSG + id).trim().to_string();
    if !words.is_empty() {
        let lines = (((y + h - 8.0 - ly) / 15.0).floor() as usize).clamp(1, 4);
        para(d, &words, kx, ly + 2.0, w - 32.0, 12.0, lines, MUTED);
    }
}

/// The pick page's row values in words.
fn pick_value(c: &Challenge, i: usize) -> String {
    let (p, costume) = match i {
        0 | 1 => (c.you, i == 1),
        _ => (c.partner, i == 3),
    };
    if costume {
        let own = c.costumes(p.0);
        let k = own.iter().position(|&x| x == p.1).map_or(1, |k| k + 1);
        format!("{k} of {}", own.len())
    } else {
        CHAR_NAMES.get(p.0).copied().unwrap_or("?").to_string()
    }
}

/// The character pick: Character, Costume, (Partner, Partner's costume,) Start; beside them (wide) the conditions.
fn pick_page(d: &mut Draw, m: &Menu, [x, y, w, h]: [f32; 4], wide: bool, hand_x: f32) {
    let c = &m.challenge;
    let Some(t) = c.table.get(c.at) else { return };
    let lw = if wide { (w * 0.46).min(330.0) } else { w.min(420.0) - 40.0 };
    let lx = if wide { x + 50.0 } else { x + (w - lw) / 2.0 + 20.0 };
    d.outlined(|d| d.text(&format!("No. {} vs {}", c.at + 1, opponents(t)), lx, y, 22.0, WHITE));
    let limit = match c.grade(c.at) {
        Some(0) => "Beginners only: ",
        Some(1) => "Up to intermediate: ",
        Some(_) => "Experts only: ",
        None => "",
    };
    let words = format!("{limit}pick from the characters and costumes you have unlocked.{}", if t.doubles { " Your partner is a computer player." } else { "" });
    para(d, &words, lx, y + 30.0, lw, 12.0, 2, WHITE);
    let names = ["Character", "Costume", "Partner", "Partner costume"];
    let n = c.pick_rows();
    for i in 0..n {
        let on = i == m.sel;
        let ry = y + 70.0 + 44.0 * i as f32;
        if i + 1 == n {
            pill(d, [lx, ry + 8.0, lw, 40.0], "Start  >", on, i, hand_x);
            continue;
        }
        let rect = [lx, ry, lw, 36.0];
        d.pill_at(rect, [INK, if on { WHITE } else { [80.0; 3] }, if on { ON } else { OFF }], 128.0);
        fit_text(d, &names.get(i).copied().unwrap_or_default().to_uppercase(), lx + 16.0, ry + 10.0, 13.0, lw * 0.42, if on { INK } else { [100.0; 3] });
        let v = format!("<  {}  >", pick_value(c, i));
        let vw = d.width(&v, 15.0).min(lw * 0.5);
        fit_text(d, &v, lx + lw - 16.0 - vw, ry + 9.0, 15.0, lw * 0.5, if on { INK } else { WHITE });
        if i % 2 == 0 {
            let ch = if i == 0 { c.you.0 } else { c.partner.0 };
            face_frame(d, (Tex::Face(Who::Disc(ch)), [0.0, 0.0, 64.0, 64.0]), lx + lw * 0.47, ry + 18.0, 26.0, WHITE);
        }
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
        if on {
            hand(d, lx, ry, 36.0, hand_x);
        }
    }
    if wide {
        let px = lx + lw + 30.0;
        let pw = (x + w - px).min(340.0);
        if pw >= 200.0 {
            conditions(d, m, c.at, [px, y, pw, h - 10.0]);
        }
    }
}

/// Back from a match: won or lost and the score, the class-up or "n more wins" message, what was unlocked, a lost
/// match's eased next try; Next Match (a win) or Try Again (a loss), or the Match list.
fn result_page(d: &mut Draw, m: &Menu, [x, y, w, h]: [f32; 4], hand_x: f32) {
    let c = &m.challenge;
    let Some(r) = c.done.as_ref() else { return };
    let Some(t) = c.table.get(r.id) else { return };
    // room left of the box for the hand by its first pill on a narrow view
    let bw = (w - 48.0).min(460.0);
    let bx = x + (w - bw) / 2.0;
    let mid = x + w / 2.0;
    let score = r.sets.iter().map(|s| format!("{}-{}", s[0], s[1])).collect::<Vec<_>>().join("  ");
    let mut lines: Vec<(String, f32, [f32; 3])> = Vec::new();
    let o = &r.outcome;
    if r.uncounted {
        let why = if r.won { "This match isn't open on your own save yet: nothing changed there." } else { "Losses count on the host's save only." };
        lines.push((why.into(), 13.0, MUTED));
    } else if r.won {
        match (o.first_win, o.rank_up, o.wins_to_go) {
            (false, ..) => lines.push(("Already cleared: nothing new this time.".into(), 13.0, MUTED)),
            (true, Some(k), _) => lines.push((format!("Class up! You reached {}.", class_name(k)), 22.0, INK)),
            (true, None, Some(n)) => lines.push((format!("{n} more win{} to class up.", if n == 1 { "" } else { "s" }), 16.0, INK)),
            (true, None, None) => lines.push(("Match cleared.".into(), 16.0, INK)),
        }
        if !o.unlocked.is_empty() {
            lines.push(("Unlocked".into(), 12.0, MUTED));
            lines.extend(o.unlocked.iter().map(|&i| (item_words(m, d.text, i), 15.0, INK)));
        }
    } else if !r.counts_losses || c.prog().is_some_and(|p| p.states[r.id] == State::Cleared) {
        lines.push(("Try it again whenever you like.".into(), 13.0, MUTED));
    } else if let Some(easier) = c.prog().filter(|p| p.could_ease(t, r.id)).map(|_| easier_words(t, r.losses)) {
        // F142: Next time asked (the pills below), or its answer
        lines.push((format!("Lost {} time{}.", r.losses, if r.losses == 1 { "" } else { "s" }), 15.0, INK));
        if r.ask {
            lines.push((format!("Make it easier: {easier}."), 13.0, MUTED));
            lines.push(("Keep it as set: the match as it is, the opponent at full strength.".into(), 13.0, MUTED));
            lines.push(("Next time".into(), 16.0, INK));
        } else if c.prog().is_some_and(|p| p.kept(r.id)) {
            lines.push(("Next time it plays as set.".into(), 13.0, MUTED));
        } else {
            lines.push((format!("Next time {easier}."), 13.0, MUTED));
        }
    } else {
        let eased = match r.losses {
            1 if rules(t, false) != ["None"] => "Next time the match's rules are lifted.",
            2 if t.opponents.iter().any(|o| o.weak_row.is_some_and(|w| w != o.ai_row)) => "Next time you face a weaker opponent.",
            n if n >= 3 => "Don't give up!",
            _ => "Try it again.",
        };
        lines.push((format!("Lost {} time{}.", r.losses, if r.losses == 1 { "" } else { "s" }), 15.0, INK));
        lines.push((eased.into(), 13.0, MUTED));
    }
    // the box fits its lines and buttons (no empty band at 4:3), up to the area's height
    let bh = h.min(86.0 + lines.iter().map(|l| l.1 + 8.0).sum::<f32>() + 66.0).max(h.min(200.0));
    let by = y + (h - bh) / 2.0;
    d.box3([bx, by, bw, bh], 16.0, [Some(INK), Some(GOLD), Some(PAPER)], 122.0);
    d.label(if r.won { "You won!" } else { "You lost" }, mid, by + 12.0, 32.0, bw - 30.0, INK);
    d.label(&format!("No. {} vs {}   {score}", r.id + 1, opponents(t)), mid, by + 54.0, 15.0, bw - 30.0, INK);
    let mut ly = by + 86.0;
    for (s, size, rgb) in &lines {
        if *size >= 22.0 {
            d.outlined(|d| d.label(s, mid, ly, *size, bw - 30.0, GOLD));
        } else {
            d.label(s, mid, ly, *size, bw - 30.0, *rgb);
        }
        ly += size + 8.0;
    }
    let pw = (bw - 48.0) / 2.0;
    // F34: a team-up guest goes back to the lobby; B837: everyone else plays on (Next Match / Try Again) or picks
    // another match
    let rows: &[&str] = if c.team && c.guest { &["Lobby"] } else if r.ask { &NEXT_TIME } else { result_rows(r.won) };
    for (i, &words) in rows.iter().enumerate() {
        pill(d, [bx + 16.0 + (pw + 16.0) * i as f32, by + bh - 50.0, pw, 32.0], words, i == m.sel, i, hand_x);
    }
}

/// F142: the loss screen's Next time buttons; the hand starts on Keep it as set.
pub(super) const NEXT_TIME: [&str; 2] = ["Make it easier", "Keep it as set"];

/// F142: what Make it easier does to match `t` after `losses`: the second loss on a weaker opponent (no rules too),
/// else the rules lifted.
fn easier_words(t: &Match, losses: u8) -> &'static str {
    let weaker = losses >= 2 && t.opponents.iter().any(|o| o.weak_row.is_some_and(|w| w != o.ai_row));
    match (weaker, rules(t, false) != ["None"]) {
        (true, true) => "a weaker opponent, no rules",
        (true, false) => "a weaker opponent",
        _ => "the match's rules are lifted",
    }
}

/// B837: the result page's buttons after a win (`won`) or a loss (not a team-up guest's).
pub(super) fn result_rows(won: bool) -> &'static [&'static str] {
    if won { &["Next Match", "Match list"] } else { &["Try Again", "Match list"] }
}

#[cfg(test)]
mod tests {
    use super::super::Dev;
    use super::*;
    use hst_data::challenge::Opponent;

    fn foe(ai_row: u8, weak_row: Option<u8>) -> Opponent {
        Opponent { ai_row, formation: 0, costume: Some(1), handicap: None, weak_row }
    }

    fn row(id: u8, rank: u8, wins_needed: u8, needs: [Option<u8>; 2], reward: Option<Item>) -> Match {
        Match { id, rank, wins_needed, needs, doubles: false, court: None, sets: 1, games: 4, grade: None, handicap: None, reward, fixed_camera: false, markers_off: false, opponents: vec![foe(id + 2, Some(id + 16))] }
    }

    /// A small ladder: class 0's matches 0 and 1 open, 2 (doubles) needs both; two wins raise the class; class 1's
    /// match 3 is beginners only with markers off; class 6's match 4 waits on 3.
    pub(super) fn table() -> Vec<Match> {
        let mut t = vec![
            row(0, 0, 2, [None, None], Some(Item::Court(1))),
            row(1, 0, 2, [None, None], Some(Item::Character(2))),
            row(2, 0, 2, [Some(0), Some(1)], Some(Item::Umpire(1))),
            row(3, 1, 1, [None, None], Some(Item::Costume4(0))),
            row(4, 6, 0, [Some(3), None], Some(Item::Costume9(0))),
        ];
        t[2].doubles = true;
        t[2].opponents.push(foe(5, None));
        (t[3].grade, t[3].markers_off) = (Some(0), true);
        t
    }

    pub(super) fn menu() -> Menu {
        let t = table();
        let mut m = Menu::default();
        m.challenge.progress = Some(Progress::new(&t));
        m.challenge.table = Arc::new(t);
        m
    }

    fn press(f: impl FnOnce(&mut Press)) -> Press {
        let mut p = Press::default();
        f(&mut p);
        p
    }

    /// The main menu's Challenge row opens the list on class 1 (rank 0), the two open matches new; a locked match
    /// can't be chosen; ✕ on an open one is the character select (F22) with the match's opponent locked in; readying
    /// 1P launches the match with the row's computer player after you.
    #[test]
    fn challenge_screen_list_to_launch() {
        let ok = press(|p| p.ok = true);
        let mut m = menu();
        m.sel = m.main_at(home::Row::Challenge);
        m.step(Dev::Keys, ok);
        assert_eq!((m.screen, m.challenge.page, m.challenge.class), (Screen::Challenge, Page::List, 0));
        assert_eq!(m.challenge.fresh, [0, 1]);
        assert_eq!(m.challenge.at, 0);
        m.step(Dev::Keys, press(|p| p.down = true));
        m.step(Dev::Keys, press(|p| p.down = true));
        assert_eq!(m.challenge.at, 2);
        let out = m.step(Dev::Keys, ok);
        assert_eq!((m.challenge.page, out.contains(&Effect::Sound(1))), (Page::List, true), "locked: stays");
        m.step(Dev::Keys, press(|p| p.down = true)); // wraps to match 0
        // F22: ✕ opens the character select, the opponent's card the match's, locked and ready
        m.step(Dev::Keys, ok);
        assert_eq!((m.screen, m.contest), (Screen::Chars, Some(super::super::contest::Contest::Challenge)));
        assert!(m.players[1].ready && m.contest_locked(1) && m.players[1].char() == 2);
        // only Ashley and Cody are owned: the rest are barred to 1P
        use super::super::Who;
        assert!(!m.contest_barred(0, Some(Who::Disc(1))) && m.contest_barred(0, Some(Who::Disc(2))));
        assert_eq!(m.players[0].char(), 0);
        let out = m.step(Dev::Keys, ok);
        assert!(out.contains(&Effect::Launch) && out.contains(&Effect::ChallengeSave), "{out:?}");
        assert_eq!((m.screen, m.challenge.playing, m.doubles), (Screen::Playing, true, false));
        assert_eq!([m.players[0].char(), m.players[1].char()], [0, 2]);
        let a = m.challenge_flags(m.args(&[]));
        assert!(a.contains(&"--singles".to_string()));
    }

    /// B814: a pointer hovering a list row (it moves the row only) brings that match's conditions panel and card along.
    #[test]
    fn challenge_screen_panel_follows_a_hovered_row() {
        let mut m = menu();
        m.sel = m.main_at(home::Row::Challenge);
        m.step(Dev::Keys, press(|p| p.ok = true));
        assert_eq!(m.challenge.at, 0);
        let mut out = Vec::new();
        out.extend(m.point(Dev::Keys, super::super::pointer::Act::Row(1, super::super::pointer::OK), false));
        assert_eq!(m.sel, 1);
        m.after_result(&mut out);
        assert_eq!(m.challenge.at, 1);
        assert_eq!(m.big_picks().first().map(|w| w.0), Some(super::super::Who::Disc(3)), "the card shows match 1's opponent");
    }

    /// Wins: the first is "1 more win" and the court reward; the second raises the class and opens class 2's match;
    /// a replay wins nothing. A loss counts; left unfinished counts nothing.
    #[test]
    fn challenge_screen_results() {
        let mut m = menu();
        let mut out = Vec::new();
        m.challenge_open(&mut out);
        m.challenge_start(&mut out);
        m.screen = Screen::Main;
        // left before its end: back on the list, nothing counted
        assert!(m.challenge_frame(&mut out));
        assert_eq!((m.screen, m.challenge.page, m.challenge.prog().unwrap().losses[0]), (Screen::Challenge, Page::List, 0));
        // lost
        m.challenge_start(&mut out);
        m.challenge_record(Some((1, vec![[2, 4]])), &mut out);
        let r = m.challenge.done.clone().unwrap();
        assert_eq!((r.won, r.losses, m.challenge.page), (false, 1, Page::Result));
        // won: one more to class up, the court owned
        m.step(Dev::Keys, press(|p| p.ok = true)); // Try Again: the roster (B865)
        assert_eq!(m.screen, Screen::Chars);
        m.step(Dev::Keys, press(|p| p.ok = true)); // Ready
        assert_eq!((m.screen, m.challenge.playing), (Screen::Playing, true));
        m.challenge_record(Some((0, vec![[4, 1]])), &mut out);
        let r = m.challenge.done.clone().unwrap();
        assert_eq!((r.outcome.wins_to_go, r.outcome.unlocked.clone()), (Some(1), vec![Item::Court(1)]));
        // Match list: match 1 next, won: class up
        m.step(Dev::Keys, press(|p| p.right = true));
        m.step(Dev::Keys, press(|p| p.ok = true));
        assert_eq!(m.challenge.page, Page::List);
        m.challenge.at = 1;
        m.challenge_start(&mut out);
        m.challenge_record(Some((0, vec![[4, 3]])), &mut out);
        let r = m.challenge.done.clone().unwrap();
        assert_eq!((r.outcome.rank_up, r.outcome.unlocked.clone(), m.challenge.class), (Some(1), vec![Item::Character(2)], 1));
        m.step(Dev::Keys, press(|p| p.back = true));
        assert_eq!(m.challenge.fresh, [0, 1, 2, 3], "matches 2 and 3 opened");
        // Jun is now yours; class 2's match 3 is beginners only: Ashley, Cody, Jun
        assert_eq!(m.challenge.characters(3), [0, 1, 2]);
        // a replay of match 0 wins nothing
        m.challenge.at = 0;
        m.challenge_start(&mut out);
        m.challenge_record(Some((0, vec![[4, 0]])), &mut out);
        assert!(!m.challenge.done.as_ref().unwrap().outcome.first_win);
    }

    /// The class tabs: ← → step through the classes reached only.
    #[test]
    fn challenge_screen_classes() {
        let mut m = menu();
        let mut out = Vec::new();
        m.challenge_open(&mut out);
        m.step(Dev::Keys, press(|p| p.right = true));
        assert_eq!(m.challenge.class, 0, "class 2 not reached");
        m.challenge.progress.as_mut().unwrap().rank = 1;
        m.step(Dev::Keys, press(|p| p.right = true));
        assert_eq!((m.challenge.class, m.challenge.at, m.sel), (1, 3, 0));
        m.step(Dev::Keys, press(|p| p.left = true));
        assert_eq!(m.challenge.class, 0);
    }

    /// A doubles match's pick has a partner, another character than yours; a pick on a computer player's own
    /// character and costume is moved to another costume.
    #[test]
    fn challenge_screen_doubles_and_clashes() {
        let mut m = menu();
        let mut out = Vec::new();
        m.challenge_open(&mut out);
        let p = m.challenge.progress.as_mut().unwrap();
        (p.states[0], p.states[1], p.states[2]) = (State::Cleared, State::Cleared, State::Seen);
        m.challenge.at = 2;
        m.challenge.fit_picks(2);
        assert_eq!(m.challenge.pick_rows(), 5);
        assert_ne!(m.challenge.you.0, m.challenge.partner.0);
        let t = table();
        let s = m.challenge.progress.clone().unwrap().setup(&t, 0, |_| 0);
        // match 0's computer player is Jun (row 2) in costume 1
        assert_eq!(clear_of((2, 1), &s, &[0, 1, 2, 3]), (2, 0));
        assert_eq!(clear_of((2, 3), &s, &[0, 1, 2, 3]), (2, 3));
    }

    /// F34: a team-up's list offers only doubles matches open on the host's save (a singles one is for playing alone);
    /// a guest's save takes only a win on a match already open there, never a loss.
    #[test]
    fn challenge_screen_team_up() {
        let mut m = menu();
        let mut out = Vec::new();
        m.challenge_open(&mut out);
        m.challenge.team = true;
        assert!(!m.challenge.playable(0) && !m.challenge.playable(2), "singles; doubles not open yet");
        assert_eq!(locked_why(&m.challenge, &m.challenge.table[0].clone()), "Play it on your own");
        m.challenge.at = 0;
        out.clear();
        m.team_challenge_pick(&mut out);
        assert!(out == [Effect::Sound(1)] && m.challenge.setup.is_none());
        let p = m.challenge.progress.as_mut().unwrap();
        (p.states[0], p.states[1], p.states[2]) = (State::Cleared, State::Cleared, State::Seen);
        assert!(m.challenge.playable(2));
        // a guest whose save has match 2 shut: neither a win nor a loss counts there
        m.challenge.guest = true;
        let t = table();
        let mut shut = Progress::new(&t);
        for winner in [0, 1] {
            m.challenge.progress = Some(shut.clone());
            m.challenge.setup = Some(shut.setup(&t, 2, |_| 0));
            m.challenge_record(Some((winner, vec![[4, 2]])), &mut out);
            let r = m.challenge.done.clone().unwrap();
            assert!(r.uncounted && r.outcome == Default::default(), "{winner}");
            assert_eq!(m.challenge.prog().unwrap().losses[2], 0);
        }
        // open there: a win counts, a loss doesn't
        let p = m.challenge.progress.as_mut().unwrap();
        (p.states[0], p.states[1], p.states[2]) = (State::Cleared, State::Cleared, State::Seen);
        let mut open = p.clone();
        m.challenge.setup = Some(open.setup(&t, 2, |_| 0));
        m.challenge_record(Some((1, vec![[2, 4]])), &mut out);
        assert!(m.challenge.done.clone().unwrap().uncounted && m.challenge.prog().unwrap().losses[2] == 0);
        m.challenge.setup = Some(open.setup(&t, 2, |_| 0));
        m.challenge_record(Some((0, vec![[4, 2]])), &mut out);
        let r = m.challenge.done.clone().unwrap();
        assert!(!r.uncounted && r.won && r.outcome.first_win);
    }

    /// The disc's help lines: message 198 + a match's number; the matches that introduce a character say "Meet".
    #[test]
    fn challenge_screen_help_lines() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return hst_data::fixture::skip("no ISO, skipped");
        };
        let msg = super::super::disc_text::messages(&mut iso);
        for id in [0, 1, 2, 3, 11, 12, 13, 16, 18, 20, 24, 28, 29, 30] {
            assert!(msg[HELP_MSG + id].contains("Meet"), "{id}: {}", msg[HELP_MSG + id]);
        }
        assert!(!msg[HELP_MSG + 4].contains("Meet") && !msg[HELP_MSG + 4].is_empty());
    }

    /// F21: the list and pick pages show the whole conditions panel (the opponent's face in it) on every view shape:
    /// beside the column (4:3), under it (a tall phone, Menu Size 130 %), drawn smaller (4:3 and 21:9 at 150 %); and
    /// nothing drawn or tappable reaches past the view.
    #[test]
    fn challenge_screen_panel_on_every_shape() {
        use super::super::{Grid, Text};
        let text = Text { msg: Vec::new(), glyphs: default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
        let new_draw = || Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
        let mut frame = new_draw();
        // F25: the frame over the orbit stage (as many quads whatever the view; it runs off the view's foot)
        super::super::arena::over_wall(&mut frame, Grid::default().view, 0.0, &super::super::arena::ORBIT, |d| d.frame(13, super::super::WALL));
        let (n0, h0) = (frame.out.len(), frame.hits.len());
        for (aspect, k) in [(4.0 / 3.0, 1.0), (390.0 / 844.0, 1.0), (390.0 / 844.0, 1.3), (4.0 / 3.0, 1.5), (21.0 / 9.0, 1.5)] {
            for page in [Page::List, Page::Pick] {
                let mut m = menu();
                m.grid = Grid::fit_at(aspect, k);
                m.challenge.page = page;
                let mut d = new_draw();
                layout(&mut d, &m, 0.0);
                let [l, t, r, b] = m.grid.view;
                let faces = d.out[n0..].iter().filter(|q| matches!(q.tex, Tex::Face(_) | Tex::Preview(_))).count();
                // the pick page draws the player's face too
                assert!(faces >= if page == Page::Pick { 2 } else { 1 }, "{aspect} {k} {page:?}: no panel");
                let inside = |[x, y, w, h]: [f32; 4]| x >= l - 0.5 && y >= t - 0.5 && x + w <= r + 0.5 && y + h <= b + 0.5;
                for q in d.out[n0..].iter().filter(|q| q.anchor == Anchor::Centre) {
                    assert!(inside(q.dst), "{aspect} {k} {page:?}: {:?} {:?} outside {:?}", q.tex, q.dst, m.grid.view);
                }
                assert!(d.hits.len() > h0);
                for h in &d.hits[h0..] {
                    assert!(inside(h.rect), "{aspect} {k} {page:?}: hit {:?} outside {:?}", h.rect, m.grid.view);
                }
            }
        }
    }
}
