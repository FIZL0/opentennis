//! F9: an online lobby's Tournament (concept K2, option A): the lobby's third mode beside Singles and Doubles. Its
//! entrants are the people in the lobby (one a machine, by its lobby name) and the names the host types; the host
//! draws the cup (`tour.rs`'s Who's playing? page and draw) and the room carries its text to every machine, which shows
//! the same Standings. Each match is the room's line-up for it (its two entrants' machines seated, the computer for a
//! computer player or one whose machine left) started as any online match; the machines with no seat watch it. Every
//! machine records the result on its own copy; the host's text stays the cup's truth (a guest takes it whenever it
//! changes). No one joins once the cup is drawn.


use super::super::tour::{Page, clean};
use super::super::{COURTS, Dev, Effect, Menu, Press, SETS, Screen, dice};
use super::Fx;
use crate::net::{CPU, Cmd, Net, Pick, Room, Seat};
use crate::play::tournament::{Cup, Entry, Rules, Side};

/// The lobby's name for the host's machine (and the peer an entrant typed on it plays on).
const HOST: &str = "host";

/// The lobby's people as a cup's entrants (name, machine): the host first (on the host's machine, by its lobby name, as
/// every path that adds a lobby person has it), then the guests by their lobby names, one with none as "Player N".
fn lobby_people(r: &Room) -> Vec<(String, String)> {
    let mut people: Vec<(String, String)> = Vec::new();
    for (peer, name) in r.names.iter().filter(|(p, _)| *p == HOST).chain(r.names.iter().filter(|(p, _)| *p != HOST)) {
        let name = clean(name);
        let name = if name.is_empty() { format!("Player {}", people.len() + 1) } else { name };
        people.push((name, peer.clone()));
    }
    people
}

/// B829: the host's Who's playing? read back from the lobby's text (`None`: none, or not one this build reads): a
/// draw size the page offers, no more lines than it, the names as the page would keep them.
fn setup_entry(text: &str) -> Option<Entry> {
    let mut e: Entry = serde_json::from_str(text).ok()?;
    if !crate::play::tournament::SIZES.contains(&e.size) || e.entrants.len() > e.size {
        return None;
    }
    for x in &mut e.entrants {
        x.name = clean(&x.name);
    }
    e.fill();
    Some(e)
}

impl Menu {
    /// The host's mode pill (□ or ✕ on it): Singles → Doubles → Tournament → Singles.
    pub(super) fn mode_cmd(r: &Room) -> Cmd {
        match (r.tour, r.doubles) {
            (true, _) => Cmd::Tour(false),
            (false, true) => Cmd::Tour(true),
            (false, false) => Cmd::Doubles(true),
        }
    }

    /// The host's Start in a Tournament lobby: the Who's playing? page with everyone in the lobby on it (the host
    /// first), to add names to, set the rules and draw. `false`: not a Tournament lobby.
    pub(super) fn cup_setup(&mut self, out: &mut Vec<Effect>) -> bool {
        let Some(r) = self.net.room.as_ref().filter(|r| r.tour && self.net.hosting) else { return false };
        let people = lobby_people(r);
        self.tour.lobby_page = false;
        let rules = self.tour.entry.rules;
        self.tour.entry = Entry::online(&people);
        // F73: the format the host chose on the lobby's Tournament menu (no Matches row there; F61: never an offline
        // cup's)
        self.tour.entry.rules = Rules { doubles: self.net.team.cup_doubles, ..rules };
        if self.net.team.cup_doubles {
            self.tour.entry.set_people_on(&people);
        }
        self.tour.lobby = Some((r.doubles, r.seats.clone()));
        (self.tour.cup, self.tour.online, self.tour.page) = (None, true, Page::Setup);
        (self.tour.typing, self.tour.ask, self.tour.start_at, self.tour.revealed, self.tour.playing) = (None, None, None, None, None);
        self.go(Screen::Tournament, out);
        true
    }

    /// The machine an entrant's seat goes to in this lobby: theirs, the host's for a name typed there, the computer for
    /// a computer player or one whose machine has left.
    fn cup_peer(r: &Room, peer: &str, human: bool) -> String {
        match peer {
            _ if !human => CPU.into(),
            "" => HOST.into(),
            p if r.names.contains_key(p) => p.into(),
            _ => CPU.into(),
        }
    }

    /// The host starts the cup's match `at` (every side the computer's with `cpu`): the cup as it stands, the court
    /// and length, the line-up (singles, the two entrants on random characters a person picks again), then Start as any lobby.
    pub(in super::super) fn cup_match(&mut self, at: (usize, usize), cpu: bool, out: &mut Vec<Effect>) {
        let again = |m: &mut Self| m.tour.start_at = Some(crate::bug_record::instant() + std::time::Duration::from_secs(1));
        if !self.cup_waiting().is_empty() {
            // tried again each second, so it starts as soon as everyone's back
            return again(self);
        }
        // the line-up went out: it starts once the lobby has it and its players have picked
        if let Some((_, ver)) = self.tour.lined.filter(|&(l, _)| l == at) {
            let Some(r) = self.net.room.as_ref() else { return };
            if r.ver <= ver || !r.picking.is_empty() {
                return again(self);
            }
            self.tour.lined = None;
            out.extend([Effect::Online(Fx::Net(Cmd::Start)), Effect::Sound(2)]);
            self.tour.playing = Some(at);
            return;
        }
        let (Some(c), Some(r)) = (self.tour.cup.as_ref(), self.net.room.as_ref()) else { return };
        let [Side::In(a), Side::In(b)] = c.sides(at.0, at.1) else { return };
        // F10: starting picks (a person picks again on their select; a computer player keeps its random one)
        let seats = Self::cup_seats(r, c, [a, b], cpu);
        let doubles = c.doubles();
        let (text, ver) = (c.to_text(), r.ver);
        (self.court, self.sets, self.games) = (c.court(at).unwrap_or(COURTS), SETS.iter().position(|&s| s == c.entry.rules.sets).unwrap_or(0), c.entry.rules.games);
        self.roll = dice();
        self.tour.wire = text.clone();
        out.push(Effect::Online(Fx::Net(Cmd::Cup(text))));
        self.send_venue(out);
        // a machine with one player in it picks their character first (two typed names on the host's meet on random picks)
        let mut held = std::collections::BTreeMap::<&str, usize>::new();
        for s in seats.iter().flatten().filter(|s| s.human()) {
            *held.entry(s.peer.as_str()).or_default() += 1;
        }
        let picks = held.values().any(|&n| n == 1);
        out.push(Effect::Online(Fx::Net(Cmd::Lineup(doubles, seats))));
        if picks {
            self.tour.lined = Some((at, ver));
            return again(self);
        }
        out.extend([Effect::Online(Fx::Net(Cmd::Start)), Effect::Sound(2)]);
        self.tour.playing = Some(at);
    }

    /// Match `sides`' seats in the lobby's order on random starting picks: singles the two entrants; F73: doubles each
    /// team's first person then their partner (a second person on the same machine, else the computer), one team's
    /// two then the other's.
    fn cup_seats(r: &Room, c: &Cup, sides: [usize; 2], cpu: bool) -> Vec<Option<Seat>> {
        let seat = |e: usize, person: usize, (ch, costume): (usize, usize)| {
            let en = &c.entry.entrants[e];
            let human = !cpu && en.person_name(person).is_some();
            Some(Seat { peer: Self::cup_peer(r, &en.peer, human), pick: Pick::disc(ch, costume) })
        };
        if !c.doubles() {
            let picks = crate::play::tournament::random_picks(dice());
            return vec![seat(sides[0], 0, picks[0]), seat(sides[1], 0, picks[1])];
        }
        let p = crate::play::tournament::random_picks4(dice());
        vec![seat(sides[0], 0, p[0]), seat(sides[0], 1, p[1]), seat(sides[1], 0, p[2]), seat(sides[1], 1, p[3])]
    }

    /// The lobby names of the machines not yet on the cup's Standings (still on a match's result screen): the next
    /// match waits for them, as a machine starting late would miss it. A guest says it's there with `Prepared`.
    pub(super) fn cup_waiting(&self) -> Vec<String> {
        let Some(r) = self.net.room.as_ref() else { return Vec::new() };
        r.names.iter().filter(|(p, _)| *p != HOST && !r.ready.contains(*p)).map(|(_, n)| n.clone()).collect()
    }

    /// The Standings' line under the next match, online: a guest's, or the host's while someone isn't back yet.
    pub(in super::super) fn cup_hint(&self) -> Option<String> {
        if !self.tour.online {
            return None;
        }
        let r = self.net.room.as_ref()?;
        let pickers: Vec<String> = r.picking.iter().map(|p| r.names.get(p).cloned().unwrap_or_else(|| "a player".into())).collect();
        if r.tour && !r.cup.is_empty() && !pickers.is_empty() {
            return Some(format!("{} picking a character", match pickers.len() {
                1 => format!("{} is", pickers[0]),
                _ => format!("{} are", pickers.join(" and ")),
            }));
        }
        if !self.net.hosting {
            return Some("The host starts each match".into());
        }
        let waiting = self.cup_waiting();
        if !waiting.is_empty() {
            return Some(format!("Waiting for {} to leave the results", waiting.join(", ")));
        }
        // its players pick on their own select, so the offline "grab a controller" doesn't fit; a match of two computer
        // players keeps the offline line
        let c = self.tour.cup.as_ref()?;
        let (round, i) = c.next()?;
        let [Side::In(a), Side::In(b)] = c.sides(round, i) else { return None };
        if !c.entry.entrants[a].human() && !c.entry.entrants[b].human() {
            return None;
        }
        Some(match self.tour.start_at {
            Some(t) => format!("Starts in {}", t.saturating_duration_since(crate::bug_record::instant()).as_secs() + 1),
            None => "Play when ready".into(),
        })
    }

    /// The host ends the cup (Back, or the champion's page): every machine back in the lobby, its line-up as before.
    pub(in super::super) fn cup_end(&mut self, out: &mut Vec<Effect>) {
        (self.tour.cup, self.tour.skipping, self.tour.ask, self.tour.start_at, self.tour.playing) = (None, None, None, None, None);
        (self.tour.lined, self.tour.picking) = (None, false);
        // a match counting down doesn't start after all
        out.push(Effect::Online(Fx::Net(Cmd::Cancel)));
        out.extend(self.cup_lobby_lineup());
        self.tour.lobby = None;
        (self.screen, self.sel) = (Screen::Lobby, 0);
        out.push(Effect::Sound(1));
    }

    /// The lobby's line-up from before the cup, to put back (a machine gone since leaves its seat open).
    fn cup_lobby_lineup(&self) -> Option<Effect> {
        let ((doubles, seats), r) = (self.tour.lobby.as_ref()?, self.net.room.as_ref()?);
        let seats = seats.iter().map(|s| s.clone().filter(|s| !s.human() || r.names.contains_key(&s.peer))).collect();
        Some(Effect::Online(Fx::Net(Cmd::Lineup(*doubles, seats))))
    }

    /// A press on the Tournament screen of an online cup, before the offline pages take it. A guest only watches the
    /// pages (Back: leave the lobby); the host's Back ends the cup. `true`: taken.
    pub(in super::super) fn cup_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        if !self.net.hosting {
            // B935: before the draw a guest's ○ keeps the lobby (`back_out`)
            if k.back && !self.back_out(out) {
                self.chars_back(out);
            }
            return true;
        }
        if self.net.team.format_page.is_some() && self.cup_page() {
            // F76: the Tournament menu over the page first
            self.cup_format_page_step(k, out);
            return true;
        }
        let end = match self.tour.page {
            Page::Standings => k.back,
            Page::Champion => k.back || (k.ok && self.sel == 1),
            Page::Setup => false,
        };
        if end {
            self.cup_end(out);
        } else if self.tour.page == Page::Champion && k.ok && self.sel == 0 {
            // F9b: Same names, new draw: the guests wait in the lobby as it was before the cup (not on the final's
            // line-up) while the host draws again; the offline page goes on to Who's playing?
            out.extend(self.cup_lobby_lineup());
        }
        end
    }

    /// The legend of an online cup's pages where it differs from the offline one's.
    pub(in super::super) fn cup_legend(&self) -> Option<Vec<(super::super::legend::Act, &'static str)>> {
        use super::super::legend::Act as L;
        if !self.tour.online {
            return None;
        }
        if !self.net.hosting {
            // B935: before the draw ○ keeps the lobby
            return Some(vec![(L::Back, if self.keepable() { "Back" } else { "Leave" })]);
        }
        match self.tour.page {
            Page::Standings if self.tour.skipping.is_some() => Some(vec![(L::Back, "End cup")]),
            Page::Standings => Some(vec![(L::Ok, "Play"), (L::Card, "Not here?"), (L::Page, "Standings"), (L::Back, "End cup")]),
            Page::Champion => Some(vec![(L::UpDown, "Move"), (L::Ok, "Choose"), (L::Back, "Lobby")]),
            Page::Setup => None,
        }
    }

    /// F9b: the champion page's buttons online: the host's second ends the cup into the lobby (`cup_step`), a guest
    /// has none (it only watches). `None`: offline.
    pub(in super::super) fn cup_champion_rows(&self) -> Option<&'static [&'static str]> {
        match (self.tour.online, self.net.hosting) {
            (false, _) => None,
            (true, true) => Some(&["Same names, new draw", "Lobby"]),
            (true, false) => Some(&[]),
        }
    }

    /// Every frame (`poll`): the host's cup out to the lobby when it changes (none: ended); a guest's taken from the
    /// lobby when the host's changes, onto its Standings (the champion's page once it's won), and off them back to the
    /// lobby when the host ends it.
    pub(super) fn cup_sync(&mut self, net: &Net) {
        self.cup_page_follow();
        if let Some(c) = self.cup_wire() {
            net.send(Cmd::Cup(c));
        }
        if let Some(t) = self.cup_setup_wire() {
            net.send(Cmd::CupSetup(t));
        }
        self.cup_follow();
        if self.cup_here() {
            self.net.prepared = true;
            net.send(Cmd::Prepared(true));
        }
        let mut out = Vec::new();
        self.cup_pick(&mut out);
        for e in out {
            if let Effect::Online(Fx::Net(c)) = e {
                net.send(c);
            }
        }
    }

    /// The cup's next match has this machine's player in it: onto the select to pick their character (once per
    /// line-up), then back onto the Standings once the pick is in.
    pub(super) fn cup_pick(&mut self, out: &mut Vec<Effect>) {
        if !self.tour.online || self.net.started {
            return;
        }
        let Some(r) = self.net.room.as_ref().filter(|r| r.tour && !r.cup.is_empty()) else { return };
        let me = if self.net.hosting { HOST } else { self.net.me.as_str() };
        let mine = r.picking.contains(me);
        if mine && !self.tour.picking && self.screen == Screen::Tournament && !self.lobby_asking() {
            self.tour.picking = true;
            self.pick_again(out);
        } else if !mine && self.tour.picking && self.screen != Screen::Chars {
            self.tour.picking = false;
        }
        // the host's own select ends on the lobby: its cup's pages again (F9b: not once it has ended the cup, while
        // the lobby still has its text)
        if self.net.hosting && self.tour.cup.is_some() && !self.tour.picking && self.screen == Screen::Lobby && !self.lobby_asking() {
            (self.screen, self.sel) = (Screen::Tournament, 0);
        }
    }

    /// The host's cup text to send, when it differs from what the lobby has and what was sent last.
    fn cup_wire(&mut self) -> Option<String> {
        let r = self.net.room.as_ref().filter(|r| self.net.hosting && r.tour && !self.net.started)?;
        let want = self.tour.cup.as_ref().filter(|_| self.tour.online).map(Cup::to_text).unwrap_or_default();
        if want == r.cup || want == self.tour.wire {
            return None;
        }
        self.tour.wire = want.clone();
        Some(want)
    }

    /// A guest on its cup's pages (back from a match, or at the draw) that hasn't told the host yet.
    fn cup_here(&self) -> bool {
        let here = !self.net.hosting && self.tour.online && !self.net.started && !self.net.prepared && self.screen == Screen::Tournament;
        here && self.net.room.as_ref().is_some_and(|r| r.tour && !r.ready.contains(&self.net.me))
    }

    /// A guest follows the lobby's cup: taken when the host's text changes, its pages shown over the lobby while it
    /// runs (not over a prompt), the lobby again once it's ended.
    pub(super) fn cup_follow(&mut self) {
        if self.net.hosting || self.net.started || self.cup_guest_page() {
            return;
        }
        let Some(r) = self.net.room.as_ref() else { return };
        if r.cup.is_empty() {
            if std::mem::take(&mut self.tour.online) {
                (self.tour.cup, self.tour.wire, self.tour.playing) = (None, String::new(), None);
                if self.screen == Screen::Tournament {
                    (self.screen, self.sel) = (Screen::Lobby, 0);
                }
            }
            return;
        }
        let mut drawn = false;
        if r.cup != self.tour.wire {
            let Some(c) = Cup::from_text(&r.cup) else { return };
            let fresh = !self.tour.online || self.tour.cup.is_none();
            drawn = fresh;
            self.tour.wire = r.cup.clone();
            self.tour.page = if c.champion().is_some() { Page::Champion } else { Page::Standings };
            if fresh && c.results.iter().flatten().flatten().all(|s| s.bye) {
                self.tour.revealed = Some(crate::bug_record::instant());
            }
            (self.tour.cup, self.tour.online, self.tour.ask, self.tour.skipping) = (Some(c), true, None, None);
            // B825: drawn: the page no longer stands for the lobby (once the cup ends, the lobby is)
            self.tour.lobby_page = false;
        }
        // an open lobby sits on its character select: the draw takes a guest off it too
        let off_select = drawn && !self.tour.picking && matches!(self.screen, Screen::Chars | Screen::Confirm);
        if self.tour.online && (self.screen == Screen::Lobby || off_select) && !self.lobby_asking() {
            (self.screen, self.sel) = (Screen::Tournament, 0);
        }
    }

    /// At a cup match's launch: the menu kept for the way back carries the cup as the room has it and the match being
    /// played, so every machine records its result (`tour_frame`); its flags get the entrants' names.
    pub(super) fn cup_kept(&mut self, room: &Room, flags: Vec<String>) -> Vec<String> {
        if !room.tour {
            return flags;
        }
        let Some(mut c) = Cup::from_text(&room.cup) else { return flags };
        // F10: the two sides' picks kept for the cup's faces
        if let Some((r, i)) = c.next()
            && let [Side::In(a), Side::In(b)] = c.sides(r, i)
        {
            let pick = |j: usize| room.seats.get(j).cloned().flatten().map(|s| (s.pick.char, s.pick.costume));
            // F73: a doubles cup's seats are one team's two, then the other's
            let half = if c.doubles() { 2 } else { 1 };
            for (k, e) in [a, b].into_iter().enumerate() {
                if let Some(p) = pick(k * half) {
                    c.set_played(e, p);
                }
                if let Some(p) = pick(k * half + 1).filter(|_| half == 2) {
                    c.set_partner(e, p);
                }
            }
        }
        (self.tour.playing, self.tour.online, self.tour.wire) = (c.next(), true, room.cup.clone());
        self.tour.cup = Some(c);
        // the names in match order for the line-up's format
        self.doubles = room.doubles;
        self.tour_flags(flags)
    }

    /// At a cup match's launch: the controllers for this machine's seats in it: its players' (in seat order), then
    /// the keyboard and the pads, as an offline cup hands them out (two names typed on the host's machine meet).
    pub(super) fn cup_devices(&self, room: &Room, me: &str, pads: &[bevy::prelude::Entity]) -> Vec<Dev> {
        let n = room.seats.iter().flatten().filter(|s| s.peer == me).count();
        let mut v: Vec<Dev> = self.seats.iter().flatten().copied().filter(|&d| d != Dev::Open).collect();
        for d in std::iter::once(Dev::Keys).chain(pads.iter().map(|&e| Dev::Pad(e))) {
            if !v.contains(&d) {
                v.push(d);
            }
        }
        v.truncate(n);
        v
    }

    /// Whether the lobby's mode item reads Tournament.
    pub(super) fn cup_lobby(&self) -> bool {
        self.net.room.as_ref().is_some_and(|r| r.tour)
    }

    /// B825: Tournament chosen online (its Clubhouse tile, or the list menu's Host a tournament): the lobby opening
    /// (`club_online`) shows the offline cup's Who's playing? straight away, the host's own name on it; the guests are
    /// added as they join (`cup_page_follow`), and the host's Draw starts the cup as ever.
    pub(in super::super) fn cup_open(&mut self, out: &mut Vec<Effect>) {
        let me = self.player_name(0).map(|n| clean(&n)).filter(|n| !n.is_empty()).unwrap_or_else(|| "Player 1".into());
        let rules = self.tour.entry.rules;
        // the host's own line is the lobby's (its name follows the lobby's, `cup_page_follow`), not a typed one
        self.tour.entry = Entry::online(&[(me, HOST.into())]);
        // F73: the lobby's format (Singles until the host's Tournament menu says Doubles), never an offline cup's
        self.tour.entry.rules = Rules { doubles: self.net.team.cup_doubles, ..rules };
        // F76: no Tournament menu left over from an earlier lobby (`club_online` puts one up)
        self.net.team.format_page = None;
        (self.tour.cup, self.tour.lobby, self.tour.online, self.tour.page, self.tour.lobby_page) = (None, None, true, Page::Setup, true);
        (self.tour.typing, self.tour.ask, self.tour.start_at, self.tour.revealed, self.tour.playing) = (None, None, None, None, None);
        (self.tour.lined, self.tour.picking, self.tour.skipping, self.tour.wire) = (None, false, None, String::new());
        self.go(Screen::Tournament, out);
    }

    /// B825: the host's Back on a Who's playing? that stands for the lobby: back where it was opened from, the lobby
    /// kept (B935, `back_out`; else out of it, asked first with others in it).
    pub(in super::super) fn cup_leave(&mut self, out: &mut Vec<Effect>) {
        if !self.back_out(out) {
            self.tour.lobby_page = false;
            self.tour.online = false;
            self.chars_back(out);
        }
    }

    /// B825: the host's Draw on a Who's playing? that stood for the lobby: the lobby as it is now is the one End cup
    /// puts back.
    pub(in super::super) fn cup_drawn(&mut self) {
        if !std::mem::take(&mut self.tour.lobby_page) || !self.tour.online {
            return;
        }
        if self.tour.lobby.is_none() {
            self.tour.lobby = self.net.room.as_ref().map(|r| (r.doubles, r.seats.clone()));
        }
    }

    /// B825: a lobby person's line on the host's Who's playing? (a guest's, or the host's own): their lobby name, set
    /// in Settings, not retyped or taken off here (a guest leaves the lobby for that).
    pub(in super::super) fn cup_guest_line(&self, i: usize) -> bool {
        self.tour.online && self.tour.entry.entrants.get(i).is_some_and(|e| !e.peer.is_empty())
    }

    /// B825: whether this machine's Who's playing? stands for an online lobby (the host's to edit, a guest's to watch).
    pub(in super::super) fn cup_page(&self) -> bool {
        self.tour.online && self.tour.lobby_page && self.tour.cup.is_none() && self.tour.page == Page::Setup
    }

    /// B825: each frame, before the cup's own sync: the host's Who's playing? that stands for the lobby follows it (a
    /// guest who joins takes the first computer line by their lobby name, one who leaves gives it back; the names
    /// typed here stay), and comes back after a cancelled leave; a lobby that failed shows why on its own screen; a
    /// guest's page is armed again for its next lobby.
    pub(super) fn cup_page_follow(&mut self) {
        if self.net.room.is_none() && !self.net.hosting && !self.cup_page() {
            self.tour.lobby_page = true;
        }
        if self.cup_page() && self.net.fail.is_some() && self.screen == Screen::Tournament {
            (self.tour.online, self.tour.lobby_page) = (false, false);
            (self.screen, self.sel) = (Screen::Lobby, 0);
            return;
        }
        if !self.net.hosting || !self.cup_page() {
            return;
        }
        let Some(r) = self.net.room.as_ref().filter(|r| r.tour && r.cup.is_empty()) else { return };
        let e = &mut self.tour.entry;
        while let Some(i) = e.entrants.iter().position(|x| !x.peer.is_empty() && !r.names.contains_key(&x.peer)) {
            if !e.remove(i) {
                break;
            }
        }
        for (name, peer) in lobby_people(r) {
            match e.entrants.iter_mut().find(|x| x.peer == peer) {
                Some(x) => x.name = name,
                None => _ = e.add_entrant(crate::play::tournament::Entrant::on(&name, &peer)),
            }
        }
        if self.screen == Screen::Lobby && !self.lobby_asking() {
            (self.screen, self.sel) = (Screen::Tournament, 0);
        }
    }

    /// B825: a guest in a Tournament lobby before its first draw is on the host's Who's playing?, read-only, its
    /// names the lobby's people as they join and leave (its select, the confirm or the lobby give way to it; not a
    /// prompt). Off it, into the lobby, if the host turns the lobby to Singles or Doubles. `true`: on it.
    fn cup_guest_page(&mut self) -> bool {
        let Some(r) = self.net.room.as_ref() else { return false };
        let watching = self.tour.lobby_page && r.tour && r.cup.is_empty();
        if !watching {
            if self.cup_page() && r.cup.is_empty() {
                self.tour.online = false;
                if self.screen == Screen::Tournament {
                    (self.screen, self.sel) = (Screen::Lobby, 0);
                }
                return true;
            }
            return false;
        }
        // B829: the host's page as it sent it (its typed names, its draw size and courts), else the lobby's people
        match setup_entry(&r.setup) {
            Some(e) => self.tour.entry = e,
            None => {
                let rules = self.tour.entry.rules;
                self.tour.entry = Entry::online(&lobby_people(r));
                self.tour.entry.rules = rules;
            }
        }
        (self.tour.online, self.tour.cup, self.tour.page, self.tour.typing) = (true, None, Page::Setup, None);
        if matches!(self.screen, Screen::Lobby | Screen::Chars | Screen::Confirm) && !self.lobby_asking() && !self.tour.picking {
            (self.screen, self.sel) = (Screen::Tournament, 0);
        }
        true
    }

    /// B829: the host's Who's playing? for the lobby (`Room::setup`) when it differs from the lobby's copy: the entry
    /// while the page stands for the lobby, nothing (cleared) once it doesn't, so a guest joining later never sees a
    /// stale one. Sent again until the lobby has it (the host's own lobby echoes it a frame or two later).
    fn cup_setup_wire(&self) -> Option<String> {
        let r = self.net.room.as_ref().filter(|r| self.net.hosting && r.tour && !self.net.started)?;
        let want = if self.cup_page() { serde_json::to_string(&self.tour.entry).unwrap_or_default() } else { String::new() };
        (want != r.setup).then_some(want)
    }

    /// B825: `--shot` samples `tour-online` (the host's Who's playing? opened on the Tournament tile, two guests
    /// joined, a name typed) and `tour-online-guest` (the same lobby from a guest's machine).
    pub(in super::super) fn cup_sample(&mut self, guest: bool) {
        let mut r = Room { name: "MAYA".into(), tour: true, doubles: true, seats: vec![None; 4], ..Default::default() };
        for (p, n) in [(HOST, "MAYA"), ("k51qzi5uqu5d", "Sunny Day"), ("r8mxw2pa0c1e", "ACE-42")] {
            r.names.insert(p.into(), n.into());
        }
        self.net.room = Some(r);
        (self.net.go, self.net.short, self.net.joinable) = (Some(super::Go::Host), "K7QX".into(), true);
        (self.net.hosting, self.net.me) = (true, HOST.into());
        self.seats[0] = Some(Dev::Keys);
        self.cup_open(&mut Vec::new());
        self.cup_page_follow();
        self.tour.entry.add("Grandpa");
        if guest {
            // B829: the host's page as the lobby carries it
            if let Some(t) = self.cup_setup_wire() {
                self.net.room.as_mut().unwrap().setup = t;
            }
            (self.net.hosting, self.net.me, self.net.go) = (false, "k51qzi5uqu5d".into(), Some(super::Go::Code));
            self.cup_follow();
        }
    }

    /// B825: the line on an online Who's playing? under the code: the lobby's state, else what happens next.
    pub(in super::super) fn cup_page_line(&self) -> String {
        if let Some(s) = super::status_line(self) {
            return s;
        }
        let host = self.net.room.as_ref().and_then(|r| r.names.get(HOST)).map(|n| clean(n)).filter(|n| !n.is_empty());
        match (self.net.hosting, self.net.room.is_some()) {
            (true, false) => "Opening the lobby...".into(),
            (true, true) => "Friends who join with the code are added. Draw when everyone's in.".into(),
            (false, _) => format!("Waiting for {} to draw.", host.unwrap_or_else(|| "the host".into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::tournament::Entrant;

    fn lobby(names: &[(&str, &str)]) -> Menu {
        let mut m = Menu { screen: Screen::Lobby, ..Default::default() };
        m.net.go = Some(super::super::Go::Host);
        (m.net.hosting, m.net.me) = (true, HOST.into());
        let mut r = Room { tour: true, doubles: true, seats: vec![None; 4], ..Default::default() };
        for (i, (p, n)) in names.iter().enumerate() {
            r.names.insert((*p).into(), (*n).into());
            r.seats[i] = Some(Seat { peer: (*p).into(), pick: Pick::disc(i, 0) });
        }
        m.net.room = Some(r);
        m
    }

    fn net(fx: &[Effect]) -> Vec<Cmd> {
        fx.iter().filter_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None }).collect()
    }

    /// The next match's player on a machine picks there: onto the select once, back on the Standings when it's in;
    /// a machine with nobody in it waits on the Standings.
    #[test]
    fn players_pick_on_their_own_machine() {
        let cup = Cup::draw(Entry::online(&[("Ann".into(), String::new()), ("Bo".into(), "p2".into())]), 5);
        for me in [HOST, "p2", "w"] {
            let mut m = lobby(&[("host", "Ann"), ("p2", "Bo"), ("w", "Cy")]);
            if me != HOST {
                (m.net.hosting, m.net.me) = (false, me.into());
            }
            let r = m.net.room.as_mut().unwrap();
            (r.cup, r.picking) = (cup.to_text(), [HOST.to_string(), "p2".into()].into());
            (m.screen, m.tour.online, m.tour.cup, m.net.prepared) = (Screen::Tournament, true, Some(cup.clone()), true);
            let mut out = vec![];
            m.cup_pick(&mut out);
            if me == "w" {
                assert_eq!((m.screen, m.tour.picking), (Screen::Tournament, false), "a watcher waits");
                assert_eq!(m.cup_hint().as_deref(), Some("Ann and Bo are picking a character"));
                continue;
            }
            assert_eq!((m.screen, m.tour.picking), (Screen::Chars, true), "{me} picks");
            assert_eq!(net(&out), [Cmd::Prepared(false)], "not back on the Standings while picking");
            // its pick sent (the select ends on the lobby), not again before the lobby has it
            (m.screen, out) = (Screen::Tournament, vec![]);
            m.cup_pick(&mut out);
            assert!(out.is_empty() && m.screen == Screen::Tournament);
            m.screen = Screen::Lobby;
            m.net.room.as_mut().unwrap().picking.clear();
            m.cup_follow();
            m.cup_pick(&mut out);
            assert_eq!((m.screen, m.tour.picking), (Screen::Tournament, false), "{me} back on the Standings");
        }
    }

    #[test]
    fn mode_cycles_through_tournament() {
        let mut r = Room::default();
        assert_eq!(Menu::mode_cmd(&r), Cmd::Doubles(true));
        r.doubles = true;
        assert_eq!(Menu::mode_cmd(&r), Cmd::Tour(true));
        r.tour = true;
        assert_eq!(Menu::mode_cmd(&r), Cmd::Tour(false));
    }

    /// The host's Start: the lobby's people are the entrants (the host first, guests by their lobby name and machine),
    /// in the smallest draw they fit (F68: the line left over a bye, no computer player).
    #[test]
    fn setup_takes_the_lobby() {
        let mut m = lobby(&[("host", "Ann"), ("p2", "Bo"), ("p3", "")]);
        let mut out = vec![];
        assert!(m.cup_setup(&mut out));
        assert_eq!((m.screen, m.tour.page, m.tour.online), (Screen::Tournament, Page::Setup, true));
        let e = &m.tour.entry.entrants;
        assert_eq!((e.len(), m.tour.entry.size), (3, 4));
        assert_eq!((e[0].name.as_str(), e[0].peer.as_str()), ("Ann", HOST));
        assert_eq!((e[1].name.as_str(), e[1].peer.as_str()), ("Bo", "p2"));
        assert_eq!((e[2].name.as_str(), e[2].peer.as_str()), ("Player 3", "p3"));
        // not a Tournament lobby: Start as ever
        let mut s = lobby(&[("host", "Ann")]);
        s.net.room.as_mut().unwrap().tour = false;
        assert!(!s.cup_setup(&mut out));
    }

    /// B868: the host's own lobby person is on the host's machine whichever path put them on Who's playing? (Start's
    /// page, the guest's copy, or the page following the lobby), so their line never has a remove x.
    #[test]
    fn the_hosts_lobby_person_is_on_the_hosts_machine_on_every_path() {
        let mut m = lobby(&[("host", "Ann"), ("p2", "Bo")]);
        assert!(m.cup_setup(&mut vec![]));
        assert_eq!(m.tour.entry.entrants[0].peer, HOST, "Start's page");
        assert!(m.cup_guest_line(0));
        let g = guest_joins(m.net.room.as_ref().unwrap());
        assert_eq!(g.tour.entry.entrants[0].peer, HOST, "a guest's copy");
        let (mut f, _) = host_from_tile();
        opened(&mut f, &[("p2", "Bo")]);
        f.cup_page_follow();
        let hosts: Vec<_> = f.tour.entry.entrants.iter().filter(|x| x.name == "Ann").map(|x| x.peer.as_str()).collect();
        assert_eq!(hosts, [HOST], "the follow: once, on the host's machine");
        assert!(f.cup_guest_line(0));
    }

    /// A match's line-up: each entrant on their own machine, a typed name on the host's, the computer for a computer
    /// player or a machine that left; the cup goes out first, then the venue, the line-up and Start.
    #[test]
    fn match_lineup() {
        let mut m = lobby(&[("host", "Ann"), ("p2", "Bo")]);
        let mut entry = Entry::online(&[("Ann".into(), String::new()), ("Bo".into(), "p2".into()), ("Cy".into(), "gone".into())]);
        entry.add_entrant(Entrant::person("Di"));
        let cup = Cup::draw(entry, 7);
        let at = cup.next().unwrap();
        let [Side::In(a), Side::In(b)] = cup.sides(at.0, at.1) else { panic!() };
        let want = |e: usize| match cup.entry.entrants[e].name.as_str() {
            "Ann" | "Di" => "host",
            "Bo" => "p2",
            _ => CPU,
        };
        let (wa, wb) = (want(a), want(b));
        let text = cup.to_text();
        (m.tour.cup, m.tour.online) = (Some(cup), true);
        // a machine still on the last match's results: it waits, tried again in a second
        let mut out = vec![];
        m.cup_match(at, false, &mut out);
        assert!(net(&out).is_empty() && m.tour.playing.is_none() && m.tour.start_at.is_some());
        assert_eq!(m.cup_hint().as_deref(), Some("Waiting for Bo to leave the results"));
        m.net.room.as_mut().unwrap().ready.insert("p2".into());
        let mut out = vec![];
        m.cup_match(at, false, &mut out);
        let cmds = net(&out);
        assert_eq!(cmds.first(), Some(&Cmd::Cup(text)));
        let Some(Cmd::Lineup(false, seats)) = cmds.iter().find(|c| matches!(c, Cmd::Lineup(..))) else { panic!("{cmds:?}") };
        let peers: Vec<&str> = seats.iter().map(|s| s.as_ref().unwrap().peer.as_str()).collect();
        assert_eq!(peers, [wa, wb]);
        // one person of a machine in the match: it waits for their pick on that machine's select
        let pickers: Vec<&str> = peers.iter().copied().filter(|&p| p != CPU && peers.iter().filter(|&&q| q == p).count() == 1).collect();
        if !pickers.is_empty() {
            assert!(!cmds.contains(&Cmd::Start) && m.tour.playing.is_none() && m.tour.lined.is_some());
            let r = m.net.room.as_mut().unwrap();
            (r.ver, r.picking, r.tour, r.cup) = (r.ver + 1, pickers.iter().map(|p| p.to_string()).collect(), true, m.tour.wire.clone());
            assert!(m.cup_hint().unwrap().contains("picking a character"), "{:?}", m.cup_hint());
            let mut out = vec![];
            m.cup_match(at, false, &mut out);
            assert!(net(&out).is_empty(), "still picking");
            m.net.room.as_mut().unwrap().picking.clear();
            let mut out = vec![];
            m.cup_match(at, false, &mut out);
            assert_eq!(net(&out), [Cmd::Start]);
        } else {
            assert!(matches!(cmds.last(), Some(Cmd::Start)));
        }
        assert_eq!(m.tour.playing, Some(at));
        // watched as a computer match: both seats the computer's
        let mut out = vec![];
        m.cup_match(at, true, &mut out);
        let Some(Cmd::Lineup(_, seats)) = net(&out).into_iter().find(|c| matches!(c, Cmd::Lineup(..))) else { panic!() };
        assert!(seats.iter().all(|s| s.as_ref().unwrap().peer == CPU));
    }

    /// F73: Doubles on the lobby's Tournament menu: Start's Who's playing? is a doubles cup (a typed name joining the
    /// host's team, a friend on their own machine with a computer partner), and its match lines up four seats, each
    /// team's two together; at the launch each team's two characters are kept for its faces.
    #[test]
    fn doubles_cup_lines_up_teams() {
        let mut m = lobby(&[("host", "Ann"), ("p2", "Bo")]);
        m.net.team.cup_doubles = true;
        assert!(m.cup_setup(&mut vec![]));
        assert!(m.tour.entry.rules.doubles);
        assert!(m.tour.entry.add_person("Di").is_some());
        let e = &m.tour.entry.entrants;
        assert_eq!((e[0].pair(), e[0].peer.as_str(), e[1].pair(), e[1].peer.as_str()), ("Ann & Di".into(), HOST, "Bo".into(), "p2"));
        let cup = Cup::draw(m.tour.entry.clone(), 3);
        let (ann, bo) = (0, 1);
        let at = (0..cup.results.len()).flat_map(|r| (0..cup.results[r].len()).map(move |i| (r, i))).find(|&(r, i)| matches!(cup.sides(r, i), [Side::In(x), Side::In(y)] if [x, y].contains(&ann) && [x, y].contains(&bo))).unwrap();
        let [Side::In(a), _] = cup.sides(at.0, at.1) else { panic!() };
        (m.tour.cup, m.tour.online) = (Some(cup), true);
        m.net.room.as_mut().unwrap().ready.insert("p2".into());
        let mut out = vec![];
        m.cup_match(at, false, &mut out);
        let Some(Cmd::Lineup(true, seats)) = net(&out).into_iter().find(|c| matches!(c, Cmd::Lineup(..))) else { panic!("{out:?}") };
        let peers: Vec<String> = seats.iter().map(|s| s.as_ref().unwrap().peer.clone()).collect();
        let (first, second) = if a == ann { ([HOST, HOST], ["p2", CPU]) } else { (["p2", CPU], [HOST, HOST]) };
        assert_eq!(peers, [first, second].concat());
        // the launch: each team's first and second characters
        let mut r = m.net.room.clone().unwrap();
        (r.doubles, r.seats, r.cup) = (true, seats.clone(), m.tour.wire.clone());
        let mut kept = m.clone();
        kept.cup_kept(&r, vec![]);
        let c = kept.tour.cup.as_ref().unwrap();
        let pick = |j: usize| seats[j].as_ref().map(|s| (s.pick.char, s.pick.costume)).unwrap();
        assert_eq!(c.faces(a), [pick(0), pick(1)]);
        assert!(kept.doubles);
    }

    /// The host's cup goes out once per change; Back on the Standings ends it, the lobby's line-up put back.
    #[test]
    fn host_sends_and_ends() {
        let mut m = lobby(&[("host", "Ann"), ("p2", "Bo")]);
        let mut out = vec![];
        m.cup_setup(&mut out);
        let before = m.net.room.as_ref().unwrap().seats.clone();
        m.tour.cup = Some(Cup::draw(m.tour.entry.clone(), 3));
        m.tour.page = Page::Standings;
        let text = m.cup_wire().expect("a new cup goes out");
        assert_eq!(Some(text.clone()), m.tour.cup.as_ref().map(Cup::to_text));
        assert_eq!(m.cup_wire(), None, "sent once");
        m.net.room.as_mut().unwrap().cup = text;
        let mut out = vec![];
        assert!(m.cup_step(Press { back: true, ..Default::default() }, &mut out));
        assert_eq!((m.screen, m.tour.cup.is_none()), (Screen::Lobby, true));
        assert!(net(&out).contains(&Cmd::Lineup(true, before)));
        assert_eq!(m.cup_wire(), Some(String::new()), "the lobby told it's over");
    }

    /// F9b: End cup (Standings) and the champion's Lobby leave the host in the lobby, though the lobby still has the
    /// cup's text until the end reaches it (live, the host sat on an empty Tournament page).
    #[test]
    fn host_stays_in_the_lobby_after_ending() {
        let cup = Cup::draw(Entry::online(&[("Ann".into(), String::new()), ("Bo".into(), "p2".into())]), 5);
        for (page, k) in [(Page::Standings, Press { back: true, ..Default::default() }), (Page::Champion, Press { ok: true, ..Default::default() })] {
            let mut m = lobby(&[("host", "Ann"), ("p2", "Bo")]);
            let mut out = vec![];
            m.cup_setup(&mut out);
            (m.tour.cup, m.tour.page, m.sel) = (Some(cup.clone()), page, 1);
            m.net.room.as_mut().unwrap().cup = cup.to_text();
            assert!(m.cup_step(k, &mut out));
            assert_eq!(m.screen, Screen::Lobby);
            m.cup_pick(&mut out);
            assert_eq!(m.screen, Screen::Lobby, "{page:?}: stays in the lobby");
        }
    }

    /// F9b: the champion's Same names, new draw puts the lobby's line-up back (the guests wait there, not on the
    /// final's) and leaves the press to the offline page (Who's playing?); a guest's champion page has no buttons.
    #[test]
    fn same_names_puts_the_lobby_back() {
        let cup = Cup::draw(Entry::online(&[("Ann".into(), String::new()), ("Bo".into(), "p2".into())]), 5);
        let mut m = lobby(&[("host", "Ann"), ("p2", "Bo")]);
        let before = m.net.room.as_ref().unwrap().seats.clone();
        let mut out = vec![];
        m.cup_setup(&mut out);
        (m.tour.cup, m.tour.page, m.sel) = (Some(cup), Page::Champion, 0);
        let mut out = vec![];
        assert!(!m.cup_step(Press { ok: true, ..Default::default() }, &mut out));
        assert_eq!(net(&out), [Cmd::Lineup(true, before)]);
        assert!(m.tour.lobby.is_some(), "kept for End cup later");
        assert_eq!(m.cup_champion_rows(), Some(&["Same names, new draw", "Lobby"][..]));
        (m.net.hosting, m.net.me) = (false, "p2".into());
        assert_eq!(m.cup_champion_rows(), Some(&[][..]));
    }

    /// A guest takes the host's cup onto its Standings, keeps its own copy until the host's changes, and goes back to
    /// the lobby when it ends; its Enter starts nothing.
    #[test]
    fn guest_follows() {
        let mut m = lobby(&[("host", "Ann"), ("p2", "Bo")]);
        (m.net.hosting, m.net.me) = (false, "p2".into());
        m.net.go = Some(super::super::Go::Code);
        let cup = Cup::draw(Entry::online(&[("Ann".into(), String::new()), ("Bo".into(), "p2".into())]), 5);
        m.net.room.as_mut().unwrap().cup = cup.to_text();
        m.cup_follow();
        assert_eq!((m.screen, m.tour.page, m.tour.online), (Screen::Tournament, Page::Standings, true));
        assert!(m.tour.revealed.is_some(), "a fresh draw is revealed");
        // on the Standings it tells the host it's here, once
        assert!(m.cup_here());
        m.net.prepared = true;
        assert!(!m.cup_here());
        let mut out = vec![];
        m.tour_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut out);
        assert!(net(&out).is_empty() && m.tour.playing.is_none(), "{out:?}");
        // its own record stays until the host's text changes
        m.tour.cup.as_mut().unwrap().played.clear();
        m.cup_follow();
        assert!(m.tour.cup.as_ref().unwrap().played.is_empty());
        m.net.room.as_mut().unwrap().cup.clear();
        m.cup_follow();
        assert_eq!((m.screen, m.tour.online, m.tour.cup.is_none()), (Screen::Lobby, false, true));
    }

    /// F9a: an open lobby sits on its character select; the draw takes a guest from there (or the confirm) onto the
    /// Standings, but a guest picking for a cup match stays on its select.
    #[test]
    fn guest_follows_the_draw_off_its_select() {
        let cup = Cup::draw(Entry::online(&[("Ann".into(), String::new()), ("Bo".into(), "p2".into())]), 5);
        for screen in [Screen::Chars, Screen::Confirm] {
            let mut m = lobby(&[("host", "Ann"), ("p2", "Bo")]);
            (m.net.hosting, m.net.me, m.screen) = (false, "p2".into(), screen);
            m.net.go = Some(super::super::Go::Code);
            m.net.room.as_mut().unwrap().cup = cup.to_text();
            m.cup_follow();
            assert_eq!((m.screen, m.tour.page, m.tour.online), (Screen::Tournament, Page::Standings, true), "from {screen:?}");
        }
        let mut m = lobby(&[("host", "Ann"), ("p2", "Bo")]);
        (m.net.hosting, m.net.me, m.screen) = (false, "p2".into(), Screen::Tournament);
        m.net.room.as_mut().unwrap().cup = cup.to_text();
        m.cup_follow();
        (m.screen, m.tour.picking) = (Screen::Chars, true);
        let mut next = cup.clone();
        next.played.clear();
        m.net.room.as_mut().unwrap().cup = next.to_text();
        m.cup_follow();
        assert_eq!(m.screen, Screen::Chars, "picking for a match: stays on the select");
    }

    /// F9a: the host's Standings give the countdown for a match with a person in it, not the offline "grab a
    /// controller" (they pick on their own machine); a computer-only match keeps the offline line.
    #[test]
    fn host_hint_online() {
        let mut m = lobby(&[("host", "Ann"), ("p2", "Bo")]);
        let cup = Cup::draw(Entry::online(&[("Ann".into(), String::new()), ("Bo".into(), "p2".into())]), 5);
        m.net.room.as_mut().unwrap().ready.insert("p2".into());
        (m.screen, m.tour.online, m.tour.cup) = (Screen::Tournament, true, Some(cup));
        assert_eq!(m.cup_hint().as_deref(), Some("Play when ready"));
        m.net.room.as_mut().unwrap().ready.clear();
        assert_eq!(m.cup_hint().as_deref(), Some("Waiting for Bo to leave the results"));
    }

    /// The launch: every machine's kept menu plays the cup's next match from the room's text, with the names on it;
    /// a machine's seats get its own controller, then the keyboard.
    #[test]
    fn launch_keeps_the_cup() {
        let mut m = lobby(&[("host", "Ann"), ("p2", "Bo")]);
        let cup = Cup::draw(Entry::online(&[("Ann".into(), String::new()), ("Bo".into(), "p2".into())]), 9);
        let mut room = m.net.room.clone().unwrap();
        room.cup = cup.to_text();
        let flags = m.cup_kept(&room, vec!["--names".into(), "x,y".into()]);
        assert_eq!(m.tour.playing, cup.next());
        let i = flags.iter().position(|f| f == "--names").unwrap();
        assert!(flags[i + 1].contains("Ann") && flags[i + 1].contains("Bo"), "{flags:?}");
        room.seats = vec![Some(Seat { peer: HOST.into(), pick: Pick::disc(0, 0) }), Some(Seat { peer: HOST.into(), pick: Pick::disc(1, 0) })];
        let pad = bevy::prelude::Entity::from_raw_u32(9).unwrap();
        m.seats = [Some(Dev::Pad(pad)), None, None, None];
        assert_eq!(m.cup_devices(&room, HOST, &[]), vec![Dev::Pad(pad), Dev::Keys]);
        assert!(m.cup_devices(&room, "p9", &[]).is_empty(), "a machine watching has none");
    }

    /// B825: the lobby as the host's machine has it once open: the host, and the guests `names` (peer, name).
    fn opened(m: &mut Menu, names: &[(&str, &str)]) {
        let mut r = Room { tour: true, doubles: true, seats: vec![None; 4], ..Default::default() };
        for (p, n) in [(HOST, "Ann")].iter().chain(names) {
            r.names.insert((*p).into(), (*n).into());
        }
        (m.net.room, m.net.short) = (Some(r), "K7QX".into());
    }

    /// B825: the host's Tournament tile, online, from the Clubhouse (F76: Singles on its Tournament menu).
    fn host_from_tile() -> (Menu, Vec<Effect>) {
        let mut m = Menu::default();
        m.seats[0] = Some(Dev::Keys);
        let mut out = vec![];
        m.club_online(super::super::super::home::Row::Tournament, &mut out);
        assert_eq!(m.net.team.format_page, Some(0), "F76: Singles or Doubles first, on Singles");
        m.tour_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut vec![]);
        assert_eq!((m.net.team.format_page, m.net.team.cup_doubles, m.tour.entry.rules.doubles), (None, false, false));
        (m, out)
    }

    /// F76: the Tournament tile (and the list menu's Host Tournament, the same way in) asks Singles or Doubles over the
    /// host's Who's playing? before anything else on it: ↑↓ and the pointer move on the menu, not the page; Doubles
    /// makes the page a doubles cup's (a typed name joining the host's team) and the cup's format; Back leaves the
    /// lobby as Back on the page does.
    #[test]
    fn tile_asks_singles_or_doubles() {
        let (ok, back, down) = (Press { ok: true, ..Default::default() }, Press { back: true, ..Default::default() }, Press { down: true, ..Default::default() });
        let mut m = Menu::default();
        m.seats[0] = Some(Dev::Keys);
        m.club_online(super::super::super::home::Row::Tournament, &mut vec![]);
        let sel = m.sel;
        // drawn over the page at any width, with its own legend
        let t = super::super::super::pointer::tests::text_with_mods(0);
        for view in [[0.0, 0.0, 640.0, 448.0], [-107.0, 0.0, 747.0, 448.0]] {
            m.grid.view = view;
            super::super::super::drawn(&m, &t, &Default::default(), &[], 0, 0.0);
        }
        assert!(m.tour_legend().iter().any(|(_, w)| *w == "Choose") && !m.tour_legend().iter().any(|(_, w)| *w == "Draw"));
        m.tour_step(Dev::Keys, down, &mut vec![]);
        assert_eq!((m.net.team.format_page, m.sel), (Some(1), sel), "↑↓ on the menu, the page's row kept");
        *m.tour_cursor() = 2;
        assert_eq!(m.net.team.format_page, Some(2), "the pointer's row is the menu's");
        *m.tour_cursor() = 1;
        let mut out = vec![];
        m.tour_step(Dev::Keys, ok, &mut out);
        assert_eq!((m.net.team.format_page, m.net.team.cup_doubles, m.tour.entry.rules.doubles), (None, true, true));
        assert!(net(&out).is_empty(), "the lobby is already on Tournament");
        assert!(m.tour.entry.add_person("Di").is_some());
        assert_eq!(m.tour.entry.entrants[0].peer.as_str(), HOST);
        assert!(m.tour.entry.entrants[0].pair().contains(" & Di"), "{:?}", m.tour.entry.entrants[0].pair());
        // Back on the menu: out of the lobby, back on the tile
        let mut m = Menu::default();
        m.seats[0] = Some(Dev::Keys);
        m.club_online(super::super::super::home::Row::Tournament, &mut vec![]);
        let mut out = vec![];
        m.tour_step(Dev::Keys, back, &mut out);
        assert!(net(&out).contains(&Cmd::Leave) && !m.net.hosting && m.net.team.format_page.is_none(), "{out:?}");
    }

    /// A guest's machine joining the host's lobby `room` from its select (as a join lands).
    fn guest_joins(room: &Room) -> Menu {
        let mut g = Menu { screen: Screen::Chars, ..Default::default() };
        (g.net.go, g.net.me) = (Some(super::super::Go::Code), "p2".into());
        // still joining: no room yet
        g.cup_page_follow();
        g.net.room = Some(room.clone());
        g.cup_follow();
        g
    }

    fn shown(m: &Menu) -> Vec<String> {
        m.tour.entry.entrants.iter().map(|e| e.shown().to_string()).collect()
    }

    /// B825: Online + the Tournament tile opens the lobby straight onto the offline cup's Who's playing? (names, rules,
    /// Draw), the host on it; once the lobby is up its code and relay status are on the page (the code pill).
    #[test]
    fn tile_opens_the_setup_page_with_the_code() {
        let (mut m, out) = host_from_tile();
        let cmds = net(&out);
        assert!(cmds.iter().any(|c| matches!(c, Cmd::Host(_))) && cmds.contains(&Cmd::Tour(true)), "{cmds:?}");
        assert_eq!((m.screen, m.tour.page, m.tour.online, m.net.hosting), (Screen::Tournament, Page::Setup, true, true));
        assert!(m.cup_page() && m.tour.cup.is_none());
        let lines = m.tour_lines();
        assert!(lines.contains(&super::super::super::tour::Line::Add) && lines.contains(&super::super::super::tour::Line::Draw));
        opened(&mut m, &[]);
        m.cup_page_follow();
        let pill = super::super::super::frame::hex(0x1d2a44);
        let t = super::super::super::pointer::tests::text_with_mods(0);
        for view in [[0.0, 0.0, 640.0, 448.0], [-107.0, 0.0, 747.0, 448.0]] {
            m.grid.view = view;
            let d = super::super::super::drawn(&m, &t, &Default::default(), &[], 0, 0.0);
            let code: Vec<_> = d.out.iter().filter(|q| q.rgb == pill).collect();
            assert!(!code.is_empty(), "the code pill at {view:?}");
            assert!(code.iter().all(|q| q.dst[0] >= view[0] && q.dst[0] + q.dst[2] <= view[2] + 0.5), "inside the view at {view:?}");
        }
    }

    /// B825: a guest who joins is an entrant on the host's page (by lobby name, on their machine) and on the guest's
    /// own (read-only: its presses start nothing); the host can still type names; one who leaves gives the line back.
    #[test]
    fn a_joined_guest_is_an_entrant_on_both_machines() {
        let (mut m, _) = host_from_tile();
        opened(&mut m, &[("p2", "Bo")]);
        m.cup_page_follow();
        assert_eq!(&shown(&m)[..2], ["Ann", "Bo"]);
        assert_eq!(m.tour.entry.entrants[1].peer, "p2");
        m.tour.typing = Some((super::super::super::tour::NEW, "Cy".into(), false));
        m.tour_commit(false, &mut vec![]);
        m.cup_page_follow();
        assert_eq!(&shown(&m)[..3], ["Ann", "Bo", "Cy"], "a typed name stays");
        // a guest's line is theirs: not retyped or taken off here
        m.sel = 1;
        m.tour_step(Dev::Keys, Press { card: true, ..Default::default() }, &mut vec![]);
        m.tour_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut vec![]);
        assert!(m.tour.typing.is_none() && shown(&m)[1] == "Bo");
        let mut g = guest_joins(m.net.room.as_ref().unwrap());
        assert_eq!((g.screen, g.tour.page, g.tour.online), (Screen::Tournament, Page::Setup, true));
        assert_eq!(&shown(&g)[..2], ["Ann", "Bo"]);
        assert!(g.tour_lines().iter().all(|l| matches!(l, super::super::super::tour::Line::Name(_))), "names only");
        let mut out = vec![];
        g.tour_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut out);
        g.tour_step(Dev::Keys, Press { name: true, ..Default::default() }, &mut out);
        assert!(net(&out).is_empty() && g.tour.cup.is_none(), "{out:?}");
        // a third machine joins: on both
        for x in [&mut m, &mut g] {
            x.net.room.as_mut().unwrap().names.insert("p3".into(), "Dee".into());
        }
        m.cup_page_follow();
        g.cup_follow();
        assert!(shown(&m).contains(&"Dee".to_string()) && shown(&g).contains(&"Dee".to_string()));
        // Bo leaves the lobby: their line is a computer player's again
        m.net.room.as_mut().unwrap().names.remove("p2");
        m.cup_page_follow();
        assert!(!shown(&m).contains(&"Bo".to_string()) && shown(&m).contains(&"Cy".to_string()));
        // the host turns the lobby to Singles: the guest is back in the lobby
        g.net.room.as_mut().unwrap().tour = false;
        g.cup_follow();
        assert_eq!((g.screen, g.tour.online), (Screen::Lobby, false));
    }

    /// B829: the host's typed names, draw size and courts reach a guest's page before the draw (the lobby still open
    /// to joins); the lobby's copy is cleared once the page no longer stands for it, and a copy this build can't read
    /// falls back to the lobby's people.
    #[test]
    fn guests_see_the_hosts_setup_before_the_draw() {
        let (mut m, _) = host_from_tile();
        opened(&mut m, &[("p2", "Bo")]);
        m.cup_page_follow();
        assert_eq!(m.cup_setup_wire(), Some(serde_json::to_string(&m.tour.entry).unwrap()));
        m.tour.typing = Some((super::super::super::tour::NEW, "Cy".into(), false));
        m.tour_commit(false, &mut vec![]);
        m.tour_step(Dev::Keys, Press { page: true, ..Default::default() }, &mut vec![]);
        m.tour.entry.rules.court = Some(2);
        let size = m.tour.entry.size;
        let sent = m.cup_setup_wire().expect("the host's page goes out");
        m.net.room.as_mut().unwrap().setup = sent;
        assert!(m.cup_setup_wire().is_none(), "not sent again once the lobby has it");
        assert!(m.net.room.as_ref().unwrap().cup.is_empty(), "joins stay open");
        let g = guest_joins(m.net.room.as_ref().unwrap());
        assert_eq!((g.screen, g.tour.page), (Screen::Tournament, Page::Setup));
        assert_eq!(&shown(&g)[..3], ["Ann", "Bo", "Cy"]);
        assert_eq!((g.tour.entry.size, g.tour.entry.rules.court), (size, Some(2)));
        let t = super::super::super::pointer::tests::text_with_mods(0);
        for view in [[0.0, 0.0, 640.0, 448.0], [-107.0, 0.0, 747.0, 448.0]] {
            let mut g = guest_joins(m.net.room.as_ref().unwrap());
            g.grid.view = view;
            super::super::super::drawn(&g, &t, &Default::default(), &[], 0, 0.0);
        }
        // a copy this build can't read: the lobby's people instead
        let mut r = m.net.room.clone().unwrap();
        r.setup = "{not an entry".into();
        assert_eq!(&shown(&guest_joins(&r))[..2], ["Ann", "Bo"]);
        assert!(setup_entry(r#"{"entrants":[],"size":5,"rules":{"sets":1,"games":4,"court":null,"final_court":null,"cpu":"Ask"}}"#).is_none());
        // drawn: the page no longer stands for the lobby, so its copy is cleared
        m.tour_step(Dev::Keys, Press { name: true, ..Default::default() }, &mut vec![]);
        assert!(m.tour.cup.is_some());
        assert_eq!(m.cup_setup_wire(), Some(String::new()));
    }

    /// B825: the host's Draw starts the cup as ever; the guest follows onto the same Standings, and End cup later puts
    /// back the lobby as it was at the draw.
    #[test]
    fn draw_reaches_the_standings_on_both() {
        let (mut m, _) = host_from_tile();
        opened(&mut m, &[("p2", "Bo")]);
        m.cup_page_follow();
        let mut g = guest_joins(m.net.room.as_ref().unwrap());
        m.sel = m.tour_lines().iter().position(|l| *l == super::super::super::tour::Line::Draw).unwrap();
        m.tour_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut vec![]);
        assert_eq!((m.screen, m.tour.page), (Screen::Tournament, Page::Standings));
        assert!(!m.tour.lobby_page && m.tour.lobby.is_some());
        let text = m.cup_wire().expect("the cup goes out");
        g.net.room.as_mut().unwrap().cup = text.clone();
        g.cup_follow();
        assert_eq!((g.screen, g.tour.page, g.tour.online), (Screen::Tournament, Page::Standings, true));
        assert_eq!(g.tour.cup.as_ref().map(Cup::to_text), Some(text));
        assert!(!g.tour.lobby_page);
        // the cup ended: the guest goes to the lobby as before (F9b), not back to the page
        g.net.room.as_mut().unwrap().cup.clear();
        g.cup_follow();
        assert_eq!(g.screen, Screen::Lobby);
    }

    /// B825: the host's Back on the page leaves the lobby (asked first with a guest in it); a cancelled leave comes
    /// back to the page.
    #[test]
    fn back_leaves_the_lobby() {
        let (mut m, _) = host_from_tile();
        opened(&mut m, &[("p2", "Bo")]);
        m.cup_page_follow();
        let mut out = vec![];
        m.tour_step(Dev::Keys, Press { back: true, ..Default::default() }, &mut out);
        assert!(m.net.leave.is_some() && m.screen == Screen::Lobby, "asked first");
        m.net.leave = None;
        m.cup_page_follow();
        assert_eq!(m.screen, Screen::Tournament, "cancelled: back on the page");
        let (mut m, _) = host_from_tile();
        opened(&mut m, &[]);
        let mut out = vec![];
        m.tour_step(Dev::Keys, Press { back: true, ..Default::default() }, &mut out);
        assert!(net(&out).contains(&Cmd::Leave) && m.screen != Screen::Tournament && !m.tour.online, "{:?}", m.screen);
    }
}
