//! F8: Tournament mode's cup (concept K2, option A: a knockout cup). Entrants by name only; F10: the two people in a
//! match pick their characters on the select before it (a computer player's side is picked at random), and the cup
//! keeps only what each entrant played last, for its faces. F68: the cup sizes itself to the people in it (the smallest
//! draw everyone fits), with no computer players. One shuffle places everyone (its own
//! seed, never a match's generators); with fewer entrants than the draw has lines, the lines left are byes, each
//! against a different entrant, so nobody meets nobody. Lose once and you're out. The cup is kept as text between its
//! matches (`save_game::cup`).
//!
//! Nothing here draws or reads the screen: the front-end's Tournament pages (`main_menu/tournament_screen.rs`) show it.

use serde::{Deserialize, Serialize};

/// The draw sizes: lines in the first round (F68: 2 is just a final).
pub const SIZES: [usize; 4] = [2, 4, 8, 16];
/// The disc characters and the costumes each has.
pub const CHARS: usize = 14;
pub const COSTUMES: usize = 10;
/// Longest name kept (the menus' name entry's).
pub const NAME_MAX: usize = 12;

/// Someone in the cup: a person by name, or a computer player.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entrant {
    /// The person's name; empty for a computer player.
    pub name: String,
    /// F9: online, the machine (its lobby peer) a person plays on; empty: the host's (and every name offline).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub peer: String,
    /// B856: in a doubles cup, the team's second person (`name` is the first's); empty: not named yet. A cup saved
    /// with one name per team reads back with this blank.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mate: String,
}

impl Entrant {
    pub fn person(name: &str) -> Self {
        Entrant { name: name.to_string(), peer: String::new(), mate: String::new() }
    }

    /// A computer player (only cups saved before F68 have them).
    #[cfg(test)]
    pub fn computer() -> Self {
        Entrant { name: String::new(), peer: String::new(), mate: String::new() }
    }

    /// F9: a person in an online cup, who plays on machine `peer`.
    pub fn on(name: &str, peer: &str) -> Self {
        Entrant { name: name.to_string(), peer: peer.to_string(), mate: String::new() }
    }

    pub fn human(&self) -> bool {
        !self.name.is_empty()
    }

    /// The name shown: the person's, or Computer.
    pub fn shown(&self) -> &str {
        if self.human() { &self.name } else { "Computer" }
    }

    /// B856: a doubles team's two people as one line, "Ana & Bo" (the first alone while the second is unnamed).
    pub fn pair(&self) -> String {
        if self.mate.is_empty() { self.shown().to_string() } else { format!("{} & {}", self.shown(), self.mate) }
    }

    /// B856: a team's person `i` (0 the first, 1 the second), if named.
    pub fn person_name(&self, i: usize) -> Option<&str> {
        let n = if i == 0 { &self.name } else { &self.mate };
        (self.human() && i < 2 && !n.is_empty()).then_some(n.as_str())
    }
}

/// What a match between two computer players does: asks first, is shown, or is played out unseen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CpuMatches {
    #[default]
    Ask,
    Watch,
    Skip,
}

impl CpuMatches {
    pub const ALL: [CpuMatches; 3] = [CpuMatches::Ask, CpuMatches::Watch, CpuMatches::Skip];

    pub fn word(self) -> &'static str {
        match self {
            CpuMatches::Ask => "Ask",
            CpuMatches::Watch => "Watch",
            CpuMatches::Skip => "Skip",
        }
    }
}

/// How the cup's matches are played.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rules {
    /// Sets in the match (1, 3 or 5: best of), games to win a set.
    pub sets: i32,
    pub games: i32,
    /// The rounds' court (`None`: a random one each round) and the final's.
    pub court: Option<usize>,
    pub final_court: Option<usize>,
    pub cpu: CpuMatches,
    /// F61: a doubles cup: each entrant is a team (one name, two characters), every match plays as doubles.
    #[serde(default)]
    pub doubles: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Rules { sets: 1, games: 4, court: None, final_court: None, cpu: CpuMatches::Ask, doubles: false }
    }
}

/// The cup before its draw: who's playing, the draw size, the rules (the Who's playing? page).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub entrants: Vec<Entrant>,
    pub size: usize,
    pub rules: Rules,
}

impl Default for Entry {
    fn default() -> Self {
        let mut e = Entry { entrants: Vec::new(), size: SIZES[0], rules: Rules::default() };
        e.fill();
        e
    }
}

impl Entry {
    /// An entry for these names, in the smallest draw they fit (F68: the lines left over are byes).
    #[cfg(test)]
    pub fn with_names(names: &[&str]) -> Self {
        let mut e = Entry { entrants: names.iter().map(|n| Entrant::person(n)).collect(), size: SIZES[0], rules: Rules::default() };
        e.fill();
        e
    }

    pub fn people(&self) -> usize {
        self.entrants.iter().filter(|e| e.human()).count()
    }

    pub fn computers(&self) -> usize {
        self.entrants.len() - self.people()
    }

    /// F68: the cup sized to the people in it: no computer players, the draw the smallest everyone fits, the lines left
    /// over byes.
    pub fn fill(&mut self) {
        self.entrants.retain(Entrant::human);
        self.size = smallest(self.entrants.len());
    }

    /// F9: an online cup's entry: the lobby's people (name, machine) in order, in the smallest draw they fit.
    pub fn online(people: &[(String, String)]) -> Self {
        let entrants: Vec<Entrant> = people.iter().take(SIZES[SIZES.len() - 1]).map(|(n, p)| Entrant::on(n, p)).collect();
        let mut e = Entry { size: smallest(entrants.len()), entrants, rules: Rules::default() };
        e.fill();
        e
    }

    /// A person added on a new line (the draw grows when it's full). `false`: the cup is full of people.
    pub fn add(&mut self, name: &str) -> bool {
        if self.people() >= SIZES[SIZES.len() - 1] {
            return false;
        }
        self.add_entrant(Entrant::person(name))
    }

    /// B856: a person into a doubles cup: the second of the first team still one short, else a new team (`add`).
    /// Singles: `add`. `Some(team)`: where they went; `None`: the cup is full.
    pub fn add_person(&mut self, name: &str) -> Option<usize> {
        if self.rules.doubles && let Some(i) = self.entrants.iter().position(|e| e.human() && e.mate.is_empty()) {
            self.entrants[i].mate = name.to_string();
            return Some(i);
        }
        self.add(name).then(|| self.people() - 1)
    }

    /// F9: `add` for an entrant who may play on another machine.
    pub fn add_entrant(&mut self, e: Entrant) -> bool {
        if self.people() >= SIZES[SIZES.len() - 1] {
            return false;
        }
        // people in the order they were added
        let at = self.people();
        self.entrants.insert(at, e);
        self.fill();
        true
    }

    /// Entrant `i` taken out of the draw; the cup shrinks to the smallest draw the rest fit. `false`: no such line.
    pub fn remove(&mut self, i: usize) -> bool {
        if i >= self.entrants.len() {
            return false;
        }
        self.entrants.remove(i);
        self.fill();
        true
    }

    /// B859a: the people list: everyone named, one per person, in the order added (in doubles each team's first person,
    /// then its second).
    pub fn people_names(&self) -> Vec<String> {
        self.entrants.iter().filter(|e| e.human()).flat_map(|e| std::iter::once(e.name.clone()).chain((!e.mate.is_empty()).then(|| e.mate.clone()))).collect()
    }

    /// B866: the people list with each person's machine (`peer`; empty: the host's, a typed name), in its order.
    pub fn people_on(&self) -> Vec<(String, String)> {
        self.entrants
            .iter()
            .filter(|e| e.human())
            .flat_map(|e| std::iter::once((e.name.clone(), e.peer.clone())).chain((!e.mate.is_empty()).then(|| (e.mate.clone(), String::new()))))
            .collect()
    }

    /// B859a: the people list put back on the cup's lines in order: one person to a line in singles, two in doubles (an
    /// odd one out alone, with a computer partner), in the smallest draw they fit (F68). `false`: more than the biggest cup holds, nothing changed. B866: each person keeps their machine. A line
    /// plays on one machine, so in doubles a person joins the team still one short on their own machine (typed names
    /// and the host's own lobby person share the host's), else starts a new one; a lobby person leads their team, so a
    /// friend on another machine keeps a computer partner.
    pub fn set_people_on(&mut self, people: &[(String, String)]) -> bool {
        let mut lines: Vec<Entrant> = Vec::new();
        for (name, peer) in people {
            let open = lines.iter_mut().find(|l| self.rules.doubles && l.mate.is_empty() && same_machine(&l.peer, peer));
            match open {
                Some(l) if peer.is_empty() => l.mate = name.clone(),
                Some(l) => *l = Entrant { mate: std::mem::take(&mut l.name), ..Entrant::on(name, peer) },
                None => lines.push(Entrant::on(name, peer)),
            }
        }
        if lines.len() > SIZES[SIZES.len() - 1] {
            return false;
        }
        self.entrants = lines;
        self.fill();
        true
    }

    /// B866: the line person `j` of the people list is on, and whether they're its second (a doubles mate).
    pub fn person_line(&self, j: usize) -> Option<(usize, bool)> {
        let mut k = 0;
        for (i, e) in self.entrants.iter().enumerate().filter(|(_, e)| e.human()) {
            let n = 1 + !e.mate.is_empty() as usize;
            if j < k + n {
                return Some((i, j > k));
            }
            k += n;
        }
        None
    }

    /// B859a: another person still fits (in doubles a team one short takes them, or a new team's line).
    pub fn room(&self) -> bool {
        self.people() < SIZES[SIZES.len() - 1] || self.rules.doubles && self.entrants.iter().any(|e| e.human() && e.mate.is_empty())
    }

    /// B859a: person `j` of the people list renamed.
    pub fn rename_person(&mut self, j: usize, name: &str) -> bool {
        if !self.rules.doubles {
            // singles: the line itself, so an online person keeps their machine
            let Some(e) = self.entrants.get_mut(j).filter(|e| e.human()) else { return false };
            e.name = name.to_string();
            return true;
        }
        let mut people = self.people_on();
        let Some(n) = people.get_mut(j) else { return false };
        n.0 = name.to_string();
        self.set_people_on(&people)
    }

    /// B859a: person `j` of the people list taken out (in doubles the people after them close up).
    pub fn remove_person(&mut self, j: usize) -> bool {
        if !self.rules.doubles {
            return j < self.people() && self.remove(j);
        }
        let mut people = self.people_on();
        if j >= people.len() {
            return false;
        }
        people.remove(j);
        self.set_people_on(&people)
    }

    /// B859a: singles ↔ doubles, the people list kept. `false`: they don't fit singles' biggest cup, unchanged.
    pub fn toggle_doubles(&mut self) -> bool {
        let people = self.people_on();
        self.rules.doubles = !self.rules.doubles;
        if self.set_people_on(&people) {
            return true;
        }
        self.rules.doubles = !self.rules.doubles;
        false
    }

    /// B859b: the entry with its doubles teams made at random: the people list shuffled with `seed` (the menu's dice,
    /// never a match's) and paired in that order, an odd one out with a computer partner. B867: online, each person
    /// keeps their machine: the people on the host's (typed names, the host's own lobby person) are shuffled and
    /// paired, a friend on their own machine keeps a computer partner. Singles as it is.
    pub fn paired(&self, seed: u64) -> Entry {
        let mut e = self.clone();
        if !e.rules.doubles {
            return e;
        }
        let (mut host, away): (Vec<_>, Vec<_>) = e.people_on().into_iter().partition(|(_, peer)| same_machine(peer, ""));
        Dice::new(seed).shuffle(&mut host);
        host.extend(away);
        e.set_people_on(&host);
        e
    }

    /// The lines with nobody on them.
    pub fn byes(&self) -> usize {
        self.size - self.entrants.len()
    }

    /// The cup can be drawn: two teams (or players) in it at least, everyone on a line, each bye against someone.
    pub fn ready(&self) -> bool {
        self.people() >= 1 && self.entrants.len() >= 2 && self.entrants.len() <= self.size && self.entrants.len() > self.size / 2
    }
}

/// B866: two people's machines (`Entrant::peer`) are the same one: equal, or both the host's (empty, a typed name, or
/// its lobby name).
fn same_machine(a: &str, b: &str) -> bool {
    let host = |p: &str| p.is_empty() || p == "host";
    a == b || host(a) && host(b)
}

/// The smallest draw `n` entrants fit.
pub fn smallest(n: usize) -> usize {
    SIZES.into_iter().find(|&s| s >= n).unwrap_or(SIZES[SIZES.len() - 1])
}

/// The draw's dice: SplitMix64 from the cup's seed (its own; online every machine draws the same from the host's).
#[derive(Clone, Copy, Debug)]
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Self {
        Dice(seed)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// 0..n, evenly.
    pub fn below(&mut self, n: usize) -> usize {
        (((self.next() >> 32) * n as u64) >> 32) as usize
    }

    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.below(i + 1));
        }
    }
}

/// A finished match: the side that won (0 the upper line's), what each side won (games in a one-set match, else
/// sets) and each side's games in all; a bye's walkover has no score.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Score {
    pub winner: usize,
    pub won: [i32; 2],
    pub bye: bool,
    #[serde(default)]
    pub games: [i32; 2],
}

/// Who is on one side of a match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Not known yet: the match before it is still to play.
    Open,
    Bye,
    In(usize),
}

/// A drawn cup: its entry, the seed it was drawn with, the first round's lines, the results.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cup {
    pub entry: Entry,
    pub seed: u64,
    /// The first round's lines, top to bottom: an entrant, or a bye.
    pub lines: Vec<Option<usize>>,
    /// F10: each entrant's character and costume in the last match they played (none yet: not played). A save from
    /// before F10 has its drawn `picks` instead: they're dropped and read back as not played.
    #[serde(default)]
    pub played: Vec<Option<(usize, usize)>>,
    /// F61: in a doubles cup, each team's second character and costume in the last match it played (`played` has the
    /// first's).
    #[serde(default)]
    pub partners: Vec<Option<(usize, usize)>>,
    /// Results by round, then by match top to bottom.
    pub results: Vec<Vec<Option<Score>>>,
    /// The match played last (the Standings' last result).
    #[serde(default)]
    pub last: Option<(usize, usize)>,
}

impl Cup {
    /// Draws `entry` with `seed`: the entrants shuffled onto the lines, each bye on a match of its own (a random one,
    /// on a random side), and the byes' walkovers decided.
    pub fn draw(entry: Entry, seed: u64) -> Cup {
        let mut dice = Dice::new(seed);
        let size = entry.size;
        let n = entry.entrants.len().min(size);
        let mut order: Vec<usize> = (0..n).collect();
        dice.shuffle(&mut order);
        let mut matches: Vec<usize> = (0..size / 2).collect();
        dice.shuffle(&mut matches);
        let byes = &matches[..size - n];
        let mut lines = vec![None; size];
        let mut next = order.into_iter();
        for m in 0..size / 2 {
            if byes.contains(&m) {
                let side = dice.below(2);
                lines[2 * m + side] = next.next();
            } else {
                lines[2 * m] = next.next();
                lines[2 * m + 1] = next.next();
            }
        }
        let played = vec![None; entry.entrants.len()];
        let partners = played.clone();
        let rounds = size.trailing_zeros() as usize;
        let results = (0..rounds).map(|r| vec![None; size >> (r + 1)]).collect();
        let mut cup = Cup { entry, seed, lines, played, partners, results, last: None };
        cup.walkovers();
        cup
    }

    pub fn rounds(&self) -> usize {
        self.results.len()
    }

    /// Who is on side `s` of round `r`'s match `i`.
    pub fn side(&self, r: usize, i: usize, s: usize) -> Side {
        if r == 0 {
            return self.lines[2 * i + s].map_or(Side::Bye, Side::In);
        }
        let a = 2 * i + s;
        match self.results[r - 1][a] {
            None => Side::Open,
            Some(sc) => self.side(r - 1, a, sc.winner),
        }
    }

    /// Both sides of a match.
    pub fn sides(&self, r: usize, i: usize) -> [Side; 2] {
        [self.side(r, i, 0), self.side(r, i, 1)]
    }

    /// Byes' matches decided: the one side there goes through.
    fn walkovers(&mut self) {
        for r in 0..self.rounds() {
            for i in 0..self.results[r].len() {
                if self.results[r][i].is_some() {
                    continue;
                }
                match self.sides(r, i) {
                    [Side::In(_), Side::Bye] => self.results[r][i] = Some(Score { winner: 0, won: [0; 2], bye: true, games: [0; 2] }),
                    [Side::Bye, Side::In(_)] => self.results[r][i] = Some(Score { winner: 1, won: [0; 2], bye: true, games: [0; 2] }),
                    _ => {}
                }
            }
        }
    }

    /// The next match to play (round, match): the first undecided one, round by round, top to bottom.
    pub fn next(&self) -> Option<(usize, usize)> {
        (0..self.rounds()).flat_map(|r| (0..self.results[r].len()).map(move |i| (r, i))).find(|&(r, i)| self.results[r][i].is_none() && matches!(self.sides(r, i), [Side::In(_), Side::In(_)]))
    }

    /// The match's result in: the winner goes through.
    pub fn record(&mut self, (r, i): (usize, usize), score: Score) {
        self.results[r][i] = Some(score);
        self.last = Some((r, i));
        self.walkovers();
    }

    /// The cup's winner, once the final is played.
    pub fn champion(&self) -> Option<usize> {
        let r = self.rounds() - 1;
        match self.results[r][0] {
            Some(s) => match self.side(r, 0, s.winner) {
                Side::In(e) => Some(e),
                _ => None,
            },
            None => None,
        }
    }

    /// The Standings' table: each entrant's wins, losses, games won and games lost (byes' walkovers don't count), in
    /// draw order.
    pub fn table(&self) -> Vec<Row> {
        let mut rows: Vec<Row> = (0..self.entry.entrants.len()).map(|e| Row { entrant: e, won: 0, lost: 0, games: [0; 2], out: false }).collect();
        for r in 0..self.rounds() {
            for i in 0..self.results[r].len() {
                let Some(sc) = self.results[r][i].filter(|s| !s.bye) else { continue };
                for k in 0..2 {
                    if let Side::In(e) = self.side(r, i, k) {
                        let row = &mut rows[e];
                        if sc.winner == k { row.won += 1 } else { (row.lost, row.out) = (row.lost + 1, true) }
                        row.games[0] += sc.games[k];
                        row.games[1] += sc.games[1 - k];
                    }
                }
            }
        }
        rows
    }

    /// The entrants not knocked out yet.
    pub fn still_in(&self) -> usize {
        let lost = self.results.iter().flatten().filter(|s| s.is_some_and(|s| !s.bye)).count();
        self.entry.entrants.len().min(self.entry.size) - lost
    }

    /// The matches played on court, in order (byes' walkovers aren't): a match's number is its place here, from 1.
    pub fn played_order(&self) -> Vec<(usize, usize)> {
        (0..self.rounds()).flat_map(|r| (0..self.results[r].len()).map(move |i| (r, i))).filter(|&(r, i)| !self.results[r][i].is_some_and(|s| s.bye) && !self.is_walkover(r, i)).collect()
    }

    /// A match that is (or will be) a bye's walkover.
    fn is_walkover(&self, r: usize, i: usize) -> bool {
        r == 0 && (self.lines[2 * i].is_none() || self.lines[2 * i + 1].is_none())
    }

    /// Match (round, match)'s number among those played, from 1, and how many there are.
    pub fn number(&self, at: (usize, usize)) -> (usize, usize) {
        let all = self.played_order();
        (all.iter().position(|&x| x == at).map_or(0, |k| k + 1), all.len())
    }

    /// Round `r`'s name: Round 1, 2, …, Quarterfinals, Semifinals, Final.
    pub fn round_name(&self, r: usize) -> String {
        match self.rounds() - r {
            1 => "Final".into(),
            2 => "Semifinals".into(),
            3 => "Quarterfinals".into(),
            _ => format!("Round {}", r + 1),
        }
    }

    /// A match's name on its own: Final, Semifinal 2, Quarterfinal 3, Round 1 match 4.
    pub fn match_name(&self, (r, i): (usize, usize)) -> String {
        match self.rounds() - r {
            1 => "Final".into(),
            2 => format!("Semifinal {}", i + 1),
            3 => format!("Quarterfinal {}", i + 1),
            _ => format!("Round {} match {}", r + 1, i + 1),
        }
    }

    /// The court a match is on (`None`: drawn at random when it starts).
    pub fn court(&self, (r, _): (usize, usize)) -> Option<usize> {
        if r + 1 == self.rounds() { self.entry.rules.final_court } else { self.entry.rules.court }
    }

    /// Entrant `e`'s name: a person's, or Computer (numbered when there's more than one: Computer 2). F61: in a
    /// doubles cup a person's name is their team's, and a computer team is Computer Team (2, …).
    pub fn name(&self, e: usize) -> String {
        let ents = &self.entry.entrants;
        let computer = if self.doubles() { "Computer Team" } else { "Computer" };
        if ents[e].human() {
            // B856: a doubles team is its two people
            return if self.doubles() { ents[e].pair() } else { ents[e].shown().to_string() };
        }
        if self.entry.computers() < 2 {
            return computer.to_string();
        }
        format!("{computer} {}", ents[..=e].iter().filter(|x| !x.human()).count())
    }

    /// B856: a doubles cup's team `e` by number: Team 1, Team 2, … for teams of people (in the order they were
    /// named), a computer team's own name (Computer Team 2).
    pub fn team(&self, e: usize) -> String {
        let ents = &self.entry.entrants;
        if !ents[e].human() {
            return self.name(e);
        }
        format!("Team {}", ents[..=e].iter().filter(|x| x.human()).count())
    }

    /// F61: a doubles cup (every entrant a team of two).
    pub fn doubles(&self) -> bool {
        self.entry.rules.doubles
    }

    /// F61: team `e`'s second character and costume in its match (the faces beside its name).
    pub fn set_partner(&mut self, e: usize, pick: (usize, usize)) {
        if let Some(p) = self.partners.get_mut(e).filter(|_| pick.0 < CHARS && pick.1 < COSTUMES) {
            *p = Some(pick);
        }
    }

    /// F61: the characters entrant `e` played on last: one in singles, the team's two in doubles (each once played).
    pub fn faces(&self, e: usize) -> Vec<(usize, usize)> {
        let second = if self.doubles() { self.partners.get(e).copied().flatten() } else { None };
        self.played.get(e).copied().flatten().into_iter().chain(second).collect()
    }

    /// F10: entrant `e` plays match after match on character and costume `pick` (the faces on the cup's pages).
    pub fn set_played(&mut self, e: usize, pick: (usize, usize)) {
        if let Some(p) = self.played.get_mut(e).filter(|_| pick.0 < CHARS && pick.1 < COSTUMES) {
            *p = Some(pick);
        }
    }

    /// The champion's road: each match it played (round, the other side, what each won, from its side).
    pub fn road(&self, e: usize) -> Vec<(usize, usize, [i32; 2])> {
        let mut out = Vec::new();
        for r in 0..self.rounds() {
            for i in 0..self.results[r].len() {
                let Some(sc) = self.results[r][i].filter(|s| !s.bye) else { continue };
                let sides = self.sides(r, i);
                let me = sides.iter().position(|s| *s == Side::In(e));
                if let (Some(k), Side::In(o)) = (me, sides[me.map_or(0, |k| 1 - k)]) {
                    out.push((r, o, [sc.won[k], sc.won[1 - k]]));
                }
            }
        }
        out
    }

    /// The next match in words for the Continue line: "Semifinals: Sam vs Ana", or the champion.
    pub fn resume_line(&self) -> String {
        if let Some(e) = self.champion() {
            return format!("{} won the cup", self.name(e));
        }
        match self.next() {
            Some((r, i)) => match self.sides(r, i) {
                [Side::In(a), Side::In(b)] => format!("{}: {} vs {}", self.round_name(r), self.name(a), self.name(b)),
                _ => self.round_name(r),
            },
            None => String::new(),
        }
    }

    pub fn to_text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// A saved cup read back (`None`: damaged, or not one this build reads).
    pub fn from_text(t: &str) -> Option<Cup> {
        let mut c: Cup = serde_json::from_str(t).ok()?;
        let size = c.entry.size;
        // a save from before F10 (drawn picks, no `played`), or a damaged list: nobody's played yet
        if c.played.len() != c.entry.entrants.len() || c.played.iter().flatten().any(|&(ch, co)| ch >= CHARS || co >= COSTUMES) {
            c.played = vec![None; c.entry.entrants.len()];
        }
        // F61: a singles cup (or one saved before doubles cups) has no partners; a damaged list: none played yet
        if c.partners.len() != c.entry.entrants.len() || c.partners.iter().flatten().any(|&(ch, co)| ch >= CHARS || co >= COSTUMES) {
            c.partners = vec![None; c.entry.entrants.len()];
        }
        let ok = SIZES.contains(&size)
            && c.lines.len() == size
            && c.results.len() == size.trailing_zeros() as usize
            && c.results.iter().enumerate().all(|(r, v)| v.len() == size >> (r + 1))
            && c.lines.iter().flatten().all(|&e| e < c.entry.entrants.len());
        ok.then_some(c)
    }
}

/// F10: two sides' characters and costumes drawn at random with `seed` (a computer player's side, or an online
/// line-up's starting picks): a costume the other side has on that character too moves on to the next one.
pub fn random_picks(seed: u64) -> [(usize, usize); 2] {
    let mut dice = Dice::new(seed);
    let pa = (dice.below(CHARS), dice.below(COSTUMES));
    let mut pb = (dice.below(CHARS), dice.below(COSTUMES));
    if pa == pb {
        pb.1 = (pb.1 + 1) % COSTUMES;
    }
    [pa, pb]
}

/// F61: a doubles match's four characters and costumes drawn at random with `seed`, by menu seat (the first side's two,
/// then the other's): a pick another seat already has moves on to the character's next costume.
pub fn random_picks4(seed: u64) -> [(usize, usize); 4] {
    let mut dice = Dice::new(seed);
    let mut out = [(0, 0); 4];
    for k in 0..4 {
        let mut p = (dice.below(CHARS), dice.below(COSTUMES));
        while out[..k].contains(&p) {
            p.1 = (p.1 + 1) % COSTUMES;
        }
        out[k] = p;
    }
    out
}

/// One entrant's line in the Standings' table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub entrant: usize,
    pub won: i32,
    pub lost: i32,
    /// Games won, games lost.
    pub games: [i32; 2],
    /// Knocked out.
    pub out: bool,
}

/// What a match's result shows in the bracket: games in a one-set match (`sets`: the match's sets), else sets.
pub fn won(sets: i32, won_sets: [i32; 2], games: [[i32; 5]; 2]) -> [i32; 2] {
    if sets == 1 { [games[0][0], games[1][0]] } else { won_sets }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(n: usize) -> Entry {
        let names: Vec<String> = (0..n).map(|k| format!("P{k}")).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        Entry::with_names(&refs)
    }

    /// A cup entered before F68: these people, computer players on the rest of a draw of `size`.
    fn old_entry(names: &[&str], size: usize) -> Entry {
        let mut entrants: Vec<Entrant> = names.iter().map(|n| Entrant::person(n)).collect();
        entrants.resize(size, Entrant::computer());
        Entry { entrants, size, rules: Rules::default() }
    }

    /// F68: the cup is the smallest draw of 2, 4, 8 or 16 everyone fits, the lines left over byes, never computer
    /// players; it grows and shrinks as people come and go.
    #[test]
    fn the_cup_sizes_itself_to_the_people_in_it() {
        for (n, size) in [(2, 2), (3, 4), (4, 4), (5, 8), (9, 16), (16, 16)] {
            let e = entry(n);
            assert_eq!((e.size, e.entrants.len(), e.computers(), e.byes()), (size, n, 0, size - n), "{n} entrants");
            assert!(e.ready());
        }
        let mut e = Entry::with_names(&["Sam", "Ana", "Dad"]);
        assert!(e.add("Mia"));
        assert_eq!((e.entrants[3].name.as_str(), e.size), ("Mia", 4));
        assert!(e.add("Leo"));
        assert_eq!((e.size, e.byes()), (8, 3));
        assert!(e.remove(0));
        assert_eq!((e.size, e.byes(), e.entrants[0].name.as_str()), (4, 0, "Ana"));
        assert!(e.remove(0) && e.remove(0));
        assert_eq!((e.size, e.entrants.len()), (2, 2));
        assert!(e.ready() && e.remove(0));
        assert_eq!((e.size, e.entrants.len()), (2, 1));
        assert!(!e.ready(), "one alone is no cup");
        assert!(!Entry::default().ready() && Entry::default().entrants.is_empty());
    }

    /// F68: a cup saved before F68 (computer players on its spare lines) reads back as it was and plays to a champion;
    /// its people entered again make a cup of their own size, no computer players.
    #[test]
    fn an_old_cup_with_computer_players_still_loads() {
        let mut c = Cup::draw(old_entry(&["Sam", "Ana", "Bo"], 8), 4);
        let back = Cup::from_text(&c.to_text()).expect("an old cup reads back");
        assert_eq!((back.entry.computers(), back.lines.len()), (5, 8));
        assert_eq!(back, c);
        while let Some(at) = c.next() {
            c.record(at, Score { winner: 0, won: [4, 2], bye: false, games: [0; 2] });
        }
        assert!(c.champion().is_some());
        let mut again = c.entry.clone();
        again.fill();
        assert_eq!((again.entrants.len(), again.computers(), again.size), (3, 0, 4));
    }

    /// F68: a doubles cup of 9 people is 5 teams (the odd one out with a computer partner) in an 8-team cup with 3 byes,
    /// and no computer team.
    #[test]
    fn nine_people_in_doubles_are_five_teams_with_three_byes() {
        let mut e = Entry::default();
        e.rules.doubles = true;
        for k in 0..9 {
            assert!(e.add_person(&format!("P{k}")).is_some());
        }
        assert_eq!((e.entrants.len(), e.computers(), e.size, e.byes()), (5, 0, 8, 3));
        let c = Cup::draw(e.paired(7), 7);
        assert_eq!(c.played_order().len(), 4);
    }

    /// F68: byes go straight through, and 2/3/4/5/9 entrants play one match fewer than there are of them, to a champion.
    #[test]
    fn byes_advance_to_the_next_round() {
        for n in [2, 3, 4, 5, 9] {
            for seed in 0..20 {
                let mut c = Cup::draw(entry(n), seed);
                assert_eq!(c.rounds(), c.lines.len().trailing_zeros() as usize);
                for i in 0..c.results[0].len() {
                    if let Some(sc) = c.results[0][i].filter(|s| s.bye) {
                        let Side::In(e) = c.side(0, i, sc.winner) else { panic!("a bye's walkover goes to someone") };
                        if c.rounds() > 1 {
                            assert_eq!(c.side(1, i / 2, i % 2), Side::In(e), "n {n} seed {seed}");
                        }
                    }
                }
                let mut played = 0;
                while let Some(at) = c.next() {
                    c.record(at, Score { winner: 0, won: [4, 2], bye: false, games: [0; 2] });
                    played += 1;
                }
                assert_eq!((played, c.champion().is_some()), (n - 1, true), "n {n} seed {seed}");
            }
        }
        // 2 = just the final; 4 = two semis then the final
        assert_eq!(Cup::draw(entry(2), 0).round_name(0), "Final");
        assert_eq!(Cup::draw(entry(4), 0).round_name(0), "Semifinals");
    }

    #[test]
    fn the_draw_puts_everyone_on_a_line_and_each_bye_against_someone() {
        for n in 2..=16 {
            let size = smallest(n);
            for seed in 0..50 {
                let c = Cup::draw(entry(n), seed);
                let mut seen: Vec<usize> = c.lines.iter().flatten().copied().collect();
                seen.sort();
                assert_eq!(seen, (0..n).collect::<Vec<_>>(), "n {n} seed {seed}");
                for m in 0..size / 2 {
                    assert!(c.lines[2 * m].is_some() || c.lines[2 * m + 1].is_some(), "bye vs bye: n {n} seed {seed}");
                }
            }
        }
    }

    #[test]
    fn the_same_seed_draws_the_same_cup() {
        let a = Cup::draw(entry(7), 42);
        assert_eq!(a, Cup::draw(entry(7), 42));
        assert!((0..20).any(|s| Cup::draw(entry(7), s).lines != a.lines));
    }

    #[test]
    fn byes_walk_over_and_go_to_different_entrants_across_seeds() {
        let mut lucky = std::collections::HashSet::new();
        for seed in 0..40 {
            let c = Cup::draw(entry(7), seed);
            let walk: Vec<_> = (0..4).filter(|&i| c.results[0][i].is_some_and(|s| s.bye)).collect();
            assert_eq!(walk.len(), 1);
            if let Side::In(e) = c.side(1, walk[0] / 2, walk[0] % 2) {
                lucky.insert(e);
            }
        }
        assert!(lucky.len() > 3, "the bye always went to the same few: {lucky:?}");
    }

    #[test]
    fn a_cup_of_eight_plays_seven_matches_to_a_champion() {
        let mut c = Cup::draw(entry(8), 3);
        let mut played = 0;
        while let Some(at) = c.next() {
            assert_eq!(c.number(at), (played + 1, 7));
            c.record(at, Score { winner: 0, won: [4, 2], bye: false, games: [0; 2] });
            played += 1;
            assert_eq!(c.still_in(), 8 - played);
        }
        assert_eq!(played, 7);
        let champ = c.champion().unwrap();
        assert_eq!(c.side(0, 0, 0), Side::In(champ));
        let road = c.road(champ);
        assert_eq!(road.len(), 3);
        assert!(road.iter().all(|r| r.2 == [4, 2]));
        assert_eq!(c.resume_line(), format!("{} won the cup", c.name(champ)));
    }

    #[test]
    fn three_entrants_play_two_matches() {
        let mut c = Cup::draw(entry(3), 9);
        assert_eq!(c.played_order().len(), 2);
        let first = c.next().unwrap();
        assert_eq!(first.0, 0);
        c.record(first, Score { winner: 1, won: [1, 4], bye: false, games: [0; 2] });
        assert_eq!(c.next(), Some((1, 0)));
        c.record((1, 0), Score { winner: 0, won: [4, 3], bye: false, games: [0; 2] });
        assert!(c.champion().is_some());
    }

    #[test]
    fn a_saved_cup_reads_back_and_a_damaged_one_does_not() {
        let mut c = Cup::draw(Entry::with_names(&["Sam", "Ana"]), 5);
        c.record(c.next().unwrap(), Score { winner: 0, won: [4, 1], bye: false, games: [0; 2] });
        assert_eq!(Cup::from_text(&c.to_text()), Some(c.clone()));
        assert_eq!(Cup::from_text("{}"), None);
        let mut bad = c;
        bad.lines.pop();
        assert_eq!(Cup::from_text(&bad.to_text()), None);
    }

    #[test]
    fn no_characters_are_drawn_and_random_picks_never_clash() {
        let mut c = Cup::draw(Entry::with_names(&["Sam", "Ana"]), 1);
        assert_eq!(c.played, vec![None; 2]);
        c.set_played(1, (6, 2));
        assert_eq!(c.played[1], Some((6, 2)));
        for seed in 0..2000 {
            let [a, b] = random_picks(seed);
            assert!(a != b && a.0 < CHARS && b.0 < CHARS && a.1 < COSTUMES && b.1 < COSTUMES);
        }
        assert_ne!(random_picks(1), random_picks(2));
    }

    /// A cup saved before F10 (each entrant's drawn character in `picks`) still reads back, nobody played yet.
    #[test]
    fn a_cup_saved_with_drawn_picks_still_loads() {
        let c = Cup::draw(old_entry(&["Sam", "Ana"], 4), 5);
        let mut v: serde_json::Value = serde_json::from_str(&c.to_text()).unwrap();
        let o = v.as_object_mut().unwrap();
        o.remove("played");
        o.insert("picks".into(), serde_json::json!([[1, 2], [3, 4], [5, 6], [7, 8]]));
        let old = Cup::from_text(&v.to_string()).expect("an old save reads back");
        assert_eq!((old.lines, old.played), (c.lines, vec![None; 4]));
    }

    #[test]
    fn round_names_count_back_from_the_final() {
        let c = Cup::draw(entry(16), 0);
        let names: Vec<String> = (0..4).map(|r| c.round_name(r)).collect();
        assert_eq!(names, ["Round 1", "Quarterfinals", "Semifinals", "Final"]);
        assert_eq!(c.match_name((1, 2)), "Quarterfinal 3");
    }

    /// The Standings' table counts each played match once per side: a win, a loss, the games both ways; the last
    /// result is the match recorded last.
    #[test]
    fn the_table_counts_wins_losses_and_games() {
        let mut c = Cup::draw(Entry::with_names(&["Sam", "Ana", "Mia", "Bo"]), 3);
        let at = c.next().unwrap();
        let [Side::In(a), Side::In(b)] = c.sides(at.0, at.1) else { panic!() };
        c.record(at, Score { winner: 1, won: [2, 4], bye: false, games: [2, 4] });
        let t = c.table();
        assert_eq!((t[a].won, t[a].lost, t[a].games, t[a].out), (0, 1, [2, 4], true));
        assert_eq!((t[b].won, t[b].lost, t[b].games, t[b].out), (1, 0, [4, 2], false));
        assert_eq!(c.last, Some(at));
        assert_eq!(Cup::from_text(&c.to_text()), Some(c));
    }

    /// F61: a doubles cup names its teams (Computer Team 2), keeps each team's two characters, and reads back as doubles;
    /// a singles save (no partners) still loads, singles.
    #[test]
    fn a_doubles_cup_keeps_its_pairs() {
        let mut e = old_entry(&["Smiths", "Joneses"], 4);
        e.rules.doubles = true;
        let mut c = Cup::draw(e, 5);
        assert_eq!((c.name(0), c.name(2), c.name(3)), ("Smiths".into(), "Computer Team 1".into(), "Computer Team 2".into()));
        c.set_played(0, (3, 1));
        c.set_partner(0, (7, 2));
        assert_eq!(c.faces(0), [(3, 1), (7, 2)]);
        let back = Cup::from_text(&c.to_text()).expect("reads back");
        assert!(back.doubles() && back.faces(0) == [(3, 1), (7, 2)]);
        let mut v: serde_json::Value = serde_json::from_str(&Cup::draw(entry(4), 1).to_text()).unwrap();
        v.as_object_mut().unwrap().remove("partners");
        v["entry"]["rules"].as_object_mut().unwrap().remove("doubles");
        let old = Cup::from_text(&v.to_string()).expect("a singles save from before doubles cups");
        assert!(!old.doubles() && old.partners == vec![None; 4]);
    }

    #[test]
    fn four_random_picks_never_clash() {
        for seed in 0..500 {
            let p = random_picks4(seed);
            for i in 0..4 {
                assert!(p[i].0 < CHARS && p[i].1 < COSTUMES && !p[..i].contains(&p[i]), "seed {seed}: {p:?}");
            }
        }
    }
}
