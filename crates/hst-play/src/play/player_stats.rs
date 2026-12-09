//! F23: career stats, the end-of-match stats ([`hst_sim::stats`]) of every match a human played, summed per player
//! name and kept as `saves/career.json` (in the browser the page's storage). The Clubhouse's player card shows them.
//!
//! Kept as counts, never as rates, so a rate over many matches is the total's (sweet-spot hits over all shots, not
//! the average of each match's percentage). Off the sim path: the match end only hands its counts over
//! ([`ended`]); they are added and written in `Update`, once per finished match.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Mutex;

use super::name_tags::Names;
use super::{Game, Pads};
use crate::Args;

/// One player's totals over every match they finished.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Career {
    pub matches: u32,
    pub wins: u32,
    pub points_won: u32,
    pub missed: u32,
    pub double_faults: u32,
    pub aces: u32,
    /// Every shot struck, and the sweet-spot ones among them.
    pub hits: u32,
    pub sweet: u32,
    /// Shots from a rally's third on, and those struck near the net.
    pub late: u32,
    pub net: u32,
    /// Ground strokes and volleys, and the forehand ones among them.
    pub strokes: u32,
    pub forehands: u32,
    /// The fastest serve (km/h, as the stats screen reads it) and the character who hit it.
    pub fastest_kmh: f32,
    pub fastest_by: String,
}

fn pct(n: u32, of: u32) -> f32 {
    if of == 0 { 0.0 } else { n as f32 * 100.0 / of as f32 }
}

impl Career {
    /// One match's counts added: `won` whether their team won it, `who` the character they played.
    pub fn add(&mut self, p: &hst_sim::stats::Player, won: bool, who: &str) {
        self.matches += 1;
        self.wins += won as u32;
        self.points_won += p.points_won;
        self.missed += p.missed();
        self.double_faults += p.double_faults;
        self.aces += p.aces;
        self.hits += p.hits;
        self.sweet += p.sweet;
        self.late += p.late;
        self.net += p.net;
        self.strokes += p.hits.saturating_sub(p.serves_struck + p.dives + p.smashes);
        self.forehands += p.forehands;
        if p.fastest_kmh > self.fastest_kmh {
            self.fastest_kmh = p.fastest_kmh;
            self.fastest_by = who.to_string();
        }
    }

    pub fn sweet_pct(&self) -> f32 {
        pct(self.sweet, self.hits)
    }

    pub fn net_pct(&self) -> f32 {
        pct(self.net, self.late)
    }

    pub fn forehand_pct(&self) -> f32 {
        pct(self.forehands, self.strokes)
    }

    /// The fastest serve in mph, as the stats screen shows it (whole km/h, then converted).
    pub fn fastest_mph(&self) -> f32 {
        (hst_sim::ps2::F((self.fastest_kmh.clamp(0.0, 999.0) as i32) as f32) * 0.62137).0
    }

    /// The card's rows, label then value: matches, points won, sweet spot, net play, forehand, missed shots, double
    /// faults, fastest serve and who hit it.
    pub fn rows(&self) -> [(&'static str, String); 8] {
        let serve = if self.fastest_kmh > 0.0 {
            format!("{:.0} mph {}", self.fastest_mph(), self.fastest_by).trim_end().to_string()
        } else {
            "-".into()
        };
        [
            ("Matches played", format!("{} ({} won)", self.matches, self.wins)),
            ("Fastest serve", serve),
            ("Points won", self.points_won.to_string()),
            ("Sweet spot hits", format!("{:.0}%", self.sweet_pct())),
            ("Net play rate", format!("{:.0}%", self.net_pct())),
            ("Forehand shots", format!("{:.0}%", self.forehand_pct())),
            ("Missed shots", self.missed.to_string()),
            ("Double faults", self.double_faults.to_string()),
        ]
    }
}

/// Every player's career by name.
pub type Careers = BTreeMap<String, Career>;

/// A finished match's counts, waiting for `Update` to add them.
struct Ended {
    players: [hst_sim::stats::Player; 4],
    winner: usize,
    humans: Vec<bool>,
}

static ENDED: Mutex<Option<Ended>> = Mutex::new(None);
/// The careers, read once at start and as last written (the main menu card reads them every frame).
static SAVED: Mutex<Option<Careers>> = Mutex::new(None);

/// The match is over (`winner` the winning team): its counts, before the stats are cleared for the next one.
pub(super) fn ended(g: &Game, winner: usize) {
    let e = Ended { players: g.match_stats.players, winner, humans: g.humans.clone() };
    *ENDED.lock().unwrap_or_else(|e| e.into_inner()) = Some(e);
}

/// Player `name`'s career, if they've finished a match.
pub fn career(name: &str) -> Option<Career> {
    let mut s = SAVED.lock().unwrap_or_else(|e| e.into_inner());
    s.get_or_insert_with(read).get(name).cloned()
}

/// F114: the careers read again from the save at next use (the cloud save wrote a newer copy).
pub fn reread() {
    *SAVED.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

fn read() -> Careers {
    super::save_game::career::read().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// The name a human's stats go under: theirs, else their seat's ("Player 1").
fn key(name: Option<&str>, slot: usize) -> String {
    name.map_or_else(|| format!("Player {}", slot + 1), str::to_string)
}

/// Each human's counts added to `all`: `names[p]` and `chars[p]` player `p`'s name (key) and character.
fn add_match(all: &mut Careers, players: &[hst_sim::stats::Player], winner: usize, humans: &[bool], names: &[String], chars: &[String]) {
    for (p, s) in players.iter().enumerate() {
        if humans.get(p) != Some(&true) {
            continue;
        }
        let (Some(name), Some(who)) = (names.get(p), chars.get(p)) else { continue };
        all.entry(name.clone()).or_default().add(s, p & 1 == winner, who);
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, commit);
}

/// Once per finished match (its result shown): the humans' counts added and the careers written.
fn commit(
    g: Res<Game>,
    pads: Res<Pads>,
    args: Res<Args>,
    names: Option<Res<Names>>,
    mods: Option<Res<crate::mods::MatchMod>>,
    mut done: Local<bool>,
) {
    if g.match_stats.result.is_none() {
        *done = false;
        return;
    }
    if *done {
        return;
    }
    *done = true;
    let Some(e) = ENDED.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    let n = g.players.len().min(4);
    let keys: Vec<String> = (0..n).map(|p| key(names.as_deref().and_then(|s| s.get(p)), pads.slot_of(p, n).unwrap_or(p))).collect();
    let chars: Vec<String> = (0..n).map(|p| super::match_stats::character_name(&args, mods.as_deref(), p)).collect();
    let mut s = SAVED.lock().unwrap_or_else(|e| e.into_inner());
    let all = s.get_or_insert_with(read);
    add_match(all, &e.players[..n], e.winner, &e.humans, &keys, &chars);
    match serde_json::to_string(all) {
        Ok(t) => {
            if let Err(err) = super::save_game::career::write(&t) {
                warn!("career.json: {err}");
            }
        }
        Err(err) => warn!("career.json: {err}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hst_sim::stats::Player;

    fn match_counts(points: u32, hits: u32, sweet: u32, late: u32, net: u32, forehands: u32, kmh: f32) -> Player {
        Player { points_won: points, hits, sweet, late, net, forehands, serves_struck: 10, outs: 3, net_outs: 1, double_faults: 2, aces: 1, fastest_kmh: kmh, ..Default::default() }
    }

    /// Two matches summed as counts: the rates are the totals', not the average of each match's.
    #[test]
    fn two_matches_sum_their_rates() {
        let mut all = Careers::new();
        let humans = [true, false];
        let names = ["Ann".to_string(), "Player 2".to_string()];
        let a = [match_counts(20, 50, 10, 20, 5, 20, 150.0), Player::default()];
        let b = [match_counts(30, 150, 90, 60, 45, 70, 180.0), Player::default()];
        add_match(&mut all, &a, 0, &humans, &names, &["Jun".into(), "Kent".into()]);
        add_match(&mut all, &b, 1, &humans, &names, &["Carol".into(), "Kent".into()]);
        assert_eq!(all.len(), 1, "the computer player isn't kept");
        let c = &all["Ann"];
        assert_eq!((c.matches, c.wins, c.points_won, c.missed, c.double_faults, c.aces), (2, 1, 50, 8, 4, 2));
        // 100 of 200 shots, 50 of 80 late shots, 90 of (40 + 140) strokes
        assert_eq!(c.sweet_pct(), 50.0);
        assert_eq!(c.net_pct(), 62.5);
        assert_eq!(c.forehand_pct(), 50.0);
        assert_eq!((c.fastest_kmh, c.fastest_by.as_str()), (180.0, "Carol"));
        let rows = c.rows();
        assert_eq!(rows[0].1, "2 (1 won)");
        assert_eq!(rows[1].1, "112 mph Carol");
        assert_eq!(rows[3].1, "50%");
    }

    #[test]
    fn a_career_round_trips() {
        let mut all = Careers::new();
        all.entry("Ann".into()).or_default().add(&match_counts(1, 2, 1, 1, 0, 1, 99.0), true, "Jun");
        let t = serde_json::to_string(&all).unwrap();
        assert_eq!(serde_json::from_str::<Careers>(&t).unwrap(), all);
    }

    #[test]
    fn a_nameless_human_goes_under_their_seat() {
        assert_eq!(key(None, 1), "Player 2");
        assert_eq!(key(Some("Bo"), 1), "Bo");
    }
}
