//! F59: the day's computer players can be mod characters from the mod store too. The UTC date draws them from the
//! store's catalog (its characters on `main`, the same list for every player), stock characters in the same draw, so
//! every machine meets the same ones ([`lineup`]). A player without a drawn mod character gets it from the store
//! before the tier starts (the Mods page's download queue, then a Reload brings it onto the roster), the page saying
//! so meanwhile; one that can't be fetched (the store can't be reached, or it isn't there any more) is replaced by a
//! stock character the date picks too ([`Lineup::stock_for`]), and with no catalog at all the whole day is the stock
//! draw from before. A Team up lobby's team run keeps the stock draw: the lobby's other machines may not have a mod.
//!
//! F79: the Modded daily is a daily of its own: its computer players are all store characters (a stock character only
//! for one that can't be fetched, or with no catalog at all), drawn from the store's characters on `main` and its open
//! uploads alike (no joke characters), and its tiers come from a draw of their own ([`tiers_for`]), so the Stock and
//! Modded dailies differ the same day.
//!
//! The day's lineup is kept with the day's runs (`Saved::lineup`) once a run has started, so a catalog changing
//! during the day never changes a run under way.

use serde::{Deserialize, Serialize};

use super::super::gauntlet::Char;
use super::*;
use crate::modstore;

/// A store character the day can draw: what the page shows of it before it's installed, and its store key (what
/// installs it).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(in crate::play::main_menu) struct StoreFoe {
    pub id: String,
    pub key: String,
    pub name: String,
    pub costumes: usize,
    /// F95: its play style as the store lists it (0 all-round, 1 baseline, 2 net, 3 big server; unlisted: 0), the same
    /// for every player, so the day's teams pair the same on every machine.
    #[serde(default)]
    pub style: u8,
}

impl StoreFoe {
    /// A store entry the day can draw: a character, on the store's `main` or (F79, user 2026-12-04) an open upload
    /// alike, not a joke character (Random leaves those out too).
    fn of(e: &modstore::Entry) -> Option<Self> {
        let m = &e.meta;
        (m.kind.is_character() && m.source != crate::mods::JOKE && !m.id.is_empty()).then(|| StoreFoe {
            id: m.id.clone(),
            key: e.key(),
            name: m.name.clone(),
            costumes: m.costumes.map_or(1, |n| n.max(1) as usize),
            style: m.style.unwrap_or(0),
        })
    }
}

/// The catalog the day draws from: the store listing's characters it can draw, one per id (F79: the one on `main`
/// before an open upload, then the first key in order, so two players' listings in any order give the same one), in
/// key order.
pub(super) fn catalog(list: &[modstore::Entry]) -> Vec<StoreFoe> {
    let mut v: Vec<(bool, StoreFoe)> = list.iter().filter_map(|e| Some((!e.verified, StoreFoe::of(e)?))).collect();
    v.sort_by(|a, b| (a.0, &a.1.key).cmp(&(b.0, &b.1.key)));
    let mut seen = std::collections::HashSet::new();
    let mut v: Vec<StoreFoe> = v.into_iter().map(|(_, f)| f).filter(|f| seen.insert(f.id.clone())).collect();
    v.sort_by(|a, b| a.key.cmp(&b.key));
    v
}

/// A day's computer players: each tier's (character, costume) and its team run's second one, and the store
/// characters among them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(in crate::play::main_menu) struct Lineup {
    pub day: String,
    pub foes: Vec<(Char, usize)>,
    pub pairs: Vec<(Char, usize)>,
    #[serde(default)]
    pub store: Vec<StoreFoe>,
}

/// F79: day `day`'s (YYYYMMDD) Modded daily computer players, all from the store's `catalog`: each character's place
/// in the day's draw comes from the date and its own store key alone, so the same catalog (in any order) gives every
/// machine the same players, and a character added to the store moves the day's players only if it draws in among
/// them. A catalog smaller than the day's ten places goes round again (a tier's two players never the same character
/// while there are two, nor in the same costume while it has two). An empty catalog: the Modded daily's own stock
/// draw ([`fallback`]).
pub(super) fn lineup(day: &str, catalog: &[StoreFoe]) -> Lineup {
    lineup_styled(day, catalog, &team_styles())
}

/// F95: [`lineup`] with the disc characters' play styles `styles`: a tier's second player the first after its place in
/// the draw whose style pairs with the tier's first player's (the store's styles); none in the catalog: a stock
/// character that pairs ([`stock_mate`]).
pub(super) fn lineup_styled(day: &str, catalog: &[StoreFoe], styles: &TeamStyles) -> Lineup {
    if catalog.is_empty() {
        return fallback(day);
    }
    let mut pool: Vec<(u64, &StoreFoe)> = catalog.iter().map(|f| (score(&format!("hst-daily/modded/1/{day}/mod/{}", f.key)), f)).collect();
    pool.sort_by(|a, b| (a.0, &a.1.key).cmp(&(b.0, &b.1.key)));
    let n = pool.len();
    let costume = |f: &StoreFoe, place: usize| Dice::new(seed_of(&format!("hst-daily/modded/1/{day}/mod/{}/costume/{place}", f.key))).below(f.costumes.max(1));
    let foes: Vec<&StoreFoe> = (0..TIERS).map(|t| pool[t % n].1).collect();
    let pairs: Vec<Option<&StoreFoe>> = (0..TIERS)
        .map(|t| {
            let i = (TIERS + t) % n;
            let fits = |f: &StoreFoe| (n == 1 || f.id != foes[t].id) && team_allowed(TeamStyle::of(foes[t].style as usize), TeamStyle::of(f.style as usize));
            (0..n).map(|k| pool[(i + k) % n].1).find(|f| fits(f))
        })
        .collect();
    let foe_picks: Vec<(Char, usize)> = foes.iter().enumerate().map(|(t, f)| (Char::Mod(f.id.clone()), costume(f, t))).collect();
    let pair_picks = pairs
        .iter()
        .enumerate()
        .map(|(t, f)| {
            let Some(f) = f else { return stock_mate(day, t, TeamStyle::of(foes[t].style as usize), styles) };
            let k = costume(f, TIERS + t);
            // the tier's first player is the same character: another costume when it has one
            let k = if foes[t].id == f.id && foe_picks[t].1 == k { (k + 1) % f.costumes.max(1) } else { k };
            (Char::Mod(f.id.clone()), k)
        })
        .collect();
    let mut store: Vec<StoreFoe> = Vec::new();
    for f in foes.iter().copied().chain(pairs.iter().flatten().copied()) {
        if !store.iter().any(|s| s.id == f.id) {
            store.push(f.clone());
        }
    }
    Lineup { day: day.to_string(), foes: foe_picks, pairs: pair_picks, store }
}

/// F95: tier `t`'s second player when no store character pairs with its first (of style `with`): the Modded daily's
/// stock draw's own for that tier if it pairs, else the first stock character that does, on that draw's costume.
fn stock_mate(day: &str, t: usize, with: TeamStyle, styles: &TeamStyles) -> (Char, usize) {
    let own = team_pairs_styled(day, true, styles)[t];
    let c = Some(own.0).into_iter().chain(0..CHARS).find(|&c| team_allowed(with, styles.disc(c))).unwrap_or(own.0);
    (Char::Disc(c), own.1)
}

/// A character's place in the day's draw: its name's hash, well mixed (names that differ only at their end, as
/// "disc/3" and "disc/4", would otherwise draw side by side).
fn score(text: &str) -> u64 {
    let mut z = seed_of(text).wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// The stock draw from before the store's characters (still a Team up run's).
fn stock(day: &str) -> Lineup {
    disc_draw(day, false)
}

/// F79: the Modded daily's stock characters, from its own draw ([`tiers_for`]): its players with no catalog, and
/// where a store character can't be fetched.
pub(super) fn fallback(day: &str) -> Lineup {
    disc_draw(day, true)
}

/// The disc characters of day `day`'s Stock draw, or (`modded`) of the Modded daily's.
fn disc_draw(day: &str, modded: bool) -> Lineup {
    let disc = |(c, k): (usize, usize)| (Char::Disc(c), k);
    let (foes, pairs) = (tiers_for(day, modded).into_iter().map(|t| disc(t.foe)), team_pairs_for(day, modded).into_iter().map(disc));
    Lineup { day: day.to_string(), foes: foes.collect(), pairs: pairs.collect(), store: Vec::new() }
}

impl Lineup {
    /// Mod character `id` (it couldn't be fetched, or doesn't play here) replaced wherever it plays by a stock
    /// character the date picks: the Modded daily's stock draw's own for that place ([`fallback`]), unless the
    /// lineup has it already, else that draw's first that isn't in it; on its costume of that draw.
    pub(super) fn stock_for(&mut self, id: &str) {
        self.stock_for_styled(id, &team_styles());
    }

    /// F95: [`Self::stock_for`] by the disc characters' play styles `styles`: a stock character that pairs with its
    /// teammate, where one does.
    pub(super) fn stock_for_styled(&mut self, id: &str, styles: &TeamStyles) {
        let st = fallback(&self.day);
        let order: Vec<(Char, usize)> = st.foes.iter().chain(&st.pairs).cloned().chain((0..CHARS).map(|c| (Char::Disc(c), 0))).collect();
        for i in 0..2 * TIERS {
            let slot = if i < TIERS { self.foes.get(i) } else { self.pairs.get(i - TIERS) };
            if !matches!(slot, Some((Char::Mod(m), _)) if m == id) {
                continue;
            }
            let own = if i < TIERS { st.foes.get(i) } else { st.pairs.get(i - TIERS) };
            let taken = |c: &Char| self.foes.iter().chain(&self.pairs).any(|(x, _)| x == c);
            // F95: only one whose play style pairs with its teammate's
            let fits = |c: &Char| self.mate_fits(i, c, styles);
            let free = |c: &Char| !taken(c) && fits(c);
            let pick = own.filter(|(c, _)| free(c)).or_else(|| order.iter().find(|(c, _)| free(c))).or_else(|| order.iter().find(|(c, _)| fits(c)));
            let pick = pick.cloned().unwrap_or((Char::Disc(0), 0));
            if i < TIERS {
                self.foes[i] = pick;
            } else {
                self.pairs[i - TIERS] = pick;
            }
        }
        self.store.retain(|f| f.id != id);
    }

    /// F95: whether `c` in place `i` (a tier's first player, then the second players) pairs with its teammate (a store
    /// character by the store's style, a stock one by the disc's).
    fn mate_fits(&self, i: usize, c: &Char, styles: &TeamStyles) -> bool {
        let mate = if i < TIERS { self.pairs.get(i) } else { self.foes.get(i - TIERS) };
        let style = |c: &Char| match c {
            Char::Disc(d) => styles.disc(*d),
            Char::Mod(m) => TeamStyle::of(self.store_foe(m).map_or(0, |f| f.style as usize)),
        };
        mate.is_none_or(|(m, _)| team_allowed(style(m), style(c)))
    }

    /// Tier `t`'s computer players (the first; a doubles tier's second too).
    pub(super) fn at(&self, t: usize, doubles: bool) -> Vec<(Char, usize)> {
        let pair = doubles.then(|| self.pairs.get(t).cloned()).flatten();
        self.foes.get(t).cloned().into_iter().chain(pair).collect()
    }

    /// A store character of the lineup by its id.
    pub(super) fn store_foe(&self, id: &str) -> Option<&StoreFoe> {
        self.store.iter().find(|f| f.id == id)
    }
}

/// A computer player as the page shows it: the roster's character when it's on it (its preview drawn), its name, its
/// costume.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Shown {
    pub who: Option<Who>,
    pub name: String,
    pub costume: usize,
}

/// A store download a tier waits on: the store keys under way (with their ids), and whether the Reload that brings
/// them onto the roster is going.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fetch {
    pub keys: Vec<(String, String)>,
    pub reloading: bool,
}

impl Menu {
    /// Whether the day's draw takes the store's characters: F70/F79 the Modded daily's (Singles and Doubles; the Stock
    /// daily's and a Team up run's: stock).
    fn daily_store_kind(&self) -> bool {
        !self.net.daily.stock(self.net.daily.kind())
    }

    /// The lineup the shown run plays: the day's (F79: the Modded daily's own stock draw until it's drawn; the stock
    /// draw on the Stock daily and a Team up run's page).
    pub(super) fn daily_lineup(&self) -> Lineup {
        let d = &self.net.daily;
        match &d.saved.lineup {
            Some(l) if l.day == d.saved.day && self.daily_store_kind() => l.clone(),
            _ if self.daily_store_kind() => fallback(&d.saved.day),
            _ => stock(&d.saved.day),
        }
    }

    /// Mod character `id` on the roster, playable as a computer player (installed here, a character of its own, a
    /// costume that loads).
    fn daily_mod_here(&self, id: &str) -> Option<usize> {
        let i = (0..self.own_mods()).find(|&i| self.mods[i].id == id && self.mods[i].costume_of.is_none())?;
        (0..self.mods[i].costumes.len()).any(|k| !self.broken.contains(&(i, k))).then_some(i)
    }

    /// Tier `t`'s computer players as the page shows them.
    pub(super) fn daily_shown(&self, t: usize) -> Vec<Shown> {
        let l = self.daily_lineup();
        l.at(t, self.net.daily.kind() != Kind::Singles)
            .into_iter()
            .map(|(c, k)| match c {
                Char::Disc(ch) => Shown { who: Some(Who::Disc(ch)), name: char_name(ch).to_string(), costume: k },
                Char::Mod(id) => match self.daily_mod_here(&id) {
                    Some(i) => Shown { who: Some(Who::Mod(i)), name: self.mods[i].name.clone(), costume: k.min(self.mods[i].costumes.len().saturating_sub(1)) },
                    None => Shown { who: None, name: l.store_foe(&id).map_or(id.clone(), |f| f.name.clone()), costume: k },
                },
            })
            .collect()
    }

    /// Tier `t`'s match: the day's tier with the lineup's computer players in it (a mod character on its own AI row;
    /// one not here yet stays the stock draw's until it is).
    pub(super) fn daily_setup_at(&self, t: usize) -> Option<Setup> {
        let d = &self.net.daily;
        // F79: the Modded daily's tiers from its own draw
        let modded = self.daily_store_kind();
        let mut s = match d.kind() {
            Kind::Singles => tiers_for(&d.saved.day, modded).get(t).map(setup_of),
            Kind::Doubles | Kind::Team => team_setup_for(&d.saved.day, t, modded),
        }?;
        if !self.daily_store_kind() {
            return Some(s);
        }
        for (c, (who, k)) in s.cpus.iter_mut().zip(self.daily_lineup().at(t, d.kind() == Kind::Doubles)) {
            let (row, costume) = match who {
                Char::Disc(ch) => (ch, k.min(COSTUMES - 1)),
                Char::Mod(id) => match self.daily_mod_here(&id) {
                    Some(i) => (self.mods[i].ai_row.min(CHARS - 1), k.min(self.mods[i].costumes.len().saturating_sub(1))),
                    None => continue,
                },
            };
            c.character = row as u8;
            c.costume = Some(costume as u8);
            c.setup = (c.setup & !0xff) | u32::from(hst_sim::ai::menu_row(row as u8, costume.min(COSTUMES - 1) as u8));
        }
        Some(s)
    }

    /// The shown run's next match (`None`: the run is over).
    pub(in crate::play::main_menu) fn daily_next_setup(&self) -> Option<Setup> {
        self.daily_setup_at(self.net.daily.next_tier()?)
    }

    /// The tier's mod characters on their seats (the computer players' seats from `first`), after the stock draw's
    /// were seated there.
    pub(super) fn daily_seat_store_foes(&mut self, first: usize) {
        let Some(t) = self.net.daily.next_tier() else { return };
        let shown = self.daily_shown(t);
        for (q, f) in shown.iter().enumerate() {
            if let (Some(w @ Who::Mod(_)), p) = (f.who, first + q)
                && p < 4
            {
                let ready = self.players[p].ready;
                self.put(p, Some(w));
                (self.players[p].costume, self.players[p].ready) = (f.costume, ready);
            }
        }
    }

    /// The day's lineup drawn once the store's listing is in (asked for here; the store not reached: the stock
    /// draw), unless a run of the day has started on the one kept.
    fn daily_draw_lineup(&mut self) {
        let d = &self.net.daily;
        let started = d.modded_started();
        if d.saved.lineup.as_ref().is_some_and(|l| l.day == d.saved.day && (started || d.drawn)) {
            return;
        }
        let list = super::super::mods_screen::store_list(self).map(catalog);
        let list = match list {
            Some(l) => l,
            None if cfg!(test) => Vec::new(),
            None => return self.want_store(),
        };
        let d = &mut self.net.daily;
        d.saved.lineup = Some(lineup(&d.saved.day, &list));
        d.drawn = true;
        save(&d.saved);
    }

    /// Before tier `t` starts: its mod characters not on this machine are fetched from the store (true: a download is
    /// under way, the tier waits); one the store doesn't list is replaced by a stock one at once.
    pub(super) fn daily_fetch_start(&mut self, out: &mut Vec<Effect>) -> bool {
        if !self.daily_store_kind() || self.net.daily.fetch.is_some() {
            return self.net.daily.fetch.is_some();
        }
        // the store's listing still on its way: the tier waits for the day's draw rather than keep the stock one
        let d = &self.net.daily;
        let started = d.modded_started();
        let drawn = d.saved.lineup.as_ref().is_some_and(|l| l.day == d.saved.day && (started || d.drawn));
        if !drawn && super::super::mods_screen::store_reading(self) {
            return true;
        }
        let Some(t) = self.net.daily.next_tier() else { return false };
        let mut l = self.daily_lineup();
        let mut keys = Vec::new();
        for (c, _) in l.at(t, self.net.daily.kind() == Kind::Doubles) {
            let Char::Mod(id) = c else { continue };
            if self.daily_mod_here(&id).is_some() {
                continue;
            }
            match l.store_foe(&id).map(|f| f.key.clone()).filter(|k| self.store_install_key(k, out)) {
                Some(key) => keys.push((key, id)),
                None => l.stock_for(&id),
            }
        }
        let d = &mut self.net.daily;
        d.saved.lineup = Some(l);
        save(&d.saved);
        if keys.is_empty() {
            return false;
        }
        d.fetch = Some(Fetch { keys, reloading: false });
        true
    }

    /// Every frame: the day's lineup drawn while the page is up; a tier's downloads followed (each one done, or
    /// failed and replaced by a stock character), the Reload that brings them onto the roster started, and once it's
    /// done the roster opened for the tier (the page still up).
    pub(super) fn daily_store_frame(&mut self, out: &mut Vec<Effect>) {
        if self.daily_page_up() && self.daily_store_kind() {
            self.daily_draw_lineup();
        }
        let Some(f) = self.net.daily.fetch.clone() else { return };
        if f.reloading {
            if super::super::mods_screen::store_reloading(self) {
                return;
            }
            self.net.daily.fetch = None;
            let mut l = self.daily_lineup();
            for (_, id) in &f.keys {
                if self.daily_mod_here(id).is_none() {
                    l.stock_for(id);
                }
            }
            self.net.daily.saved.lineup = Some(l);
            save(&self.net.daily.saved);
            if self.screen == Screen::Online && self.net.daily.open {
                self.daily_pick(out);
            }
            return;
        }
        let jobs: Vec<Option<&'static str>> = f.keys.iter().map(|(k, _)| super::super::mods_screen::store_job(self, k)).collect();
        if jobs.iter().any(|j| matches!(j, Some("Queued" | "Downloading"))) {
            return;
        }
        // one in: the Reload brings it onto the roster (none: the failed ones become stock characters at its end)
        if jobs.contains(&Some("Installed")) {
            self.reload_live();
        }
        self.net.daily.fetch = Some(Fetch { reloading: true, ..f });
    }

    /// A board entry's character's name (a mod character not installed here: its id).
    pub(super) fn daily_id_name(&self, c: &board::CharId) -> String {
        match c {
            board::CharId::Disc(ch) => char_name(*ch as usize).to_string(),
            board::CharId::Mod(id) => (0..self.own_mods()).find(|&i| self.mods[i].id == *id).map_or_else(|| id.clone(), |i| self.mods[i].name.clone()),
        }
    }

    /// The page's note while a tier waits on the store: what's downloading and how far it's got.
    pub(super) fn daily_fetch_note(&self) -> Option<String> {
        let f = self.net.daily.fetch.as_ref()?;
        if f.reloading {
            return Some("Bringing the new players onto the roster...".into());
        }
        let l = self.daily_lineup();
        let names: Vec<String> = f.keys.iter().map(|(_, id)| l.store_foe(id).map_or(id.clone(), |s| s.name.clone())).collect();
        let how = f.keys.iter().find_map(|(k, _)| super::super::mods_screen::store_job_words(self, k)).unwrap_or_default();
        Some(format!("Getting {} from the mod store for this tier. {how}", names.join(" & ")).trim_end().to_string())
    }
}
