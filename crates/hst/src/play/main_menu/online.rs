//! The Online screens (M2f, `net.rs`): Host, Find, Quickplay, Join by Code and the relay setting. Find lists every open
//! lobby first (singles and doubles together); Host and Quickplay ask singles/doubles, Join by Code and a link take the
//! lobby's (B225). Then this
//! machine's 1–3 players take their controllers (no more than the lobby's open seats) and join (or open) the lobby on
//! placeholder picks, which holds their seats while they pick on the same character select as Local (B195; no
//! computer players: the open seats are for the other peers). The lobby: its seats (who, their name, picking or
//! ready), the code and link to share, Start (the open seats to the computer), Ready, Characters (pick again), Court
//! (the host's confirm screen: court, sets, games, umpire, until Start), Leave and taking a player out. The host adds a
//! computer player to an open seat and picks its character, costume and level on the select with its own cursor
//! (B216; △ removes it); its pick goes into the room like a person's. The player's
//! name (Name, `online.txt`'s `name`) is typed on Join by Code's keys.

use bevy::prelude::*;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use super::osk::{self, Did};
use super::pointer::{Act, OK};
use super::{Draw, Effect, Menu, Press, Screen, Tex, WHITE, step_rows};

mod arrange;
mod cup;
mod lobby;
mod team;
// F27: Gauntlet's and Challenge's Open to online
mod open;
pub(super) use open::OPEN_TO_ONLINE;
pub(super) use open::as_doubles;
use crate::mods_online::{self as mo, Ask, Wire};
use crate::net::{Cmd, Event, Listing, Live, Msg, Net, Online, Pick, Relay, Room, SHORT, SYMBOLS, Seat, is_short};

/// What Online does once this machine's players are picked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Go {
    Host,
    Find,
    Quick,
    Code,
}

/// The Online screens' state, in `Menu`.
#[derive(Clone, Debug, Default)]
pub struct View {
    /// F41: the Daily challenge's page and run.
    pub daily: super::daily_challenge::Daily,
    pub go: Option<Go>,
    pub cfg: Option<Online>,
    pub status: String,
    pub code: String,
    /// Hosting: the short code (B104; empty until it's on the DHT, or if it can't be).
    pub short: String,
    /// Join by Code's code to join (typed, pasted or from the link).
    pub paste: String,
    /// Join by Code's typed short code so far.
    pub entry: String,
    pub room: Option<Room>,
    pub list: Vec<Listing>,
    pub started: bool,
    /// Mods in the lobby (M2i), by their looks (pack hash): where this machine has them (`None`: a stand-in plays
    /// it), the ones asked for and not here yet, the one the prompt asks about, the line-up last reported settled.
    pub looks: HashMap<u64, Option<PathBuf>>,
    pub wanted: HashSet<u64>,
    /// B537: how far each `wanted` one's download is (bytes so far, the pack's length), once its bytes start coming.
    pub progress: HashMap<u64, (u64, u64)>,
    pub ask: Option<u64>,
    /// After a match, the mods it downloaded (folder, name) the lobby asks whether to keep (Keep Online Downloads),
    /// and the ones already kept or turned down, not asked about again.
    pub keep: Vec<(PathBuf, String)>,
    pub kept: HashSet<PathBuf>,
    /// B484: the prompt's cursor when it's asked over the select or the confirm (the lobby's is `sel`).
    pub ask_row: usize,
    /// M171: the host's rules (`Room::rules`) while the note on how they differ from this disc's shows (`rules_note`).
    pub rules_note: Option<String>,
    pub ready: Option<u32>,
    /// The lobby's picks' faces still being drawn here (`previews::lent_drawn`): Ready holds for them, `poll` caps it.
    pub faces: bool,
    /// B530: the line-up (`Room.ver`) this machine last tried to send its custom characters' picks again for.
    pub rewired: Option<u32>,
    /// B641: the picks this machine last sent from the select during the host's countdown (what its players were on).
    pub rushed: Option<Vec<Pick>>,
    /// B281: what this machine last told the host about still choosing about a mod.
    pub deciding: bool,
    /// M122: what this machine last told the host about downloading mods' looks (how far, in 5 % steps).
    pub fetching: Option<u8>,
    /// This machine hosts the lobby; as a guest, it said it's ready.
    pub hosting: bool,
    pub prepared: bool,
    /// The code screen types this player's name, not a code.
    pub naming: bool,
    /// B323: the Relay row on its last choice, Custom... (OK types a relay URL); the code screen types that URL
    /// (`naming` too: Save, not Join).
    pub custom: bool,
    pub url: bool,
    /// Find: the chosen lobby's open seats, the most players this machine may bring (0: no lobby chosen).
    pub fit: usize,
    /// Joining or opening a lobby: its first line-up opens the character select (B195).
    pub pick_next: bool,
    /// B393: the select is the one joining or opening the lobby opened (no lobby screen seen yet): its Back leaves the
    /// lobby for the controllers it came from, not on to a lobby screen never shown.
    pub first: bool,
    /// B201: this machine's peer name in the seats ("host", or a guest's endpoint ID; empty until known), and the
    /// select's places last sent.
    pub me: String,
    pub sent: Option<Vec<Live>>,
    /// B236: Find's lists still to come (two a search: the LAN's, then the DHT's), what the last failure stopped (its
    /// panel's title), and the spinner's clock (seconds).
    pub finding: u8,
    pub fail: Option<&'static str>,
    pub spin: f32,
    /// B467: why the Online screen's own search came up empty (the lobby list couldn't be read); its card says it.
    pub why: String,
    /// B216: the host's computer player (its seat) whose character it's picking on the select.
    pub edit: Option<usize>,
    /// The court or umpire select was opened from the lobby's settings row (closing it goes back there).
    pub venue: bool,
    /// B523: the host's held card (its seat), carried to another to swap them; the kick being confirmed (the seat,
    /// and the lobby item to go back to; the prompt's cursor is `sel`).
    pub grab: Option<usize>,
    pub kick: Option<(usize, usize)>,
    /// Concept: leaving with others in the lobby, being confirmed (the lobby item to go back to).
    pub leave: Option<usize>,
    /// B519 (M120): hosting, friends can join now (`Event::Joinable`): until then the code is greyed and not copied.
    pub joinable: bool,
    /// M120: a guest's players all ready on the select before the lobby's first line-up came: their picks go to the
    /// host as it comes (`poll`).
    pub early: bool,
    /// M126: joining to rejoin the match a refresh or crash left (`linked`): the seat this player had there.
    pub rejoin: Option<u8>,
    /// M199: a saved online match chosen to host again (Continue's Open lobby, `netplay::host_again`): the next lobby
    /// hosted skips the select and offers it once it's open (`poll`).
    pub host_save: bool,
    /// F34: the lobby's Team up (its menu, the host's run out to the lobby, a guest following it).
    pub team: team::Team,
}

/// M120: another machine's seat on the select's compact card: its player's name and ping (none for the computer's),
/// where they are (Picking..., Not ready, Ready), a computer's rank.
pub(super) struct Facts {
    pub owner: String,
    pub ping: Option<u32>,
    /// B733: how its machine's link to the host goes (Direct / Relayed), shown with the ping.
    pub path: Option<hst_base::net::PathKind>,
    pub state: &'static str,
    pub rank: Option<String>,
    /// M95: a human's platform and input.
    pub device: Option<crate::device::Device>,
    /// M122: its machine still downloading a mod's looks, this far (percent).
    pub fetching: Option<u8>,
}

/// B733: a seat card's ping line: the round trip, and whether its link is direct or through a relay ("Online" while
/// the host hasn't seen the path yet, or from an older host's room).
pub(super) fn ping_line(ms: u32, path: Option<hst_base::net::PathKind>) -> String {
    format!("{} - {ms} ms", path.map_or("Online", |p| p.label()))
}

/// What an Online press asks of the app.
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)] // a press's few effects live for one frame; boxing `Net`'s command only adds an allocation
pub enum Fx {
    Net(Cmd),
    /// Stop the network (back to the main menu, or the relay changed).
    Off,
    Paste,
    /// B526: what the browser's clipboard read got (`web::read_clipboard`): its text, and whether the next tap reads it
    /// again (refused outside a tap).
    #[cfg(target_arch = "wasm32")]
    Clip(Option<String>, bool),
    Copy,
    SaveCfg,
    /// Read `online.txt` (opening the Online screen).
    Load,
    /// F27: Open to online from a Gauntlet or Challenge page: `online.txt` read, then a team-up lobby of that mode
    /// hosted.
    Open(u8),
}

/// The name's keys on the same grid, and its longest.
const NAME_MAX: usize = 16;
/// B323: a relay URL's keys (the rest typed or pasted), and its longest.
const URL_KEYS: &[u8; 40] = b"abcdefghijklmnopqrstuvwxyz0123456789.-:/";
const URL_MAX: usize = 120;
/// F25: the modes as Play's (Singles, Doubles, Tournament), then Find a lobby (its list has Join by Code).
const ROWS: [&str; 9] = ["Singles", "Doubles", "Tournament", "Team up", "Daily challenge", "Find a lobby", "Name", "Relay", "Back"];
/// F34: `ROWS`' places after the modes: Team up (its menu: Gauntlet or Challenge), F41's Daily challenge, Find a lobby,
/// Name, Relay, Back.
const TEAM_ROW: usize = 3;
pub(super) const DAILY_ROW: usize = 4;
const FIND_ROW: usize = 5;
const NAME_ROW: usize = 6;
const RELAY_ROW: usize = 7;
const BACK_ROW: usize = 8;
/// Where `ROWS` are drawn (Back has none: the title tab and ○ are Back), before `online_screen` scrolls them. B695: on
/// a short view (a big Menu Size) the big pills close up to fit over the help line, then stop at 36 apart (the list
/// scrolls).
fn row_rects(g: &super::Grid) -> Vec<[f32; 4]> {
    let (top, foot) = card_span(g);
    // F25: one centred column of Play's coloured bars, Name and Relay small under them; no card
    // B695: a short view closes the gaps (to 4) and then scrolls (`online_screen`); the pills keep their height
    let p = PITCH.min(((foot - top - 76.0) / NAME_ROW as f32).floor()).max(PITCH - 6.0);
    // a narrow view (a big Menu Size) narrows the bars so the hand still fits left of them
    let bw = 378.0f32.min(g.view[2] - g.view[0] - 2.0 * 66.0);
    let sw = 300.0f32.min(bw - 40.0);
    let mut v: Vec<[f32; 4]> = (0..NAME_ROW).map(|i| [320.0 - bw / 2.0, top + p * i as f32, bw, PITCH - 10.0]).collect();
    v.extend((0..2).map(|i| [320.0 - sw / 2.0, top + NAME_ROW as f32 * p + 20.0 + 30.0 * i as f32, sw, 26.0]));
    v
}

/// B695: the lobby list's place on the view: its left and width (480, narrower on a narrow view), the first row's
/// top, how many rows show (6 while the screen fits the view), the note's top and whether the court column fits.
struct LobbiesGeo {
    x: f32,
    w: f32,
    top: f32,
    rows: usize,
    note: f32,
    court: bool,
}

fn lobbies_geo(g: &super::Grid) -> LobbiesGeo {
    let cut = g.view[1].max(0.0);
    // a short view closes the gap under the title tab first (by up to 20)
    let top = 76.0 + cut - cut.min(20.0);
    let note = 346.0 + (g.view[3] - 432.0).min(0.0);
    let rows = (((note - top + 6.0) / 44.0 + 0.01).floor() as usize).clamp(1, 6);
    let w = 480.0f32.min(640.0 + 2.0 * g.extra - 140.0);
    LobbiesGeo { x: 320.0 - w / 2.0, w, top, rows, note, court: w >= 400.0 }
}

/// B695: where Join by Code's (and the relay URL's) block goes on the view (`code_fit`).
struct CodeFit {
    /// How far the entry row moves (from 72).
    dy: f32,
    /// The keys' first row and the rows' pitch.
    top: f32,
    pitch: f32,
    /// The buttons' row's gap under the keys, and the keys' and buttons' height (the letters keep their size).
    gap: f32,
    kh: f32,
    /// The keys' left and pitch across (a button is two keys wide).
    left: f32,
    across: f32,
    /// The scale the block is drawn at, about its top's middle.
    s: f32,
}

/// B695: Join by Code's block on the view `g`, its keys' first row at `top` (`rows` of them, none on a touch screen).
/// While the screen fits the view, as it is (72 down, keys 58 across and 44 apart); a short view closes the gap under
/// the title tab (by up to 28) and over the info bar (to 4), the gap over the keys (to 2) and flattens the keys (to 26 high, 2 apart), and a
/// narrow one narrows them (to 48 across), before the block shrinks as one; the letters stay their size.
fn code_fit(g: &super::Grid, top: f32, rows: usize) -> CodeFit {
    let cut = g.view[1].max(0.0);
    let (from, foot) = (72.0 + cut - cut.min(28.0), 396.0 + (g.view[3] - 432.0).min(0.0));
    // a short view's block comes as close as 4 to the info bar
    let room = foot - from + if cut > 0.0 { 4.0 } else { 0.0 };
    let across = ((640.0 + 2.0 * g.extra - 24.0) / 8.0).floor().clamp(48.0, 58.0);
    let rows = rows as f32;
    let (lead, pitch, gap, kh) = if top - 72.0 + 44.0 * rows + 46.0 <= room {
        (top - 72.0, 44.0, 8.0, 38.0)
    } else {
        // the entry pills (38; the code's 4 lower than the URL's), then the rows and the buttons' row, each 2 under
        // the last
        let lead = if top > 124.0 { 44.0 } else { 40.0 };
        let pitch = ((room - lead) / (rows + 1.0)).floor().clamp(28.0, 40.0);
        (lead, pitch, 2.0, pitch - 2.0)
    };
    let high = lead + pitch * rows + gap + kh;
    let s = (room / high).min((640.0 + 2.0 * g.extra - 16.0) / (8.0 * across)).min(1.0);
    CodeFit { dy: from - 72.0, top: from + lead, pitch, gap, kh, left: 320.0 - 4.0 * across, across, s }
}

/// The big pills' pitch (`row_rects`).
const PITCH: f32 = 54.0;

/// B695: the Online card's (and its list's) top and foot on the view `g`: over the help line (`Draw::info`, from 404),
/// closer in by what a big Menu Size cuts off the screen.
fn card_span(g: &super::Grid) -> (f32, f32) {
    let (top, foot) = super::home::span(g);
    (top, foot - 30.0)
}

/// The lobby's buttons: the host's, a seated guest's (Ready shows "Not Ready" once ready), and with no lobby. B214:
/// no Vote button (B226 removes lobby voting).
/// B213: "Public" is the host's Public/Private switch (labelled with what the lobby is).
/// B370: "Code" is the invite box's code (OK copies the link, as Copy Link).
/// B526: a browser's LAN lobby (`lan_host`) has "Paste" (a guest's link back) where "Public" is: it's listed nowhere.
/// B396: in the side panel's invite box and the bottom bar; "Chat" (when chat's on) goes before Start / Ready; a
/// player's own seat card is where they pick again (no Characters button).
const HOST_BUTTONS: [&str; 4] = ["Code", "Copy Link", "Public", "Start"];
const GUEST_BUTTONS: [&str; 3] = ["Code", "Copy Link", "Ready"];

/// What a lobby selection is: a seat (the host's △ takes a guest out, a computer off) or a button.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Item {
    Seat(usize),
    Button(&'static str),
    /// B201: the host's singles / doubles switch (the settings row's last pill).
    Mode,
    /// The host's settings row (`SETTINGS` of them): the court and umpire (✕ opens their select), sets, games, mods,
    /// markers (←→ change them for everyone).
    Set(usize),
}
/// The settings row's pills before Mode: court, umpire, sets, games, mods, markers.
const SETTINGS: usize = 6;
/// A seat's note for a mod this machine doesn't have and won't download.
const STAND_IN: &str = "You don't have this mod: you'll see its base character";
/// The prompt for a mod this machine doesn't have: fetch its looks or not, and whether to ask again.
const ASK_ROWS: [(&str, bool, Ask); 4] =
    [("Always download", true, Ask::Always), ("Download this one", true, Ask::Each), ("Not this time", false, Ask::Each), ("Never download", false, Ask::Never)];

/// The prompt after a match for the mods it downloaded: add them to this machine's mods or not, and whether to ask again.
const KEEP_ROWS: [(&str, bool, Ask); 4] =
    [("Keep these", true, Ask::Each), ("Always keep", true, Ask::Always), ("Not this time", false, Ask::Each), ("Never keep", false, Ask::Never)];
/// `KEEP_ROWS`' "Not this time" (○ on the prompt).
const NOT_NOW: usize = 2;

impl Menu {
    /// A prompt is up over the lobby: a mod to download, or the downloads to keep.
    pub(super) fn lobby_asking(&self) -> bool {
        self.net.ask.is_some() || !self.net.keep.is_empty() || self.net.kick.is_some() || self.net.leave.is_some()
    }

    pub(super) fn online(&self) -> bool {
        self.net.go.is_some()
    }

    /// The most players this machine may bring online.
    pub(super) fn local_max(&self) -> usize {
        let n = if self.doubles { 3 } else { 1 };
        if self.net.fit > 0 { n.min(self.net.fit) } else { n }
    }

    /// Concept: the room seat another pad on this machine takes with ✕: the first open one (the host seats it there,
    /// `Room::repick`), while this machine may bring another player.
    pub(super) fn lobby_join_seat(&self) -> Option<usize> {
        if !self.select_online() || !matches!(self.screen, Screen::Lobby | Screen::Chars) || self.net.edit.is_some() || self.counting() > 0 {
            return None;
        }
        let mine = (0..4).filter(|&p| self.seats[p].is_some()).count();
        let held = self.seats.contains(&Some(super::Dev::Open));
        if mine == 0 || mine >= self.local_max() && !held {
            return None;
        }
        if let Some(p) = (0..4).find(|&p| self.seats[p] == Some(super::Dev::Open)) {
            return Some(p);
        }
        self.net.room.as_ref()?.seats.iter().position(Option::is_none).filter(|&i| i < 4)
    }

    /// Concept: `dev` joins the lobby in [`Menu::lobby_join_seat`] and picks on the select.
    pub(super) fn lobby_join(&mut self, dev: super::Dev, out: &mut Vec<Effect>) -> bool {
        let Some(i) = self.lobby_join_seat() else { return false };
        (self.seats[i], self.players[i], self.scroll[i]) = (Some(dev), default(), 0);
        self.recall(i);
        out.extend([Effect::Sound(2), Effect::Online(Fx::Net(Cmd::Picks(self.picks())))]);
        if self.screen == Screen::Lobby {
            self.go(Screen::Chars, out);
        }
        true
    }

    /// This machine's players' picks, in seat order.
    fn picks(&self) -> Vec<Pick> {
        (0..self.players()).filter(|&p| self.seats[p].is_some()).map(|p| self.wire(p)).collect()
    }

    /// Player `p`'s pick as it travels.
    fn wire(&self, p: usize) -> Pick {
        let random = self.players[p].random;
        let (w, costume) = self.pick(p);
        Pick { random, swap: self.players[p].swap, ..self.who_pick(w, costume) }
    }

    /// Character `w` in `costume` as it goes over the network.
    fn who_pick(&self, w: super::Who, costume: usize) -> Pick {
        match w {
            // a mod: its donor, and its gameplay data for every peer
            super::Who::Mod(i) => {
                let m = &self.mods[i];
                // ponytail: B336's read-in is asked here but not waited for; a hover in the select has read it already
                crate::modfs::ready(&m.dir);
                Pick { r#mod: Wire::of(m, costume).map_err(|e| warn!("{e}")).ok().map(Box::new), ..Pick::disc(m.donor, costume) }
            }
            super::Who::Disc(c) => Pick::disc(c, costume),
        }
    }

    /// B216: online, the player `dev` drives on the select (it sits in seat `p`): the host's first device drives the
    /// computer player it's picking for, every other its own.
    pub(super) fn online_driven(&self, dev: super::Dev, p: usize) -> Option<usize> {
        let first = (0..4).find(|&q| self.seats[q].is_some()).and_then(|q| self.seats[q]);
        match self.net.edit {
            Some(i) if self.net.hosting && first == Some(dev) => Some(i),
            _ => Some(p),
        }
    }

    /// B216: the host's lobby into the select to pick seat `i`'s computer player (`new`: the one just added).
    fn edit_bot(&mut self, i: usize, new: Option<&Pick>, out: &mut Vec<Effect>) {
        self.align();
        if let Some(p) = new {
            self.players[i] = super::Player { cursor: super::GRID.iter().position(|g| g.0 == p.char).unwrap_or(0), costume: p.costume, ..default() };
            // B269: the cursor on the cell the last pick readied on
            if let Some(c) = self.last {
                self.put(i, c);
                self.players[i].tab = self.last_tab;
                self.skip_taken();
            }
            // B311: on the costume the lobby has
            if p.r#mod.is_none() && !p.random && self.cell(i) == Some(super::Who::Disc(p.char)) {
                self.players[i].costume = p.costume;
            }
        }
        self.players[i].ready = false;
        self.scroll = [0; 4];
        self.net.edit = Some(i);
        self.net.status.clear();
        self.go(Screen::Chars, out);
    }

    /// B216: the host's computer player in seat `p` ready on the select: its pick to the lobby, which carries it to
    /// everyone and into the handshake at Start like a person's.
    pub(super) fn online_bot_ready(&mut self, p: usize, out: &mut Vec<Effect>) {
        self.bot_to_lobby(p, out);
        out.push(Effect::Online(Fx::Net(Cmd::Bot(p, Some(self.wire(p))))));
    }

    /// The host's select on computer seat `p` done (readied or backed out): the lobby, the cursor on that seat.
    pub(super) fn bot_to_lobby(&mut self, p: usize, out: &mut Vec<Effect>) {
        self.net.edit = None;
        self.go(Screen::Lobby, out);
        self.sel_seat(p);
    }

    /// The lobby's cursor back on seat `p`'s card (the computer player just picked for), not 1P's.
    /// The seat under the lobby cursor (its card shows the host's △ hint).
    pub(super) fn lobby_focus(&self) -> Option<usize> {
        match self.items().get(self.sel) {
            Some(Item::Seat(i)) => Some(*i),
            _ => None,
        }
    }
    pub(super) fn sel_seat(&mut self, p: usize) {
        if let Some(k) = self.items().iter().position(|it| *it == Item::Seat(p)) {
            self.sel = k;
        }
    }

    /// B611: seat `p`'s card's place in the lobby's items (its row), if it's in the room.
    pub(super) fn seat_row(&self, p: usize) -> Option<usize> {
        self.items().iter().position(|it| *it == Item::Seat(p))
    }

    /// The lobby this machine would host: its players in the first seats, the rest open.
    fn room(&self) -> Room {
        let cfg = self.net.cfg.clone().unwrap_or_default();
        let mut seats: Vec<Option<Seat>> = vec![None; self.players()];
        for (s, pick) in seats.iter_mut().zip(self.picks()) {
            *s = Some(Seat { peer: "host".into(), pick });
        }
        let (court, umpire) = self.venue();
        let names = [("host".to_string(), cfg.name.clone())].into();
        let picking = ["host".to_string()].into();
        let court_mod = self.court_mod_wire();
        // F27: opened to online from Gauntlet or Challenge: hosted already in that team-up mode
        let team = self.net.team.open;
        Room { name: cfg.name, doubles: self.doubles, court, sets: self.sets, games: self.games, umpire, seats, names, picking, private: cfg.private, court_mod, no_marks: self.no_marks, team, ..Default::default() }
    }

    /// B323: the relay URL screen's keys (the name and the code type in `osk`).
    pub(super) fn keys(&self) -> &'static [u8] {
        URL_KEYS
    }

    /// The lobby's selectable things (B396): the seats' cards (the host's: every seat; a guest's: its own), the side
    /// panel's settings (host), then the buttons.
    fn items(&self) -> Vec<Item> {
        let room = self.net.room.as_ref();
        // Settings → Chat (what `chat::HIDDEN` follows)
        // concept: chat is the in-game overlay (T), not a lobby item
        let chat: Option<Item> = None;
        let with_chat = |b: &[&'static str]| {
            let (last, rest) = b.split_last().unwrap();
            rest.iter().map(|b| Item::Button(b)).chain(chat).chain([Item::Button(last)]).collect::<Vec<_>>()
        };
        let n = room.map_or(0, |r| r.seats.len());
        // no room yet ("Creating lobby...", or it failed): only Leave is drawn
        if self.net.hosting && room.is_some() {
            let seats = (0..n).map(Item::Seat);
            let lan = self.lan_host();
            let mut items: Vec<Item> = seats.chain(lobby::SIDE).chain(with_chat(&HOST_BUTTONS)).map(|it| if lan && it == Item::Button("Public") { Item::Button("Paste") } else { it }).collect();
            // M197: an unfinished match's Resume / New match picker leads the bottom bar, before Start
            if room.is_some_and(|r| r.resume.is_some()) {
                items.insert(items.len() - 1, Item::Button("Match"));
            }
            items
        } else if room.is_some() && !self.net.started && !self.net.pick_next {
            (0..n).filter(|&i| self.mine(i)).map(Item::Seat).chain(with_chat(&GUEST_BUTTONS)).collect()
        } else if !self.net.hosting && crate::net::rtc::is_answer(&self.net.code) {
            // B526: a browser's LAN guest waiting for the host: its answer goes back by Copy Link
            vec![Item::Button("Copy Link"), Item::Button("Leave")]
        } else {
            vec![Item::Button("Leave")]
        }
    }

    /// B526: hosting a browser's LAN lobby (M2k): its code is a WebRTC offer, the guests' answers come back by Paste.
    pub(super) fn lan_host(&self) -> bool {
        self.net.hosting && crate::net::rtc::is_offer(&self.net.code)
    }

    /// B370: where `items` are drawn (640×448, `lobby::Geo`): a seat's card, the top bar's code pill and Start (a guest's Ready), the settings row, the bottom row's buttons.
    pub(super) fn lobby_rects(&self) -> Vec<[f32; 4]> {
        self.lobby_rects_geo()
    }

    /// The host's ←→ (or ✕) on settings pill `i` (1: umpire, 2: sets, 3: games, 4: mods, 5: markers): the next value,
    /// sent to everyone.
    fn change_setting(&mut self, i: usize, d: isize, out: &mut Vec<Effect>) {
        let step = |v: usize, n: usize| (v as isize + d).rem_euclid(n as isize) as usize;
        match i {
            // B396: Random, the disc's five, the umpire mods, round
            1 => self.umpire = step(self.umpire as usize, super::UMPIRES + 1 + self.umpire_mods.len()) as u8,
            2 => self.sets = step(self.sets, super::SETS.len()),
            3 => self.games = super::GAMES[step(super::GAMES.iter().position(|&g| g >= self.games).unwrap_or(1), super::GAMES.len())],
            4 => {
                let vanilla = self.net.room.as_ref().is_some_and(|r| r.vanilla);
                out.extend([Effect::Sound(0), Effect::Online(Fx::Net(Cmd::Vanilla(!vanilla)))]);
                // B520: a Random court drawn again from the courts it can be now (the disc's alone with mods off)
                if self.court != super::COURTS {
                    return;
                }
                let mut m = self.clone();
                if let Some(r) = m.net.room.as_mut() {
                    r.vanilla = !vanilla;
                    let mut fx = Vec::new();
                    m.send_venue(&mut fx);
                    out.extend(fx.into_iter().filter(|e| !matches!(e, Effect::Sound(_))));
                }
                return;
            }
            5 => {
                self.no_marks = !self.no_marks;
                out.extend([Effect::Sound(0), Effect::Online(Fx::Net(Cmd::NoMarks(self.no_marks)))]);
                return;
            }
            _ => return,
        }
        self.send_venue(out);
    }

    /// B451: the lobby as it stands under the umpire picker opened from it (its Umpire pill chosen).
    pub(super) fn lobby_under_umpire(&self) -> Menu {
        let mut m = self.clone();
        (m.screen, m.picking, m.net.venue) = (Screen::Lobby, None, false);
        m.sel = m.items().iter().position(|it| *it == Item::Set(1)).unwrap_or(0);
        m
    }

    /// M8f3: the host's umpire mod (id, name) to everyone, or none.
    fn umpire_mod_fx(&self) -> Effect {
        let u = self.umpire_mod_of(self.umpire_pick()).map(|x| (x.id.clone(), x.name.clone()));
        Effect::Online(Fx::Net(Cmd::UmpireMod(u)))
    }

    /// M8f8: the host's court mod, or none.
    fn court_mod_wire(&self) -> Option<mo::CourtWire> {
        self.court_mod_of(self.court_pick()).map(mo::CourtWire::of)
    }

    /// Hosting: the room's court mod again once its looks are hashed (the browser reads a mod's files in first, so
    /// the pick went out with none), for guests without it to fetch.
    fn court_looks_out(&self, net: &Net) {
        let Some(c) = self.net.room.as_ref().filter(|_| self.net.hosting && !self.net.started).and_then(|r| r.court_mod.as_ref()).filter(|c| c.looks == 0) else { return };
        if let Some(w) = self.court_mod_wire().filter(|w| w.id == c.id && w.looks != 0) {
            net.send(Cmd::CourtMod(Some(w)));
        }
    }

    /// B530: this machine's picks again once its custom characters' wires build. The browser reads a mod's files in
    /// only when asked (`modfs::ready`), so a pick readied before that went out as the bare donor: every peer, this
    /// one too, played the plain donor, and nobody was asked about its looks. Tried once per line-up; a wire that
    /// still won't build says why.
    fn mod_picks_out(&mut self, net: &Net) {
        let Some(r) = self.net.room.as_ref().filter(|r| !r.vanilla && !self.net.started && !self.net.me.is_empty()) else { return };
        if !matches!(self.screen, Screen::Lobby | Screen::Confirm) || self.net.rewired == Some(r.ver) {
            return;
        }
        let held: Vec<&Pick> = r.seats.iter().flatten().filter(|s| s.peer == self.net.me).map(|s| &s.pick).collect();
        let mine: Vec<usize> = (0..self.players()).filter(|&p| self.seats[p].is_some()).collect();
        let own = self.own_mods();
        // the seats hold this machine's players in order (`align`); one on its own mod whose seat has none
        let unwired: Vec<usize> = match held.len() == mine.len() {
            true => mine.iter().zip(&held).filter(|(_, h)| h.r#mod.is_none()).filter_map(|(&p, _)| match self.pick(p).0 {
                super::Who::Mod(i) if i < own => Some(i),
                _ => None,
            }).collect(),
            false => Vec::new(),
        };
        // read in first (asked again each frame until they are)
        if unwired.is_empty() || unwired.iter().filter(|&&i| !crate::modfs::ready(&self.mods[i].dir)).count() > 0 {
            return;
        }
        self.net.rewired = Some(r.ver);
        let picks = self.picks();
        if picks.iter().filter(|p| p.r#mod.is_some()).count() > held.iter().filter(|p| p.r#mod.is_some()).count() {
            net.send(Cmd::Picks(picks));
        } else if let Some(e) = unwired.iter().find_map(|&i| Wire::of(&self.mods[i], 0).err().map(|e| (i, e))) {
            self.net.status = format!("{} couldn't go online, so its donor plays it: {}", self.mods[e.0].name, e.1);
        }
    }

    /// B641: the host's countdown runs while this machine's players are still on the select: their picks go in as
    /// they stand (a custom character with its wire, read in first; one on the Random card drawn), so the match plays
    /// what they're on rather than the pick they joined with, and a mod among them is in the line-up early enough for every peer to be asked about
    /// its looks (the start waits for that, B281). Sent again whenever they move on before the start.
    fn rush_picks(&mut self, net: &Net) {
        if self.counting() == 0 {
            self.net.rushed = None;
            return;
        }
        if self.net.room.is_none() || self.net.started || self.net.me.is_empty() {
            return;
        }
        let mine: Vec<usize> = (0..self.players()).filter(|&p| self.seats[p].is_some()).collect();
        if self.screen != Screen::Chars || mine.iter().all(|&p| self.players[p].ready) {
            return;
        }
        // one on the Random card draws now, as readying would (once a countdown; the card still shows ?)
        if self.net.rushed.is_none() {
            self.net.rushed = Some(Vec::new());
            for &p in &mine {
                if !self.players[p].ready && self.players[p].random {
                    self.roll_random(p);
                }
            }
        }
        let own = self.own_mods();
        // the browser: a custom character's files read in first (asked again each frame until they are)
        let unread = mine.iter().filter_map(|&p| match self.pick(p).0 {
            super::Who::Mod(i) if i < own => Some(i),
            _ => None,
        });
        if unread.filter(|&i| !crate::modfs::ready(&self.mods[i].dir)).count() > 0 {
            return;
        }
        let picks = self.picks();
        let Some(r) = self.net.room.as_ref() else { return };
        let held: Vec<Pick> = r.seats.iter().flatten().filter(|s| s.peer == self.net.me).map(|s| Pick { handicap: 0, ..s.pick.clone() }).collect();
        if picks.len() != held.len() || picks == held || self.net.rushed.as_ref() == Some(&picks) {
            return;
        }
        self.net.rushed = Some(picks.clone());
        net.send(Cmd::Picks(picks));
    }

    /// The host's court mod as one this guest may fetch (it has none of its own to draw yet, or a copy).
    fn court_to_fetch<'r>(&self, room: &'r Room) -> Option<&'r mo::CourtWire> {
        room.court_mod.as_ref().filter(|c| !room.vanilla && !self.net.hosting && c.looks != 0)
    }

    /// The host's court, sets, games and umpire (and their mods) to everyone.
    fn send_venue(&mut self, out: &mut Vec<Effect>) {
        let (court, umpire) = self.venue();
        out.extend([Effect::Sound(0), Effect::Online(Fx::Net(Cmd::Venue(court, self.sets, self.games, umpire))), self.umpire_mod_fx()]);
        out.push(Effect::Online(Fx::Net(Cmd::CourtMod(self.court_mod_wire()))));
        out.push(Effect::Online(Fx::Net(Cmd::RandomCourt(self.court == super::COURTS))));
    }

    /// The lobby's Court or Umpire pill (`i` 0 / 1): their select (the confirm screen's picker), back to the lobby
    /// once it's kept or put back (`venue_picked`).
    fn pick_venue(&mut self, i: usize, out: &mut Vec<Effect>) {
        self.net.venue = true;
        self.screen = Screen::Confirm;
        self.sel = [1, 4][i];
        self.picking = Some(if i == 0 { self.court } else { self.umpire as usize });
        out.push(Effect::Sound(2));
    }

    /// B450: the lobby as it stands under the court picker opened from it (the court card chosen).
    pub(super) fn venue_under(&self) -> Menu {
        let mut m = self.clone();
        (m.screen, m.picking, m.net.venue) = (Screen::Lobby, None, false);
        m.sel = m.items().iter().position(|it| *it == Item::Set(0)).unwrap_or(0);
        m
    }

    /// The court or umpire select opened from the lobby closed: back on its pill, the venue sent if it changed.
    pub(super) fn venue_picked(&mut self, out: &mut Vec<Effect>) {
        if !std::mem::take(&mut self.net.venue) {
            return;
        }
        let pill = Item::Set(if self.sel == 1 { 0 } else { 1 });
        // M121: opened by a tap while this machine's players pick: back to picking
        if (0..self.players()).any(|p| self.seats[p].is_some() && !self.players[p].ready) {
            (self.screen, self.sel) = (Screen::Chars, 0);
            return self.send_venue(out);
        }
        self.screen = Screen::Lobby;
        self.sel = self.items().iter().position(|it| *it == pill).unwrap_or(0);
        self.send_venue(out);
    }

    /// M14: the chosen lobby item is a computer player's seat (←→ and L1 / R1 change its pick).
    /// M14: on Online or the lobby, whether ↑↓ and ←→ reach another pill from the chosen one.
    pub(super) fn pill_axes(&self) -> (bool, bool) {
        let rects = if self.screen == Screen::Lobby { self.lobby_rects() } else { row_rects(&self.grid) };
        let to = |f: fn(&mut Press) -> &mut bool| {
            let mut k = Press::default();
            *f(&mut k) = true;
            pill_step(&rects, self.sel, k) != self.sel
        };
        (to(|k| &mut k.up) || to(|k| &mut k.down), to(|k| &mut k.left) || to(|k| &mut k.right))
    }

    /// B449: the host's □ switches singles / doubles from anywhere in the lobby (refused while it can't). F9: on to
    /// Tournament and back to Singles from any line-up (`Menu::mode_cmd`).
    pub(super) fn lobby_mode(&self) -> bool {
        self.screen == Screen::Lobby && !self.lobby_asking() && self.net.hosting && self.net.room.is_some() && self.can_cycle()
    }

    /// F9: the lobby's mode pill can move on: always, as a full doubles lobby goes on to Tournament, and Tournament's
    /// next (Singles) stays doubles while the taken seats don't fit in two.
    fn can_cycle(&self) -> bool {
        self.net.room.is_some()
    }

    /// B396: the chosen lobby item is this machine's own seat, not on Random (L1 / R1 costume, Select hand).
    pub(super) fn lobby_own(&self) -> bool {
        matches!(self.items().get(self.sel), Some(Item::Seat(i)) if self.mine(*i) && self.players.get(*i).is_some_and(|p| !p.random))
    }

    pub(super) fn lobby_bot(&self) -> bool {
        matches!(self.items().get(self.sel), Some(Item::Seat(i)) if self.net.room.as_ref().is_some_and(|r| r.seats[*i].as_ref().is_some_and(|s| !s.human())))
    }

    /// M14: what ✕ does on the chosen lobby item, as `online_step` takes it (None: nothing).
    pub(super) fn lobby_ok(&self) -> Option<&'static str> {
        Some(match self.items().get(self.sel).copied().unwrap_or(Item::Button("Leave")) {
            // B396: their own seat's card is where a player picks again
            Item::Seat(i) if self.movable(i) => "Move",
            Item::Seat(i) if self.mine(i) => "Change Character",
            Item::Seat(i) if self.guest(i).is_some() => return None,
            Item::Seat(_) if self.lobby_bot() => "Pick",
            Item::Seat(i) => return self.bot_pick(i, 0, 0).map(|_| "Add COM"),
            Item::Mode if !self.net.hosting => return self.lobby_team().map(|_| "Swap team"),
            Item::Mode if self.can_cycle() => "Change mode",
            Item::Mode => return None,
            Item::Set(0 | 1) => "Choose",
            Item::Button("Chat") => "Chat",
            Item::Set(_) => "Change",
            Item::Button("Copy Link" | "Code") if long_code(&self.net) => "Copy Long Code",
            Item::Button("Copy Link") => return shared(&self.net).map(|_| "Copy Link"),
            Item::Button("Code") => return shared(&self.net).map(|_| "Copy Link"),
            Item::Button("Start" | "Ready") if self.counting() > 0 || self.held() => "Cancel",
            Item::Button("Ready") if self.net.prepared => "Not Ready",
            Item::Button("Public") if self.net.room.as_ref().is_some_and(|r| r.private) => "Make Public",
            Item::Button("Public") => "Make Private",
            Item::Button("Paste") => "Paste",
            Item::Button("Match") if self.net.room.as_ref().is_some_and(|r| r.resuming()) => "New Match",
            Item::Button("Match") => "Resume",
            Item::Button(b @ ("Start" | "Ready" | "Leave")) => b,
            Item::Button(_) => return None,
        })
    }

    /// M197: item `item` can't change while the lobby resumes a saved match: the seats and the settings are its.
    fn resume_locked(&self, item: Item) -> bool {
        self.net.room.as_ref().is_some_and(|r| r.resuming()) && matches!(item, Item::Seat(_) | Item::Set(_) | Item::Mode)
    }

    /// B215: the start's countdown, seconds left (0: none).
    pub(super) fn counting(&self) -> u32 {
        self.net.room.as_ref().map_or(0, |r| r.count)
    }

    /// M161: the start waits on, cancellable from Start / Ready: held for the downloads, or (the countdown over) B281's
    /// wait for the players still choosing about a mod.
    pub(super) fn held(&self) -> bool {
        self.net.room.as_ref().is_some_and(|r| r.held || r.wait > 0)
    }

    /// A guest's seat's peer and name.
    fn guest(&self, seat: usize) -> Option<(String, String)> {
        let r = self.net.room.as_ref()?;
        let s = r.seats.get(seat)?.as_ref().filter(|s| s.human())?;
        Some((s.peer.clone(), name_of(r, &s.peer)))
    }

    /// M120: on the online select, seat `p` is a compact card (another machine's player, the computer's or an open
    /// seat), not a roster column: only this machine's players (and a computer the host picks for) browse there.
    pub(super) fn compact(&self, p: usize) -> bool {
        self.online() && p < 4 && self.seats[p].is_none() && self.net.edit != Some(p)
    }

    /// M120: who has seat `p` on its compact card: `None` for an open seat (or no lobby yet).
    pub(super) fn card_facts(&self, text: &super::Text, p: usize) -> Option<Facts> {
        let r = self.net.room.as_ref()?;
        let st = self.remote(p)?;
        if !st.human() {
            let rank = super::com_rank(&text.ranks, st.pick.char, st.pick.costume, r.doubles);
            let rank = super::RANK_NAMES.get(rank).copied().unwrap_or("COM").trim_start_matches("Tennis ");
            return Some(Facts { owner: "Computer".into(), ping: None, path: None, state: "Ready", rank: Some(rank.to_string()), device: None, fetching: None });
        }
        let me = if self.net.hosting { "host" } else { self.net.me.as_str() };
        let ping = if st.peer == "host" { r.ping.get(me) } else { r.ping.get(&st.peer) }.copied();
        let path = if st.peer == "host" { r.path.get(me) } else { r.path.get(&st.peer) }.copied();
        let state = match lobby::state(r, p) {
            lobby::State::Picking => "Picking...",
            lobby::State::Waiting => "Not ready",
            lobby::State::Open | lobby::State::Ready => "Ready",
        };
        let fetching = r.fetching.get(&st.peer).copied();
        Some(Facts { owner: seat_name(self, r, p, &st.peer), ping, path, state, rank: None, device: r.devices.get(&st.peer).copied(), fetching })
    }

    /// B201: lobby seat `p` when another peer's player or the computer has it (this machine's players are in their
    /// own seats' panels on the select, `align`).
    pub(super) fn remote(&self, p: usize) -> Option<&Seat> {
        let r = self.net.room.as_ref().filter(|_| self.online() && !self.net.me.is_empty())?;
        r.seats.get(p)?.as_ref().filter(|s| s.peer != self.net.me)
    }

    /// B234: the name of the mod another machine's player in seat `p` is on, when this machine doesn't have it (the
    /// select shows its donor's looks); `None` for a disc character or a mod of this machine's own.
    pub(super) fn remote_mod_name(&self, p: usize) -> Option<&str> {
        let s = self.remote(p)?;
        let r = self.net.room.as_ref()?;
        let (id, name) = match r.live_of(p).filter(|_| s.human()) {
            Some(l) => (l.r#mod.as_deref()?, l.name.as_str()),
            None => s.pick.r#mod.as_deref().map(|w| (w.id.as_str(), w.name.as_str()))?,
        };
        (!self.mods.iter().any(|m| m.id == id) && !name.is_empty()).then_some(name)
    }

    /// B484: the note under a `remote_mod_name` seat: what this machine does about that mod's looks (fetching them,
    /// asking, a stand-in only once declined or unavailable). The card names the mod, so the note doesn't; none on
    /// the Random card, which doesn't give away who it drew.
    pub(super) fn remote_mod_note(&self, p: usize) -> Option<String> {
        let n = self.remote_mod_name(p)?;
        let s = self.remote(p)?;
        let r = self.net.room.as_ref()?;
        if r.live_of(p).filter(|_| s.human()).map_or(s.pick.random, |l| l.random) {
            return None;
        }
        // the seat's pick names the looks once it's in the lobby; a player still choosing only names the mod
        let h = s.pick.r#mod.as_deref().filter(|w| w.name == n).map(|w| w.looks);
        let what = match h {
            Some(h) if self.net.looks.get(&h).is_some_and(|d| d.is_none()) => STAND_IN,
            // B537: how far, once its bytes come (the host may still be getting it from its owner first)
            Some(h) if self.net.wanted.contains(&h) => match self.net.progress.get(&h) {
                Some(&(got, len)) => return Some(format!("Downloading this mod: {}%", got * 100 / len.max(1))),
                None => "Downloading this mod...",
            },
            Some(h) if self.net.ask == Some(h) => "You don't have this mod: download it?",
            _ => match self.settings.online_mods {
                Ask::Never => STAND_IN,
                Ask::Always => "You don't have this mod: it downloads by itself",
                Ask::Each => "You don't have this mod: you'll be asked",
            },
        };
        Some(what.into())
    }

    /// B201: the select's panels as the lobby's seats: this machine's players moved into the seats it holds (in
    /// order), every other seat showing its player's live place (a computer's pick, ready; an open seat empty).
    pub(super) fn align(&mut self) {
        if !self.online() || self.net.me.is_empty() || self.net.started {
            return;
        }
        // P52: the room is lent out (not copied) while the seats follow it; nothing below reads `net.room`
        let Some(r) = self.net.room.take() else { return };
        self.align_to(&r);
        self.net.room = Some(r);
    }

    fn align_to(&mut self, r: &Room) {
        let mine: Vec<usize> = (0..r.seats.len()).filter(|&i| r.seats[i].as_ref().is_some_and(|s| s.peer == self.net.me)).collect();
        let local: Vec<_> = (0..4).filter_map(|p| Some((self.seats[p]?, self.players[p]))).collect();
        if mine.len() != local.len() || r.seats.len() > 4 {
            return;
        }
        self.doubles = r.doubles;
        self.seats = [None; 4];
        for (&i, (d, pl)) in mine.iter().zip(local) {
            (self.seats[i], self.players[i]) = (Some(d), pl);
        }
        if r.vanilla {
            for &i in &mine {
                self.unmod(i, r);
            }
        }
        for i in (0..4).filter(|i| !mine.contains(i) && self.net.edit != Some(*i)) {
            let Some(s) = r.seats.get(i).cloned().flatten() else {
                self.players[i] = default();
                continue;
            };
            // B370: the hand toggle too, so the lobby's card and preview follow it
            let (char, costume, ready, id, swap, random) = match r.live_of(i).filter(|_| s.human()) {
                Some(l) => (l.char, l.costume, l.ready, l.r#mod.clone(), l.swap, l.random),
                None => (s.pick.char, s.pick.costume, !r.picking.contains(&s.peer), s.pick.r#mod.as_ref().map(|w| w.id.clone()), s.pick.swap, s.pick.random),
            };
            let mut pl = super::Player { cursor: super::GRID.iter().position(|g| g.0 == char).unwrap_or(0), costume, ready, swap, ..default() };
            match id.map(|id| self.mods.iter().position(|m| m.id == id)) {
                Some(Some(m)) => (pl.modded, pl.pick) = (true, m),
                // ponytail: a mod this machine doesn't have shows as its donor's first costume
                Some(None) => pl.costume = 0,
                None => {}
            }
            // a peer's Random card (live as they pick, then their pick's), and a computer added on Random stays on it
            pl.random = random;
            self.players[i] = pl;
        }
    }

    /// B520: an online lobby with mods off (vanilla): every pick, Random's too, is a disc character.
    pub(super) fn vanilla_lobby(&self) -> bool {
        self.online() && self.net.room.as_ref().is_some_and(|r| r.vanilla)
    }

    /// B520: mods off: this machine's player in seat `i` on a custom character (or a costume pack's costume) goes to
    /// its donor's, as `Room::set_vanilla` put its seat (a Random draw stays on the Random card). Not while still
    /// choosing on the select: only a pick that's in (ready, or the lobby's card).
    fn unmod(&mut self, i: usize, r: &Room) {
        let pl = self.players[i];
        if self.screen == Screen::Chars && !pl.ready {
            return;
        }
        let super::Who::Mod(m) = self.pick(i).0 else { return };
        let donor = self.mods[m].donor;
        let seat = r.seats.get(i).cloned().flatten().map(|s| s.pick).filter(|p| p.r#mod.is_none() && p.char == donor);
        self.put(i, Some(super::Who::Disc(donor)));
        let me = &mut self.players[i];
        (me.costume, me.random, me.ready, me.swap) = (seat.map_or(0, |p| p.costume), pl.random, pl.ready, pl.swap);
    }

    /// B520: mods off and this machine's picks in the room differ from its players' (a custom character readied
    /// after, refused by the host, now on its donor): its picks to send again.
    fn vanilla_repick(&self) -> Option<Vec<Pick>> {
        let r = self.net.room.as_ref().filter(|r| r.vanilla && self.screen == Screen::Lobby && !self.net.started && !self.net.me.is_empty())?;
        let held: Vec<Pick> = r.seats.iter().flatten().filter(|s| s.peer == self.net.me).map(|s| s.pick.clone()).collect();
        let picks = self.picks();
        (picks.len() == held.len() && picks != held && picks.iter().all(|p| p.r#mod.is_none())).then_some(picks)
    }

    /// B285: how many of `mods` are this machine's roster; after them come the lobby's mods it has the looks of but
    /// hasn't installed ([`Menu::borrow`]: online ones, with the lobby's skeleton), shown but never on the grid.
    pub(super) fn own_mods(&self) -> usize {
        self.mods.iter().position(|m| m.skeleton.is_some()).unwrap_or(self.mods.len())
    }

    /// B285: the lobby's mods whose looks this machine received (or kept from an earlier lobby) put after the roster
    /// in `mods` (their select text in `text`), so the lobby and the select draw a downloaded mod as itself; gone with
    /// the lobby.
    fn borrow(&mut self, text: &mut super::Text) {
        let own = self.own_mods();
        let mut want: Vec<(Wire, PathBuf)> = Vec::new();
        for (_, w) in self.net.room.iter().flat_map(|r| r.mods()) {
            if let Some(Some(d)) = self.net.looks.get(&w.looks)
                && !self.mods[..own].iter().any(|m| m.id == w.id)
                && !want.iter().any(|(x, _)| x.id == w.id)
            {
                want.push((w.clone(), d.clone()));
            }
        }
        // the menu after a match keeps them (`Kept`) but builds its text afresh from the roster
        if text.mods.len() == self.mods.len() && self.mods[own..].iter().map(|m| (&m.id, &m.dir)).eq(want.iter().map(|(w, d)| (&w.id, d))) {
            return;
        }
        self.mods.truncate(own);
        text.mods.truncate(own);
        for (w, d) in want {
            let mut m = mo::for_match(&w, Some(&d));
            if m.costumes.is_empty() {
                // its looks didn't read: the donor stands in, here and in the match
                self.net.looks.insert(w.looks, None);
                continue;
            }
            (m.id, m.costume_of) = (w.id, None);
            // its `stats` and serve, else its base row's (its other cells need the disc's TParam, `mods::tparam`)
            text.mods.push((super::mod_style(&m, &text.style), super::mod_grades(&m, &[], &[], [0.0; 3], &text.grades)));
            self.mods.push(m);
        }
    }

    /// B201: this machine's players' places on the select, for the others to see.
    fn lives(&self) -> Vec<Live> {
        (0..4)
            .filter(|&p| self.seats[p].is_some())
            .map(|p| {
                let (who, costume) = self.pick(p);
                let (char, id, name) = match who {
                    super::Who::Disc(c) => (c, None, String::new()),
                    super::Who::Mod(i) => (self.mods[i].donor, Some(self.mods[i].id.clone()), self.mods[i].name.clone()),
                };
                let pl = &self.players[p];
                Live { char, costume, ready: pl.ready, r#mod: id, name, swap: pl.swap, random: pl.random, player: self.player_name(p).unwrap_or_default() }
            })
            .collect()
    }

    /// B201: the host's computer player in open seat `i` changed by `dc` characters (grid order) and `dk` costumes,
    /// on a disc character and costume nobody else has (B66); `None` if every one is.
    fn bot_pick(&self, i: usize, dc: isize, dk: isize) -> Option<Pick> {
        let r = self.net.room.as_ref()?;
        let taken = self.bot_taken(i)?;
        let now = r.seats.get(i)?.as_ref().map(|s| &s.pick);
        let (n, nk) = (super::CHARS as isize, super::COSTUMES as isize);
        let free = |c: usize, k: isize| Some((c, k.rem_euclid(nk) as usize)).filter(|ck| !taken.contains(ck)).map(|(c, k)| Pick::disc(c, k));
        if let Some(p) = now.filter(|_| dk != 0) {
            return (1..=nk).find_map(|j| free(p.char, p.costume as isize + dk * j));
        }
        // the next character that way (adding: the grid's first) on its first free costume
        let at = now.map_or(0, |p| super::GRID.iter().position(|g| g.0 == p.char).unwrap_or(0) as isize);
        let (step, from) = if dc == 0 { (1, 0) } else { (dc, 1) };
        (from..from + n).map(|j| super::GRID[(at + step * j).rem_euclid(n) as usize].0).find_map(|c| (0..nk).find_map(|k| free(c, k)))
    }

    /// B311: a computer player added to open seat `i` starts on the cell the last pick readied on (B269: a character
    /// on its first free costume, or a Random draw after a ready on the Random card), else on the pick an open seat
    /// gets at Start; never on Random by itself, as the lobby keeps this pick when the select is left unreadied.
    fn bot_added(&mut self, i: usize) -> Option<Pick> {
        let first = self.bot_default(i)?;
        match self.last {
            Some(None) => self.bot_random(i, super::dice()),
            Some(Some(c)) => {
                self.players[i] = default();
                self.put(i, Some(c));
                self.players[i].tab = self.last_tab;
                self.skip_taken();
                if self.blocked(i) {
                    return Some(first);
                }
                // a disc character on its first costume the lobby's other seats don't hold (as `bot_pick`)
                let p = self.wire(i);
                let taken = self.bot_taken(i)?;
                if p.r#mod.is_some() || !taken.contains(&(p.char, p.costume)) {
                    return Some(p);
                }
                Some((0..super::COSTUMES).find(|&k| !taken.contains(&(p.char, k))).map_or(first, |k| Pick { costume: k, ..p }))
            }
            None => Some(first),
        }
    }

    /// B311: where L1 / R1 start on an open seat: the first disc character in number order nobody
    /// holds, else any with a free costume, on its first free costume (B66).
    fn bot_default(&self, i: usize) -> Option<Pick> {
        let taken = self.bot_taken(i)?;
        let free = |c: usize| (0..super::COSTUMES).find(|&k| !taken.contains(&(c, k))).map(|k| Pick::disc(c, k));
        let held = |c: usize| taken.iter().any(|t| t.0 == c);
        (0..super::CHARS).filter(|&c| !held(c)).chain(0..super::CHARS).find_map(free)
    }

    /// The host's Start (B215: a countdown, ready or not): open seats go to computer players on Random (mods too),
    /// each seated here as drawn so the next draw skips it; the room comes back from the host as usual.
    fn start(&mut self, out: &mut Vec<Effect>) {
        self.net.status.clear();
        // F9: a Tournament lobby's Start is its cup's Who's playing? page
        if self.cup_setup(out) {
            return;
        }
        // F34: a team-up lobby's Start is its mode's own pages
        if self.team_setup(out) {
            return;
        }
        out.push(Effect::Sound(2));
        let open: Vec<usize> = self.net.room.as_ref().map_or(vec![], |r| (0..r.seats.len()).filter(|&i| r.seats[i].is_none()).collect());
        for i in open {
            if let Some(p) = self.bot_random(i, super::dice()) {
                self.net.room.as_mut().unwrap().seats[i] = Some(Seat { peer: crate::net::CPU.into(), pick: p.clone() });
                out.push(Effect::Online(Fx::Net(Cmd::Bot(i, Some(p)))));
            }
        }
        out.push(Effect::Online(Fx::Net(Cmd::Start)));
    }

    /// M196: Rematch on an online match's result screen, back in its lobby: a guest says it's ready; the host waits
    /// (`host_rematch`) for every seat to be ready, then starts as Start does.
    pub(super) fn online_rematch(&mut self, out: &mut Vec<Effect>) -> bool {
        if self.net.hosting {
            return true;
        }
        if !self.net.prepared {
            self.net.prepared = true;
            self.net.status.clear();
            out.push(Effect::Online(Fx::Net(Cmd::Prepared(true))));
        }
        false
    }

    /// M196: the host's Rematch, waiting in the lobby: starts once every seat's ready (nobody picking or gone, no
    /// countdown or wait already); whether it's still waiting (off the lobby, it's dropped).
    pub(super) fn host_rematch(&mut self, out: &mut Vec<Effect>) -> bool {
        if self.screen != Screen::Lobby || !self.net.hosting || self.lobby_asking() {
            return self.screen == Screen::Lobby && self.net.hosting;
        }
        let Some(r) = self.net.room.as_ref() else { return true };
        // a seat left open (a player gone) waits for the host's own Start
        let (ready, seats) = lobby::ready_count(r);
        if ready < seats || self.counting() > 0 || self.held() {
            return true;
        }
        self.start(out);
        false
    }

    /// B217: a computer player added to open seat `i` starts on Random: a character (disc, or one of this machine's
    /// custom ones unless the lobby is vanilla) with a costume nobody else has, then one of its free costumes, each
    /// at random by `seed` (the host draws; the pick travels as any bot's).
    fn bot_random(&self, i: usize, seed: u64) -> Option<Pick> {
        let (w, k) = self.bot_draw(i, seed)?;
        Some(Pick { random: true, ..self.who_pick(w, k) })
    }

    /// `bot_random`'s draw: the character and costume.
    fn bot_draw(&self, i: usize, seed: u64) -> Option<(super::Who, usize)> {
        use super::Who;
        let taken = self.bot_taken(i)?;
        let r = self.net.room.as_ref()?;
        let mods_taken: Vec<(&str, usize)> =
            r.seats.iter().enumerate().filter(|&(j, _)| j != i).filter_map(|(_, s)| s.as_ref()).filter_map(|s| Some((s.pick.r#mod.as_ref()?.id.as_str(), s.pick.costume))).collect();
        let mods = if r.vanilla { 0 } else { self.own_mods() };
        let whos = (0..super::CHARS).map(Who::Disc).chain((0..mods).filter(|&m| self.mods[m].costume_of.is_none()).map(Who::Mod));
        let open: Vec<(Who, Vec<usize>)> = whos
            .map(|w| {
                let ks = match w {
                    Who::Disc(c) => (0..super::COSTUMES).filter(|&k| !taken.contains(&(c, k))).collect::<Vec<_>>(),
                    Who::Mod(m) => (0..self.mods[m].costumes.len()).filter(|&k| !self.broken.contains(&(m, k)) && !mods_taken.contains(&(self.mods[m].id.as_str(), k))).collect(),
                };
                (w, ks)
            })
            .filter(|(_, ks)| !ks.is_empty())
            .collect();
        let n = open.len() as u64;
        let (w, ks) = open.get((seed % n.max(1)) as usize)?;
        Some((*w, ks[(seed / n % ks.len() as u64) as usize]))
    }

    /// B66: the disc characters and costumes the lobby's other seats hold (the readied ones), as `bot_pick` skips them.
    fn bot_taken(&self, i: usize) -> Option<Vec<(usize, usize)>> {
        let r = self.net.room.as_ref()?;
        let taken: Vec<(usize, usize)> = (0..r.seats.len())
            .filter(|&j| j != i)
            .filter_map(|j| {
                let s = r.seats[j].as_ref()?;
                match r.live_of(j).filter(|_| s.human()) {
                    Some(l) if l.ready && l.r#mod.is_none() => Some((l.char, l.costume)),
                    Some(_) => None,
                    None => (s.pick.r#mod.is_none() && !r.picking.contains(&s.peer)).then_some((s.pick.char, s.pick.costume)),
                }
            })
            .collect();
        Some(taken)
    }

    /// This machine's players took their controllers: open or join the lobby on placeholder picks (holding the seats);
    /// its first line-up opens the character select (`heard`).
    pub(super) fn online_open(&mut self, out: &mut Vec<Effect>) {
        let go = self.net.go.unwrap();
        self.net.status.clear();
        self.net.room = None;
        self.net.started = false;
        // B321: no code from an earlier lobby, and the Online screen's search (if it was still going) is dropped
        (self.net.code, self.net.short, self.net.finding) = (String::new(), String::new(), 0);
        (self.net.ask, self.net.ready, self.net.hosting, self.net.prepared, self.net.deciding) = (None, None, false, false, false);
        self.net.wanted.clear();
        self.net.progress.clear();
        self.net.fetching = None;
        self.net.pick_next = true;
        self.net.fail = None;
        (self.net.me, self.net.sent) = (if go == Go::Host { "host".into() } else { String::new() }, None);
        // M120: Host and every join go straight to the lobby's select (the code, or how the joining goes, comes into its
        // corner meanwhile)
        self.go(Screen::Chars, out);
        (self.net.first, self.net.joinable, self.net.early) = (true, false, false);
        let cmd = match go {
            Go::Host => {
                // ponytail: std's per-call hasher keys as the dice for a random court (not the match's RNG)
                self.roll = std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), 0u8);
                self.net.hosting = true;
                self.net.status = "Opening the lobby...".into();
                Cmd::Host(self.room())
            }
            // B213: a lobby Quickplay opens is always listed
            Go::Quick => Cmd::Quick(Room { private: false, ..self.room() }),
            Go::Find | Go::Code => Cmd::Join(self.net.paste.clone(), self.picks()),
        };
        out.push(Effect::Online(Fx::Net(cmd)));
        // M199: hosting a saved match again: its picks are the save's, so straight to the lobby (it offers the save
        // once it's open, `poll`)
        self.net.host_save &= go == Go::Host;
        if self.net.host_save {
            self.go(Screen::Lobby, out);
            out.push(Effect::Online(Fx::Net(Cmd::Picks(self.picks()))));
        }
    }

    /// Every one of this machine's players ready on the lobby's character select: their picks into the held seats.
    pub(super) fn online_ready(&mut self, out: &mut Vec<Effect>) {
        // M120: a guest still joining stays on the select, its picks held until the lobby's line-up comes
        if self.net.room.is_none() && !self.net.hosting {
            self.net.early = true;
            return;
        }
        self.go(Screen::Lobby, out);
        // M120: the host's picks queue behind its Host while the lobby still opens
        if self.net.room.is_some() || self.net.hosting {
            out.push(Effect::Online(Fx::Net(Cmd::Picks(self.picks()))));
        }
    }

    /// The host's confirm screen's Start: the lobby's court, sets, games and umpire as chosen.
    pub(super) fn online_host(&mut self, out: &mut Vec<Effect>) {
        self.go(Screen::Lobby, out);
        let (court, umpire) = self.venue();
        out.extend([Effect::Online(Fx::Net(Cmd::Venue(court, self.sets, self.games, umpire))), self.umpire_mod_fx()]);
        out.push(Effect::Online(Fx::Net(Cmd::CourtMod(self.court_mod_wire()))));
        out.push(Effect::Online(Fx::Net(Cmd::RandomCourt(self.court == super::COURTS))));
    }

    /// One device's presses on the Online screens.
    pub(super) fn online_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        // B393: the lobby screen seen, the select is its again
        if self.screen == Screen::Lobby {
            self.net.first = false;
        }
        match self.screen {
            // F34: the Team up menu over the Online menu or the lobby
            Screen::Online if self.net.daily.open => self.daily_step(k, out),
            Screen::Online | Screen::Lobby if self.net.team.ask.is_some() => self.team_ask_step(k, out),
            Screen::Online => self.online_menu_step(k, out),
            Screen::Lobbies => self.lobbies_step(k, out),
            // B441: the name and the code type in the Mods page's keyboard popup (`osk`) over the Online menu
            Screen::Code if !self.net.url => self.online_name_step(k, out),
            Screen::Code => self.code_step(k, out),
            Screen::Lobby if let Some(h) = self.net.ask.filter(|_| !k.back) => {
                // the prompt may have come up on another screen (the select's cursor, say 15): its first row
                if self.sel >= ASK_ROWS.len() {
                    self.sel = 0;
                }
                step_rows(k, ASK_ROWS.len(), &mut self.sel, out);
                if k.ok {
                    self.answer_ask(h, self.sel, out);
                }
            }
            Screen::Lobby if !self.net.keep.is_empty() => {
                if self.sel >= KEEP_ROWS.len() {
                    self.sel = 0;
                }
                step_rows(k, KEEP_ROWS.len(), &mut self.sel, out);
                if k.ok || k.back {
                    self.answer_keep(if k.back { NOT_NOW } else { self.sel }, out);
                }
            }
            // B523: the host's kick prompt; a card carried to another
            Screen::Lobby if self.net.kick.is_some() => self.kick_step(k, out),
            Screen::Lobby if self.net.leave.is_some() => self.leave_step(k, out),
            Screen::Lobby if self.net.grab.is_some() => self.carry_step(k, out),
            // F43: the host's team Daily challenge page over the lobby
            Screen::Lobby if self.net.daily.team => self.daily_team_step(k, out),
            Screen::Lobby => self.lobby_step(k, out),
            _ => {}
        }
    }

    /// The Online menu (F25): Singles, Doubles, Tournament, Find a lobby, Name, Relay, Back.
    fn online_menu_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        use Effect::Sound;
        let to = pill_step(&row_rects(&self.grid), self.sel.min(RELAY_ROW), k);
        if to != self.sel {
            self.sel = to;
            out.push(Sound(0));
        }
        // B323: off the Relay row, Custom... is the relay it's on again
        self.net.custom &= self.sel == RELAY_ROW && !k.back;
        let cfg = self.net.cfg.get_or_insert_with(Online::default);
        if self.sel == RELAY_ROW && k.ok && self.net.custom {
            // B323: type a relay URL (the last one to start from)
            (self.net.naming, self.net.url) = (true, true);
            self.net.entry = if cfg.relay_url.is_empty() { "https://".into() } else { cfg.relay_url.clone() };
            self.net.status.clear();
            self.go(Screen::Code, out);
        } else if self.sel == RELAY_ROW && k.ok && matches!(cfg.relay, Relay::Own(_)) || self.sel == RELAY_ROW && k.ok && cfg.relay == Relay::Off && cfg.relay_url.is_empty() {
            // B323: the cycle's last choice, for advanced players: their own relay's URL
            self.net.custom = true;
            out.push(Sound(0));
        } else if self.sel == RELAY_ROW && k.ok {
            cfg.next_relay();
            (self.net.list, self.net.finding) = (vec![], 0);
            out.extend([Sound(0), Effect::Online(Fx::SaveCfg), Effect::Online(Fx::Off)]);
        } else if k.ok && self.sel == NAME_ROW {
            // Name (F25: Join by Code is on Find a lobby's list)
            self.net.naming = true;
            self.net.entry = cfg.name.to_ascii_uppercase().chars().take(NAME_MAX).collect();
            self.net.status.clear();
            self.go(Screen::Code, out);
        } else if k.ok && self.sel == TEAM_ROW {
            // F34: Team up's menu (Gauntlet or Challenge), its lobby opened on the mode chosen
            self.team_ask(false, out);
        } else if k.ok && self.sel == DAILY_ROW {
            // F41: the Daily challenge's page
            self.daily_open(out);
        } else if k.ok && self.sel == FIND_ROW {
            // B195: every open lobby first, singles and doubles; the players after choosing one
            self.net.go = Some(Go::Find);
            self.net.list.clear();
            self.net.fit = 0;
            self.go(Screen::Lobbies, out);
            (self.net.finding, self.net.fail) = (crate::net::FINDS, None);
            out.push(Effect::Online(Fx::Net(Cmd::Find)));
        } else if k.ok && self.sel < TEAM_ROW {
            // B392: no controllers screen, 1P alone. F25: Play's modes: Singles / Doubles quickplay a lobby of that kind
            // (or open one); Tournament opens a lobby already on Tournament (a doubles room, as the lobby's pill makes it)
            let cup = self.sel == 2;
            (self.net.go, self.net.fit, self.doubles) = (Some(if cup { Go::Host } else { Go::Quick }), 0, self.sel != 0);
            self.online_enter(out);
            if cup {
                out.push(Effect::Online(Fx::Net(Cmd::Tour(true))));
            }
        } else if (k.ok && self.sel == BACK_ROW) || k.back {
            self.net.go = None;
            self.sel = self.main_at(super::home::Row::Online);
            self.screen = Screen::Main;
            out.extend([Sound(1), Effect::Online(Fx::Off)]);
        }
    }

    /// F53: the Clubhouse's online tile or pill `r`, its players set (`Menu::online_prep`): Match a quick singles
    /// match, Tournament a lobby already on Tournament, Challenge / Gauntlet / Daily a lobby teaming up in that mode,
    /// Find a lobby the open lobbies, Join by code its entry.
    pub(super) fn club_online(&mut self, r: super::home::Row, out: &mut Vec<Effect>) {
        use super::home::Row;
        match r {
            Row::Local | Row::Tournament => {
                let cup = r == Row::Tournament;
                (self.net.go, self.net.fit, self.doubles) = (Some(if cup { Go::Host } else { Go::Quick }), 0, cup);
                self.online_enter(out);
                if cup {
                    out.push(Effect::Online(Fx::Net(Cmd::Tour(true))));
                }
            }
            Row::Challenge => self.team_host(Cmd::TeamUp(crate::net::TEAM_CHALLENGE), out),
            Row::Gauntlet => self.team_host(Cmd::TeamUp(crate::net::TEAM_GAUNTLET), out),
            Row::Daily => self.team_host(Cmd::TeamUp(crate::net::daily::TEAM_DAILY), out),
            Row::FindLobby => {
                (self.net.go, self.net.fit) = (Some(Go::Find), 0);
                self.net.list.clear();
                self.go(Screen::Lobbies, out);
                (self.net.finding, self.net.fail) = (crate::net::FINDS, None);
                out.push(Effect::Online(Fx::Net(Cmd::Find)));
            }
            Row::JoinCode => {
                self.net.go = None;
                (self.net.naming, self.net.entry) = (false, String::new());
                self.go(Screen::Code, out);
            }
            _ => {}
        }
    }

    /// The list of open lobbies found.
    fn lobbies_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        use Effect::Sound;
        let n = self.net.list.len();
        step_rows(k, n + 3, &mut self.sel, out);
        if (k.ok && self.sel == n + 1) || k.page {
            // B496: discovery can lag or miss a lobby: Join by Code one press away (its row, or □)
            self.net.go = None;
            (self.net.naming, self.net.entry) = (false, String::new());
            self.net.status.clear();
            self.go(Screen::Code, out);
        } else if k.ok && self.sel < n && !self.net.list[self.sel].same_build() {
            // M22: another build's lobby is greyed out: it would refuse this one at the door
            let l = &self.net.list[self.sel];
            self.net.status = format!("Can't join {}: {}", l.name, crate::net::version_differs(&other_build(l), crate::handshake::build()));
            out.push(Sound(1));
        } else if k.ok && self.sel < n {
            // the lobby's kind and room: this machine's controllers next, then join it
            let l = &self.net.list[self.sel];
            (self.net.go, self.net.paste, self.doubles, self.net.fit) = (Some(Go::Find), l.dial().into(), l.doubles, l.open());
            self.online_enter(out);
        } else if k.ok && self.sel == n {
            self.net.list.clear();
            (self.net.finding, self.net.fail) = (self.net.finding.saturating_add(crate::net::FINDS), None);
            out.extend([Sound(2), Effect::Online(Fx::Net(Cmd::Find))]);
        } else if k.ok || k.back {
            self.back_to_online(out);
        }
    }

    /// The on-screen keyboard: a join code or a relay URL.
    fn code_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        use Effect::Sound;
        // B323: the relay URL's 8 columns of keys, 5 rows, then Delete, Paste, Save, Back (two columns each)
        let (s, keys) = (self.sel, self.keys().len());
        let rows = keys / 8;
        if k.left || k.right {
            self.sel = if s < keys { s / 8 * 8 + (s % 8 + if k.right { 1 } else { 7 }) % 8 } else { keys + (s - keys + if k.right { 1 } else { 3 }) % 4 };
            out.push(Sound(0));
        }
        if k.up || k.down {
            let (row, col) = if s < keys { (s / 8, s % 8) } else { (rows, (s - keys) * 2) };
            let row = (row + if k.down { 1 } else { rows }) % (rows + 1);
            self.sel = if row == rows { keys + col / 2 } else { row * 8 + col };
            out.push(Sound(0));
        }
        if k.ok {
            match self.sel.checked_sub(keys) {
                None => {
                    self.type_char(self.keys()[self.sel] as char);
                    out.push(Sound(0));
                }
                Some(0) => out.push(Sound(if self.net.entry.pop().is_some() { 1 } else { 0 })),
                Some(1) => out.push(Effect::Online(Fx::Paste)),
                // B323: Save a relay URL that parses: Host, Find and Join use it from now on (the network
                // restarts on it), and online.txt keeps it
                Some(2) if self.net.url => match crate::net::relay_url(&self.net.entry) {
                    Ok(url) => {
                        self.net.cfg.get_or_insert_with(Online::default).set_own(url);
                        (self.net.list, self.net.finding, self.net.custom) = (vec![], 0, false);
                        out.extend([Sound(2), Effect::Online(Fx::SaveCfg), Effect::Online(Fx::Off)]);
                        self.code_back(out);
                    }
                    Err(e) => {
                        self.net.status = format!("Not a relay URL ({e}): type it as https://your.relay");
                        out.push(Sound(1));
                    }
                },
                Some(2) => out.push(Sound(1)),
                _ => self.code_back(out),
            }
        } else if k.back {
            // B239: ○ (Esc) leaves the entry; □ deletes (Backspace too, `typing`)
            self.code_back(out);
        } else if k.page {
            out.push(Sound(if self.net.entry.pop().is_some() { 1 } else { 0 }));
        }
    }

    /// The lobby with no prompt up: moving about it, then the press on its item.
    fn lobby_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        use Effect::Sound;
        let items = self.items();
        let bot = match items.get(self.sel) {
            Some(Item::Seat(i)) if self.net.room.as_ref().is_some_and(|r| r.seats[*i].as_ref().is_some_and(|s| !s.human())) => Some(*i),
            _ => None,
        };
        let rects = self.lobby_rects();
        // B449: a tap on a value's ‹ › halves (✕ with ← or →): back or on
        if let (Some(&Item::Set(i @ 2..)), true) = (items.get(self.sel), k.ok && (k.left || k.right) && !self.resume_locked(Item::Set(2))) {
            return self.change_setting(i, if k.right { 1 } else { -1 }, out);
        }
        // B449: the host's □ switches singles / doubles; Start starts
        if k.page && self.net.hosting {
            return match self.net.room.as_ref() {
                // F34: on from Tournament or a team-up lobby, the Team up menu
                Some(_) if self.can_cycle() => self.mode_next(2, out),
                _ => out.push(Sound(1)),
            };
        }
        // B522: a guest's □ moves its player to the other team instead
        if k.page && !self.net.hosting {
            return self.switch_team(self.lobby_team_seat(), out);
        }
        if k.name && self.net.hosting && self.net.room.is_some() && self.counting() == 0 {
            return self.start(out);
        }
        // B40g3: the host's L2 / R2 on a seat's card: its player's handicap
        if self.lobby_handicap(k, out) {
            return;
        }
        // B449: the arrows go about the screen as its parts lie
        let to = pill_step(&rects, self.sel, k);
        // B396: on this machine's own seat L1 / R1 step the costume and Select the hand, sent to everyone
        let own = match items.get(self.sel) {
            Some(Item::Seat(i)) if self.lobby_own() => Some(*i),
            _ => None,
        };
        if let Some(p) = own.filter(|_| k.prev || k.next || k.hand) {
            if k.hand {
                self.players[p].swap = !self.players[p].swap;
            } else {
                let (who, n) = (self.who(p), self.costumes(self.who(p)));
                let from = (self.players[p].costume + if k.prev { n - 1 } else { 1 }) % n;
                match self.next_free(p, who, from, k.prev) {
                    Some(c) => self.players[p].costume = c,
                    None => return out.push(Sound(1)),
                }
            }
            return out.extend([Sound(0), Effect::Online(Fx::Net(Cmd::Picks(self.picks())))]);
        }
        // B201: on a computer's seat L1 / R1 change its costume (and so its level); ←→ reach its ✕
        if let Some(i) = bot.filter(|_| k.prev || k.next) {
            // a Random computer stays Random: a new costume doesn't show who it drew
            let random = self.net.room.as_ref().is_some_and(|r| r.seats[i].as_ref().is_some_and(|s| s.pick.random));
            match self.bot_pick(i, 0, k.next as isize - k.prev as isize).map(|p| Pick { random, ..p }) {
                Some(p) => out.extend([Sound(0), Effect::Online(Fx::Net(Cmd::Bot(i, Some(p))))]),
                None => out.push(Sound(1)),
            }
        } else if to != self.sel {
            self.sel = to;
            self.net.status.clear();
            out.push(Sound(0));
        }
        let item = items.get(self.sel).copied().unwrap_or(Item::Button("Leave"));
        self.lobby_press(k, item, bot, out);
    }

    /// The lobby: what a press does on the item under the cursor (`bot`: a computer's seat).
    fn lobby_press(&mut self, k: Press, item: Item, bot: Option<usize>, out: &mut Vec<Effect>) {
        use Effect::Sound;
        if let Some(i) = self.kickable().filter(|_| k.card) {
            // B523: △ on a guest's card: kick them, once confirmed
            self.ask_kick(i, out);
        } else if let Some(i) = bot.filter(|_| k.card) {
            // B216: △ takes the computer player off its seat
            out.extend([Sound(1), Effect::Online(Fx::Net(Cmd::Bot(i, None)))]);
        } else if k.back && self.seats[0].is_some_and(|d| d != super::Dev::Open) {
            // concept: ○ steps back one at a time: 1P's pick undone here, 1P off its seat on the select
            // (`step`), then out of the lobby
            self.pick_again(out);
        } else if (k.back || (k.ok && item == Item::Button("Leave"))) && !self.ask_leave(out) {
            self.chars_back(out);
        } else if !k.ok {
        } else if self.resume_locked(item) {
            // M197: resuming, the line-up and the settings are the save's
            out.push(Sound(1));
        } else if let Item::Seat(i) = item {
            if self.movable(i) {
                // B523: the host picks up another player's card, to put it down on another
                self.pick_up(i, out);
            } else if self.mine(i) {
                // B396: their own card: pick again, not ready meanwhile
                self.pick_again(out);
            } else if self.guest(i).is_some() {
                // a guest's card: △ takes them out
                out.push(Sound(1));
            } else if bot.is_some() {
                // B216: its character, costume and level on the select
                self.edit_bot(i, None, out);
            } else if let Some(p) = self.bot_added(i) {
                // B311's starting pick (B217's Random only after a Random ready), then B216's select on it
                out.push(Effect::Online(Fx::Net(Cmd::Bot(i, Some(p.clone())))));
                self.edit_bot(i, Some(&p), out);
            }
        } else if let Item::Set(i @ (0 | 1)) = item {
            self.pick_venue(i, out);
        } else if let Item::Set(i) = item {
            // OK steps it on, as →
            self.change_setting(i, 1, out);
        } else if item == Item::Mode && !self.net.hosting {
            // a guest's pill is Swap team (its □)
            self.switch_team(self.lobby_team_seat(), out);
        } else if item == Item::Mode {
            let r = self.net.room.as_ref();
            // F9: Singles → Doubles → Tournament → Singles
            if !self.can_cycle() {
                // the help line says why
                out.push(Sound(1));
            } else if r.is_some() {
                self.mode_next(2, out);
            }
        } else if let Some(r) = self.net.room.as_ref().filter(|_| item == Item::Button("Public")) {
            // B213: listed in Find and Quickplay or not; Host remembers it
            let p = !r.private;
            self.net.cfg.get_or_insert_with(Online::default).private = p;
            out.extend([Sound(2), Effect::Online(Fx::Net(Cmd::Private(p))), Effect::Online(Fx::SaveCfg)]);
        } else if matches!(item, Item::Button("Code" | "Copy Link")) && (shared(&self.net).is_some() || long_code(&self.net)) {
            out.extend([Sound(2), Effect::Online(Fx::Copy)]);
        } else if item == Item::Button("Paste") {
            // B526: a guest's link back to this LAN lobby, off the clipboard
            out.extend([Sound(2), Effect::Online(Fx::Paste)]);
        } else if matches!(item, Item::Button("Start" | "Ready")) && (self.counting() > 0 || self.held()) {
            // B215: stop the countdown for everyone (M161: or the wait for the downloads)
            self.net.status.clear();
            out.extend([Sound(1), Effect::Online(Fx::Net(Cmd::Cancel))]);
        } else if item == Item::Button("Match") {
            // M197: Resume the saved match or a New match (the host's own court and rules again)
            let on = self.net.room.as_ref().is_some_and(|r| r.resuming());
            out.extend([Sound(2), Effect::Online(Fx::Net(Cmd::ResumeOn(!on)))]);
            if on {
                let (court, umpire) = self.venue();
                out.extend([Effect::Online(Fx::Net(Cmd::Venue(court, self.sets, self.games, umpire))), self.umpire_mod_fx()]);
                out.push(Effect::Online(Fx::Net(Cmd::CourtMod(self.court_mod_wire()))));
                out.push(Effect::Online(Fx::Net(Cmd::RandomCourt(self.court == super::COURTS))));
                out.push(Effect::Online(Fx::Net(Cmd::NoMarks(self.no_marks))));
            }
        } else if item == Item::Button("Start") && self.net.room.as_ref().is_some_and(|r| r.resuming() && !r.resume_ready()) {
            // M197: a resume starts only with every saved player back in their seat
            out.push(Sound(1));
        } else if item == Item::Button("Start") {
            // B215: a countdown, ready or not
            self.start(out);
        } else if item == Item::Button("Chat") {
            // B396: the chat box; B512: the typed line on a pad or a touch screen too, a second press closes it
            crate::chat::ASK.store(1, std::sync::atomic::Ordering::Relaxed);
            out.push(Sound(2));
        } else if item == Item::Button("Ready") {
            self.net.prepared = !self.net.prepared;
            self.net.status.clear();
            out.extend([Sound(if self.net.prepared { 2 } else { 1 }), Effect::Online(Fx::Net(Cmd::Prepared(self.net.prepared)))]);
        } else {
            out.push(Sound(1));
        }
    }

    /// B396: back to the select from the lobby (a player's own card): not ready meanwhile.
    fn pick_again(&mut self, out: &mut Vec<Effect>) {
        // 1P off its seat takes it back
        if !self.seats.contains(&self.p1) && let Some(q) = self.seats.iter().position(|s| *s == Some(super::Dev::Open)) {
            self.seats[q] = self.p1;
        }
        for p in 0..4 {
            self.unready(p);
        }
        if self.net.prepared {
            self.net.prepared = false;
            out.push(Effect::Online(Fx::Net(Cmd::Prepared(false))));
        }
        self.net.status.clear();
        self.go(Screen::Chars, out);
    }

    /// M121: a tap on the lobby's item `i` while this machine's players pick (the lobby around the select): the
    /// settings, the code, Copy link, Public, Chat as on the lobby, the select staying up; Leave leaves as the select's
    /// Back does.
    pub(super) fn lobby_tap(&mut self, i: usize, k: Press) -> Vec<Effect> {
        let mut out = Vec::new();
        if self.screen != Screen::Chars || !self.online() {
            return out;
        }
        if self.items().get(i) == Some(&Item::Button("Leave")) {
            if !self.ask_leave(&mut out) {
                self.chars_back(&mut out);
            }
            return out;
        }
        let (sel, first) = (self.sel, self.net.first);
        (self.screen, self.sel) = (Screen::Lobby, i);
        self.online_step(k, &mut out);
        if self.screen == Screen::Lobby {
            (self.screen, self.sel, self.net.first) = (Screen::Chars, sel, first);
        }
        out
    }

    /// B441: a press in the name's popup: its keys type the name (in capitals), Save keeps one that isn't blank,
    /// ○ leaves it as it was.
    fn online_name_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        let did = osk::step(&mut self.sel, k, out);
        match did {
            Did::Nothing => {}
            Did::Type(c) => self.type_char(c.to_ascii_uppercase()),
            Did::Space if self.net.naming => self.type_char(' '),
            Did::Space => out.push(Effect::Online(Fx::Paste)),
            Did::Delete => _ = self.net.entry.pop(),
            Did::Clear => self.net.entry.clear(),
            Did::Done if !self.net.naming && is_short(&self.net.entry) => {
                self.net.paste = self.net.entry.clone();
                self.join_code(out);
            }
            Did::Done if !self.net.naming => {
                out.pop();
                out.push(Effect::Sound(1));
            }
            Did::Done if self.net.entry.trim().is_empty() => {
                out.pop();
                out.push(Effect::Sound(1));
            }
            Did::Done => {
                self.net.cfg.get_or_insert_with(Online::default).name = self.net.entry.trim().to_string();
                out.push(Effect::Online(Fx::SaveCfg));
                self.code_back(out);
            }
            Did::Close => {
                out.pop();
                self.code_back(out);
            }
        }
    }

    fn code_back(&mut self, out: &mut Vec<Effect>) {
        // F53: Join by code opened from the Clubhouse goes back there
        if !self.net.url && !self.net.naming && self.home_from_online(out) {
            self.net.status.clear();
            return out.push(Effect::Sound(1));
        }
        (self.screen, self.sel) = (Screen::Online, if self.net.url { RELAY_ROW } else if self.net.naming { NAME_ROW } else { FIND_ROW });
        // B323: leaving the relay URL unsaved goes on round the cycle, to n0
        if std::mem::take(&mut self.net.url) && std::mem::take(&mut self.net.custom) {
            self.net.cfg.get_or_insert_with(Online::default).relay = Relay::N0;
            (self.net.list, self.net.finding) = (vec![], 0);
            out.extend([Effect::Online(Fx::SaveCfg), Effect::Online(Fx::Off)]);
        }
        self.net.naming = false;
        self.net.status.clear();
        out.push(Effect::Sound(1));
    }

    /// A symbol typed into Join by Code (any case; others ignored); the code full: the cursor to Join. Naming: any
    /// character the menu font has, up to `NAME_MAX`.
    pub(super) fn type_char(&mut self, c: char) {
        if self.net.url {
            // B323: a URL's characters (no spaces), up to `URL_MAX`
            if self.net.entry.len() < URL_MAX && c.is_ascii_graphic() {
                self.net.entry.push(c);
            }
            return;
        }
        if self.net.naming {
            if self.net.entry.chars().count() < NAME_MAX && (c == ' ' || super::FONT.iter().any(|r| r.contains(c))) {
                self.net.entry.push(c);
            }
            return;
        }
        let c = c.to_ascii_uppercase();
        if self.net.entry.len() < SHORT && SYMBOLS.contains(&(c as u8)) {
            self.net.entry.push(c);
            if self.net.entry.len() == SHORT {
                self.sel = osk::DONE;
            }
        }
    }

    /// B393: Back on the select joining or opening the lobby opened: out of the lobby (as its Leave) and back to the
    /// Online menu it was opened from (B392: no controllers screen in between), on the row that opened it.
    pub(super) fn chars_back(&mut self, out: &mut Vec<Effect>) {
        out.push(Effect::Online(Fx::Net(Cmd::Leave)));
        for p in 0..4 {
            self.unready(p);
        }
        self.net.status.clear();
        self.net.started = false;
        self.back_to_online(out);
    }

    pub(super) fn back_to_online(&mut self, out: &mut Vec<Effect>) {
        // F25: back on the row it came from: Singles / Doubles (quickplay), Tournament (host), Find a lobby (or its code)
        self.sel = match self.net.go {
            Some(Go::Quick) => usize::from(self.doubles),
            Some(Go::Host) if self.net.room.as_ref().is_some_and(|r| r.team != 0) => TEAM_ROW,
            Some(Go::Host) => 2,
            Some(Go::Find | Go::Code) => FIND_ROW,
            None => 0,
        };
        self.net.go = None;
        // F34: out of the lobby, out of its team-up
        self.team_pages_off();
        let opened = self.net.team.open;
        self.net.team = team::Team::default();
        self.net.code.clear();
        self.net.short.clear();
        self.net.room = None;
        (self.net.hosting, self.net.prepared, self.net.pick_next, self.net.fit, self.net.first) = (false, false, false, 0, false);
        (self.net.me, self.net.sent, self.net.edit) = (String::new(), None, None);
        (self.net.joinable, self.net.early) = (false, false);
        self.screen = Screen::Online;
        out.push(Effect::Sound(1));
        // F53: opened from the Clubhouse: back there
        if self.home_from_online(out) {
            return;
        }
        // F27: opened to online from Gauntlet or Challenge: back on its page
        self.open_back(opened, out);
    }

    /// Join by Code's code chosen: no singles/doubles (the lobby has it, taken from its room once in, B225), straight
    /// into the lobby (B392).
    fn join_code(&mut self, out: &mut Vec<Effect>) {
        (self.net.go, self.doubles, self.net.fit) = (Some(Go::Code), true, 0);
        self.online_enter(out);
    }

    /// B392: Quickplay, Host, a found lobby or a code chosen: no singles/doubles or controllers screens, 1P alone
    /// straight into the lobby, which opens its roster (`heard`), as a local match goes straight to its own (B331).
    pub(super) fn online_enter(&mut self, out: &mut Vec<Effect>) {
        self.seats[1..].fill(None);
        self.bots = [false; 4];
        self.players = [super::Player::fresh(); 4];
        self.recall_all();
        self.scroll = [0; 4];
        self.online_open(out);
    }

    /// B392: whether `dev` may move the lobby's mode on from the online roster: the host's 1P, while not picking for a
    /// computer player. B792: refused only where the lobby's mode pill is (`can_cycle`).
    pub(super) fn online_can_swap(&self, dev: super::Dev) -> bool {
        self.screen == Screen::Chars && self.net.hosting && !self.net.started && self.net.edit.is_none() && self.seats[0] == Some(dev) && self.can_cycle()
    }

    /// B392: the host's □ / Tab (or a tap on the mode pill) on the online roster: the lobby to its next mode for
    /// everyone (B792: Singles → Doubles → Tournament → Singles, as the lobby's pill, `Menu::mode_cmd`) (its room comes back and `align` re-seats the select). False: not the host's roster.
    pub(super) fn online_swap(&mut self, dev: super::Dev, out: &mut Vec<Effect>) -> bool {
        if !(self.screen == Screen::Chars && self.online() && self.net.hosting && self.seats[0] == Some(dev)) {
            return false;
        }
        match self.net.room.as_ref().filter(|_| self.online_can_swap(dev)) {
            Some(_) => self.mode_next(0, out),
            // the help line says why
            None => out.push(Effect::Sound(1)),
        }
        true
    }

    /// B522: a guest's player in seat `p` may go to the other team (`Room::team_target`): the seat it would take.
    fn team_target(&self, p: usize) -> Option<usize> {
        if self.net.hosting || self.net.started || !self.online() || !self.mine(p) {
            return None;
        }
        self.net.room.as_ref()?.team_target(p)
    }

    /// B522: the guest's seat its □ / X moves on the online roster (`dev`'s own; the host's is singles / doubles).
    pub(super) fn online_team(&self, dev: super::Dev) -> Option<usize> {
        if self.screen != Screen::Chars || self.net.hosting || !self.online() {
            return None;
        }
        (0..4).find(|&p| self.seats[p] == Some(dev)).filter(|&p| self.team_target(p).is_some())
    }

    /// B522: the guest's seat its □ / X moves in the lobby: the chosen card if it's this machine's, else its first.
    pub(super) fn lobby_team(&self) -> Option<usize> {
        if self.screen != Screen::Lobby || self.lobby_asking() {
            return None;
        }
        self.lobby_team_seat().filter(|&p| self.team_target(p).is_some())
    }

    fn lobby_team_seat(&self) -> Option<usize> {
        match self.items().get(self.sel) {
            Some(&Item::Seat(i)) if self.mine(i) => Some(i),
            _ => (0..4).find(|&i| self.mine(i)),
        }
    }

    /// B522: a guest's □ / X: its player in seat `p` to the other team. The player moves here at once, so this
    /// machine's players keep the order the host's room puts them in (`align_to` pairs them up in seat order).
    fn switch_team(&mut self, p: Option<usize>, out: &mut Vec<Effect>) {
        let Some((p, q)) = p.and_then(|p| Some((p, self.team_target(p)?))) else { return out.push(Effect::Sound(1)) };
        self.seats.swap(p, q);
        self.players.swap(p, q);
        self.scroll.swap(p, q);
        out.extend([Effect::Sound(0), Effect::Online(Fx::Net(Cmd::Team(p)))]);
    }

    /// B522: a guest's □ / X on the online roster (true: taken; the host's goes to `online_swap`).
    pub(super) fn online_team_step(&mut self, dev: super::Dev, out: &mut Vec<Effect>) -> bool {
        if self.screen != Screen::Chars || self.net.hosting || !self.online() {
            return false;
        }
        let p = (0..4).find(|&p| self.seats[p] == Some(dev));
        self.switch_team(p, out);
        true
    }

    /// The pasted text as Join by Code's code: on to the picks if it parses.
    pub(super) fn pasted(&mut self, text: Option<String>, out: &mut Vec<Effect>) {
        if self.net.url {
            // B323: a relay URL replaces what's typed
            match text.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
                Some(t) => {
                    self.net.entry.clear();
                    t.chars().for_each(|c| self.type_char(c));
                    self.net.status.clear();
                    self.sel = URL_KEYS.len() + 2;
                    out.push(Effect::Sound(0));
                }
                None => {
                    self.net.status = "Copy the relay's URL first, then choose Paste.".into();
                    out.push(Effect::Sound(1));
                }
            }
        } else if let Some(code) = text.as_deref().and_then(crate::net::code_in) {
            self.net.paste = code;
            self.join_code(out);
        } else {
            self.net.status = if cfg!(target_arch = "wasm32") {
                "Copy a lobby link or code first, then choose Paste (on a computer, Ctrl+V on the page works too)."
            } else {
                "Copy a lobby link or code first, then choose Paste."
            }
            .into();
            out.push(Effect::Sound(1));
        }
    }

    /// A network event into the view.
    fn heard(&mut self, e: Event) {
        let v = &mut self.net;
        match e {
            // the Online screen's background search (`Fx::Load`): its card says how it goes
            Event::Status(_) if self.screen == Screen::Online => {}
            Event::Status(s) => v.status = s,
            // the lobby's gone (refused, taken out, the host left, or it couldn't open): only Leave is left
            // the Online screen's own search failing: its card says none found
            Event::Failed(s) if self.screen == Screen::Online && v.finding > 0 => (v.finding, v.why) = (0, s),
            // B545: a dropped search's last answer, come in after a lobby was chosen: not this join's failure
            Event::Failed(s) if v.pick_next && v.finding == 0 && s.starts_with(crate::net::LIST_UNREAD) => {}
            // B545: Quickplay's join of one lobby found failing: it tries the next, else opens one (`Hosting` first, so
            // a failure while hosting is still the real one)
            Event::Failed(s) if v.go == Some(Go::Quick) && v.pick_next && !v.hosting && v.finding == 0 => v.status = crate::update::refused(s),
            Event::Failed(s) => {
                v.status = crate::update::refused(s);
                v.fail = Some(match v.go {
                    _ if v.finding > 0 => "Couldn't search for lobbies",
                    Some(Go::Host) if v.pick_next => "Couldn't create the lobby",
                    Some(Go::Quick) if v.pick_next => "Couldn't find or create a lobby",
                    _ if v.pick_next => "Couldn't join the lobby",
                    _ => "The lobby closed",
                });
                v.finding = 0;
                if !v.started {
                    (v.room, v.hosting, v.prepared, v.pick_next) = (None, false, false, false);
                    self.sel = 0;
                    // gone while picking: the lobby screen says why
                    if matches!(self.screen, Screen::Chars | Screen::Confirm) {
                        self.screen = Screen::Lobby;
                    }
                }
            }
            Event::Hosting => (v.hosting, v.me) = (true, "host".into()),
            Event::Me(me) => v.me = me,
            Event::Code(c) => v.code = c,
            Event::Short(c) => v.short = c,
            Event::Joinable => v.joinable = true,
            // B545: a dropped search's list, come in after a lobby was chosen
            Event::Found(_) if v.finding == 0 && (v.pick_next || v.room.is_some()) => {}
            Event::Found(l) => {
                v.finding = v.finding.saturating_sub(1);
                v.why.clear();
                // the Online screen's card shows them (the lobby count on its chip)
                if self.screen != Screen::Online {
                    v.status = match l.len() {
                    0 if v.finding > 0 => "None found yet: still looking...".into(),
                    0 => "No open lobbies found: Refresh to look again, or Host one from Online.".into(),
                        n => format!("{n} open lobb{}.", if n == 1 { "y" } else { "ies" }),
                    };
                }
                v.list = l;
            }
            // B393: one still on its way from a lobby left for the Online menu (none is open from there)
            Event::Room(_) if self.screen == Screen::Online => {}
            Event::Room(r) => {
                // the lobby's singles or doubles is everyone's (a code join didn't choose)
                self.doubles = r.doubles;
                // B322: a guest shows the host's short code and its link (the host's own comes as `Event::Short`)
                if !v.hosting && !r.short.is_empty() {
                    v.short = r.short.clone();
                }
                // M171: a guest joining a lobby on another disc's rules is told how they differ
                if !v.hosting && v.room.is_none() {
                    v.rules_note = super::rules_note::on_join(&r.rules);
                }
                v.room = Some(r);
                // M120: the host and a guest are already on the select (or done picking): they stay where they are
                if v.pick_next {
                    (v.pick_next, v.first) = (false, self.screen == Screen::Chars);
                }
                self.align();
            }
            Event::Start(r, _) => {
                v.room = Some(r);
                v.started = true;
                v.status = "Starting the match...".into();
            }
            // B279: the host left the result screen after this machine: the lobby is open again
            Event::Match(_, Msg::Lobby(r)) => {
                (v.room, v.started) = (Some(r), false);
                v.status = "Back in the lobby.".into();
                self.align();
            }
            Event::Match(..) | Event::Dropped(_) | Event::Datagram(..) | Event::Pack(..) | Event::Progress(..) | Event::Chat { .. } | Event::Emote { .. } => {}
        }
    }

    /// The lobby's mods, each to its looks: found here, fetched or a stand-in by the remembered answer, else asked
    /// (one at a time); once every one is settled, tell the host (the match waits for everyone).
    fn settle(&mut self, iso: &str, net: &Net) {
        if self.net.started {
            return;
        }
        // P52: lent out, not copied, as in `align`
        let Some(room) = self.net.room.take() else { return };
        self.settle_to(iso, net, &room);
        self.net.room = Some(room);
    }

    fn settle_to(&mut self, iso: &str, net: &Net, room: &Room) {
        let cache = mo::cache(iso);
        // B281: the host's wait is over: the mod still asked about plays as its stand-in
        if room.stand_in
            && let Some(h) = self.net.ask.take()
        {
            self.net.looks.insert(h, None);
        }
        let court = self.court_to_fetch(room);
        for h in room.mods().map(|(_, w)| w.looks).chain(court.map(|c| c.looks)).collect::<Vec<_>>() {
            if self.net.looks.contains_key(&h) || self.net.wanted.contains(&h) || self.net.ask == Some(h) {
                continue;
            }
            let own = self.own_mods();
            // B530: this machine's own pick always draws its own copy, whatever its pack hashes to now
            let mine = room.mods().find(|(s, w)| s.peer == self.net.me && w.looks == h).and_then(|(_, w)| self.mods[..own].iter().find(|m| m.id == w.id));
            let found = match (mine, room.mods().find(|(_, w)| w.looks == h)) {
                (Some(m), _) => Some(m.dir.clone()),
                // the browser: an installed copy's files read in first, then hashed (asked again next frame)
                (None, Some((_, w))) if self.mods[..own].iter().any(|m| m.id == w.id && !crate::modfs::ready(&m.dir)) => continue,
                (None, Some((s, w))) => mo::find(w, s.pick.costume, &self.mods, &cache),
                // the court: installed (by id), or fetched before
                (None, None) =>self.room_court_dir(room).or_else(|| Some(cache.join(format!("{h:016x}"))).filter(|d| crate::modfs::is_file(&d.join("mod.json")))),
            };
            if let Some(d) = found {
                self.net.looks.insert(h, Some(d));
                continue;
            }
            match self.settings.online_mods {
                Ask::Always => {
                    self.net.wanted.insert(h);
                    net.want(h, looks_id(room, h), &cache);
                }
                Ask::Never => drop(self.net.looks.insert(h, None)),
                _ if room.stand_in => drop(self.net.looks.insert(h, None)),
                _ if self.net.ask.is_none() => {
                    self.net.ask = Some(h);
                    self.net.ask_row = 0;
                    // B484: on the select or the confirm their own cursors stay put
                    if self.screen == Screen::Lobby {
                        self.sel = 0;
                    }
                }
                _ => {}
            }
        }
        // the court mod drawn here read in first (the browser's; asked every frame, so it stays in memory)
        let court_in = self.room_court_dir(room).is_none_or(|d| crate::modfs::ready(&d));
        let court_known = court.is_none_or(|c| self.net.looks.contains_key(&c.looks));
        // B530: and the mods' looks drawn here read in (the browser's, as the court's)
        let mods_in = room.mods().all(|(_, w)| self.net.looks.get(&w.looks).is_some_and(|d| d.as_ref().is_none_or(|d| crate::modfs::ready(d))));
        if self.net.ready != Some(room.ver) && court_in && court_known && mods_in && !self.net.faces {
            self.net.ready = Some(room.ver);
            net.send(Cmd::Ready(room.ver));
        }
    }

    /// The prompt's row `i` chosen for the mod `h`: its looks asked for, or a stand-in, and the answer remembered.
    fn answer_ask(&mut self, h: u64, i: usize, out: &mut Vec<Effect>) {
        let (_, fetch, remember) = ASK_ROWS[i];
        self.net.ask = None;
        if fetch {
            self.net.wanted.insert(h);
            out.push(Effect::Online(Fx::Net(Cmd::Want(h))));
        } else {
            self.net.looks.insert(h, None);
        }
        // B289: kept with the settings (Settings → Online Mod Downloads changes it later)
        self.settings.online_mods = remember;
        out.extend([Effect::Sound(2), Effect::SaveSettings]);
    }

    /// The keep prompt's row `i`: the match's downloads added to the mods or not, and the answer remembered.
    fn answer_keep(&mut self, i: usize, out: &mut Vec<Effect>) {
        let (_, keep, remember) = KEEP_ROWS[i];
        let dirs: Vec<PathBuf> = std::mem::take(&mut self.net.keep).into_iter().map(|(d, _)| d).collect();
        if keep && let Some(s) = keep_downloads(&dirs) {
            self.net.status = s;
        }
        self.net.kept.extend(dirs);
        self.sel = 0;
        self.settings.keep_downloads = remember;
        out.extend([Effect::Sound(2), Effect::SaveSettings]);
    }

    /// B484: the prompt for the other side's mod is up over the select or the confirm (this side still picking).
    pub(super) fn mod_asking(&self) -> bool {
        self.online() && self.net.ask.is_some() && matches!(self.screen, Screen::Chars | Screen::Confirm)
    }

    /// B484: a press while `mod_asking`: it answers the prompt (○: a stand-in this time), whoever's device it is;
    /// false when no prompt is up there.
    pub(super) fn mod_ask_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(h) = self.net.ask.filter(|_| self.mod_asking()) else { return false };
        let n = ASK_ROWS.len();
        if k.up || k.down {
            self.net.ask_row = if k.down { (self.net.ask_row + 1) % n } else { (self.net.ask_row + n - 1) % n };
            out.push(Effect::Sound(0));
        }
        if k.back {
            self.answer_ask(h, 2, out);
        } else if k.ok {
            self.answer_ask(h, self.net.ask_row.min(n - 1), out);
        }
        true
    }

    /// B281: a mod in the lobby this machine hasn't chosen to download or not (asked, or not asked yet).
    fn undecided(&self) -> bool {
        let open = |h: &u64| !self.net.looks.contains_key(h) && !self.net.wanted.contains(h);
        self.net.room.as_ref().filter(|_| !self.net.started).is_some_and(|r| r.mods().any(|(_, w)| open(&w.looks)) || self.court_to_fetch(r).is_some_and(|c| open(&c.looks)))
    }

    /// B537: mod `h`'s looks are `got` bytes of `len` in, for its seat's note; only while still wanted (a late one after
    /// a new lobby is dropped).
    fn download_progress(&mut self, h: u64, got: u64, len: u64) {
        if self.net.wanted.contains(&h) {
            self.net.progress.insert(h, (got, len));
        }
    }

    /// M122: how far this machine's downloads of mods' looks are, all of them together (one not started counts as
    /// none in), in 5 % steps; `None` when it waits for none.
    pub(super) fn fetching(&self) -> Option<u8> {
        if self.net.room.is_none() || self.net.started || self.net.wanted.is_empty() {
            return None;
        }
        let sum: u64 = self.net.wanted.iter().map(|h| self.net.progress.get(h).map_or(0, |&(got, len)| (got * 100 / len.max(1)).min(100))).sum();
        Some((sum / self.net.wanted.len() as u64 / 5 * 5) as u8)
    }

    /// A mod's looks arrived: checked and kept, or refused (a stand-in plays it).
    fn got_pack(&mut self, iso: &str, h: u64, pack: &[u8]) {
        self.net.progress.remove(&h);
        if !self.net.wanted.remove(&h) {
            return;
        }
        let dir = mo::unpack(pack, h, &mo::cache(iso)).map(|m| m.dir).map_err(|e| self.net.status = format!("A mod's files were broken, so you'll see its base character instead: {e}")).ok();
        self.net.looks.insert(h, dir);
    }
}

/// M125: the id of the lobby's mod with the looks `h` (a pick's, or the host's court), what the store knows it by.
fn looks_id(room: &Room, h: u64) -> Option<&str> {
    room.mods().find(|(_, w)| w.looks == h).map(|(_, w)| w.id.as_str()).or_else(|| room.court_mod.as_ref().filter(|c| c.looks == h).map(|c| c.id.as_str()))
}

fn relay_name(cfg: &Online) -> String {
    match &cfg.relay {
        Relay::N0 => "n0 (public)".into(),
        Relay::Own(url) => url.trim_start_matches("https://").trim_start_matches("http://").chars().take(18).collect(),
        Relay::Off => "Off (LAN)".into(),
    }
}

/// The name `peer`'s player gave (its ID's start if none).
/// B371: the name on lobby seat `i`: its player's own (this machine's, or the one its machine sent with its pick),
/// else its machine's.
pub(super) fn seat_name(m: &Menu, r: &Room, i: usize, peer: &str) -> String {
    let sent = || r.live_of(i).map(|l| super::names::clean(&l.player)).filter(|n| !n.is_empty());
    m.player_name(i).or_else(sent).unwrap_or_else(|| name_of(r, peer))
}

fn name_of(r: &Room, peer: &str) -> String {
    r.names.get(peer).filter(|n| !n.is_empty()).cloned().unwrap_or_else(|| if peer == "host" { "Host".into() } else { peer.chars().take(6).collect() })
}

/// M122: who in the lobby is still downloading a mod's looks and how far ("you" for this machine), for the chat box
/// and Start / Ready; `None` when nobody is.
pub(super) fn downloading(m: &Menu, r: &Room) -> Option<String> {
    let me = if m.net.hosting { "host" } else { m.net.me.as_str() };
    let who: Vec<String> = r.fetching.iter().map(|(p, pct)| format!("{} ({pct}%)", if p == me { "you".into() } else { name_of(r, p) })).collect();
    (!who.is_empty()).then(|| who.join(", "))
}

/// B281: after Start, who the match waits for to choose about a mod, and for how long.
fn waiting(r: &Room) -> String {
    let who: Vec<String> = r.deciding.iter().map(|p| name_of(r, p)).collect();
    format!("Waiting for {} to choose whether to download a mod ({} s left).", who.join(", "), r.wait)
}

fn court_name(text: &super::Text, c: usize) -> String {
    format!("{} {}", text.msg(276 + 2 * c), text.msg(277 + 2 * c))
}

/// M22: a listed lobby's build id for the player, "an older version" from a build before the lobby list carried it.
fn other_build(l: &Listing) -> String {
    if l.build.is_empty() { "an older version".into() } else { l.build.clone() }
}

pub(super) fn layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    let text = d.text;
    match m.screen {
        // F41: the Daily challenge's page over the Online menu
        Screen::Online if m.net.daily.open => super::daily_challenge::layout(d, m, hand_x),
        Screen::Online => {
            online_screen(d, m, hand_x);
            // F34: the Team up menu over it
            Menu::draw_team_ask(d, m);
        }
        Screen::Lobbies => {
            d.frame(8, super::WALL);
            // B195: every open lobby, singles and doubles together, a row each: host, kind, court, open seats
            let n = m.net.list.len();
            // ponytail: one page of 6 rows (B496: the note under them); scroll when lobbies get that many
            // B695: fewer on a short view, and narrower on a narrow one (`lobbies_geo`)
            let geo = lobbies_geo(&m.grid);
            let (x, w, top, note) = (geo.x, geo.w, geo.top, geo.note);
            // none listed: room under the rows for the searching / none found panel (at least 80)
            let shown = if n == 0 { geo.rows.min((((note - top - 80.0) / 44.0).floor() as usize).max(1)) } else { geo.rows };
            let col = |c: f32| x + c * w / 480.0;
            let first = m.sel.saturating_sub(shown - 1);
            for (row, i) in (first..n + 3).take(shown).enumerate() {
                let (y, on) = (top + 44.0 * row as f32, i == m.sel);
                d.pill(x, y, w, if on { [128.0, 110.0, 40.0] } else { [70.0, 70.0, 80.0] });
                d.hit([x, y, w, 38.0], Act::Row(i, OK));
                let rgb = if on { WHITE } else { [100.0; 3] };
                let Some(l) = m.net.list.get(i) else {
                    d.centred(["Refresh", "Join by Code", "Back"][i - n], x + w / 2.0, y + 7.0, 24.0, rgb);
                    continue;
                };
                if !l.same_build() {
                    // M22: another build's lobby, greyed out: its host, kind and why it can't be joined
                    d.pill(x, y, w, if on { [84.0, 80.0, 70.0] } else { [52.0, 52.0, 58.0] });
                    d.hit([x, y, w, 38.0], Act::Row(i, OK));
                    let grey = [72.0; 3];
                    if !geo.court {
                        // B695: too narrow for the kind as well: the host and why
                        let nw = w * 0.32;
                        d.centred(&l.name, x + w * 0.2, y + 9.0, 20.0 * (nw / d.width(&l.name, 20.0).max(nw)), grey);
                        d.label("Other version: update", x + w * 0.67, y + 9.0, 20.0, w * 0.54, grey);
                        continue;
                    }
                    let nw = 120.0 * w / 480.0;
                    d.centred(&l.name, col(70.0), y + 9.0, 20.0 * (nw / d.width(&l.name, 20.0).max(nw)), grey);
                    d.label(&super::rules_note::kind(l.doubles, &l.rules), col(180.0), y + 9.0, 20.0, 90.0 * w / 480.0, grey);
                    d.label("Other version: update", col(360.0), y + 9.0, 20.0, 230.0 * w / 480.0, grey);
                    continue;
                }
                if geo.court {
                    d.fitted(&l.name, col(70.0), y + 9.0, 20.0, 120.0);
                    d.label(&super::rules_note::kind(l.doubles, &l.rules), col(180.0), y + 9.0, 20.0, 100.0 * w / 480.0, rgb);
                    d.fitted(&court_name(text, l.court), col(315.0), y + 9.0, 20.0, 170.0);
                    d.centred(&format!("{} open", l.open()), col(440.0), y + 9.0, 20.0, rgb);
                } else {
                    // B695: too narrow for the court's column: the host, the kind, the seats
                    let c = |k: f32| x + w * k;
                    d.fitted(&l.name, c(0.2), y + 9.0, 20.0, w * 0.34);
                    d.label(&super::rules_note::kind(l.doubles, &l.rules), c(0.56), y + 9.0, 20.0, w * 0.2, rgb);
                    d.centred(&format!("{} open", l.open()), c(0.84), y + 9.0, 20.0, rgb);
                }
            }
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [x - 60.0 + hand_x, top + 44.0 * (m.sel - first) as f32 + 3.0, 64.0, 32.0], WHITE, 128.0);
            // B236: searching, nothing found or failed, under Refresh / Back; still searching with some listed, a
            // spinner up by the title
            // B695: the panel's box between the rows and the note (`lobbies_geo`), shrunk as one if it has less room
            let (rows_end, mark) = (top + 44.0 * (n + 3).min(shown) as f32 - 6.0, d.mark());
            match (n, m.net.finding > 0, m.net.fail) {
                (0, true, _) => busy(d, m.net.spin, 276.0, "Searching for lobbies...", "This network first, then the internet."),
                (0, false, Some(t)) => failed(d, 276.0, t, "Refresh to try again (the reason is below)."),
                (0, false, None) => notice(d, 276.0, "No open lobbies found", "Refresh to look again, or Host one from Online."),
                (_, true, _) => {
                    // up by the title, kept to the window's top right
                    d.anchor = super::Anchor::Sides;
                    spinner(d, m.net.spin, 596.0, 44.0, 12.0);
                    d.outlined(|d| d.text("Searching...", 452.0, 34.0, 20.0, WHITE));
                    d.anchor = super::Anchor::Centre;
                }
                _ => {}
            }
            if n == 0 && (rows_end + 8.0 > if m.net.finding > 0 { 220.0 } else { 240.0 } || note - 8.0 < 332.0) {
                // as drawn: 220..332 with the spinner's room (the others from 240); fit between the rows and the note
                let (from, to) = (if m.net.finding > 0 { 220.0 } else { 240.0 }, 332.0);
                let (lo, hi) = (rows_end + 8.0, note - 8.0);
                let s = ((hi - lo) / (to - from)).min(1.0);
                let y0 = lo + ((hi - lo) - (to - from) * s) / 2.0;
                d.scale_since(mark, [320.0, from], s);
                let dy = y0 - from;
                d.out[mark.0..].iter_mut().for_each(|q| q.dst[1] += dy);
                d.hits[mark.1..].iter_mut().for_each(|h| h.rect[1] += dy);
            }
            // B496: the list comes from discovery, so it can lag, linger or differ between players: always say so
            d.box3([x, note, w, 48.0], 12.0, [Some(super::INK), Some(WHITE), Some([40.0, 40.0, 50.0])], 120.0);
            d.label("Lobbies can take a while to show up, or may be missing.", 320.0, note + 6.0, 16.0, w - 24.0, WHITE);
            d.label("Join by Code is more reliable.", 320.0, note + 26.0, 16.0, w - 24.0, super::GOLD);
            d.hit([x, note, w, 48.0], Act::Row(n + 1, OK));
            let info = match m.net.list.get(m.sel) {
                Some(l) if !l.same_build() => format!("{}'s lobby: {}", l.name, crate::net::version_differs(&other_build(l), crate::handshake::build())),
                Some(l) => format!("{}'s {} lobby on {}: {} of {} seats open. OK joins, then you pick your characters.", l.name, if l.doubles { "doubles" } else { "singles" }, court_name(text, l.court), l.open(), l.seats),
                None if m.sel == n + 1 => "Type the host's 4-character code, or paste their link or code.".into(),
                None if m.net.status.is_empty() => "Looking for lobbies...".into(),
                None => m.net.status.clone(),
            };
            d.info(&info);
        }
        Screen::Code if m.net.naming && !m.net.url => {
            // B441: the Mods page's keyboard popup over the Online menu
            online_screen(d, m, hand_x);
            let full = m.net.entry.chars().count() >= NAME_MAX;
            osk::draw(d, &m.net.entry, m.sel, hand_x, osk::Look { title: Some("Your name (the other players see it)"), space: "Space", done: "Save", full });
        }
        Screen::Code if !m.net.url => {
            // the code types in the name's popup too; a failed join or paste says why over the field
            online_screen(d, m, hand_x);
            let title = if m.net.status.is_empty() { "The host's 4-character code (or Paste their link)" } else { &m.net.status };
            osk::draw(d, &m.net.entry, m.sel, hand_x, osk::Look { title: Some(title), space: "Paste", done: "Join", full: is_short(&m.net.entry) });
        }
        Screen::Code => {
            d.frame(8, super::WALL);
            const ON: [f32; 3] = [128.0, 110.0, 40.0];
            const OFF: [f32; 3] = [70.0, 70.0, 80.0];
            let keys = m.keys();
            let (top, rows) = (124.0, keys.len() / 8);
            let grid = !touch_typing();
            // B695: on a short or narrow view the keys close up (`code_fit`), then the whole block shrinks to fit
            let CodeFit { dy, top, pitch, gap, kh, left, across, s } = code_fit(&m.grid, top, if grid { rows } else { 0 });
            let mark = d.mark();
            // B323: the URL so far in the long pill, shrunk to fit, the cursor after it
            d.pill(left + 3.0, 72.0 + dy, 8.0 * across - 6.0, [40.0, 40.0, 50.0]);
            let cursor = if m.net.entry.len() < URL_MAX { "_" } else { "" };
            d.fitted(&format!("{}{cursor}", m.net.entry), 320.0, 78.0 + dy, 26.0, 8.0 * across - 44.0);
            for (i, c) in keys.iter().enumerate().filter(|_| grid) {
                let (x, y, w) = (left + across * (i % 8) as f32 + 3.0, top + pitch * (i / 8) as f32, across - 6.0);
                d.pill_at([x, y, w, kh], [[30.0; 3], WHITE, if m.sel == i { ON } else { OFF }], 128.0);
                d.hit([x, y, w, kh], Act::Row(i, OK));
                let rgb = if m.sel == i { WHITE } else { [100.0; 3] };
                if *c == b' ' {
                    d.centred("Spc", x + w / 2.0, y + (kh - 16.0) / 2.0, 16.0, rgb);
                } else {
                    d.centred(&(*c as char).to_string(), x + w / 2.0, y + (kh - 24.0) / 2.0, 24.0, rgb);
                }
            }
            let buttons = ["Delete", "Paste", "Save", "Back"];
            for (i, l) in buttons.iter().enumerate().filter(|_| grid) {
                let (x, y, w, on) = (left + 2.0 * across * i as f32 + 2.0, top + pitch * rows as f32 + gap, 2.0 * across - 4.0, m.sel == keys.len() + i);
                let dim = i == 2 && crate::net::relay_url(&m.net.entry).is_err();
                d.pill_at([x, y, w, kh], [[30.0; 3], WHITE, if on { ON } else { OFF }], 128.0);
                d.hit([x, y, w, kh], Act::Row(keys.len() + i, OK));
                d.centred(l, x + w / 2.0, y + (kh - 24.0) / 2.0, 24.0, if on && !dim { WHITE } else if dim { [60.0; 3] } else { [100.0; 3] });
            }
            d.scale_since(mark, [320.0, 72.0 + dy], s);
            let info = match () {
                _ if !m.net.status.is_empty() => m.net.status.clone(),
                _ if !grid => "Tap to type your own relay's URL (https://...). Return saves it; Back switches to n0's public relays.".into(),
                _ => "Type or Paste your own iroh-relay's URL (https://...). Save uses it; Back switches to n0's public relays.".into(),
            };
            d.info(&info);
        }
        Screen::Lobby => {
            // B449 (ours, the board "Concept v4: Lobby"); M121: with a lobby, `roster::chars` drew it (the select's
            // columns and `lobby::over`); here only a prompt over it
            let room = m.net.room.as_ref();
            let status = status_line(m);
            if !m.net.keep.is_empty() {
                keep_popup(d, &m.net.keep, m.sel);
                return;
            }
            // F34: the host's Team up menu (the mode pill on from Tournament or a team-up lobby)
            if Menu::draw_team_ask(d, m) {
                return;
            }
            if let Some((name, court)) = m.net.ask.and_then(|h| asked(room?, h)) {
                // a mod this machine doesn't have: its looks, or its donor as a stand-in, asked over the lobby; the gold
                // pill is the cursor, and it has to be answered
                ask_popup(d, name, court, room.map_or(0, |r| r.wait), m.sel, None);
                return;
            }
            // F43: the host's team Daily challenge page over the lobby
            if m.net.daily.team {
                super::daily_challenge::layout(d, m, hand_x);
                return;
            }
            if let Some((title, help)) = m.kick_words() {
                // B523: the host's kick, confirmed (a press off the box: Cancel)
                rows_popup(d, &title, &arrange::KICK_ROWS, &help, m.sel, Some(Act::Press(Press { back: true, ..Default::default() })));
                return;
            }
            if m.net.leave.is_some() {
                let help = if m.net.hosting { "The lobby closes for everyone in it." } else { "Your seats open for others." };
                rows_popup(d, "Leave the lobby?", &arrange::LEAVE_ROWS, help, m.sel, Some(Act::Press(Press { back: true, ..Default::default() })));
                return;
            }
            if room.is_some() {
                return;
            }
            d.frame(6, super::WALL);
            // B236: no lobby yet: what's happening, the spinner turning; or why it stopped
            let sub = "Progress shows below. It gives up on its own if nothing answers.";
            match (m.net.pick_next, m.net.go) {
                (true, _) if m.net.hosting => busy(d, m.net.spin, 230.0, "Creating lobby...", sub),
                (true, Some(Go::Quick)) => busy(d, m.net.spin, 230.0, "Finding a lobby...", sub),
                (true, _) => busy(d, m.net.spin, 230.0, "Joining...", sub),
                _ => failed(d, 230.0, m.net.fail.unwrap_or("The lobby closed"), "Leave to go back (the reason is below)."),
            }
            if let Some(s) = &status {
                d.info(s);
            }
            // B526: a LAN guest's answer, back to the host
            if let Some(k) = m.items().iter().position(|it| *it == Item::Button("Copy Link")) {
                let r = [250.0, 292.0, 140.0, 30.0];
                d.pill_at(r, [super::INK, if m.sel == k { super::GOLD } else { WHITE }, [90.0, 104.0, 80.0]], 128.0);
                d.label("Copy link", 320.0, r[1] + 6.0, 16.0, 120.0, super::INK);
                d.hit(r, Act::Row(k, OK));
            }
            // Leave, the one item (but a LAN guest's Copy Link): Back goes too
            if let Some(k) = m.items().iter().position(|it| *it == Item::Button("Leave")) {
                let r = [250.0, 330.0, 140.0, 30.0];
                d.pill_at(r, [super::INK, if m.sel == k { super::GOLD } else { WHITE }, [90.0, 104.0, 80.0]], 128.0);
                d.label("Leave lobby", 320.0, r[1] + 6.0, 16.0, 120.0, super::INK);
                d.hit(r, Act::Row(k, OK));
            }
        }
        _ => {}
    }
}

/// What's happening in the lobby (the wait for a mod's answer, a guest being taken out), for its chat box.
pub(super) fn status_line(m: &Menu) -> Option<String> {
    let room = m.net.room.as_ref();
    match () {
        _ if let Some(r) = room.filter(|r| r.wait > 0) => Some(waiting(r)),
        // M122: why a player isn't ready yet: their mods' looks still coming
        _ if let Some(who) = room.filter(|_| !m.net.started).and_then(|r| downloading(m, r)) => Some(format!("Still downloading a mod: {who}.")),
        _ if !m.net.status.is_empty() => Some(m.net.status.clone()),
        // B526: a browser's LAN guest waiting for the host says how its answer gets there
        _ if room.is_none() && shared(&m.net).is_some() => Some(GUEST_LAN.into()),
        _ => None,
    }
}

/// M121: the lobby around the online select's columns (`lobby::over`).
pub(super) fn lobby_over(d: &mut Draw, m: &Menu) {
    lobby::over(d, m);
}

/// The lobby under the court or umpire picker opened from it: the picker's panel covers the columns.
pub(super) fn lobby_behind(d: &mut Draw, m: &Menu) {
    super::look::backdrop(d);
    lobby::over(d, m);
}

/// B236: dots in a ring, the bright one going round (once a second) with a fading tail, centred on (cx, cy).
/// The Online screen (F25): one centred column of Play's coloured bars (Singles, Doubles, Tournament, Find a lobby),
/// Name and Relay small under them, the chosen row's words on the help line.
fn online_screen(d: &mut Draw, m: &Menu, hand_x: f32) {
    use super::INK;
    const ON: [f32; 3] = [128.0, 108.0, 38.0];
    const SMALL: [f32; 3] = [84.0, 96.0, 110.0];
    let fit = super::home::fit_text;
    d.frame(8, super::WALL);
    d.anchor = super::Anchor::Span;
    d.outlined(|d| d.text("<", 10.0, 5.0, 30.0, WHITE));
    d.anchor = super::Anchor::Centre;
    let cfg = m.net.cfg.clone().unwrap_or_default();
    // B323: the cycle's last choice, until OK types its URL
    let relay = if m.net.custom { "Custom...".into() } else { relay_name(&cfg) };
    // B441: the name's popup up over it: its row on, the hand the popup's
    let popup = m.screen == Screen::Code;
    let sel = online_back_row(m);
    let rects = row_rects(&m.grid);
    // B695: scrolled on a short view to keep the chosen row on it; B807: with no scroll bar (it showed as a stray blue
    // line through the bars), the hand keeping its row on the page
    let (top, foot) = card_span(&m.grid);
    let hs: Vec<f32> = (0..rects.len()).map(|i| rects.get(i + 1).map_or(rects[i][3] + 4.0, |n| n[1] - rects[i][1])).collect();
    let quads = d.out.len();
    let at = super::home::scrolled(d, &hs, sel, top, foot - top + 4.0, rects[0][0] + 205.0);
    d.out.truncate(quads);
    let mut you = None;
    for (i, &r) in rects.iter().enumerate() {
        let on = i == sel;
        let Some(y) = at[i] else { continue };
        let r = [r[0], y, r[2], r[3]];
        let [x, y, w, h] = r;
        if i < NAME_ROW {
            // F34: Team up in its own colour, Find a lobby keeping its green
            match i {
                DAILY_ROW => super::daily_challenge::bar(d, on, r, ROWS[i]),
                _ => super::mode_bar(d, [0, 1, 2, 4, 0, 3][i], on, r, ROWS[i]),
            }
        } else {
            if i == NAME_ROW {
                you = Some([x, y]);
            }
            d.pill_at(r, [INK, WHITE, if on { ON } else { SMALL }], 128.0);
            let value = if i == NAME_ROW { cfg.name.clone() } else { relay.clone() };
            d.text(ROWS[i], x + 12.0, y + 5.0, 15.0, INK);
            let vw = d.width(&value, 15.0).min(w - 80.0);
            fit(d, &value, x + w - 12.0 - vw, y + 5.0, 15.0, w - 80.0, INK);
        }
        d.hit(r, Act::Row(i, OK));
        if on && !popup {
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [x - 60.0 + hand_x, y + h / 2.0 - 16.0, 64.0, 32.0], WHITE, 128.0);
        }
    }
    if let Some([x, y]) = you {
        d.outlined(|d| d.text("YOU", x + 6.0, y - 17.0, 13.0, WHITE));
    }

    let words = online_words(m, sel);
    d.info(if m.net.status.is_empty() { &words } else { &m.net.status });
}

/// The Online menu's row the page scrolls to and the help line is for: the name's or code's popup's row while one is up,
/// Team up while its menu is (B807: the popup's ↑↓ move only the popup), else the chosen row.
pub(super) fn online_back_row(m: &Menu) -> usize {
    if m.net.team.ask.is_some() {
        TEAM_ROW
    } else if m.screen != Screen::Code {
        m.sel.min(RELAY_ROW)
    } else if m.net.naming {
        NAME_ROW
    } else {
        FIND_ROW
    }
}

/// The Online screen's help line for row `sel`.
fn online_words(m: &Menu, sel: usize) -> String {
    let cfg = m.net.cfg.clone().unwrap_or_default();
    match sel {
        0 => "Singles over the internet or this network: join the fullest open singles lobby with room, or open one and wait.".to_string(),
        1 => "Doubles, 1-4 players: join the fullest open doubles lobby with room for your players, or open one.".into(),
        2 => "Open a lobby for a knockout cup: friends join by code or the list, you draw it and play it out match by match.".into(),
        TEAM_ROW => "Team up with friends in a doubles lobby: play Gauntlet or Challenge together against the computer.".into(),
        DAILY_ROW => "One hard challenge a day, the same for every player: climb its tiers against the computer and post how far you got.".into(),
        FIND_ROW => "Every open lobby, on this network first (no internet needed), then over the internet; or join one by its code.".into(),
        NAME_ROW => format!("Your name on your lobby seats (now {}).", cfg.name),
        _ if m.net.custom => "Advanced, for self-hosted relays: OK types your own iroh-relay's URL (kept in online.txt). Every player needs the same one.".into(),
        _ if cfg!(target_arch = "wasm32") => "Relay: n0's public relays or your own (Custom...) for the internet; Off for this network only (no internet needed): codes go by copied link both ways.".into(),
        _ => "The relay carries the match when players can't connect directly: n0's public relays, none, or your own (Custom...).".into(),
    }
}

/// B519 (M120): whether friends can reach this lobby yet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Reach {
    Connecting,
    Up,
    Offline,
}

pub(super) fn reach(v: &View) -> Reach {
    match () {
        _ if v.room.is_none() && v.fail.is_some() => Reach::Offline,
        _ if !v.hosting => if v.room.is_some() { Reach::Up } else { Reach::Connecting },
        _ if v.joinable => Reach::Up,
        _ if v.cfg.as_ref().is_some_and(|c| c.relay == Relay::Off) => Reach::Offline,
        _ => Reach::Connecting,
    }
}

impl Reach {
    /// The chip's words, its fill, rim, dot and ink (mockup colours).
    fn chip(self, hosting: bool) -> (&'static str, [u32; 4]) {
        match self {
            Reach::Connecting if hosting => ("Relay: connecting...", [0xfff3c4, 0xd99a00, 0xf0b400, 0x4a3300]),
            Reach::Connecting => ("Joining...", [0xfff3c4, 0xd99a00, 0xf0b400, 0x4a3300]),
            Reach::Up => ("Online, joinable", [0xdff3d2, 0x3f7d2e, 0x3f9d2e, 0x1f4a14]),
            Reach::Offline => ("Offline", [0xf8d7d7, 0xb8343f, 0xd0404a, 0x5a1218]),
        }
    }
}

/// B519: the plain line under the code while friends can't join (None once they can).
pub(super) fn reach_line(v: &View) -> Option<(&'static str, String)> {
    let why = |dflt: &str| if v.status.is_empty() { dflt.to_string() } else { v.status.clone() };
    match reach(v) {
        Reach::Up => None,
        Reach::Offline if v.room.is_none() => Some(("Offline", why("Couldn't open the lobby."))),
        Reach::Offline => Some(("Relay off: only players on this network can join", "Turn the relay on in Options → Online for friends elsewhere. Pick your player meanwhile.".into())),
        Reach::Connecting if v.hosting => Some((
            "Connecting to the relay: friends can't join yet",
            if v.status.starts_with("Waiting") { v.status.clone() } else { "Copy long code meanwhile: players on this network (or reaching this machine directly) join by it now. Pick your player meanwhile.".into() },
        )),
        Reach::Connecting => Some((if v.go == Some(Go::Quick) { "Finding a lobby..." } else { "Joining the lobby..." }, why("Pick your player meanwhile: your picks go in as you get there."))),
    }
}

/// A padlock, `h` high, its left edge at `x`, centred on `cy`.
pub(super) fn lock(d: &mut Draw, x: f32, cy: f32, h: f32, rgb: [f32; 3]) {
    let (w, t) = (h * 0.72, (h * 0.1).max(1.0));
    let y = cy - h / 2.0;
    super::frame::ringed(d, [x + w * 0.2, y, w * 0.6, h * 0.7], w * 0.3, t, rgb, None);
    super::frame::rounded(d, [x, y + h * 0.42, w, h * 0.58], h * 0.1, rgb, 128.0);
}

/// B519: the status chip (`h` high, from `x`, centred on `cy`): a dot and its words. Returns its width.
pub(super) fn chip(d: &mut Draw, v: &View, x: f32, cy: f32, h: f32, measure: bool) -> f32 {
    use super::frame::hex;
    let (words, [fill, rim, dot, ink]) = reach(v).chip(v.hosting);
    let size = h * 0.52;
    let w = h * 0.4 + h * 0.36 + h * 0.3 + d.width(words, size) + h * 0.45;
    if measure {
        return w;
    }
    let y = cy - h / 2.0;
    super::frame::rounded(d, [x, y, w, h], h / 2.0, hex(rim), 128.0);
    super::frame::rounded(d, [x + 1.5, y + 1.5, w - 3.0, h - 3.0], h / 2.0 - 1.5, hex(fill), 128.0);
    // the dot pulses while it connects
    let a = if reach(v) == Reach::Connecting { 80.0 + 48.0 * (v.spin * 4.0).sin() } else { 128.0 };
    let r = h * 0.18;
    super::frame::rounded(d, [x + h * 0.4, cy - r, 2.0 * r, 2.0 * r], r, hex(dot), a);
    d.text(words, x + h * 0.4 + h * 0.36 + h * 0.3, cy - size / 2.0, size, hex(ink));
    w
}

/// M120/B519: the online select's corner pill, right-aligned to `right` at `y`, `h` high, no further left than `min`:
/// a lock while friends can't join, CODE and the lobby's code (greyed until it's live), the relay chip. Returns its
/// left edge.
pub(super) fn corner(d: &mut Draw, m: &Menu, right: f32, y: f32, h: f32, min: f32) -> f32 {
    use super::frame::hex;
    let v = &m.net;
    let up = reach(v) == Reach::Up;
    let caption = if !v.hosting { "LOBBY" } else if v.room.as_ref().is_some_and(|r| r.private) { "PRIVATE" } else if ticket_only(v) { "LINK" } else { "CODE" };
    let value = match () {
        _ if !v.short.is_empty() => v.short.clone(),
        _ if ticket_only(v) => "Ready to share".into(),
        _ if !v.hosting => v.room.as_ref().map(|r| r.name.clone()).unwrap_or_else(|| "...".into()),
        _ => "----".into(),
    };
    let (cs, vs, pad) = (h * 0.36, h * 0.6, h * 0.4);
    let lw = if up { 0.0 } else { h * 0.5 + pad * 0.5 };
    let ch = h * 0.72;
    let cw = chip(d, v, 0.0, 0.0, ch, true);
    let want = pad + lw + d.width(caption, cs) + pad * 0.6 + d.width(&value, vs) + pad * 0.6 + cw + pad * 0.5;
    let w = want.min(right - min).max(0.0);
    if w < h * 2.0 {
        return right;
    }
    let x = right - w;
    super::frame::rounded(d, [x, y, w, h], h / 2.0, WHITE, 128.0);
    super::frame::rounded(d, [x + 2.0, y + 2.0, w - 4.0, h - 4.0], h / 2.0 - 2.0, hex(0x1d2a44), 128.0);
    let grey = hex(0x6f6b85);
    let mut tx = x + pad;
    if !up {
        lock(d, tx, y + h / 2.0, h * 0.5, grey);
        tx += lw;
    }
    d.text(caption, tx, y + (h - cs) / 2.0, cs, [110.0; 3]);
    tx += d.width(caption, cs) + pad * 0.6;
    let cx = x + w - pad * 0.5 - cw;
    super::left(d, &value, tx, y + (h - vs) / 2.0, vs, (cx - pad * 0.6 - tx).max(1.0), if up { WHITE } else { grey });
    chip(d, v, cx, y + h / 2.0, ch, false);
    x
}

/// B519 (M120): the select's notice band while friends can't join, `w` wide: its title's and line's wrapped lines
/// (sizes [`BAND_SIZES`]); None once they can.
pub(super) fn band_lines(m: &Menu, w: f32) -> Option<(Vec<String>, Vec<String>)> {
    if !m.online() {
        return None;
    }
    let (title, line) = reach_line(&m.net)?;
    // ponytail: a glyph's advance taken as 0.55 em (wide glyphs squeeze in `left`)
    let py = super::roster::PY;
    let cols = |size: f32| ((w - 2.0 * BAND_PAD * py) / (size * py * 0.55)).max(8.0) as usize;
    Some((super::wrap(title, cols(BAND_SIZES[0])), super::wrap(&line, cols(BAND_SIZES[1]))))
}

const BAND_SIZES: [f32; 2] = [17.0, 13.0];
const BAND_PAD: f32 = 12.0;

/// The band's height (and the gap under it) for `w`, 0 without one.
pub(super) fn band_h(m: &Menu, w: f32) -> f32 {
    let py = super::roster::PY;
    band_lines(m, w).map_or(0.0, |(a, b)| (2.0 * 8.0 + a.len() as f32 * BAND_SIZES[0] * 1.25 + b.len() as f32 * BAND_SIZES[1] * 1.3 + 8.0) * py)
}

/// The band across `[x, y, w]`: amber while it connects, red offline, an icon at the left.
pub(super) fn band(d: &mut Draw, m: &Menu, x: f32, y: f32, w: f32) {
    use super::frame::hex;
    let Some((title, line)) = band_lines(m, w) else { return };
    let py = super::roster::PY;
    let h = band_h(m, w) - 8.0 * py;
    let (fill, rim, ink) = if reach(&m.net) == Reach::Offline { (0xf8d7d7, 0xb8343f, 0x5a1218) } else { (0xfff3c4, 0xd99a00, 0x4a3300) };
    super::frame::rounded(d, [x, y, w, h], 10.0 * py, hex(rim), 128.0);
    super::frame::rounded(d, [x + 2.0, y + 2.0, w - 4.0, h - 4.0], 10.0 * py - 2.0, hex(fill), 128.0);
    let mut ty = y + 8.0 * py;
    let tx = x + BAND_PAD * py;
    let max = w - 2.0 * BAND_PAD * py;
    for l in &title {
        super::left(d, l, tx, ty, BAND_SIZES[0] * py, max, hex(ink));
        ty += BAND_SIZES[0] * 1.25 * py;
    }
    for l in &line {
        super::left(d, l, tx, ty, BAND_SIZES[1] * py, max, hex(ink));
        ty += BAND_SIZES[1] * 1.3 * py;
    }
}

fn spinner(d: &mut Draw, t: f32, cx: f32, cy: f32, r: f32) {
    let lead = (t * 8.0).floor() as i32;
    let dot = r * 0.32;
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        let age = (lead - i).rem_euclid(8) as f32;
        let (x, y) = (cx + r * a.sin(), cy - r * a.cos());
        d.box3([x - dot, y - dot, 2.0 * dot, 2.0 * dot], dot, [None, None, Some(super::GOLD)], 128.0 * (1.0 - age / 9.0));
    }
}

/// B236: a box across the middle at `y` (its centre) with a title and a line under it (`room` above them for the
/// spinner).
fn panel(d: &mut Draw, y: f32, title: &str, rgb: [f32; 3], line: &str, room: bool) {
    let top = if room { 56.0 } else { 36.0 };
    d.box3([120.0, y - top, 400.0, top + 56.0], 16.0, [Some(super::INK), Some(WHITE), Some([40.0, 40.0, 50.0])], 120.0);
    d.outlined(|d| d.label(title, 320.0, y - 10.0, 26.0, 360.0, rgb));
    d.label(line, 320.0, y + 24.0, 16.0, 372.0, [100.0; 3]);
}

/// Something under way: its words, the spinner turning above them.
fn busy(d: &mut Draw, t: f32, y: f32, title: &str, line: &str) {
    panel(d, y, title, WHITE, line, true);
    spinner(d, t, 320.0, y - 30.0, 14.0);
}

fn notice(d: &mut Draw, y: f32, title: &str, line: &str) {
    panel(d, y, title, super::GOLD, line, false);
}

fn failed(d: &mut Draw, y: f32, title: &str, line: &str) {
    panel(d, y, title, [128.0, 50.0, 40.0], line, false);
}

/// What the lobby's Copy Link shares: the short code's link, or the browser's LAN offer (nothing else reaches it) or a
/// LAN guest's answer back (B526). The long iroh ticket (B224: useless to type) only as a link while the short code
/// can't be put online (B321, `ticket_only`).
fn shared(v: &View) -> Option<String> {
    if !v.short.is_empty() {
        Some(crate::net::link(&v.short))
    } else if ticket_only(v) {
        Some(crate::net::link(&v.code))
    } else {
        (crate::net::rtc::is_offer(&v.code) || crate::net::rtc::is_answer(&v.code)).then(|| v.code.clone())
    }
}

/// B526: how a browser's LAN lobby is joined: the host's open seats say it, a waiting guest's help line.
pub(super) const HOST_LAN: &str = "Copy Link to players; they open it or Paste it. Then Paste the link they send back.";
const GUEST_LAN: &str = "Copy Link and send it back to the host: they Paste it in their lobby.";

/// Hosting, the relay not up yet: Copy Link copies the whole ticket (the long code; Join by Code takes it), which
/// reaches this machine without the relay (the same network, or a direct connection).
pub(super) fn long_code(v: &View) -> bool {
    v.hosting && !v.joinable && crate::net::is_ticket(&v.code)
}

/// B321: hosting, and the short code's put failed (it's retried): the code is the whole ticket, shared as a link.
fn ticket_only(v: &View) -> bool {
    v.hosting && v.short.is_empty() && crate::net::is_ticket(&v.code)
}

/// Room `r`'s mod with looks `h`: its name, and whether it's the court (else a pick).
fn asked(r: &Room, h: u64) -> Option<(&str, bool)> {
    r.mods().find(|(_, w)| w.looks == h).map(|(_, w)| (w.name.as_str(), false)).or_else(|| r.court_mod.as_ref().filter(|c| c.looks == h).map(|c| (c.name.as_str(), true)))
}

/// A mod this machine doesn't have: its looks, or its donor (the court: its layout's disc court) as a stand-in, asked
/// over the screen under it; the gold pill (row `sel`) is the cursor, and it has to be answered (`outside`: what a
/// press off the box does).
fn ask_popup(d: &mut Draw, name: &str, court: bool, wait: u32, sel: usize, outside: Option<Act>) {
    let instead = if court { "the match is played on the plain court" } else { "you'll see the character it's based on, recoloured" };
    let help = match wait {
        0 => format!("You don't have this mod. If you don't download it, {instead}."),
        s => format!("The match is waiting for you: choose within {s} s. If you don't download it, {instead}."),
    };
    rows_popup(d, &format!("Download {name}?"), &ASK_ROWS.map(|r| r.0), &help, sel, outside);
}

/// After a match: keep the mods it downloaded (`keep`, by name) or not, over the lobby (○: not this time).
fn keep_popup(d: &mut Draw, keep: &[(PathBuf, String)], sel: usize) {
    let names: Vec<&str> = keep.iter().map(|(_, n)| n.as_str()).collect();
    let help = format!("Add {} to your installed mods, so you can pick them yourself?", names.join(", "));
    rows_popup(d, "Keep the mods you downloaded?", &KEEP_ROWS.map(|r| r.0), &help, sel, Some(Act::Press(Press { back: true, ..Default::default() })));
}

/// A centred box: `title`, a pill per row (`sel` gold), two lines of `help` under them.
fn rows_popup(d: &mut Draw, title: &str, rows: &[&str], help: &str, sel: usize, outside: Option<Act>) {
    d.popup(outside);
    // B523: as tall as its rows (four: 230)
    let (sw, sh) = (260.0, 70.0 + 40.0 * rows.len() as f32);
    let (sx, sy) = (320.0 - sw / 2.0, 224.0 - sh / 2.0);
    d.box3([sx, sy, sw, sh], 14.0, [Some(super::INK), Some(WHITE), Some(super::CREAM)], 128.0);
    d.label(title, sx + sw / 2.0, sy + 14.0, 14.0, sw - 20.0, super::BROWN);
    for (i, r) in rows.iter().enumerate() {
        let rect = [sx + 10.0, sy + 40.0 + 40.0 * i as f32, sw - 20.0, 32.0];
        super::side_button(d, rect, r, sel == i, false);
        d.hit(rect, Act::Row(i, OK));
    }
    for (k, l) in super::wrap(help, 44).iter().take(2).enumerate() {
        d.label(l, sx + sw / 2.0, sy + sh - 28.0 + 12.0 * k as f32, 10.0, sw - 20.0, super::BROWN);
    }
}

/// B484: the prompt over the select or the confirm (`mod_asking`), dimming what's under it; a press off the box is
/// ○ (a stand-in this time).
pub(super) fn draw_ask_over(d: &mut Draw, m: &Menu) {
    let Some(room) = m.net.room.as_ref().filter(|_| m.mod_asking()) else { return };
    let Some((name, court)) = m.net.ask.and_then(|h| asked(room, h)) else { return };
    d.anchor = super::Anchor::Span;
    d.q(Tex::Solid, [0.0; 4], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 64.0);
    d.anchor = super::Anchor::Centre;
    ask_popup(d, name, court, room.wait, m.net.ask_row, Some(Act::Press(Press { back: true, ..Default::default() })));
}

/// The network's events into the menu.
pub(super) fn poll(
    net: Option<Res<Net>>,
    mut menu: ResMut<Menu>,
    gamepads: Query<(Entity, &Gamepad)>,
    args: Res<crate::Args>,
    time: Res<Time>,
    mut commands: Commands,
    art: Option<ResMut<super::Art>>,
    (mut loader, baker, mut since): (Option<ResMut<super::previews::Loader>>, Option<Res<super::previews::Baker>>, Local<Option<f32>>),
) {
    // the lobby's picks' faces drawn (a Random draw's too) before this machine says Ready, as a local launch waits (`picks_drawn`);
    // ponytail: capped at a mod launch's wait, so a bake that never lands can't hold the match
    let drawn = match (loader.as_deref_mut(), baker.as_deref()) {
        (Some(l), Some(b)) if menu.online() && !menu.net.started => super::previews::lent_drawn(&menu, l, b),
        _ => true,
    };
    let t = *since.get_or_insert(time.elapsed_secs());
    menu.net.faces = !drawn && time.elapsed_secs() - t < 8.0;
    if drawn {
        *since = None;
    }
    menu.net.spin = (menu.net.spin + time.delta_secs()) % 60.0;
    // B558: the lobby's screen back under the Settings pages for this, the pages again after (`over.rs`)
    let held = super::over::under(&mut menu);
    if let Some(net) = net {
        for e in net.poll() {
            if let Event::Start(r, me) = &e {
                remember(&menu, r, me, &args.iso);
                launch(&menu, r.clone(), me.clone(), &gamepads, &args, &mut commands);
            }
            // M126: the match to rejoin is over, or can't be joined
            if matches!(e, Event::Failed(_) | Event::Dropped(_) | Event::Match(_, Msg::Lobby(_))) {
                crate::net::rejoin::forget(&args.iso);
            }
            if let Event::Pack(h, b) = &e {
                menu.got_pack(&args.iso, *h, b);
            }
            if let Event::Progress(h, got, len) = e {
                menu.download_progress(h, got, len);
            }
            menu.heard(e);
        }
        // B281: once the host's wait is over, settled on any screen (stand-ins: no prompt, no cursor moved)
        // B484: on the select and the confirm too, so the other side's mod is fetched (or asked about) while this side
        // still picks, not only once it is back in the lobby
        if matches!(menu.screen, Screen::Lobby | Screen::Chars | Screen::Confirm) || menu.net.room.as_ref().is_some_and(|r| r.stand_in) {
            menu.settle(&args.iso, &net);
        }
        menu.court_looks_out(&net);
        menu.cup_sync(&net);
        menu.team_sync(&net);
        menu.mod_picks_out(&net);
        menu.rush_picks(&net);
        let d = menu.undecided();
        if d != menu.net.deciding {
            menu.net.deciding = d;
            net.send(Cmd::Deciding(d));
        }
        let f = menu.fetching();
        if f != menu.net.fetching {
            menu.net.fetching = f;
            net.send(Cmd::Fetching(f));
        }
        if let Some(mut art) = art {
            menu.borrow(&mut art.2);
        }
        // B201: everyone's places on the select into its panels, and this machine's out when they move
        menu.align();
        // M120: a guest that readied while still joining: in now, its picks to the host
        if menu.net.early && menu.net.room.is_some() && menu.screen == Screen::Chars {
            menu.net.early = false;
            if (0..menu.players()).all(|q| menu.seats[q].is_none() || menu.players[q].ready) {
                (menu.screen, menu.sel) = (Screen::Lobby, 0);
                net.send(Cmd::Picks(menu.picks()));
            }
        }
        // M199: the host's lobby open: the saved match chosen to host again on offer (Resume / New match)
        if menu.net.host_save && menu.net.hosting && menu.net.room.is_some() && !menu.net.started {
            menu.net.host_save = false;
            let Some(r) = crate::play::netplay::saved_offer() else { return super::over::back(&mut menu, held) };
            menu.sel = menu.items().iter().position(|it| *it == Item::Button("Match")).unwrap_or(menu.sel);
            net.send(Cmd::Resume(Some(r)));
        }
        if let Some(p) = menu.vanilla_repick() {
            net.send(Cmd::Picks(p));
        }
        if menu.net.room.is_some() && !menu.net.me.is_empty() && !menu.net.started && matches!(menu.screen, Screen::Chars | Screen::Lobby | Screen::Confirm) {
            let lives = menu.lives();
            if menu.net.sent.as_ref() != Some(&lives) {
                net.send(Cmd::Live(lives.clone()));
                menu.net.sent = Some(lives);
            }
        }
    }
    super::over::back(&mut menu, held);
}

/// M126: a guest's match starting (or rejoined): its lobby code and this player's first seat, for a refresh or crash to
/// come back with. The host's isn't kept (a host gone ends the match).
fn remember(menu: &Menu, room: &Room, me: &str, iso: &str) {
    let code = if menu.net.paste.is_empty() { &menu.net.short } else { &menu.net.paste };
    let seat = room.seats.iter().position(|s| s.as_ref().is_some_and(|s| s.peer == me));
    match seat {
        Some(seat) if me != "host" && !code.is_empty() && !crate::net::rtc::is_offer(code) => crate::net::rejoin::save(iso, &crate::net::rejoin::Rejoin { code: code.clone(), seat: seat as u8 }),
        _ => crate::net::rejoin::forget(iso),
    }
}

/// B214: a pill grid's cursor moved by ←→↑↓: the nearest pill that way (sideways distance counted double, as the
/// select's `grid_step`; ←→ only along its row); none that way, it stays (the grids don't wrap).
pub(super) fn pill_step(rects: &[[f32; 4]], from: usize, k: Press) -> usize {
    let (dx, dy) = ((k.right as i32 - k.left as i32) as f32, (k.down as i32 - k.up as i32) as f32);
    let centre = |[x, y, w, h]: [f32; 4]| (x + w / 2.0, y + h / 2.0);
    let Some(&f) = rects.get(from) else { return 0 };
    let (fx, fy) = centre(f);
    let cost = |&(i, &r): &(usize, &[f32; 4])| {
        let (ax, ay) = (centre(r).0 - fx, centre(r).1 - fy);
        let along = ax * dx + ay * dy;
        // ←→ keep to the row
        (along > 1.0 && (dx == 0.0 || ay.abs() < r[3])).then_some((along + 2.0 * (ax * dy - ay * dx).abs(), i))
    };
    rects.iter().enumerate().filter_map(|e| cost(&e)).min_by(|a, b| a.0.total_cmp(&b.0)).map_or(from, |c| c.1)
}

/// Started from a lobby link (the browser's `?code=`, or `HST_CODE`): straight to joining that lobby as one player
/// (the first device to press anything is it, `Menu::step`), then its character select.
/// M126: or the match a browser refresh or crash left (`net::rejoin`), its old seat asked for.
pub(super) fn linked(m: &mut Menu, args: &crate::Args) {
    #[cfg(target_arch = "wasm32")]
    let text = crate::web::pasted();
    #[cfg(not(target_arch = "wasm32"))]
    let text = std::env::var("HST_CODE").ok();
    let back = if args.shot.is_none() { crate::net::rejoin::take(&args.iso) } else { None };
    let linked = text.as_deref().and_then(crate::net::code_in);
    let Some(code) = linked.clone().or_else(|| back.as_ref().map(|b| b.code.clone())) else { return };
    let rejoin = back.filter(|b| b.code == code).map(|b| b.seat);
    if rejoin.is_some() {
        info!("online: rejoining the match left at {code}");
    }
    let status = if rejoin.is_some() { "Rejoining your match: press any button.".into() } else { String::new() };
    let net = View { paste: code, go: Some(Go::Code), rejoin, status, ..default() };
    *m = Menu { screen: Screen::Assign, doubles: true, net, settings: m.settings, mods: std::mem::take(&mut m.mods), ..default() };
}

/// Join by Code's keyboard: typed symbols, Backspace and Enter (finish) go into the code, not to the menu's key bindings (the
/// browser's on-screen keyboard too, `web.rs`).
pub(super) fn typing(
    mut menu: ResMut<Menu>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut typed: MessageReader<bevy::input::keyboard::KeyboardInput>,
    mut was: Local<bool>,
    gamepads: Query<&Gamepad>,
    mut pending: Option<ResMut<super::pointer::Pending>>,
) {
    use bevy::input::keyboard::Key;
    let on = menu.screen == Screen::Code;
    if on != *was {
        *was = on;
        #[cfg(target_arch = "wasm32")]
        crate::web::code_entry(on, menu.net.url);
    }
    if !on {
        typed.clear();
        return;
    }
    // B441: the name's popup: Enter (Return) is its Save
    let popup = !menu.net.url;
    let save = if popup { osk::DONE } else { menu.keys().len() + 2 };
    for e in typed.read().filter(|e| e.state.is_pressed()) {
        match &e.logical_key {
            // B441: the iPhone's system keyboard's Return comes as a character: a tap on Save / Join
            Key::Character(c) if c.contains(['\n', '\r']) => {
                menu.sel = save;
                if let Some(p) = pending.as_mut() {
                    p.0.push((Act::Row(save, OK), true));
                }
            }
            Key::Space if popup => {
                menu.type_char(' ');
                keys.clear_just_pressed(e.key_code);
            }
            Key::Character(c) => {
                if !e.repeat {
                    c.chars().for_each(|c| menu.type_char(c));
                }
                keys.clear_just_pressed(e.key_code);
            }
            Key::Backspace => {
                menu.net.entry.pop();
                keys.clear_just_pressed(e.key_code);
            }
            // B159: Enter (either) finishes the entry: the cursor onto Save / Join, which the menu's OK then takes
            Key::Enter => menu.sel = save,
            _ => {}
        }
    }
    // B207: Start on a pad finishes the entry from any key, as Enter: the cursor onto Save / Join, which its OK takes
    if gamepads.iter().any(|g| super::controls::readable(g) && g.just_pressed(GamepadButton::Start)) {
        menu.sel = save;
    }
    #[cfg(target_arch = "wasm32")]
    for c in crate::web::typed().chars() {
        match c {
            '\u{8}' => _ = menu.net.entry.pop(),
            // B207: the phone keyboard's Return / Go: a tap on Save / Join
            '\n' => {
                menu.sel = save;
                if let Some(p) = pending.as_mut() {
                    p.0.push((Act::Row(save, OK), true));
                }
            }
            c => menu.type_char(c),
        }
    }
    // B207: typing on the phone's keyboard only: the cursor stays on Save / Join (the touch pad's ✕ takes it)
    if touch_typing() && !popup {
        menu.sel = save;
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = &mut pending;
}

/// B207: a touch page with no controller types on the phone's own keyboard: no letter grid or its buttons (B441:
/// `osk`'s mobile keyboard mode, the iPhone and Android apps' system keyboard too).
pub(super) fn touch_typing() -> bool {
    osk::mobile()
}

/// B531: a finger lands on the lobby's Chat button with the box closed: the page brings the phone's keyboard up from
/// its lift (`web::chat_arm`), so one tap opens both (the button acts on the lift, a frame too late for the keyboard).
#[cfg(target_arch = "wasm32")]
pub(super) fn chat_arm(menu: Res<Menu>, touches: Res<Touches>, hits: Res<super::pointer::Hits>, window: Query<&Window, With<bevy::window::PrimaryWindow>>) {
    if menu.screen != Screen::Lobby || crate::chat::OPEN.load(std::sync::atomic::Ordering::Relaxed) || touches.iter_just_pressed().next().is_none() {
        return;
    }
    let (Some(k), Ok(win)) = (menu.items().iter().position(|i| *i == Item::Button("Chat")), window.single()) else { return };
    if touches.iter_just_pressed().any(|t| super::pointer::touch_act(win, &hits, t.position()) == Some(Act::Row(k, OK))) {
        crate::web::chat_arm();
    }
}

/// A made-up lobby and lobby list for `HST_MENU=lobby|lobbies` shots: two seats taken, a code (for the link).
pub(super) fn sample(m: &mut Menu) {
    let pick = |char| Pick::disc(char, 0);
    let menu = std::env::var("HST_MENU").unwrap_or_default();
    // F41: the Daily challenge's page, a run under way beside a sample board
    if menu.starts_with("online-daily") {
        super::daily_challenge::sample(m);
    }
    let peers = ["k51qzi5uqu5d", "r8mxw2pa0c1e"];
    let seats = vec![Some(Seat { peer: "host".into(), pick: pick(6) }), Some(Seat { peer: peers[0].into(), pick: pick(1) }), Some(Seat { peer: peers[1].into(), pick: pick(10) }), None];
    let names = [("host", "MAYA"), (peers[0], "Sunny Day"), (peers[1], "ACE-42")].map(|(p, n)| (p.to_string(), n.to_string())).into();
    let ready = [peers[0].to_string()].into();
    // B195: ACE-42 still on the character select, the seat held
    let picking = [peers[1].to_string()].into();
    m.net.room = Some(Room { name: "MAYA".into(), doubles: true, court: 0, sets: 1, games: 4, umpire: 4, seats, names, ready, picking, ..Default::default() });
    m.net.hosting = menu != "lobby-guest";
    if menu == "lobby-guest" {
        m.net.me = peers[0].into();
    }
    // the host's settings as its lobby has them
    (m.court, m.sets, m.games, m.umpire) = (0, 1, 4, 4);
    m.net.naming = menu == "name" || menu == "relay-url";
    if m.net.naming {
        m.net.entry = "SUNNY DAY".into();
    }
    // B323: the relay URL being typed
    if menu == "relay-url" {
        (m.net.url, m.net.custom, m.net.entry) = (true, true, "https://relay.example.org".into());
    }
    if menu == "online-custom" {
        (m.net.custom, m.sel) = (true, RELAY_ROW);
    }
    // B201: ACE-42 on Kaoru's second costume, live; as 2P (Sunny Day) on the shared select, the host ready beside them
    let r = m.net.room.as_mut().unwrap();
    r.live.insert(peers[1].into(), vec![Live { char: 4, costume: 1, ready: false, r#mod: None, name: String::new(), ..Default::default() }]);
    // M95: a desktop with a pad, a browser on the keyboard, a phone on touch (an iPhone in `lobby-ios`)
    {
        use crate::device::{Device, Input, Platform};
        let phone = if menu == "lobby-ios" { Platform::Ios } else { Platform::Android };
        let devices = [("host", Platform::Desktop, Input::Controller), (peers[0], Platform::Browser, Input::Keyboard), (peers[1], phone, Input::Touch)];
        r.devices = devices.iter().map(|&(p, platform, input)| (p.to_string(), Device { platform, input })).collect();
    }
    // B216: a computer player on 4P, the host's hand on it
    if menu == "lobby-bot" {
        r.seats[3] = Some(Seat { peer: crate::net::CPU.into(), pick: Pick::disc(9, 4) });
    }
    if menu == "lobby-bot" {
        m.sel = m.items().iter().position(|it| *it == Item::Seat(3)).unwrap_or(0);
    }
    // B490: a singles lobby (no side names on the court)
    if menu == "lobby-singles" {
        let r = m.net.room.as_mut().unwrap();
        r.doubles = false;
        r.seats.truncate(2);
    }
    let r = m.net.room.as_mut().unwrap();
    // M121: the select's columns are the room's seats, as joining sets them
    m.doubles = r.doubles;
    m.net.go.get_or_insert(if m.net.hosting { Go::Host } else { Go::Code });
    if menu == "chars-online" {
        r.live.insert("host".into(), vec![Live { char: 6, costume: 0, ready: true, r#mod: None, name: String::new(), ..Default::default() }]);
        r.ready.clear();
        (m.net.hosting, m.net.me, m.net.go) = (false, peers[0].into(), Some(Go::Code));
        m.align();
    }
    // B281: the host pressed Start; Sunny Day is still choosing about a mod
    if menu == "lobby-wait" {
        let r = m.net.room.as_mut().unwrap();
        r.deciding.insert(peers[0].into());
        r.wait = 7;
    }
    // M122: Sunny Day still downloading a mod's looks
    if menu == "lobby-fetching" {
        m.net.room.as_mut().unwrap().fetching.insert(peers[0].into(), 45);
    }
    if std::env::var("HST_MENU").as_deref() == Ok("lobby-ask") {
        // 2P brought a mod this machine doesn't have: the prompt
        let w = Wire { emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, id: "x".into(), name: "Emi".into(), donor: 1, hand: 1.0, base: 1, overrides: vec![], ai_row: 1, names: vec![], parent: vec![], rest: vec![], looks: 7, dir: None };
        m.net.room.as_mut().unwrap().seats[1].as_mut().unwrap().pick.r#mod = Some(Box::new(w));
        m.net.ask = Some(7);
    }
    // B370: the lobby's shots as this machine sees it (the host's keyboard on 1P, a guest's on 2P), the pings, and
    // Sunny Day on a mod this machine doesn't have
    if menu.starts_with("lobby") && !matches!(menu.as_str(), "lobby-hosting" | "lobby-joining" | "lobby-failed") {
        let r = m.net.room.as_mut().unwrap();
        r.ping = [(peers[0].to_string(), 35), (peers[1].to_string(), 165)].into();
        // B733: the far one through a relay
        r.path = [(peers[0].to_string(), hst_base::net::PathKind::Direct), (peers[1].to_string(), hst_base::net::PathKind::Relayed)].into();
        if menu == "lobby" {
            let w = Wire { emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, id: "golf".into(), name: "Golf".into(), donor: 1, hand: 1.0, base: 1, overrides: vec![], ai_row: 1, names: vec![], parent: vec![], rest: vec![], looks: 9, dir: None };
            r.seats[1].as_mut().unwrap().pick.r#mod = Some(Box::new(w));
        }
        m.net.me = if m.net.hosting { "host".into() } else { peers[0].into() };
        m.net.go = Some(if m.net.hosting { Go::Host } else { Go::Code });
        m.seats[0] = Some(super::Dev::Keys);
        m.align();
    }
    // B523: the host carrying Sunny Day's card onto ACE-42's; asked to kick Sunny Day
    if menu == "lobby-move" {
        m.net.grab = Some(1);
        m.sel = m.items().iter().position(|it| *it == Item::Seat(2)).unwrap_or(0);
    }
    if menu == "lobby-kick" {
        m.sel = m.items().iter().position(|it| *it == Item::Seat(1)).unwrap_or(0);
        m.ask_kick(1, &mut vec![]);
    }
    // M197: ACE-42 dropped out of the match; back in the lobby the host resumes it, their seat held
    if menu == "lobby-resume" || menu == "lobby-resume-new" {
        let r = m.net.room.as_mut().unwrap();
        r.picking.clear();
        let saved = Box::new(r.clone());
        r.seats[2] = None;
        r.names.remove(peers[1]);
        r.resume = Some(crate::net::Resume { chip: "3-5 · 40-40 · MAYA to serve".into(), score: "3-5".into(), on: menu == "lobby-resume", saved });
        m.sel = m.items().iter().position(|it| *it == Item::Button("Match")).unwrap_or(0);
    }
    m.net.short = "K7QX".into();
    // B519: friends can join (but the relay samples, its code still going up)
    m.net.joinable = !matches!(menu.as_str(), "chars-relay" | "lobby-relay");
    if menu == "chars-relay" {
        let r = m.net.room.as_mut().unwrap();
        r.seats = vec![r.seats[0].clone(), None, None, None];
        (m.net.me, m.net.go, m.seats[0]) = ("host".into(), Some(Go::Host), Some(super::Dev::Keys));
        m.align();
    }
    if !m.net.naming {
        m.net.entry = "K7".into();
    }
    m.net.code = "endpointaabbccddeeffgghhiijjkkllmmnnooppqqrrssttuuvvwwxxyyzz223344556677".into();
    // M22: the third one is another build's, greyed out
    let build = |i| if i == 2 { "0.9.0 1a2b3c4".to_string() } else { crate::handshake::build().into() };
    m.net.list = (0..3).map(|i| Listing { id: format!("{i}"), name: format!("Lobby {i}"), doubles: i != 1, court: i, taken: 1 + i % 2, seats: if i != 1 { 4 } else { 2 }, time: 0, code: String::new(), build: build(i), rules: String::new() }).collect();
    // B236: the loading, empty and failed states
    match menu.as_str() {
        "lobbies-searching" | "lobbies-none" | "lobbies-failed" => m.net.list.clear(),
        "online" | "online-custom" => m.net.room = None,
        // B467: the Online card when the lobby list couldn't be read (the pkarr relay refusing this network)
        "online-unread" => {
            (m.net.room, m.net.finding) = (None, 1);
            m.net.list.clear();
            m.heard(Event::Failed("Couldn't read the lobby list: the code server (relay.pkarr.org) is refusing this network for now (too many requests, maybe from other devices on the same Wi-Fi): wait a minute and try again.".into()));
        }
        "lobby-hosting" | "lobby-joining" | "lobby-failed" => (m.net.room, m.net.short, m.net.go, m.net.pick_next) = (None, String::new(), Some(Go::Code), true),
        _ => {}
    }
    match menu.as_str() {
        "lobbies-searching" | "lobbies-more" => (m.net.finding, m.net.status) = (1, "Looking for lobbies...".into()),
        "lobby-hosting" => (m.net.go, m.net.status) = (Some(Go::Host), "Connecting...".into()),
        "lobby-joining" => (m.net.hosting, m.net.status) = (false, "Looking up K7QX...".into()),
        "lobbies-failed" | "lobby-failed" => {
            m.net.finding = (menu == "lobbies-failed") as u8;
            m.heard(Event::Failed("Couldn't reach the host (timed out).".into()));
        }
        "lobbies-none" => m.heard(Event::Found(vec![])),
        // B450: the host's court picker over the lobby; ACE-42 lacks every third court mod (left off its row)
        "lobby-courts" => {
            let ids = m.court_mod_ids();
            let r = m.net.room.as_mut().unwrap();
            for p in ["host", peers[0]] {
                r.courts.insert(p.into(), ids.clone());
            }
            r.courts.insert(peers[1].into(), ids.iter().enumerate().filter(|(i, _)| i % 3 != 2).map(|(_, x)| x.clone()).collect());
            m.pick_venue(0, &mut Vec::new());
        }
        // M120: Host pressed, the lobby still opening: its select already up, the code to come in the corner
        "chars-hosting" => {
            (m.net.room, m.net.short, m.net.go, m.net.hosting, m.net.me) = (None, String::new(), Some(Go::Host), true, "host".into());
            (m.net.pick_next, m.net.first, m.doubles) = (true, true, false);
            m.net.status = "Opening the lobby...".into();
            m.seats[0] = Some(super::Dev::Keys);
        }
        // B545: a guest's join on its way in, the host's line-up still to come
        "chars-joining" => {
            (m.net.room, m.net.short, m.net.go, m.net.hosting, m.net.me) = (None, String::new(), Some(Go::Find), false, String::new());
            (m.net.pick_next, m.net.first, m.doubles) = (true, true, false);
            m.net.status = "Joining 1ea1b5db...".into();
            m.seats[0] = Some(super::Dev::Keys);
        }
        _ => {}
    }
}

/// The mods this match's lobby downloaded (`mods_online::cache`) not kept or turned down yet, with their names; none
/// with Keep Online Downloads on Never.
// ponytail: asked about only back in the lobby; a match that ends out of it (the lobby closed) keeps them on Always only
fn fetched(menu: &Menu, iso: &str) -> Vec<(PathBuf, String)> {
    let cache = mo::cache(iso);
    let mut v: Vec<_> = menu.net.looks.values().flatten().filter(|d| menu.settings.keep_downloads != Ask::Never && d.starts_with(&cache) && !menu.net.kept.contains(*d)).filter_map(|d| Some((d.clone(), crate::mods::read_any(d).ok()?.name))).collect();
    v.sort();
    v.dedup();
    v
}

/// `fetched` copied into the installed mods (`modfs::keep`); what came of it for the lobby's status line.
fn keep_downloads(fetched: &[PathBuf]) -> Option<String> {
    let (mut kept, mut failed) = (Vec::new(), None);
    for d in fetched {
        match crate::modfs::keep(d, crate::modfs::root()) {
            Ok(m) => kept.push(m.name),
            Err(e) => failed = Some(format!("Couldn't keep a downloaded mod: {e}")),
        }
    }
    failed.or_else(|| (!kept.is_empty()).then(|| format!("Kept {} in your mods (in the menus after a reload).", kept.join(", "))))
}

/// Everyone's in: the online match (`netplay`), this machine's players on their devices; it ends back in the menu.
fn launch(menu: &Menu, room: Room, me: String, gamepads: &Query<(Entity, &Gamepad)>, args: &crate::Args, commands: &mut Commands) {
    let mut pads: Vec<_> = gamepads.iter().filter(|(_, g)| super::controls::readable(g)).map(|(e, _)| e).collect();
    pads.sort();
    // F9: a cup's match: this machine's seats in it get its controllers as an offline cup's do
    let local: Vec<_> = if room.tour || room.team != 0 { menu.cup_devices(&room, &me, &pads) } else { (0..menu.players()).filter_map(|p| menu.seats[p]).collect() };
    let devices: Vec<_> = local
        .into_iter()
        .map(|d| match d {
            super::Dev::Keys => Some(super::Seat::Keys),
            super::Dev::Pad(e) => pads.iter().position(|x| *x == e).map(super::Seat::Pad),
            super::Dev::Open => None,
        })
        .collect();
    let mut flags = crate::play::netplay::flags(&room, &me, &devices, &menu.settings.flags());
    // B371: every player's own name over them (presentation only: not part of the match's state)
    flags.extend(menu.online_name_flags(&room, &me));
    // the host's court mod as this machine has it (installed or fetched; `--court-mod-id` stays for the layout check)
    if let Some(d) = menu.room_court_dir(&room) {
        flags.extend(["--court-mod".into(), d.display().to_string()]);
    }
    // the mods by match slot (as `netplay::flags` orders the seats): the wire's gameplay, the looks this machine has
    let order: &[usize] = if room.doubles { &[0, 2, 1, 3] } else { &[0, 1] };
    let mut mm = crate::mods::MatchMod::default();
    for (k, &s) in order.iter().enumerate() {
        if let Some(w) = room.seats.get(s).and_then(|x| x.as_ref()?.pick.r#mod.as_deref()) {
            mm.set(k, mo::for_match(w, menu.net.looks.get(&w.looks).cloned().flatten().as_deref()));
        }
    }
    // F9: a cup's match: the entrants' names, and the cup kept for its result
    let mut kept = menu.clone();
    let flags = kept.cup_kept(&room, flags);
    let flags = kept.team_kept(&room, flags);
    info!("starting the online match: {}", flags.join(" "));
    resume_from_save(&room, &me);
    let base = args.clone();
    let (fetched, always) = (fetched(menu, &args.iso), menu.settings.keep_downloads == Ask::Always);
    commands.queue(move |w: &mut World| {
        let Some(net) = w.remove_resource::<Net>() else { return };
        let back = crate::mode::Mode::new(move |app| {
            app.insert_resource(base);
            // the match is over: only now are the downloads kept (or asked about), nothing is written during it
            let saved = if always { keep_downloads(&fetched.iter().map(|(d, _)| d.clone()).collect::<Vec<_>>()) } else { None };
            // B196: the match ended for a player who didn't come back: this lobby again, with whoever is still in
            if let Some((net, room, wait)) = crate::play::netplay::LOBBY.lock().unwrap().take() {
                let mut m = kept;
                (m.screen, m.sel) = (super::Screen::Lobby, 0);
                // B279: a guest ahead of its host holds as started (only Leave) until the host's `Msg::Lobby`
                (m.net.room, m.net.started, m.net.prepared, m.net.ready, m.net.sent) = (Some(room), wait, false, None, None);
                m.net.status = if wait { "Waiting for the host to leave the results..." } else { "Back in the lobby." }.into();
                if let Some(n) = saved {
                    m.net.status = n;
                }
                if always {
                    m.net.kept.extend(fetched.into_iter().map(|(d, _)| d));
                } else if !fetched.is_empty() {
                    (m.net.keep, m.sel) = (fetched, 0);
                }
                offer_saved(&m, &net);
                app.insert_resource(net).insert_resource(super::Kept(m));
            }
            crate::menu_mode(app);
        });
        let iso = w.resource::<crate::Args>().iso.clone();
        let mode = crate::play::netplay::mode(crate::match_mode(&iso, &flags, back), net, room, me);
        // B550: their costumes loaded in the background from here, as the disc characters
        let early_mods = crate::online_mod_lineup(&iso, &flags, &mm);
        let mode = if mm.0.is_empty() { mode } else { mode.and(move |app| {
            app.insert_resource(mm);
        }).early(move |w| crate::preload::mods(w, &iso, &early_mods)) };
        w.insert_resource(crate::mode::Next(Some(mode)));
    });
}

/// M197: back in the lobby after a drop, the host offers the match it saved going back (`netplay::SAVED`): Resume or
/// New match.
fn offer_saved(m: &Menu, net: &Net) {
    if !m.net.hosting {
        return;
    }
    if let Some((save, room)) = crate::play::netplay::SAVED.lock().unwrap().as_ref() {
        net.send(Cmd::Resume(Some(crate::play::netplay::offer(save, room))));
    }
}

/// M197: a match starting takes the host's saved match: a resumed one starts from it (`netplay::mode`), a new one
/// leaves it behind.
fn resume_from_save(room: &Room, me: &str) {
    if me != "host" {
        return;
    }
    let saved = crate::play::netplay::SAVED.lock().unwrap().take();
    *crate::play::netplay::RESUME.lock().unwrap() = saved.filter(|_| room.resuming()).map(|(s, _)| s);
}

/// What Copy Link did with the text.
enum Copied {
    Done,
    /// B464: a touch screen in the browser: the page's card holds it, with Copy / Share buttons of its own (iOS Safari
    /// copies only inside a tap's own event, and the game sees the tap a frame later)
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Sheet,
    Failed,
}

fn copy(clipboard: &mut bevy::clipboard::Clipboard, text: &str) -> Copied {
    #[cfg(target_arch = "wasm32")]
    if crate::web::copy_sheet(text) {
        return Copied::Sheet;
    }
    if clipboard.set_text(text.to_owned()).is_ok() { Copied::Done } else { Copied::Failed }
}

/// M126: the seat to ask back for with `c`: a Join of the code a refresh or crash left (`linked`).
fn rejoin_seat(menu: &Menu, c: &Cmd) -> Option<u8> {
    menu.net.rejoin.filter(|_| matches!(c, Cmd::Join(code, _) if *code == menu.net.paste))
}

/// An Online effect (from `Menu::step`).
/// Returns the sounds to play.
pub(super) fn apply(fx: Fx, menu: &mut Menu, commands: &mut Commands, net: Option<&Net>, clipboard: &mut bevy::clipboard::Clipboard, iso: &str) -> Vec<u8> {
    let mut out = Vec::new();
    // M197: this player's own id, which a join's hello carries
    if matches!(fx, Fx::Net(_)) {
        crate::net::player::load(iso);
    }
    match fx {
        Fx::Net(c) => match net {
            Some(n) => {
                // the name may have changed since the network started
                if matches!(c, Cmd::Host(_) | Cmd::Join(..) | Cmd::Quick(_)) {
                    n.send(Cmd::Name(menu.net.cfg.as_ref().map_or_else(String::new, |c| c.name.clone())));
                    n.send(Cmd::Courts(menu.court_mod_ids()));
                    n.send(Cmd::Seat(rejoin_seat(menu, &c)));
                }
                // M125: a mod's looks from the store when it has them
                match c {
                    Cmd::Want(h) => n.want(h, menu.net.room.as_ref().and_then(|r| looks_id(r, h)), &mo::cache(iso)),
                    c => n.send(c),
                }
            }
            None => {
                let mut cfg = menu.net.cfg.clone().unwrap_or_else(|| Online::load(iso));
                // a browser's LAN code (M2k) needs no relay: none is dialled (none would be reachable with no internet)
                if matches!(&c, Cmd::Join(code, _) if crate::net::rtc::is_offer(code)) {
                    cfg.relay = Relay::Off;
                }
                let n = Net::start(cfg);
                n.send(Cmd::Courts(menu.court_mod_ids()));
                n.send(Cmd::Seat(rejoin_seat(menu, &c)));
                n.send(c);
                commands.insert_resource(n);
            }
        },
        Fx::Off => commands.remove_resource::<Net>(),
        // desktop clipboards answer at once
        #[cfg(not(target_arch = "wasm32"))]
        Fx::Paste => menu.pasted(clipboard.fetch_text().poll_result().and_then(Result::ok), &mut out),
        // the browser: Join by Code takes what was pasted on the page (Ctrl+V) or the URL's `?code=`; else (and the LAN
        // host's Paste) the page reads the clipboard, its answer a frame or more later (B526: `Fx::Clip`; not Bevy's
        // read, which would ask the browser a second time)
        #[cfg(target_arch = "wasm32")]
        Fx::Paste => match crate::web::take_pasted().filter(|_| menu.screen == Screen::Code) {
            Some(t) => menu.pasted(Some(t), &mut out),
            None => {
                menu.net.status = "Reading the clipboard...".into();
                crate::web::read_clipboard();
            }
        },
        // B526: an answer goes to the hosting lobby (`web::paste`), anything else to Join by Code
        #[cfg(target_arch = "wasm32")]
        Fx::Clip(text, again) => {
            let text = text.filter(|t| !t.trim().is_empty());
            let answer = text.clone().is_some_and(crate::web::paste);
            if !again && !answer && menu.screen == Screen::Code {
                menu.pasted(text, &mut out);
            } else {
                menu.net.status = match (again, answer, text.is_some()) {
                    (true, ..) => "Tap Paste again to let the game read the clipboard.",
                    (_, true, _) => "Got their link: connecting...",
                    (_, _, true) => "That isn't a player's link back: copy the one they sent, then choose Paste.",
                    _ => "Copy the link they sent first, then choose Paste (on a computer, Ctrl+V on the page works too).",
                }
                .into();
                out.push(Effect::Sound(if answer { 2 } else { 1 }));
            }
        }
        Fx::Copy if long_code(&menu.net) => {
            let code = menu.net.code.clone();
            menu.net.status = match copy(clipboard, &code) {
                Copied::Done => "Long code copied: players paste it in Join by Code. It works without the relay on the same network or a direct connection.".into(),
                Copied::Sheet => "Tap Copy or Share on the code's card: players paste it in Join by Code.".into(),
                Copied::Failed => code,
            };
        }
        Fx::Copy if shared(&menu.net).is_none() => {}
        Fx::Copy if !menu.net.short.is_empty() || ticket_only(&menu.net) => {
            let link = shared(&menu.net).unwrap_or_default();
            menu.net.status = match copy(clipboard, &link) {
                Copied::Done => "Link copied: send it to a friend (it opens this lobby), or they type the code in Join by Code.".into(),
                Copied::Sheet => "Tap Copy or Share on the link's card to send it to a friend (it opens this lobby).".into(),
                Copied::Failed => link,
            };
        }
        Fx::Copy => {
            // only the browser's LAN offer or answer gets here (`shared`): the long iroh ticket is never offered (B224)
            let back = !menu.net.hosting;
            menu.net.status = match copy(clipboard, &menu.net.code) {
                Copied::Done if back => "Link copied: send it back to the host (they Paste it in their lobby).".into(),
                Copied::Done => "Link copied: send it to the other players (they open it, or Paste it in Join by Code).".into(),
                Copied::Sheet => "Tap Copy or Share on the link's card to send it.".into(),
                Copied::Failed => menu.net.code.clone(),
            };
        }
        Fx::Open(mode) => {
            menu.net.cfg.get_or_insert_with(|| Online::load(iso));
            menu.open_host(mode, &mut out);
        }
        Fx::Load => {
            menu.net.cfg.get_or_insert_with(|| Online::load(iso));
            // the Online screen's card lists the open lobbies: look for them at once
            if net.is_none() {
                menu.net.list.clear();
                menu.net.why.clear();
                menu.net.finding = crate::net::FINDS;
                return apply(Fx::Net(Cmd::Find), menu, commands, net, clipboard, iso);
            }
        }
        Fx::SaveCfg => {
            if let Some(cfg) = &menu.net.cfg {
                let path = Online::path(iso);
                if let Err(e) = crate::store::write(&path, cfg.text()) {
                    warn!("{}: {e}", path.display());
                }
            }
        }
    }
    let mut sounds = Vec::new();
    for e in out {
        match e {
            Effect::Sound(s) => sounds.push(s),
            // B526: a Paste's join (`join_code`) goes on to the network
            Effect::Online(fx) => sounds.extend(apply(fx, menu, commands, net, clipboard, iso)),
            _ => {}
        }
    }
    sounds
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B269: a computer player the host adds opens on the cell the last pick readied on (Random here).
    #[test]
    fn an_added_bot_starts_on_the_last_pick() {
        let mut m = Menu { doubles: true, last: Some(None), ..default() };
        m.edit_bot(2, Some(&Pick::disc(6, 0)), &mut vec![]);
        assert!(m.players[2].random && !m.players[2].ready);
        m.last = Some(Some(super::super::Who::Disc(4)));
        m.edit_bot(3, Some(&Pick::disc(6, 0)), &mut vec![]);
        assert_eq!((m.players[3].char(), m.players[3].random), (4, false));
    }

    #[test]
    fn back_on_the_select_goes_where_it_came_from() {
        // B393: the select joining or opening the lobby opened: Back leaves the lobby for the Online menu
        let dev = super::super::Dev::Keys;
        let (ok, back) = (Press { ok: true, ..default() }, Press { back: true, ..default() });
        let mut m = Menu { screen: Screen::Online, sel: 2, seats: [Some(dev), None, None, None], net: View { cfg: Some(Online::default()), ..default() }, ..default() };
        let room = |fx: Vec<Effect>| fx.into_iter().find_map(|e| if let Effect::Online(Fx::Net(Cmd::Host(r))) = e { Some(r) } else { None }).unwrap();
        let r = room(m.step(dev, ok));
        m.heard(Event::Room(r.clone()));
        assert_eq!(m.screen, Screen::Chars);
        let fx = m.step(dev, back);
        assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Leave))), "{fx:?}");
        assert_eq!((m.screen, m.sel, m.net.room.is_some(), m.net.hosting), (Screen::Online, 2, false, false));
        m.heard(Event::Room(r));
        assert_eq!((m.screen, m.net.room.is_some()), (Screen::Online, false), "a late line-up from the lobby left");
        // OK opens it again; seen once, the lobby is where the select goes back to
        let r = room(m.step(dev, ok));
        m.heard(Event::Room(r));
        assert_eq!(m.screen, Screen::Chars);
        m.step(dev, ok);
        assert_eq!(m.screen, Screen::Lobby);
        // B396: no Characters button, its own seat's card picks again
        m.sel = m.items().iter().position(|i| matches!(*i, Item::Seat(s) if m.mine(s))).unwrap();
        m.step(dev, ok);
        assert_eq!(m.screen, Screen::Chars);
        m.step(dev, back);
        assert_eq!(m.screen, Screen::Lobby);
    }

    #[test]
    fn online_singles_quickplays_singles() {
        // F25: Online → Singles looks for (or opens) a singles lobby, whatever the last local match was
        let dev = super::super::Dev::Keys;
        for (sel, want) in [(0, false), (1, true)] {
            let mut m = Menu { screen: Screen::Online, sel, doubles: !want, seats: [Some(dev), None, None, None], p1: Some(dev), net: View { cfg: Some(Online::default()), ..default() }, ..default() };
            let fx = m.step(dev, Press { ok: true, ..default() });
            let room = fx.iter().find_map(|e| if let Effect::Online(Fx::Net(Cmd::Quick(r))) = e { Some(r.clone()) } else { None });
            assert_eq!(room.map(|r| (r.doubles, r.seats.len())), Some((want, if want { 4 } else { 2 })), "{fx:?}");
            assert_eq!(m.doubles, want);
        }
    }

    #[test]
    fn back_unpicks_then_unseats_then_leaves() {
        // concept: from the lobby ○ undoes 1P's pick, then takes 1P off its seat, then leaves (asked with others in)
        let dev = super::super::Dev::Keys;
        let (ok, back, up) = (Press { ok: true, ..default() }, Press { back: true, ..default() }, Press { up: true, ..default() });
        let mut m = Menu { screen: Screen::Online, sel: 2, seats: [Some(dev), None, None, None], p1: Some(dev), net: View { cfg: Some(Online::default()), ..default() }, ..default() };
        let Some(Effect::Online(Fx::Net(Cmd::Host(mut r)))) = m.step(dev, ok).into_iter().find(|e| matches!(e, Effect::Online(_))) else { panic!() };
        m.heard(Event::Room(r.clone()));
        m.step(dev, ok);
        assert_eq!((m.screen, m.players[0].ready), (Screen::Lobby, true));
        m.step(dev, back);
        assert_eq!((m.screen, m.players[0].ready, m.seats[0]), (Screen::Chars, false, Some(dev)));
        m.step(dev, back);
        assert_eq!((m.screen, m.seats[0], m.lead()), (Screen::Lobby, Some(super::super::Dev::Open), Some(dev)));
        r.names.insert("g".into(), "Guest".into());
        m.heard(Event::Room(r));
        let fx = m.step(dev, back);
        assert_eq!((fx.iter().any(|e| matches!(e, Effect::Online(_))), m.net.leave.is_some(), m.sel), (false, true, 1), "asked, on Cancel");
        m.step(dev, back);
        assert_eq!((m.screen, m.net.leave), (Screen::Lobby, None));
        m.step(dev, back);
        m.step(dev, up);
        assert!(m.step(dev, ok).contains(&Effect::Online(Fx::Net(Cmd::Leave))));
        assert_eq!(m.screen, Screen::Online);
    }

    #[test]
    fn online_flow_host_and_code() {
        let mut m = Menu { net: View { cfg: Some(Online::default()), ..default() }, ..default() };
        // F53: the Clubhouse's Online list is its Name & Relay pill, with Online on its switch
        m.party_tap(2, &mut Vec::new());
        m.sel = m.main_at(super::super::home::Row::Online);
        let dev = super::super::Dev::Keys;
        let ok = Press { ok: true, ..default() };
        // B195 / B392: Online → Host → the lobby (no character yet, 1P alone) → its select → lobby. F25: Tournament is
        // Online's Host, its lobby opened on Tournament
        m.step(dev, ok);
        assert_eq!((m.screen, m.sel), (Screen::Online, 0), "Singles first");
        m.step(dev, Press { down: true, ..default() });
        m.step(dev, Press { down: true, ..default() });
        let fx = m.step(dev, ok);
        assert_eq!((m.screen, m.net.go), (Screen::Chars, Some(Go::Host)), "M120: straight to the lobby's select");
        assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Tour(true)))), "{fx:?}");
        let Some(Effect::Online(Fx::Net(Cmd::Host(r)))) = fx.into_iter().find(|e| matches!(e, Effect::Online(_))) else { panic!() };
        assert_eq!((r.doubles, r.open(), r.picking.contains("host")), (true, 3, true));
        // the host's □ cycled it back round to Singles (B792)
        let r = Room { doubles: false, seats: r.seats[..2].to_vec(), ..r };
        assert_eq!(r.open(), 1);
        // B392: on the lobby's select the host's □ swaps it (the lobby's room comes back doubles); a guest's doesn't
        m.heard(Event::Room(r.clone()));
        assert_eq!(m.screen, Screen::Chars);
        let page = Press { page: true, ..default() };
        let pad = super::super::Dev::Pad(Entity::from_raw_u32(9).unwrap());
        assert!(m.step(pad, page).is_empty(), "not 1P's device");
        assert!(m.step(dev, page).contains(&Effect::Online(Fx::Net(Cmd::Doubles(true)))));
        let r = Room { doubles: true, seats: r.seats.iter().cloned().chain([None, None]).collect(), ..r };
        assert_eq!(r.open(), 3);
        m.heard(Event::Room(r.clone()));
        assert_eq!((m.screen, m.doubles, m.players(), m.seats[0]), (Screen::Chars, true, 4, Some(dev)));
        // concept: another pad's ✕ joins the first open seat, from the lobby onto the select
        let mut join = m.clone();
        join.screen = Screen::Lobby;
        let fx = join.step(pad, ok);
        assert_eq!((join.screen, join.seats[1]), (Screen::Chars, Some(pad)), "{fx:?}");
        assert!(fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Picks(p))) if p.len() == 2)), "{fx:?}");
        let mut guest = m.clone();
        guest.net.hosting = false;
        // B522: a guest's □ is its team instead
        assert!(!guest.step(dev, page).iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Doubles(_))))), "only the host swaps");
        let mut full = m.clone();
        full.net.room.as_mut().unwrap().seats = r.seats.iter().map(|_| r.seats[0].clone()).collect();
        // B792: four seated, the host's □ goes on to Tournament as the lobby's pill does
        assert!(full.step(dev, page).contains(&Effect::Online(Fx::Net(Cmd::Tour(true)))), "four seated: on to Tournament");
        // B792: three seated (a doubles lobby, two guests in) the same, and Tournament's next is Singles
        let mut three = m.clone();
        three.net.room.as_mut().unwrap().seats = r.seats.iter().enumerate().map(|(i, s)| if i < 3 { r.seats[0].clone() } else { s.clone() }).collect();
        assert!(three.step(dev, page).contains(&Effect::Online(Fx::Net(Cmd::Tour(true)))), "three seated: on to Tournament");
        three.net.room.as_mut().unwrap().tour = true;
        // F42: Tournament's next is the Team up menu, on its Singles row: ✕ goes back to Singles
        assert!(three.step(dev, page).iter().all(|e| !matches!(e, Effect::Online(Fx::Net(_)))) && three.net.team.ask.is_some(), "Tournament: the Team up menu");
        assert!(three.step(dev, Press { ok: true, ..Default::default() }).contains(&Effect::Online(Fx::Net(Cmd::Tour(false)))), "Tournament: back to Singles");
        // B305: the court and umpire start on Random as offline; the host throws the dice once and every peer gets the
        // same resolved pair, in the lobby and again at Start
        assert_eq!((m.court, m.umpire as usize), (super::super::COURTS, super::super::UMPIRES));
        assert!(r.court < super::super::COURTS && (r.umpire as usize) < super::super::UMPIRES, "{r:?}");
        let mut start = Vec::new();
        m.clone().online_host(&mut start);
        assert!(start.contains(&Effect::Online(Fx::Net(Cmd::Venue(r.court, m.sets, m.games, r.umpire)))), "{start:?}");
        m.heard(Event::Room(r));
        assert_eq!(m.screen, Screen::Chars, "the lobby open: its character select");
        let fx = m.step(dev, ok);
        assert_eq!(m.screen, Screen::Lobby, "{fx:?}: one local player ready is everyone here");
        assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Picks(m.picks())))), "{fx:?}");
        // B449: the host's strip: court and umpire open their select (back on the cell, sent to everyone), ✕ steps
        // sets, games (wrapping) and mods on, a tap on a ‹ half back; ←→ go along it
        let r = Press { right: true, ..default() };
        let venue = |fx: &[Effect]| fx.iter().find_map(|e| if let Effect::Online(Fx::Net(Cmd::Venue(c, s, g, u))) = e { Some((*c, *s, *g, *u)) } else { None });
        (m.screen, m.net.hosting, m.court, m.sets, m.games, m.umpire) = (Screen::Lobby, true, 0, 0, 4, 1);
        m.sel = m.items().iter().position(|i| *i == Item::Set(0)).unwrap();
        m.step(dev, ok);
        assert_eq!((m.screen, m.sel, m.picking), (Screen::Confirm, 1, Some(0)), "Select Court");
        m.court = 1;
        assert_eq!(venue(&m.step(dev, ok)), Some((1, 0, 4, 1)), "kept: the court to everyone");
        assert_eq!((m.screen, m.items()[m.sel]), (Screen::Lobby, Item::Set(0)));
        m.step(dev, r);
        assert_eq!(m.items()[m.sel], Item::Set(1));
        m.step(dev, r);
        assert_eq!(venue(&m.step(dev, Press { ok: true, left: true, ..default() })), Some((1, 2, 4, 1)), "one set back: five");
        m.step(dev, r);
        assert_eq!(venue(&m.step(dev, ok)), Some((1, 2, 6, 1)));
        assert_eq!(venue(&m.step(dev, ok)), Some((1, 2, 2, 1)), "games wrap");
        m.step(dev, r);
        assert!(m.step(dev, ok).contains(&Effect::Online(Fx::Net(Cmd::Vanilla(true)))), "mods off: a vanilla lobby");
        assert_eq!(m.items()[m.sel], Item::Set(4));
        m.sel = m.items().iter().position(|i| *i == Item::Set(1)).unwrap();
        m.step(dev, ok);
        assert_eq!((m.screen, m.sel), (Screen::Confirm, 4), "Select Umpire");
        m.step(dev, Press { back: true, ..default() });
        assert_eq!((m.screen, m.items()[m.sel], m.umpire), (Screen::Lobby, Item::Set(1), 1), "put back");
        // a bad paste stays put
        let mut m = Menu { screen: Screen::Online, sel: 3, ..default() };
        let mut out = Vec::new();
        m.pasted(Some("hello".into()), &mut out);
        assert_eq!(m.screen, Screen::Online);
        m.pasted(Some(iroh::SecretKey::generate().public().to_string()), &mut out);
        assert_eq!((m.screen, m.net.go), (Screen::Chars, Some(Go::Code)), "M120: straight onto the select");
    }

    /// B519 (M120): a host's code is greyed until the relay's up (`Event::Joinable`), but already copies; relay off says
    /// offline; a guest ready before the lobby's line-up came stays on the select, its picks held (`early`).
    #[test]
    fn the_code_waits_for_the_relay() {
        let mut m = Menu { screen: Screen::Chars, ..default() };
        sample(&mut m);
        (m.net.hosting, m.net.joinable) = (true, false);
        assert_eq!(reach(&m.net), Reach::Connecting);
        assert!(shared(&m.net).is_some(), "copied before it's live");
        assert!(reach_line(&m.net).is_some_and(|(t, _)| t.contains("can't join yet")));
        m.heard(Event::Joinable);
        assert_eq!(reach(&m.net), Reach::Up);
        assert!(shared(&m.net).is_some() && reach_line(&m.net).is_none());
        let mut off = m.clone();
        off.net.joinable = false;
        off.net.cfg = Some(Online { relay: Relay::Off, ..Online::default() });
        assert_eq!(reach(&off.net), Reach::Offline);
        // a guest ready while it still joins
        let mut g = Menu { screen: Screen::Chars, ..default() };
        (g.net.go, g.net.hosting) = (Some(Go::Code), false);
        let mut out = Vec::new();
        g.online_ready(&mut out);
        assert!(g.net.early && out.is_empty() && g.screen == Screen::Chars);
        assert_eq!(reach(&g.net), Reach::Connecting);
    }

    /// B733: a seat card's ping says whether the link is direct or relayed.
    #[test]
    fn ping_line_shows_the_path() {
        use hst_base::net::PathKind;
        assert_eq!(ping_line(35, Some(PathKind::Direct)), "Direct - 35 ms");
        assert_eq!(ping_line(165, Some(PathKind::Relayed)), "Relayed - 165 ms");
        assert_eq!(ping_line(80, None), "Online - 80 ms");
    }

    #[test]
    fn join_by_typing_a_short_code() {
        let mut m = Menu { screen: Screen::Online, sel: FIND_ROW, seats: [Some(super::super::Dev::Keys), None, None, None], ..default() };
        let dev = super::super::Dev::Keys;
        let ok = Press { ok: true, ..default() };
        // F25: Join by Code is on Find a lobby's list (its row after Refresh, or □)
        m.step(dev, ok);
        assert_eq!(m.screen, Screen::Lobbies);
        m.step(dev, Press { page: true, ..default() });
        assert_eq!(m.screen, Screen::Code);
        // "k" from the keyboard ("0" isn't a code's), the rest on the popup's QWERTY keys: 7, Q, X
        m.type_char('k');
        m.type_char('0');
        // a Join with the code short sounds no and stays
        m.sel = osk::DONE;
        assert_eq!((m.step(dev, ok), m.screen), (vec![Effect::Sound(1)], Screen::Code));
        for i in [6, 10, 31] {
            m.sel = i;
            m.step(dev, ok);
        }
        assert_eq!((m.net.entry.as_str(), m.sel), ("K7QX", osk::DONE), "full: on Join");
        // B225 / B392: no singles/doubles or controllers; M120: straight onto the lobby's select
        let fx = m.step(dev, ok);
        assert_eq!((m.screen, m.net.go), (Screen::Chars, Some(Go::Code)));
        assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Join("K7QX".into(), m.picks())))), "{fx:?}");
        assert_eq!(reach(&m.net), Reach::Connecting);
        // the lobby's mode, whatever this machine had: a singles lobby's select is singles
        m.heard(Event::Room(Room { doubles: false, seats: vec![None; 2], ..Default::default() }));
        assert_eq!((m.screen, m.doubles, m.players()), (Screen::Chars, false, 2));
        // B322: the guest shows the host's short code and its link once the host's code is online
        assert_eq!(shared(&m.net), None);
        m.heard(Event::Room(Room { doubles: false, seats: vec![None; 2], short: "K7QX".into(), ..Default::default() }));
        assert_eq!((m.net.short.as_str(), shared(&m.net)), ("K7QX", Some(crate::net::link("K7QX"))));
        // B239: □ deletes one character, ○ leaves at once
        let mut m = Menu { screen: Screen::Code, net: View { entry: "AB".into(), ..default() }, ..default() };
        m.step(dev, Press { page: true, ..default() });
        assert_eq!((m.screen, m.net.entry.as_str()), (Screen::Code, "A"));
        m.step(dev, Press { back: true, ..default() });
        assert_eq!((m.screen, m.sel), (Screen::Online, FIND_ROW));
        // the popup's Paste key reads the clipboard
        let mut m = Menu { screen: Screen::Code, sel: osk::SPACE, ..default() };
        assert!(m.step(dev, ok).contains(&Effect::Online(Fx::Paste)));
        // a pasted link joins its code
        let mut out = Vec::new();
        m.pasted(Some(crate::net::link("K7QX")), &mut out);
        assert_eq!((m.screen, m.net.paste.as_str()), (Screen::Chars, "K7QX"));
        // B392: a lobby link's start: the first device to press anything joins it, no controllers screen
        let mut m = Menu { screen: Screen::Assign, doubles: true, net: View { paste: "K7QX".into(), go: Some(Go::Code), ..default() }, ..default() };
        let fx = m.step(dev, Press { down: true, ..default() });
        assert_eq!((m.screen, m.seats), (Screen::Chars, [Some(dev), None, None, None]));
        assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Join("K7QX".into(), m.picks())))), "{fx:?}");
    }

    /// Concept: a pad joining the lobby takes its open seat onto the select; the keyboard's Back still goes back
    #[test]
    fn keys_back_after_a_pad_joins() {
        let mut m = Menu { screen: Screen::Lobby, seats: [Some(super::super::Dev::Keys), None, None, None], ..default() };
        sample(&mut m);
        m.net.me = "host".into();
        m.players[0].ready = true;
        let pad = super::super::Dev::Pad(Entity::from_raw_u32(9).unwrap());
        m.step(pad, Press { ok: true, ..default() });
        assert_eq!((m.screen, m.seats[3]), (Screen::Chars, Some(pad)));
        m.step(super::super::Dev::Keys, Press { back: true, ..default() });
        assert_eq!((m.screen, m.players[0].ready, m.seats[3]), (Screen::Lobby, true, Some(pad)));
    }

    /// Concept: a pad went into the lobby as 1P; the keyboard (no seat) still backs out of it; and whoever works the
    /// online menus goes in as 1P.
    #[test]
    fn keys_back_out_of_a_pads_lobby() {
        use super::super::Dev;
        let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
        let mut m = Menu { screen: Screen::Lobby, p1: Some(pad), seats: [Some(pad), None, None, None], ..default() };
        sample(&mut m);
        m.net.me = "host".into();
        m.net.hosting = true;
        let fx = m.step(Dev::Keys, Press { back: true, ..default() });
        assert!(m.screen != Screen::Lobby || fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Leave)))), "{:?} {fx:?}", m.screen);
        let mut m = Menu { screen: Screen::Online, p1: Some(pad), seats: [Some(pad), None, None, None], ..default() };
        m.step(Dev::Keys, Press { ok: true, ..default() });
        assert_eq!((m.seats[0], m.p1), (Some(Dev::Keys), Some(Dev::Keys)));
        // the pad opened Join by Code: the keyboard types the code and its Enter joins, the pad stays 1P
        let mut m = Menu { screen: Screen::Code, p1: Some(pad), seats: [Some(pad), None, None, None], ..default() };
        "AB23".chars().for_each(|c| m.type_char(c));
        m.sel = osk::DONE;
        m.step(Dev::Keys, Press { ok: true, ..default() });
        assert_eq!((m.seats[0], m.p1, m.net.go), (Some(pad), Some(pad), Some(Go::Code)));
    }

    #[test]
    fn creating_lobby_ok_leaves() {
        // no room yet: the hidden side panel isn't there, ✕ is on Leave (not Select Court)
        let mut m = Menu { screen: Screen::Lobby, net: View { hosting: true, pick_next: true, ..default() }, ..default() };
        assert_eq!(m.items(), [Item::Button("Leave")]);
        let fx = m.step(super::super::Dev::Keys, Press { ok: true, ..default() });
        assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Leave))), "{fx:?}");
    }

    #[test]
    fn lobby_taps_hit_items() {
        let mut m = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut m);
        m.net.hosting = true;
        let at = |m: &Menu, x: f32, y: f32| match super::super::pointer::tests::act_at(m, x, y) {
            Some(Act::Row(i, _)) => Some(i),
            _ => None,
        };
        // B396 the host: every seat's card, the side panel, the invite box, the bottom bar:
        // each one's middle hits it
        let rects = m.lobby_rects();
        assert_eq!(rects.len(), m.items().len());
        assert!(m.items().len() >= 14, "{:?}", m.items());
        for (k, [x, y, w, h]) in rects.iter().enumerate() {
            assert_eq!(at(&m, x + w / 2.0, y + h / 2.0), Some(k), "{:?}", m.items()[k]);
        }
        // every item inside the 4:3 screen
        assert!(rects.iter().all(|r| r[0] >= 0.0 && r[0] + r[2] <= 640.0 && r[1] >= 0.0 && r[1] + r[3] <= 448.0), "{rects:?}");
        // a guest: their own card, then Code, Copy Link, Leave, (Chat,) Ready
        (m.net.hosting, m.net.me) = (false, "k51qzi5uqu5d".into());
        let items = m.items();
        assert_eq!((items[0], items[1], *items.last().unwrap()), (Item::Seat(1), Item::Button("Code"), Item::Button("Ready")));
        for (k, [x, y, w, h]) in m.lobby_rects().iter().enumerate() {
            assert_eq!(at(&m, x + w / 2.0, y + h / 2.0), Some(k), "{:?}", items[k]);
        }
        let [x, y, ..] = m.lobby_geo().plates[0];
        assert_eq!(at(&m, x + 20.0, y + 60.0), None, "the host's seat, to a guest");
    }

    /// M161: Start with a player still downloading holds the start (sent as Start; the host waits); held, or in the
    /// wait for a choice about a mod, Start and Ready are Cancel.
    #[test]
    fn a_held_start_is_cancelled_from_start_and_ready() {
        let (dev, ok) = (super::super::Dev::Keys, Press { ok: true, ..default() });
        let net = |fx: &[Effect]| fx.iter().rev().find_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None });
        let mut m = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut m);
        m.net.hosting = true;
        m.sel = m.items().iter().position(|x| *x == Item::Button("Start")).unwrap();
        m.net.room.as_mut().unwrap().fetching.insert("k51qzi5uqu5d".into(), 40);
        assert_eq!((m.lobby_ok(), net(&m.step(dev, ok))), (Some("Start"), Some(Cmd::Start)));
        m.net.room.as_mut().unwrap().held = true;
        assert_eq!((m.lobby_ok(), net(&m.step(dev, ok))), (Some("Cancel"), Some(Cmd::Cancel)));
        let r = m.net.room.as_mut().unwrap();
        (r.held, r.wait) = (false, 7);
        assert_eq!((m.lobby_ok(), net(&m.step(dev, ok))), (Some("Cancel"), Some(Cmd::Cancel)));
        // a guest's Ready
        m.net.room.as_mut().unwrap().wait = 0;
        (m.net.hosting, m.net.me) = (false, "k51qzi5uqu5d".into());
        m.sel = m.items().iter().position(|x| *x == Item::Button("Ready")).unwrap();
        assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Prepared(true)));
        m.net.room.as_mut().unwrap().held = true;
        assert_eq!((m.lobby_ok(), net(&m.step(dev, ok))), (Some("Cancel"), Some(Cmd::Cancel)));
    }

    #[test]
    fn lobby_start_ready_kick_and_name() {
        let dev = super::super::Dev::Keys;
        let ok = Press { ok: true, ..default() };
        let net = |fx: &[Effect]| fx.iter().find_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None });
        let to = |m: &mut Menu, it: Item| m.sel = m.items().iter().position(|x| *x == it).unwrap();
        // B396 the host: every seat, the side panel, then the buttons; Start (a countdown, ready or not), which Cancel
        // stops
        let mut m = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut m);
        m.net.hosting = true;
        let items = m.items();
        assert_eq!(items[..11], [Item::Seat(0), Item::Seat(1), Item::Seat(2), Item::Seat(3), Item::Set(0), Item::Set(1), Item::Set(2), Item::Set(3), Item::Set(4), Item::Set(5), Item::Mode]);
        assert_eq!(items[11..14], [Item::Button("Code"), Item::Button("Copy Link"), Item::Button("Public")]);
        assert_eq!(*items.last().unwrap(), Item::Button("Start"));
        // B523: a guest's card: ✕ picks it up (○ puts it back); △ asks to kick them (its hint on the card), Kick takes
        // them out
        to(&mut m, Item::Seat(1));
        assert_eq!((m.lobby_ok(), net(&m.step(dev, ok)), m.net.grab), (Some("Move"), None, Some(1)));
        assert_eq!((net(&m.step(dev, Press { back: true, ..default() })), m.net.grab, m.items()[m.sel]), (None, None, Item::Seat(1)));
        assert_eq!((net(&m.step(dev, Press { card: true, ..default() })), m.net.kick, m.sel), (None, Some((1, 1)), 1), "asked, on Cancel");
        m.step(dev, Press { up: true, ..default() });
        assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Kick("k51qzi5uqu5d".into())));
        assert_eq!((m.items()[m.sel], m.net.kick), (Item::Seat(1), None));
        to(&mut m, Item::Button("Start"));
        let fx = m.step(dev, ok);
        assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Start))), "ACE-42 isn't ready: B215 starts the countdown anyway");
        // the open seat goes to a computer player on Random, on a character nobody has
        let Some(Cmd::Bot(3, Some(p))) = net(&fx) else { panic!("{fx:?}") };
        assert!(p.random && ![(6, 0), (1, 0)].contains(&(p.char, p.costume)), "{p:?}");
        m.net.room.as_mut().unwrap().seats[3] = None;
        m.net.room.as_mut().unwrap().count = 4;
        assert_eq!((m.lobby_ok(), net(&m.step(dev, ok))), (Some("Cancel"), Some(Cmd::Cancel)));
        m.net.room.as_mut().unwrap().count = 0;
        // the host's own card: OK picks again; L1 / R1 the costume and Select the hand, sent to everyone
        to(&mut m, Item::Seat(0));
        assert_eq!(m.lobby_ok(), Some("Change Character"));
        let picks = |fx: &[Effect]| fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Picks(_)))));
        let c = m.players[0].costume;
        assert!(picks(&m.step(dev, Press { next: true, ..default() })));
        assert_ne!(m.players[0].costume, c);
        let swap = m.players[0].swap;
        assert!(picks(&m.step(dev, Press { hand: true, ..default() })));
        assert_ne!(m.players[0].swap, swap);
        m.step(dev, ok);
        assert_eq!(m.screen, Screen::Chars);
        m.screen = Screen::Lobby;
        // B213: Public / Private, remembered for the next Host
        to(&mut m, Item::Button("Public"));
        assert_eq!(m.lobby_ok(), Some("Make Private"));
        let fx = m.step(dev, ok);
        assert_eq!(net(&fx), Some(Cmd::Private(true)));
        assert!(fx.contains(&Effect::Online(Fx::SaveCfg)) && m.net.cfg.as_ref().is_some_and(|c| c.private));
        assert!(m.room().private);
        // a guest: Ready toggles; Leave leaves
        let mut m = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut m);
        (m.net.hosting, m.net.me) = (false, "k51qzi5uqu5d".into());
        to(&mut m, Item::Button("Ready"));
        assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Prepared(true)));
        assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Prepared(false)));
        // B215: a countdown running: Ready is Cancel
        m.net.room.as_mut().unwrap().count = 3;
        assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Cancel));
        m.net.room.as_mut().unwrap().count = 0;
        // their own card: unready (it was), back to the select
        m.net.prepared = true;
        to(&mut m, Item::Seat(1));
        assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Prepared(false)));
        assert_eq!(m.screen, Screen::Chars);
        m.screen = Screen::Lobby;
        // no Leave button: Back leaves, asked first with others in
        assert_eq!(net(&m.step(dev, Press { back: true, ..default() })), None);
        m.step(dev, Press { up: true, ..default() });
        assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Leave));
        assert_eq!((m.screen, m.net.room.is_none()), (Screen::Online, true));
        // taken out: only Leave is left
        let mut m = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut m);
        m.net.hosting = false;
        m.heard(Event::Failed("the host took you out of the lobby".into()));
        assert_eq!(m.items(), vec![Item::Button("Leave")]);
        // Name: typed, saved to online.txt's name
        let mut m = Menu { screen: Screen::Online, sel: NAME_ROW, net: View { cfg: Some(Online::default()), ..default() }, ..default() };
        m.step(dev, ok);
        assert_eq!((m.screen, m.net.naming, m.net.entry.as_str()), (Screen::Code, true, "PLAYER"));
        m.net.entry.clear();
        "Sunny Day~".chars().for_each(|c| m.type_char(c));
        // B441: the popup's keys type capitals: ✕ on its "a", Space; ○ leaves the name as it was
        m.sel = 20;
        m.step(dev, ok);
        m.sel = osk::SPACE;
        m.step(dev, ok);
        assert_eq!(m.net.entry, "Sunny DayA ");
        let back = m.step(dev, Press { back: true, ..default() });
        assert_eq!((m.screen, m.sel, m.net.naming, m.net.cfg.as_ref().unwrap().name.as_str(), back), (Screen::Online, NAME_ROW, false, "Player", vec![Effect::Sound(1)]));
        m.step(dev, ok);
        m.net.entry = "Sunny Day".into();
        // a blank name isn't saved; Save keeps one that isn't
        let keep = std::mem::replace(&mut m.net.entry, " ".into());
        m.sel = osk::DONE;
        assert_eq!((m.step(dev, ok), m.screen), (vec![Effect::Sound(1)], Screen::Code));
        m.net.entry = keep;
        let fx = m.step(dev, ok);
        assert!(fx.contains(&Effect::Online(Fx::SaveCfg)), "{fx:?}");
        assert_eq!((m.screen, m.sel, m.net.cfg.unwrap().name.as_str()), (Screen::Online, NAME_ROW, "Sunny Day"));
    }

    /// B323: Relay cycles n0, Off, then Custom... (no URL yet); OK there types one, Save keeps a URL that parses (the
    /// network restarts on it: Host and Join start from this `cfg`) and Own then sits before Custom... in the cycle;
    /// Back from typing goes on to n0.
    #[test]
    fn relay_custom_url() {
        let (dev, ok) = (super::super::Dev::Keys, Press { ok: true, ..default() });
        let mut m = Menu { screen: Screen::Online, sel: RELAY_ROW, net: View { cfg: Some(Online::default()), ..default() }, ..default() };
        let relay = |m: &Menu| m.net.cfg.as_ref().unwrap().relay.clone();
        assert!(m.step(dev, ok).contains(&Effect::Online(Fx::Off)));
        assert_eq!(relay(&m), Relay::Off);
        let fx = m.step(dev, ok);
        assert!(m.net.custom && relay(&m) == Relay::Off && !fx.contains(&Effect::Online(Fx::Off)), "Custom... changes nothing yet");
        // moving off the row: the relay it's on again
        m.step(dev, Press { up: true, ..default() });
        assert!(!m.net.custom);
        m.sel = RELAY_ROW;
        m.step(dev, ok);
        m.step(dev, ok);
        assert_eq!((m.screen, m.net.url, m.net.entry.as_str(), m.keys().len()), (Screen::Code, true, "https://", URL_KEYS.len()));
        // a bad one isn't saved
        m.net.entry = "relay.example.org".into();
        m.sel = URL_KEYS.len() + 2;
        assert!(!m.step(dev, ok).contains(&Effect::Online(Fx::SaveCfg)) && m.screen == Screen::Code && !m.net.status.is_empty());
        m.net.entry.clear();
        m.pasted(Some(" https://Relay.Example.org:8443 \n".into()), &mut vec![]);
        assert_eq!((m.net.entry.as_str(), m.sel), ("https://Relay.Example.org:8443", URL_KEYS.len() + 2));
        let fx = m.step(dev, ok);
        assert!(fx.contains(&Effect::Online(Fx::SaveCfg)) && fx.contains(&Effect::Online(Fx::Off)), "{fx:?}");
        let url = "https://relay.example.org:8443/";
        assert_eq!((m.screen, m.sel, m.net.url, m.net.custom, relay(&m)), (Screen::Online, RELAY_ROW, false, false, Relay::Own(url.into())));
        let cfg = m.net.cfg.clone().unwrap();
        assert_eq!((Online::parse(&cfg.text()), relay_name(&cfg).as_str()), (cfg.clone(), "relay.example.org:"));
        // own, Custom...: typing again starts from the saved URL; Back goes on to n0, then Off, own again
        m.step(dev, ok);
        assert!(m.net.custom);
        m.step(dev, ok);
        assert_eq!(m.net.entry, url);
        let fx = m.step(dev, Press { back: true, ..default() });
        assert!(fx.contains(&Effect::Online(Fx::SaveCfg)) && fx.contains(&Effect::Online(Fx::Off)), "{fx:?}");
        assert_eq!((m.screen, m.sel, m.net.custom, relay(&m), m.net.cfg.as_ref().unwrap().relay_url.as_str()), (Screen::Online, RELAY_ROW, false, Relay::N0, url));
        for want in [Relay::Off, Relay::Own(url.into())] {
            m.step(dev, ok);
            assert_eq!(relay(&m), want);
        }
        // the name's entry is untouched by it
        let mut m = Menu { screen: Screen::Online, sel: NAME_ROW, net: View { cfg: Some(Online::default()), ..default() }, ..default() };
        m.step(dev, ok);
        assert_eq!((m.net.url, m.net.naming), (false, true));
    }

    /// A computer player on Random draws this machine's custom characters too, but not in a vanilla lobby.
    #[test]
    fn bot_random_draws_mods() {
        let w = Wire { emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, id: "emi".into(), name: "Emi".into(), donor: 4, hand: 1.0, base: 4, overrides: vec![], ai_row: 4, names: vec![], parent: vec![], rest: vec![], looks: 7, dir: None };
        let mut m = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut m);
        // this machine's own (installed) mod: no skeleton carried over the wire
        m.mods = vec![crate::mods::Mod { skeleton: None, costumes: vec!["model/c00.glb".into()], ..crate::mods_online::for_match(&w, None) }];
        let modded = |m: &Menu| (0..2_000u64).any(|s| matches!(m.bot_draw(3, s.wrapping_mul(0x9e37_79b9_7f4a_7c15)), Some((super::super::Who::Mod(0), _))));
        assert!(modded(&m));
        m.net.room.as_mut().unwrap().vanilla = true;
        assert!(!modded(&m));
    }

    /// B520: mods off: this machine's own player on a custom character (the host's too) goes to its donor as the room's
    /// seat did, hand kept; one still choosing on the select isn't moved; Random draws only disc characters and
    /// costumes; a Random court is drawn again from the disc's.
    #[test]
    fn mods_off_puts_own_mods_on_their_donors() {
        let w = Wire { emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, id: "emi".into(), name: "Emi".into(), donor: 4, hand: 1.0, base: 4, overrides: vec![], ai_row: 4, names: vec![], parent: vec![], rest: vec![], looks: 7, dir: None };
        let mut m = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut m);
        (m.net.hosting, m.net.me, m.net.go, m.seats[0]) = (true, "host".into(), Some(Go::Host), Some(super::super::Dev::Keys));
        m.mods = vec![crate::mods::Mod { skeleton: None, costumes: vec!["model/c00.glb".into()], ..crate::mods_online::for_match(&w, None) }];
        m.align();
        m.put(0, Some(super::super::Who::Mod(0)));
        (m.players[0].ready, m.players[0].swap) = (true, true);
        let drawn = |m: &Menu| (0..2_000u64).map(|s| m.draw(0, s.wrapping_mul(0x9e37_79b9_7f4a_7c15))).collect::<Vec<_>>();
        assert!(drawn(&m).iter().any(|d| matches!(d, Some((super::super::Who::Mod(0), _)))));
        let r = m.net.room.as_mut().unwrap();
        r.vanilla = true;
        r.seats[0].as_mut().unwrap().pick = Pick { swap: true, ..Pick::disc(4, 0) };
        // still choosing on the select: left on it
        let mut chars = m.clone();
        (chars.screen, chars.players[0].ready) = (Screen::Chars, false);
        chars.align();
        assert_eq!(chars.who(0), super::super::Who::Mod(0));
        m.align();
        assert_eq!((m.who(0), m.players[0].costume, m.players[0].swap, m.players[0].ready), (super::super::Who::Disc(4), 0, true, true));
        assert_eq!(m.vanilla_repick(), None, "the room has it already");
        assert!(drawn(&m).iter().all(|d| matches!(d, Some((super::super::Who::Disc(_), c)) if *c < super::super::COSTUMES)));
        // a custom character readied after (the host refused it, the seat kept the pick before): on its donor, sent again
        m.net.room.as_mut().unwrap().seats[0].as_mut().unwrap().pick.char = 9;
        m.put(0, Some(super::super::Who::Mod(0)));
        m.players[0].ready = true;
        m.align();
        assert_eq!(m.vanilla_repick().map(|p| p[0].char), Some(4));
        // the host's mods pill on a Random court: the court drawn again
        m.court = super::super::COURTS;
        m.net.room.as_mut().unwrap().vanilla = false;
        let mut out = Vec::new();
        m.change_setting(4, 1, &mut out);
        assert!(out.contains(&Effect::Online(Fx::Net(Cmd::Vanilla(true)))) && out.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Venue(c, ..))) if *c < super::super::COURTS)), "{out:?}");
        assert_eq!(out.iter().filter(|e| matches!(e, Effect::Sound(_))).count(), 1);
    }

    /// B234: a mod pick is named by the mod, not its donor, on the peer that has it and on one that doesn't (the
    /// name rides along with the live place and the seat's pick).
    #[test]
    fn mod_name_not_donor() {
        let w = Wire { emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, id: "emi".into(), name: "Emi".into(), donor: 4, hand: 1.0, base: 4, overrides: vec![], ai_row: 4, names: vec![], parent: vec![], rest: vec![], looks: 7, dir: None };
        // the guest with the mod, on it: its live place carries the name
        let mut a = Menu { screen: Screen::Chars, ..default() };
        a.mods = vec![crate::mods_online::for_match(&w, None)];
        a.seats[0] = Some(super::super::Dev::Keys);
        (a.players[0].modded, a.players[0].pick) = (true, 0);
        let live = a.lives();
        assert_eq!((live[0].char, live[0].r#mod.as_deref(), live[0].name.as_str()), (4, Some("emi"), "Emi"));
        // the host without it: still choosing, then ready with the mod's pick in the seat
        let mut b = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut b);
        (b.net.me, b.net.go) = ("host".into(), Some(Go::Code));
        let r = b.net.room.as_mut().unwrap();
        r.live.insert("k51qzi5uqu5d".into(), live);
        assert_eq!(b.remote_mod_name(1), Some("Emi"));
        let r = b.net.room.as_mut().unwrap();
        r.live.clear();
        r.seats[1].as_mut().unwrap().pick = Pick { r#mod: Some(Box::new(w.clone())), ..Pick::disc(4, 0) };
        assert_eq!((b.remote_mod_name(1), b.remote_mod_name(2)), (Some("Emi"), None), "a disc pick keeps the sheet's name");
        // with the mod installed the select draws it as this machine's own (its name from its pack)
        b.mods = vec![crate::mods_online::for_match(&w, None)];
        assert_eq!(b.remote_mod_name(1), None);
        b.seats[0] = Some(super::super::Dev::Keys);
        b.align();
        assert_eq!(b.pick(1), (super::super::Who::Mod(0), 0));
    }

    /// The mod prompt up on the lobby with the cursor left far down by another screen (15 of its 4 rows): its first
    /// row, not a panic.
    #[test]
    fn mod_prompt_with_a_stale_cursor() {
        let mut b = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut b);
        (b.net.ask, b.sel) = (Some(7), 15);
        let out = b.step(super::super::Dev::Keys, OK);
        assert!(out.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Want(7))))), "{out:?}");
    }

    /// B484: the other side's mod is settled while this side still picks: asked about over the select (its cursors
    /// kept), answered there (○: a stand-in this time), fetched at once with "always" on the confirm; the seat's note
    /// says which.
    #[test]
    fn remote_mod_asked_on_the_select() {
        use super::super::Dev;
        let w = Wire { emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, id: "emi".into(), name: "Emi".into(), donor: 4, hand: 1.0, base: 4, overrides: vec![], ai_row: 4, names: vec![], parent: vec![], rest: vec![], looks: 7, dir: None };
        let iso = "/nonexistent-b484/hst.iso";
        let (net, mut rx) = Net::wired();
        let mut b = Menu { screen: Screen::Chars, ..default() };
        sample(&mut b);
        (b.net.me, b.net.go, b.settings.online_mods) = ("host".into(), Some(Go::Code), Ask::Each);
        b.seats[0] = Some(Dev::Keys);
        let r = b.net.room.as_mut().unwrap();
        r.live.clear();
        r.seats[1].as_mut().unwrap().pick = Pick { r#mod: Some(Box::new(w.clone())), ..Pick::disc(4, 0) };
        assert_eq!(b.remote_mod_note(1).as_deref(), Some("You don't have this mod: you'll be asked"));
        b.sel = 3;
        b.settle(iso, &net);
        assert_eq!((b.net.ask, b.sel, b.mod_asking()), (Some(7), 3, true), "asked on the select, its cursor left alone");
        assert_eq!(b.remote_mod_note(1).as_deref(), Some("You don't have this mod: download it?"));
        let cursor = b.players[0].cursor;
        b.step(Dev::Keys, Press { down: true, ..default() });
        assert_eq!((b.net.ask_row, b.players[0].cursor), (1, cursor), "the prompt takes the press, not the grid");
        let out = b.step(Dev::Keys, OK);
        assert!(out.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Want(7))))), "{out:?}");
        assert_eq!((b.net.ask, b.net.wanted.contains(&7), b.settings.online_mods, b.mod_asking()), (None, true, Ask::Each, false));
        assert_eq!(b.remote_mod_note(1).as_deref(), Some("Downloading this mod..."));
        // B537: how far, as its bytes come; another mod's (not wanted here) changes nothing
        b.download_progress(7, 0, 200);
        assert_eq!(b.remote_mod_note(1).as_deref(), Some("Downloading this mod: 0%"));
        b.download_progress(7, 101, 200);
        b.download_progress(8, 200, 200);
        assert_eq!(b.remote_mod_note(1).as_deref(), Some("Downloading this mod: 50%"));
        assert!(!b.net.progress.contains_key(&8));
        // M122: and to the lobby, in 5 % steps over all of them (one not started yet counts as none in)
        assert_eq!(b.fetching(), Some(50));
        b.net.wanted.insert(9);
        assert_eq!(b.fetching(), Some(25));
        b.net.wanted.remove(&9);
        // every player sees who is still downloading and how far, on its card and in the chat box and Start
        let r = b.net.room.as_mut().unwrap();
        let peer = r.seats[1].as_ref().unwrap().peer.clone();
        r.fetching.insert(peer.clone(), 45);
        r.fetching.insert("host".into(), 50);
        let who = format!("you (50%), {} (45%)", name_of(r, &peer));
        assert_eq!(downloading(&b, b.net.room.as_ref().unwrap()).as_deref(), Some(who.as_str()));
        assert_eq!(status_line(&b), Some(format!("Still downloading a mod: {who}.")));
        b.net.room.as_mut().unwrap().fetching.clear();
        b.got_pack(iso, 7, b"not a pack");
        assert_eq!((b.net.progress.get(&7), b.remote_mod_note(1).as_deref()), (None, Some(STAND_IN)), "refused");
        b.net.looks.clear();
        b.net.wanted.insert(7);
        // asked again (its looks never came): ○ plays it as a stand-in
        b.net.wanted.clear();
        b.settle(iso, &net);
        assert!(b.mod_asking());
        b.step(Dev::Keys, Press { back: true, ..default() });
        assert_eq!((b.screen, b.net.ask, b.net.looks.get(&7)), (Screen::Chars, None, Some(&None)), "○ answers, it doesn't leave the select");
        assert_eq!(b.remote_mod_note(1).as_deref(), Some(STAND_IN));
        // "always": fetched with no prompt, on the confirm too
        while rx.try_recv().is_ok() {}
        (b.screen, b.settings.online_mods) = (Screen::Confirm, Ask::Always);
        b.net.looks.clear();
        b.settle(iso, &net);
        assert_eq!((b.net.ask, b.net.wanted.contains(&7)), (None, true));
        assert_eq!(rx.try_recv().ok(), Some(Cmd::Want(7)));
    }

    /// The host's court mod this guest doesn't have: fetched as a pick's looks ("always"), the guest not ready until
    /// it's here, then the match draws the fetched copy (`--court-mod`).
    #[test]
    fn a_missing_court_mod_is_fetched_from_the_host() {
        let tmp = std::env::temp_dir().join(format!("hst-court-fetch-{}", std::process::id()));
        let host = tmp.join("host/gag_c07");
        std::fs::create_dir_all(&host).unwrap();
        let json = br#"{"asset":{"version":"2.0"}}"#;
        let glb = [&b"glTF"[..], &2u32.to_le_bytes(), &(20 + json.len() as u32).to_le_bytes(), &(json.len() as u32).to_le_bytes(), b"JSON", json].concat();
        std::fs::write(host.join("court.glb"), glb).unwrap();
        std::fs::write(host.join("mod.json"), r#"{"standard": 1, "kind": "court", "id": "gag_c07", "name": "Wonderland", "layout": 6}"#).unwrap();
        let wire = mo::CourtWire::of(&crate::mods_court::read(&host).unwrap());
        let pack = mo::pack(&host).unwrap();
        assert_eq!(wire.looks, mo::hash(&pack));
        let iso = tmp.join("guest/hst.iso").display().to_string();
        let (net, mut rx) = Net::wired();
        let mut b = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut b);
        (b.net.me, b.net.go, b.net.hosting, b.settings.online_mods) = ("g".into(), Some(Go::Code), false, Ask::Always);
        let r = b.net.room.as_mut().unwrap();
        r.seats.iter_mut().flatten().for_each(|s| s.pick.r#mod = None);
        r.court_mod = Some(mo::CourtWire { dir: None, ..wire.clone() });
        b.settle(&iso, &net);
        let sent: Vec<Cmd> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
        assert!(sent.contains(&Cmd::Want(wire.looks)) && !sent.iter().any(|c| matches!(c, Cmd::Ready(_))), "{sent:?}");
        assert!(b.undecided() || b.net.wanted.contains(&wire.looks));
        b.got_pack(&iso, wire.looks, &pack);
        let dir = b.room_court_dir(b.net.room.as_ref().unwrap()).expect("fetched");
        assert!(dir.starts_with(mo::cache(&iso)));
        b.settle(&iso, &net);
        assert!(std::iter::from_fn(|| rx.try_recv().ok()).any(|c| matches!(c, Cmd::Ready(_))), "ready once it's here");
        // after the match: asked whether to keep it; "Not this time" isn't asked again this session, Never not at all
        b.net.keep = fetched(&b, &iso);
        assert_eq!(b.net.keep, [(dir.clone(), "Wonderland".to_string())]);
        assert!(b.lobby_asking());
        b.answer_keep(NOT_NOW, &mut Vec::new());
        assert!(!b.lobby_asking() && b.net.kept.contains(&dir) && fetched(&b, &iso).is_empty() && b.settings.keep_downloads == Ask::Each);
        b.net.kept.clear();
        b.settings.keep_downloads = Ask::Never;
        assert!(fetched(&b, &iso).is_empty());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// B285: a mod pick shows as the mod for its owner (its pick carries it, its looks are its own folder) and, in the
    /// lobby and the select, for a peer that downloaded it (kept after the roster, off the grid); a stand-in otherwise.
    #[test]
    fn own_and_downloaded_mods_show_as_themselves() {
        let dir = &hst_data::fixture::path("fixtures/mods/test_pc00");
        if !dir.is_dir() {
            return hst_data::fixture::skip("no fixtures/mods/test_pc00");
        }
        let m = crate::mods::read(dir).unwrap();
        let tmp = std::env::temp_dir().join(format!("hst-b285-{}", std::process::id()));
        // the owner: the pick carries the mod, and its looks are found in the roster
        let mut a = Menu { screen: Screen::Chars, mods: vec![m.clone()], ..default() };
        a.seats[0] = Some(super::super::Dev::Keys);
        (a.players[0].modded, a.players[0].pick) = (true, 0);
        let w = *a.wire(0).r#mod.expect("the owner's pick carries its mod");
        assert_eq!(mo::find(&w, 0, &a.mods, &tmp), Some(m.dir.clone()));
        // a guest that downloaded it: drawn as the mod in its seat, not on its own roster
        let got = mo::unpack(&mo::pack(dir).unwrap(), w.looks, &tmp).unwrap();
        let mut b = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut b);
        (b.net.me, b.net.go) = ("host".into(), Some(Go::Code));
        let r = b.net.room.as_mut().unwrap();
        r.live.clear();
        r.picking.clear();
        r.seats[1].as_mut().unwrap().pick = Pick { r#mod: Some(Box::new(w.clone())), ..Pick::disc(w.donor, 0) };
        let mut text = super::super::Text { msg: Vec::new(), glyphs: default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
        b.borrow(&mut text);
        assert!(b.mods.is_empty(), "no looks yet: the donor stands in");
        b.net.looks.insert(w.looks, Some(got.dir));
        b.borrow(&mut text);
        assert_eq!((b.mods.len(), text.mods.len(), b.own_mods(), b.mods[0].id.as_str()), (1, 1, 0, w.id.as_str()));
        assert!(!b.roster().contains(&Some(super::super::Who::Mod(0))));
        // back in the lobby after the match: the menu's text is new, the borrowed mod's is put back
        text.mods.clear();
        b.borrow(&mut text);
        assert_eq!(text.mods.len(), 1);
        b.seats[0] = Some(super::super::Dev::Keys);
        b.align();
        assert_eq!((b.pick(1), b.remote_mod_name(1)), ((super::super::Who::Mod(0), 0), None));
        // gone with the lobby
        b.net.room = None;
        b.borrow(&mut text);
        assert!(b.mods.is_empty() && text.mods.is_empty());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// B641: the host's countdown runs out while a guest is still on the select on a custom character: its seat held
    /// the pick it joined with (Ashley, the grid's first), so the match played that, and with no mod in the line-up
    /// nobody was asked about its looks. Its picks now go in as it stands once the countdown is on, the mod's wire with
    /// them (read in first), and again when it moves on.
    #[test]
    fn a_countdown_takes_the_select_as_it_stands() {
        let src = &hst_data::fixture::path("fixtures/mods/getagrip_pc00_emi");
        if !src.is_dir() {
            return hst_data::fixture::skip("no fixtures/mods/getagrip_pc00_emi");
        }
        fn copy(from: &std::path::Path, to: &std::path::Path) {
            std::fs::create_dir_all(to).unwrap();
            for e in std::fs::read_dir(from).unwrap().flatten() {
                let p = std::fs::canonicalize(e.path()).unwrap();
                if p.is_dir() {
                    copy(&p, &to.join(e.file_name()));
                } else {
                    std::fs::copy(&p, to.join(e.file_name())).unwrap();
                }
            }
        }
        let tmp = std::env::temp_dir().join(format!("hst-b641-{}", std::process::id()));
        let dir = tmp.join("mods/getagrip_pc00_emi");
        copy(src, &dir);
        let m = crate::mods::read(&dir).unwrap();
        let (net, mut rx) = Net::wired();
        let mut g = Menu { screen: Screen::Chars, mods: vec![m.clone()], ..default() };
        sample(&mut g);
        (g.net.me, g.net.go, g.net.hosting) = ("r8mxw2pa0c1e".into(), Some(Go::Code), false);
        g.seats[0] = Some(super::super::Dev::Keys);
        // the seat holds what it joined with; the player is on the mod, not ready
        g.net.room.as_mut().unwrap().seats[2].as_mut().unwrap().pick = Pick::disc(0, 0);
        (g.players[0].modded, g.players[0].pick) = (true, 0);
        g.rush_picks(&net);
        assert!(rx.try_recv().is_err(), "no countdown: still choosing");
        g.net.room.as_mut().unwrap().count = 4;
        // a costume still in the browser's storage: read in first
        crate::modfs::add_lazy(&dir.join(&m.costumes[0]), 1);
        g.rush_picks(&net);
        assert!(rx.try_recv().is_err(), "still being read in");
        crate::modfs::loaded(&dir.display().to_string());
        g.rush_picks(&net);
        let Ok(Cmd::Picks(p)) = rx.try_recv() else { panic!("the countdown takes the select as it stands") };
        assert_eq!((p.len(), p[0].char, p[0].r#mod.as_ref().map(|w| w.id.as_str())), (1, m.donor, Some(m.id.as_str())));
        g.rush_picks(&net);
        assert!(rx.try_recv().is_err(), "once for the same picks");
        // moved on to a disc character before the start: that goes in instead
        (g.players[0].modded, g.players[0].cursor) = (false, super::super::GRID.iter().position(|c| c.0 == 4).unwrap());
        g.rush_picks(&net);
        let Ok(Cmd::Picks(p)) = rx.try_recv() else { panic!("sent again") };
        assert_eq!((p[0].char, p[0].r#mod.is_none()), (4, true));
        // ready (into the lobby) or no countdown: nothing more from here
        g.players[0].ready = true;
        (g.players[0].modded, g.players[0].pick) = (true, 0);
        g.rush_picks(&net);
        assert!(rx.try_recv().is_err());
        // on the Random card (where a guest's select opens, its join pick the grid's first): drawn once, sent as drawn
        g.net.room.as_mut().unwrap().count = 0;
        g.rush_picks(&net);
        g.players[0] = super::super::Player { random: true, ..default() };
        g.net.room.as_mut().unwrap().count = 3;
        g.rush_picks(&net);
        let Ok(Cmd::Picks(p)) = rx.try_recv() else { panic!("the Random card drawn") };
        assert!(p[0].random && g.players[0].random, "still the ? card");
        let drawn = g.pick(0);
        g.rush_picks(&net);
        assert_eq!((g.pick(0), rx.try_recv().is_err()), (drawn, true), "drawn once");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// B530: the browser reads a mod's files in only when asked, so a pick readied before then went out as the bare
    /// donor (every peer, the owner too, played the plain donor, and nobody was asked). Once read in it goes out again
    /// with the mod, and the owner's own pick draws its own folder without being asked.
    #[test]
    fn a_mod_pick_goes_out_again_once_read_in() {
        fn copy(from: &std::path::Path, to: &std::path::Path) {
            std::fs::create_dir_all(to).unwrap();
            for e in std::fs::read_dir(from).unwrap().flatten() {
                let p = std::fs::canonicalize(e.path()).unwrap();
                if p.is_dir() {
                    copy(&p, &to.join(e.file_name()));
                } else {
                    std::fs::copy(&p, to.join(e.file_name())).unwrap();
                }
            }
        }
        let src = &hst_data::fixture::path("fixtures/mods/getagrip_pc00_emi");
        if !src.is_dir() {
            return hst_data::fixture::skip("no fixtures/mods/getagrip_pc00_emi");
        }
        let tmp = std::env::temp_dir().join(format!("hst-b530-{}", std::process::id()));
        let dir = tmp.join("mods/getagrip_pc00_emi");
        copy(src, &dir);
        let m = crate::mods::read(&dir).unwrap();
        // a costume still in the browser's storage
        crate::modfs::add_lazy(&dir.join(&m.costumes[0]), 1);
        let (net, mut rx) = Net::wired();
        let mut a = Menu { screen: Screen::Lobby, mods: vec![m.clone()], ..default() };
        sample(&mut a);
        (a.net.me, a.net.go, a.settings.online_mods) = ("host".into(), Some(Go::Code), Ask::Each);
        a.seats[0] = Some(super::super::Dev::Keys);
        (a.players[0].modded, a.players[0].pick) = (true, 0);
        let p = a.picks();
        assert_eq!((p.len(), p[0].char, p[0].r#mod.is_none()), (1, m.donor, true), "not read in: the donor alone");
        a.net.room.as_mut().unwrap().seats[0].as_mut().unwrap().pick = p[0].clone();
        a.mod_picks_out(&net);
        assert!(rx.try_recv().is_err(), "still being read in");
        crate::modfs::loaded(&dir.display().to_string());
        a.mod_picks_out(&net);
        let Ok(Cmd::Picks(p)) = rx.try_recv() else { panic!("sent again once read in") };
        let w = p[0].r#mod.clone().expect("with its mod now");
        assert_eq!((w.id.as_str(), w.looks), (m.id.as_str(), mo::hash(&mo::pack(&dir).unwrap())));
        a.mod_picks_out(&net);
        assert!(rx.try_recv().is_err(), "once per line-up");
        // the host seats it: the owner draws its own folder (even with a looks hash it no longer packs to), unasked
        let r = a.net.room.as_mut().unwrap();
        r.seats[0].as_mut().unwrap().pick = Pick { r#mod: Some(Box::new(Wire { dir: None, looks: w.looks ^ 1, ..*w })), ..p[0].clone() };
        r.ver += 1;
        a.settle("/nonexistent-b530/hst.iso", &net);
        assert_eq!((a.net.ask, a.net.looks.get(&(w.looks ^ 1))), (None, Some(&Some(dir.clone()))));
        assert!(std::iter::from_fn(|| rx.try_recv().ok()).any(|c| matches!(c, Cmd::Ready(_))), "settled: ready");
        a.mod_picks_out(&net);
        assert!(rx.try_recv().is_err(), "the seat has it: nothing to send");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Every lobby item reachable with ↑↓←→ from every other, whatever the seats hold (host and guest).
    #[test]
    fn arrows_reach_every_lobby_item() {
        let dev = super::super::Dev::Keys;
        let cpu = || Some(Seat { peer: crate::net::CPU.into(), pick: Pick::disc(9, 4) });
        let guest = || Some(Seat { peer: "k51qzi5uqu5d".into(), pick: Pick::disc(1, 0) });
        let host = || Some(Seat { peer: "host".into(), pick: Pick::disc(6, 0) });
        for doubles in [false, true] {
            for mask in 0..if doubles { 27 } else { 3 } {
                for hosting in [true, false] {
                    let mut m = Menu { screen: Screen::Lobby, ..default() };
                    sample(&mut m);
                    (m.net.me, m.net.go, m.seats[0], m.doubles, m.net.hosting) = ("host".into(), Some(Go::Host), Some(dev), doubles, hosting);
                    let r = m.net.room.as_mut().unwrap();
                    r.doubles = doubles;
                    r.seats = vec![host()];
                    let mut k = mask;
                    for _ in 1..if doubles { 4 } else { 2 } {
                        r.seats.push([None, cpu(), guest()][k % 3].clone());
                        k /= 3;
                    }
                    let n = m.items().len();
                    for from in 0..n {
                        let mut seen = vec![false; n];
                        let mut todo = vec![from];
                        while let Some(i) = todo.pop() {
                            if std::mem::replace(&mut seen[i], true) {
                                continue;
                            }
                            for f in [|k: &mut Press| k.up = true, |k: &mut Press| k.down = true, |k: &mut Press| k.left = true, |k: &mut Press| k.right = true] {
                                let mut c = m.clone();
                                c.sel = i;
                                let mut k = Press::default();
                                f(&mut k);
                                c.step(dev, k);
                                assert_eq!((c.screen, c.net.room.as_ref().map(|r| r.seats.len())), (Screen::Lobby, m.net.room.as_ref().map(|r| r.seats.len())));
                                todo.push(c.sel);
                            }
                        }
                        assert!(seen.iter().all(|&s| s), "doubles {doubles} mask {mask} hosting {hosting}: from {:?} not {:?}", m.items()[from], m.items().iter().zip(&seen).filter(|p| !p.1).collect::<Vec<_>>());
                    }
                }
            }
        }
    }

    /// B370: a guest's hand toggle and Random card travel live (`Live`) and in the pick it readies on (`Pick`); the host's
    /// lobby mirrors them onto the guest's seat, so its card and preview follow, and the match flags get the hand.
    #[test]
    fn hand_and_random_travel_live() {
        let mut g = Menu { screen: Screen::Chars, ..default() };
        sample(&mut g);
        (g.net.hosting, g.net.me, g.net.go, g.seats[0]) = (false, "k51qzi5uqu5d".into(), Some(Go::Code), Some(super::super::Dev::Keys));
        g.align();
        g.players[1].swap = true;
        let live = g.lives();
        assert_eq!(live.len(), 1);
        assert!(live[0].swap && !live[0].random);
        assert!(g.wire(1).swap);
        g.players[1].random = true;
        assert!(g.lives()[0].random && g.wire(1).random);
        // the host: Sunny Day's live place on seat 1, left-handed
        let mut h = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut h);
        (h.net.me, h.net.go, h.seats[0]) = ("host".into(), Some(Go::Host), Some(super::super::Dev::Keys));
        h.net.room.as_mut().unwrap().live.insert("k51qzi5uqu5d".into(), vec![Live { char: 1, swap: true, ..Default::default() }]);
        h.align();
        assert!(h.players[1].swap && !h.players[2].swap && !h.players[1].random);
        // the guest on the Random card: the host's lobby shows Random, not the card under it
        h.net.room.as_mut().unwrap().live.insert("k51qzi5uqu5d".into(), vec![Live { char: 1, random: true, ..Default::default() }]);
        h.align();
        assert!(h.players[1].random);
        // readied: the pick carries it
        let r = h.net.room.as_mut().unwrap();
        r.live.remove("k51qzi5uqu5d");
        let pick = &mut r.seats[1].as_mut().unwrap().pick;
        (pick.swap, pick.random) = (true, true);
        h.players[1].swap = false;
        h.align();
        assert!(h.players[1].swap && h.players[1].random);
    }

    /// B522: a guest's □ moves its player to the other team (on the roster and in the lobby, the legend saying so);
    /// the host's stays Singles / Doubles.
    #[test]
    fn a_guests_square_swaps_team() {
        let (dev, page) = (super::super::Dev::Keys, Press { page: true, ..default() });
        let mut g = Menu { screen: Screen::Chars, ..default() };
        sample(&mut g);
        (g.net.hosting, g.net.me, g.net.go, g.seats[0]) = (false, "k51qzi5uqu5d".into(), Some(Go::Code), Some(dev));
        g.align();
        assert_eq!(g.seats[1], Some(dev));
        let legend = |m: &Menu| super::super::legend::acts(m, dev).into_iter().any(|(a, l)| a == super::super::legend::Act::Page && l == "Swap team");
        assert!(legend(&g));
        let fx = g.step(dev, page);
        assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Team(1)))) && !fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Doubles(_))))), "{fx:?}");
        assert_eq!((g.seats[1], g.seats[3]), (None, Some(dev)), "the open seat on the far team");
        // the host's room comes back with the guest moved
        let r = g.net.room.as_mut().unwrap();
        r.seats.swap(1, 3);
        g.align();
        assert_eq!(g.seats[3], Some(dev));
        // from the lobby back (the near team has the host and an open seat now)
        g.screen = Screen::Lobby;
        g.sel = 0;
        assert!(legend(&g));
        assert!(g.step(dev, page).contains(&Effect::Online(Fx::Net(Cmd::Team(3)))));
        assert_eq!(g.seats[1], Some(dev));
        // nowhere to go: a person in every seat over there
        let mut full = g.clone();
        full.net.room.as_mut().unwrap().seats = vec![Some(Seat { peer: "host".into(), pick: Pick::disc(0, 0) }), Some(Seat { peer: "k51qzi5uqu5d".into(), pick: Pick::disc(1, 0) })];
        full.net.room.as_mut().unwrap().doubles = false;
        full.align();
        assert!(!legend(&full));
        assert_eq!(full.step(dev, page), vec![Effect::Sound(1)]);
        // the host's □ is Singles / Doubles still, never a team swap
        let mut h = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut h);
        (h.net.hosting, h.net.me, h.net.go, h.seats[0]) = (true, "host".into(), Some(Go::Host), Some(dev));
        h.net.room.as_mut().unwrap().seats[2] = None;
        let fx = h.step(dev, page);
        // F9: a doubles lobby's next is Tournament
        assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Tour(true)))) && !fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Team(_))))), "{fx:?}");
        assert!(h.lobby_team().is_none());
    }

    /// Hosting with the relay down: Copy Link (and the code pill) copy the long code, which works without it.
    #[test]
    fn copy_long_code_while_the_relay_is_down() {
        let dev = super::super::Dev::Keys;
        let mut m = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut m);
        (m.net.me, m.net.go, m.seats[0], m.net.hosting, m.net.joinable) = ("host".into(), Some(Go::Host), Some(dev), true, false);
        m.net.code = "endpointacxfr74igmsbvsbnn73wcecg5vt3kbzncqwfrdiampuufwnhkublmaa".into();
        assert!(crate::net::is_ticket(&m.net.code));
        m.sel = m.items().iter().position(|&i| i == Item::Button("Copy Link")).unwrap();
        assert_eq!(m.lobby_ok(), Some("Copy Long Code"));
        assert!(m.clone().step(dev, Press { ok: true, ..default() }).contains(&Effect::Online(Fx::Copy)));
        m.net.joinable = true;
        assert_eq!(m.lobby_ok(), Some("Copy Link"), "the short code's link once the relay's up");
    }

    /// B370: ←→ go along the seat cards (a computer's card onto its ✕ and back), ↓ from a card to the bottom row, ↑ to
    /// the settings row, and from the settings row on up to the top bar; the code pill's OK copies the link (as
    /// Copy Link).
    #[test]
    fn arrows_cross_the_lobby_cards() {
        let dev = super::super::Dev::Keys;
        let mut m = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut m);
        (m.net.me, m.net.go, m.seats[0], m.net.hosting) = ("host".into(), Some(Go::Host), Some(dev), true);
        m.doubles = true;
        m.net.room.as_mut().unwrap().seats[3] = Some(Seat { peer: crate::net::CPU.into(), pick: Pick::disc(9, 4) });
        let items = m.items();
        let at = |it: Item| items.iter().position(|&i| i == it).unwrap();
        let go = |from: Item, f: fn(&mut Press)| {
            let mut c = m.clone();
            c.sel = at(from);
            let mut k = Press::default();
            f(&mut k);
            c.step(dev, k);
            items[c.sel]
        };
        assert_eq!(go(Item::Seat(0), |k| k.right = true), Item::Seat(1));
        assert_eq!(go(Item::Seat(1), |k| k.right = true), Item::Seat(2), "across VS");
        assert_eq!(go(Item::Seat(2), |k| k.left = true), Item::Seat(1));
        assert_eq!(go(Item::Seat(3), |k| k.right = true), Item::Seat(3), "the court's edge");
        assert!(matches!(go(Item::Seat(1), |k| k.down = true), Item::Set(_)), "↓ onto the strip");
        assert!(matches!(go(Item::Seat(0), |k| k.up = true), Item::Button(_) | Item::Mode), "↑ onto the bar");
        // B616: Start under the strip where its cells and Start won't fit one row (4:3), inline with them where they do
        assert_eq!(go(Item::Set(5), |k| k.down = true), Item::Button("Start"), "Start under the settings");
        let mut wide = Menu { grid: super::super::Grid::fit(16.0 / 9.0), ..m.clone() };
        wide.sel = at(Item::Set(5));
        wide.step(dev, Press { right: true, ..default() });
        assert_eq!(items[wide.sel], Item::Button("Start"), "Start inline with the settings");
        // the code pill: OK copies the link
        let mut c = m.clone();
        c.sel = at(Item::Button("Code"));
        let out = c.step(dev, Press { ok: true, ..default() });
        assert!(out.iter().any(|e| matches!(e, Effect::Online(Fx::Copy))), "{out:?}");
        assert_eq!(c.screen, Screen::Lobby);
    }

    /// B201: the select's panels are the lobby's seats (this machine's player in the one it holds, the others' live
    /// places beside it, their ready costumes taken); the host's computer players and singles / doubles.
    #[test]
    fn shared_select_and_host_bots() {
        let dev = super::super::Dev::Keys;
        let ok = Press { ok: true, ..default() };
        let net = |fx: &[Effect]| fx.iter().find_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None });
        // a guest holding seat 1: its player moves there, the host's and ACE-42's live places fill the others
        let mut m = Menu { screen: Screen::Chars, ..default() };
        sample(&mut m);
        let r = m.net.room.as_mut().unwrap();
        r.live.insert("host".into(), vec![Live { char: 6, costume: 2, ready: true, r#mod: None, name: String::new(), ..Default::default() }]);
        r.live.insert("r8mxw2pa0c1e".into(), vec![Live { char: 4, costume: 1, ready: false, r#mod: None, name: String::new(), ..Default::default() }]);
        (m.net.hosting, m.net.me, m.net.go, m.seats[0], m.doubles) = (false, "k51qzi5uqu5d".into(), Some(Go::Code), Some(dev), false);
        m.players[0].cursor = 3;
        m.align();
        assert_eq!((m.doubles, m.seats), (true, [None, Some(dev), None, None]));
        assert_eq!(m.players[1].cursor, 3, "this machine's own place kept");
        assert_eq!((m.pick(0), m.players[0].ready), ((super::super::Who::Disc(6), 2), true));
        assert_eq!((m.pick(2), m.players[2].ready), ((super::super::Who::Disc(4), 1), false));
        assert_eq!((m.players[3].ready, m.remote(3).is_none(), m.remote(1).is_none()), (false, true, true));
        // B66: the host's ready costume is passed over; this machine's place goes out
        m.players[1].cursor = super::super::GRID.iter().position(|g| g.0 == 6).unwrap();
        m.players[1].costume = 2;
        assert!(m.blocked(1));
        assert_eq!(m.lives(), vec![Live { char: 6, costume: 2, ready: false, r#mod: None, name: String::new(), ..Default::default() }]);
        // the host: OK on the open seat adds a computer player nobody has and opens the select on it (B216): the
        // host's device drives its cursor; ready, its pick goes to the lobby
        let mut m = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut m);
        (m.net.me, m.net.go, m.seats[0]) = ("host".into(), Some(Go::Host), Some(dev));
        m.sel = m.items().iter().position(|it| *it == Item::Seat(3)).unwrap();
        let Some(Cmd::Bot(3, Some(p))) = net(&m.step(dev, ok)) else { panic!() };
        assert!(!m.bot_taken(3).unwrap().contains(&(p.char, p.costume)));
        // B217: added on Random: every character and costume comes up, never a taken one
        let taken = m.bot_taken(3).unwrap();
        assert!(!taken.is_empty());
        let drawn: HashSet<(usize, usize)> = (0..20_000u64).map(|s| m.bot_random(3, s.wrapping_mul(0x9e37_79b9_7f4a_7c15))).map(|p| p.map(|p| (p.char, p.costume)).unwrap()).collect();
        assert_eq!(drawn.len(), super::super::CHARS * super::super::COSTUMES - taken.len());
        assert!(drawn.iter().all(|t| !taken.contains(t)));
        assert_eq!((m.screen, m.net.edit, m.driven(dev), m.players[3].ready), (Screen::Chars, Some(3), Some(3), false));
        m.align();
        assert_eq!(m.players[3].char(), p.char, "the seat being picked isn't overwritten by the room");
        // from the grid's first card (the add drew a random one), so the steps below land on known picks
        (m.players[3].cursor, m.players[3].costume) = (0, 0);
        // (from Jun, ← onto Cody)
        m.players[3].cursor = super::super::GRID.iter().position(|g| g.0 == 2).unwrap();
        m.step(dev, Press { left: true, ..default() });
        m.step(dev, Press { next: true, ..default() });
        let c = m.players[3].char();
        let Some(Cmd::Bot(3, Some(p))) = net(&m.step(dev, ok)) else { panic!() };
        // Cody: Sunny Day is ready on costume 1, so it landed on 2 and R1 took it to 3
        assert_eq!((p.char, p.costume, m.screen, m.net.edit), (c, 2, Screen::Lobby, None));
        assert_eq!(m.items()[m.sel], Item::Seat(3), "the cursor stays on the computer's card");
        let mut r = m.net.room.clone().unwrap();
        r.seats[3] = Some(Seat { peer: crate::net::CPU.into(), pick: Pick::disc(6, 0) });
        m.heard(Event::Room(r));
        assert_eq!(m.items()[m.sel], Item::Seat(3), "and once the lobby has it");
        // OK on a computer's seat: its pick on the select again; ○ back to the lobby as it was
        m.sel = m.items().iter().position(|it| *it == Item::Seat(3)).unwrap();
        assert_eq!(net(&m.step(dev, ok)), None);
        assert_eq!((m.screen, m.players[3].char(), m.players[3].ready), (Screen::Chars, 6, false));
        assert_eq!(net(&m.step(dev, Press { back: true, ..default() })), None);
        assert_eq!((m.screen, m.net.edit, m.items()[m.sel]), (Screen::Lobby, None, Item::Seat(3)), "back on the computer's card");
        let Some(Cmd::Bot(3, Some(p))) = net(&m.step(dev, Press { next: true, ..default() })) else { panic!() };
        assert_eq!((p.char, p.costume, m.items()[m.sel]), (6, 1, Item::Seat(3)), "the host's costume 0 of the same character taken");
        m.net.room.as_mut().unwrap().seats[3].as_mut().unwrap().pick.random = true;
        let Some(Cmd::Bot(3, Some(p))) = net(&m.step(dev, Press { next: true, ..default() })) else { panic!() };
        assert!(p.random, "a new costume keeps a Random computer hidden");
        // the arrows never take it off (no ✕ to land on); △ does, its hint on the card
        for k in [Press { right: true, ..default() }, Press { left: true, ..default() }, ok] {
            let mut c = m.clone();
            c.sel = c.items().iter().position(|it| *it == Item::Seat(3)).unwrap();
            let fx = c.step(dev, k);
            assert!(!fx.contains(&Effect::Online(Fx::Net(Cmd::Bot(3, None)))), "{k:?}: {fx:?}");
            let fx = c.step(dev, ok);
            assert!(!fx.contains(&Effect::Online(Fx::Net(Cmd::Bot(3, None)))), "{k:?} then OK: {fx:?}");
        }
        assert_eq!((m.items()[m.sel], net(&m.step(dev, Press { card: true, ..default() }))), (Item::Seat(3), Some(Cmd::Bot(3, None))));
        // F9: a full doubles lobby goes on to Tournament, and Tournament back to Singles
        m.sel = m.items().iter().position(|it| *it == Item::Mode).unwrap();
        assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Tour(true)));
        m.net.room.as_mut().unwrap().tour = true;
        m.sel = m.items().iter().position(|it| *it == Item::Mode).unwrap();
        // F42: by way of the Team up menu, on its Singles row
        assert_eq!((net(&m.step(dev, ok)), m.net.team.ask), (None, Some(true)));
        assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Tour(false)));
    }

    /// B311: a computer player the host adds starts on the last pick readied, else the default an open seat gets at
    /// Start, never on Random by itself; ○ leaves the lobby on that pick.
    #[test]
    fn an_added_computer_keeps_the_last_or_default_pick() {
        let dev = super::super::Dev::Keys;
        let net = |fx: &[Effect]| fx.iter().find_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None });
        let add = |last: Option<Option<super::super::Who>>| {
            let mut m = Menu { screen: Screen::Lobby, ..default() };
            sample(&mut m);
            (m.net.me, m.net.go, m.seats[0], m.last) = ("host".into(), Some(Go::Host), Some(dev), last);
            m.sel = m.items().iter().position(|it| *it == Item::Seat(3)).unwrap();
            let Some(Cmd::Bot(3, Some(p))) = net(&m.step(dev, Press { ok: true, ..default() })) else { panic!() };
            (m, p)
        };
        // nothing readied yet: the first character nobody holds (the host has Sunny Day's 1 and its own 6)
        let (mut m, p) = add(None);
        assert_eq!((p.char, p.costume, p.random), (0, 0, false));
        assert_eq!((m.players[3].char(), m.players[3].random), (0, false), "the select opens on it too");
        assert_eq!(net(&m.step(dev, Press { back: true, ..default() })), None, "○ leaves the lobby's pick as it is");
        assert_eq!(m.screen, Screen::Lobby);
        // the last ready on the host's own character: its next free costume
        let (m, p) = add(Some(Some(super::super::Who::Disc(6))));
        assert_eq!((p.char, p.costume, p.random), (6, 1, false));
        assert_eq!((m.players[3].char(), m.players[3].costume), (6, 1), "the select on the lobby's costume");
        // the last ready on the Random card: a Random draw
        let (m, p) = add(Some(None));
        assert!(p.random && m.players[3].random);
    }

    /// B214: ←→↑↓ walk the Online screen's grid and the host's lobby grid (seats, then the buttons three to a row).
    #[test]
    fn cursor_walks_the_grids() {
        let dev = super::super::Dev::Keys;
        let [l, r, u, d] = [0, 1, 2, 3].map(|i| Press { left: i == 0, right: i == 1, up: i == 2, down: i == 3, ..default() });
        let walk = |m: &mut Menu, steps: &[(Press, usize)]| {
            for (n, (k, to)) in steps.iter().enumerate() {
                m.step(dev, *k);
                assert_eq!(m.sel, *to, "step {n} on {:?}", m.screen);
            }
        };
        // Quickplay, Host, Team up, Daily challenge, Find, then Name and Relay: one column
        let mut m = Menu { screen: Screen::Online, sel: 0, net: View { cfg: Some(Online::default()), ..default() }, ..default() };
        walk(&mut m, &[(l, 0), (d, 1), (r, 1), (d, 2), (d, 3), (d, 4), (d, 5), (d, 6), (d, 7), (d, 7), (u, 6), (u, 5), (u, 4), (u, 3), (u, 2), (u, 1), (u, 0), (u, 0)]);
        let relay = m.net.cfg.clone();
        m.sel = RELAY_ROW;
        m.step(dev, r);
        assert_eq!((m.sel, &m.net.cfg), (RELAY_ROW, &relay), "←→ don't change Relay");
        // B449, the host's lobby: the plates left to right; ↓ the strip
        // along, ↓ the bottom row; ↑ the bar
        let walk = |m: &mut Menu, steps: &[(Press, Item)]| {
            for (n, (k, to)) in steps.iter().enumerate() {
                m.step(dev, *k);
                assert_eq!(m.items()[m.sel], *to, "step {n}");
            }
        };
        let mut m = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut m);
        (m.net.hosting, m.sel) = (true, 0);
        let (seat, set, b) = (Item::Seat, Item::Set, Item::Button);
        walk(&mut m, &[(r, seat(1)), (r, seat(2)), (l, seat(1)), (r, seat(2)), (r, seat(3))]);
        m.sel = m.items().iter().position(|i| *i == set(0)).unwrap();
        walk(&mut m, &[(r, set(1)), (r, set(2)), (r, set(3)), (r, set(4)), (l, set(3))]);
        // M121: the top bar left to right: Copy link, Public, the code, Singles / Doubles
        m.sel = m.items().iter().position(|i| *i == b("Copy Link")).unwrap();
        walk(&mut m, &[(r, b("Public")), (r, b("Code")), (r, Item::Mode), (l, b("Code"))]);
        m.sel = m.items().iter().position(|i| *i == set(5)).unwrap();
        // B616: at 4:3 Start is under the strip (its cells and Start don't fit one row)
        walk(&mut m, &[(d, b("Start"))]);
        // every item reachable with the arrows, the host's and a guest's
        for guest in [false, true] {
            if guest {
                (m.net.hosting, m.net.me) = (false, "k51qzi5uqu5d".into());
            }
            let n = m.items().len();
            let mut seen = vec![false; n];
            let mut todo = vec![0];
            while let Some(at) = todo.pop() {
                if std::mem::replace(&mut seen[at], true) {
                    continue;
                }
                for k in [l, r, u, d] {
                    let mut c = m.clone();
                    c.sel = at;
                    c.step(dev, k);
                    todo.push(c.sel);
                }
            }
            assert!(seen.iter().all(|&s| s), "guest {guest}: {:?} {seen:?}", m.items());
        }
    }

    /// B195: Find lists every open lobby before any pick; choosing one takes this machine's controllers (no more
    /// than its open seats), joins on placeholder picks, and the seat opens the character select.
    #[test]
    fn loading_states_end() {
        // B236: Find spins until both lists are in (or it fails); a join spins until seated or refused
        let dev = super::super::Dev::Keys;
        let ok = Press { ok: true, ..default() };
        let mut m = Menu { screen: Screen::Online, sel: FIND_ROW, seats: [Some(dev), None, None, None], net: View { cfg: Some(Online::default()), ..default() }, ..default() };
        m.step(dev, ok);
        // B267: one list per lookup (LAN, DHT board, slots), each as it answers
        assert_eq!(m.net.finding, crate::net::FINDS);
        for left in (0..crate::net::FINDS).rev() {
            m.heard(Event::Found(vec![]));
            assert_eq!(m.net.finding, left);
        }
        assert_eq!((m.net.finding, m.net.fail), (0, None));
        assert!(m.net.status.starts_with("No open lobbies"), "{}", m.net.status);
        m.net.finding = 2;
        m.heard(Event::Failed("DHT: down".into()));
        assert_eq!((m.net.finding, m.net.fail), (0, Some("Couldn't search for lobbies")));
        (m.net.go, m.net.pick_next, m.screen) = (Some(Go::Code), true, Screen::Lobby);
        m.heard(Event::Failed("timed out".into()));
        assert_eq!((m.net.pick_next, m.net.fail), (false, Some("Couldn't join the lobby")));
    }

    /// B467: the Online screen's own search failing keeps its reason for the card (not "none open"), and the next
    /// answer clears it; on the Find screen the reason is the status under "Couldn't search for lobbies".
    #[test]
    fn online_card_says_why_it_found_none() {
        let mut m = Menu { screen: Screen::Online, net: View { cfg: Some(Online::default()), finding: 1, ..default() }, ..default() };
        m.heard(Event::Failed("Couldn't read the lobby list: busy.".into()));
        assert_eq!((m.net.finding, m.net.fail, m.net.why.as_str()), (0, None, "Couldn't read the lobby list: busy."));
        assert!(m.net.status.is_empty());
        m.heard(Event::Found(vec![]));
        assert!(m.net.why.is_empty());
        let mut m = Menu { screen: Screen::Lobbies, net: View { finding: 1, go: Some(Go::Find), ..default() }, ..default() };
        m.heard(Event::Failed("Couldn't read the lobby list: busy.".into()));
        assert_eq!((m.net.fail, m.net.status.as_str()), (Some("Couldn't search for lobbies"), "Couldn't read the lobby list: busy."));
    }

    /// B279: a guest back from the results ahead of its host has only Leave until the host's lobby comes.
    #[test]
    fn waits_for_the_hosts_lobby() {
        let room = Room { seats: vec![None, None], ..default() };
        let mut m = Menu { screen: Screen::Lobby, net: View { room: Some(room.clone()), me: "g".into(), started: true, ..default() }, ..default() };
        assert_eq!(m.items(), [Item::Button("Leave")]);
        m.heard(Event::Match("host".into(), Msg::Lobby(Room { ver: 7, ..room })));
        assert_eq!((m.net.started, m.net.room.as_ref().map(|r| r.ver)), (false, Some(7)));
        // no seat of its own in this room yet: the buttons
        assert_eq!(m.items().iter().filter(|it| **it != Item::Button("Chat")).copied().collect::<Vec<_>>(), GUEST_BUTTONS.map(Item::Button));
    }

    /// M22: another build's lobby is listed greyed out; OK on it says why and doesn't join.
    #[test]
    fn another_builds_lobby_is_not_joined() {
        let dev = super::super::Dev::Keys;
        let ok = Press { ok: true, ..default() };
        let mut m = Menu { screen: Screen::Lobbies, seats: [Some(dev), None, None, None], net: View { cfg: Some(Online::default()), ..default() }, ..default() };
        let l = |build: &str| Listing { id: "X".into(), name: "Kim".into(), doubles: false, court: 1, taken: 1, seats: 2, time: 0, code: String::new(), build: build.into(), rules: String::new() };
        m.heard(Event::Found(vec![l("0.0.0 1a2b3c4"), l(crate::handshake::build())]));
        let fx = m.step(dev, ok);
        assert_eq!(m.screen, Screen::Lobbies);
        assert!(!fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Join(..))))), "{fx:?}");
        assert!(m.net.status.contains(&format!("host 0.0.0 1a2b3c4, you {}", crate::handshake::build())), "{}", m.net.status);
        m.sel = 1;
        let fx = m.step(dev, ok);
        assert!(fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Join(..))))), "the same build's joins: {fx:?}");
    }

    #[test]
    fn find_first_then_pick_in_the_lobby() {
        let dev = super::super::Dev::Keys;
        let ok = Press { ok: true, ..default() };
        let mut m = Menu { screen: Screen::Online, sel: FIND_ROW, seats: [Some(dev), None, None, None], net: View { cfg: Some(Online::default()), ..default() }, ..default() };
        let fx = m.step(dev, ok);
        assert_eq!(m.screen, Screen::Lobbies);
        assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Find))), "{fx:?}");
        // a singles and a doubles lobby side by side
        let l = |id: &str, doubles, taken| Listing { id: id.into(), name: id.into(), doubles, court: 1, taken, seats: if doubles { 4 } else { 2 }, time: 0, code: String::new(), build: crate::handshake::build().into(), rules: String::new() };
        m.heard(Event::Found(vec![l("S", false, 1), l("D", true, 2)]));
        assert_eq!(m.net.list.len(), 2);
        for (sel, id, doubles, fit) in [(0, "S", false, 1), (1, "D", true, 2)] {
            m.screen = Screen::Lobbies;
            m.sel = sel;
            let fx = m.step(dev, ok);
            assert_eq!((m.screen, m.doubles, m.local_max()), (Screen::Chars, doubles, fit), "B392/M120: straight into its select");
            let Some(Effect::Online(Fx::Net(Cmd::Join(code, picks)))) = fx.into_iter().find(|e| matches!(e, Effect::Online(_))) else { panic!() };
            assert_eq!((code.as_str(), picks.len()), (id, 1));
            // seated: the lobby's character select; ready there: the picks into the held seat
            let mut r = Room { doubles, seats: vec![None; if doubles { 4 } else { 2 }], ..Default::default() };
            r.seats[1] = Some(Seat { peer: "me".into(), pick: picks[0].clone() });
            r.picking.insert("me".into());
            m.heard(Event::Room(r));
            assert_eq!(m.screen, Screen::Chars);
            let fx = m.step(dev, ok);
            assert_eq!(m.screen, Screen::Lobby);
            assert!(fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Picks(p))) if p.len() == 1)), "{fx:?}");
            // a later line-up doesn't reopen the select
            m.heard(Event::Room(m.net.room.clone().unwrap()));
            assert_eq!(m.screen, Screen::Lobby);
        }
        // turned away while picking: the lobby screen says why
        m.screen = Screen::Chars;
        m.heard(Event::Failed("Refused: full".into()));
        assert_eq!(m.screen, Screen::Lobby);
    }

    /// B545: while a join is on its way in nothing says it can't join: the open seat says it's joining (not the host's
    /// "friends can join once the relay is up"), a dropped search's late answers don't touch it, and Quickplay's
    /// failed try at one lobby isn't the end of it (it goes on to the next, or opens one).
    #[test]
    fn joining_shows_no_failure_before_it_fails() {
        let dev = super::super::Dev::Keys;
        let ok = Press { ok: true, ..default() };
        let l = Listing { id: "S".into(), name: "Kim".into(), doubles: false, court: 1, taken: 1, seats: 2, time: 0, code: String::new(), build: crate::handshake::build().into(), rules: String::new() };
        let mut m = Menu { screen: Screen::Lobbies, seats: [Some(dev), None, None, None], net: View { cfg: Some(Online::default()), finding: 2, ..default() }, ..default() };
        m.heard(Event::Found(vec![l.clone()]));
        m.step(dev, ok);
        assert_eq!((m.screen, m.net.pick_next), (Screen::Chars, true));
        let joining = |m: &Menu| {
            assert_eq!((m.screen, m.net.fail), (Screen::Chars, None));
            assert_eq!(reach(&m.net), Reach::Connecting);
            assert!(reach_line(&m.net).is_some_and(|(t, _)| t == "Joining the lobby..."), "{:?}", reach_line(&m.net));
            assert_eq!(super::super::roster::open_line(m), "Joining the lobby...");
        };
        joining(&m);
        // the Find it cut short, still answering
        m.heard(Event::Found(vec![]));
        m.heard(Event::Failed(format!("{}: busy.", crate::net::LIST_UNREAD)));
        joining(&m);
        assert!(m.net.status.is_empty(), "{}", m.net.status);
        m.heard(Event::Status("Joining Kim...".into()));
        joining(&m);
        // the host's line-up: in
        let mut r = Room { seats: vec![None; 2], ..Default::default() };
        r.seats[0] = Some(Seat { peer: "host".into(), pick: m.picks()[0].clone() });
        r.seats[1] = Some(Seat { peer: "me".into(), pick: m.picks()[0].clone() });
        m.heard(Event::Room(r));
        assert_eq!((m.screen, reach(&m.net)), (Screen::Chars, Reach::Up));
        // a real refusal still says so
        m.net.room = None;
        m.screen = Screen::Lobbies;
        m.sel = 0;
        m.net.list = vec![l];
        m.step(dev, ok);
        m.heard(Event::Failed("Refused: full".into()));
        assert_eq!((m.screen, m.net.fail), (Screen::Lobby, Some("Couldn't join the lobby")));
        // Quickplay: one stale lobby unreachable, then this machine hosts
        m.back_to_online(&mut Vec::new());
        m.sel = 0;
        m.step(dev, ok);
        assert_eq!((m.net.go, m.screen), (Some(Go::Quick), Screen::Chars));
        assert_eq!(super::super::roster::open_line(&m), "Finding a lobby...");
        m.heard(Event::Failed("Couldn't find the host's address".into()));
        assert_eq!((m.screen, m.net.fail, m.net.pick_next), (Screen::Chars, None, true));
        m.heard(Event::Hosting);
        m.heard(Event::Failed("relay down".into()));
        assert_eq!((m.screen, m.net.fail), (Screen::Lobby, Some("Couldn't find or create a lobby")));
    }

    /// B496: Find's list comes from discovery (late, stale or different per player): Join by Code is a row under
    /// Refresh and □ from anywhere on the list, and its Back lands on Online's Join by Code.
    #[test]
    fn find_offers_join_by_code() {
        let dev = super::super::Dev::Keys;
        let l = Listing { id: "S".into(), name: "S".into(), doubles: false, court: 1, taken: 1, seats: 2, time: 0, code: String::new(), build: crate::handshake::build().into(), rules: String::new() };
        for (sel, p) in [(2, Press { ok: true, ..default() }), (0, Press { page: true, ..default() }), (1, Press { page: true, ..default() })] {
            let net = View { cfg: Some(Online::default()), list: vec![l.clone()], go: Some(Go::Find), finding: 1, ..default() };
            let mut m = Menu { screen: Screen::Lobbies, sel, seats: [Some(dev), None, None, None], net, ..default() };
            m.step(dev, p);
            assert_eq!((m.screen, m.net.naming, m.net.url, m.net.go, m.net.entry.as_str()), (Screen::Code, false, false, None, ""));
            m.step(dev, Press { back: true, ..default() });
            assert_eq!((m.screen, m.sel), (Screen::Online, FIND_ROW));
        }
        // Back is the last row, after Join by Code
        let mut m = Menu { screen: Screen::Lobbies, sel: 3, net: View { cfg: Some(Online::default()), list: vec![l], go: Some(Go::Find), ..default() }, ..default() };
        m.step(dev, Press { ok: true, ..default() });
        assert_eq!(m.screen, Screen::Online);
    }

    /// B159: Enter on the keyboard finishes the entry, it doesn't type the hovered key.
    #[test]
    fn enter_finishes_entry() {
        use bevy::input::{ButtonState, keyboard::{Key, KeyboardInput}};
        let mut app = App::new();
        app.add_message::<KeyboardInput>().init_resource::<ButtonInput<KeyCode>>().add_systems(Update, typing);
        let mut m = Menu { screen: Screen::Code, net: View { naming: true, entry: "SUNNY".into(), cfg: Some(Online::default()), ..default() }, ..default() };
        m.sel = 0; // hovering "A"
        app.insert_resource(m);
        for code in [KeyCode::Enter, KeyCode::NumpadEnter] {
            app.world_mut().resource_mut::<Menu>().sel = 0;
            app.world_mut().write_message(KeyboardInput { key_code: code, logical_key: Key::Enter, state: ButtonState::Pressed, text: None, repeat: false, window: Entity::PLACEHOLDER });
            app.update();
            assert_eq!(app.world().resource::<Menu>().sel, osk::DONE, "{code:?}: on Save");
        }
        let mut m = app.world_mut().remove_resource::<Menu>().unwrap();
        m.step(super::super::Dev::Keys, Press { ok: true, ..default() });
        assert_eq!((m.screen, m.net.cfg.unwrap().name.as_str()), (Screen::Online, "SUNNY"), "saved without the hovered A");
    }

    /// B207: Start on a pad finishes the entry from any hovered key, as Enter.
    #[test]
    fn start_finishes_entry() {
        use bevy::input::keyboard::KeyboardInput;
        let mut app = App::new();
        app.add_message::<KeyboardInput>().init_resource::<ButtonInput<KeyCode>>().add_systems(Update, typing);
        let mut m = Menu { screen: Screen::Code, net: View { naming: true, entry: "SUNNY".into(), cfg: Some(Online::default()), ..default() }, ..default() };
        m.sel = 5; // hovering "F"
        app.insert_resource(m);
        let mut g = Gamepad::default();
        g.digital_mut().press(GamepadButton::Start);
        app.world_mut().spawn(g);
        app.update();
        let mut m = app.world_mut().remove_resource::<Menu>().unwrap();
        assert_eq!(m.sel, osk::DONE, "on Save");
        // the same Start is the pad's OK
        m.step(super::super::Dev::Keys, Press { ok: true, ..default() });
        assert_eq!((m.screen, m.net.cfg.unwrap().name.as_str()), (Screen::Online, "SUNNY"), "saved without the hovered F");
    }

    /// B526: a browser's LAN host has Paste (a guest's link back) where Public is; a guest waiting on the host, Copy Link.
    #[test]
    fn a_lan_lobby_pastes_and_copies_links_back() {
        use crate::net::rtc::{ANSWER, OFFER, Sig};
        let dev = super::super::Dev::Keys;
        let ok = Press { ok: true, ..default() };
        let sig = Sig { ufrag: "abcd".into(), pwd: "p".repeat(22), fingerprint: [1; 32], ..default() };
        let mut m = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut m);
        (m.net.me, m.net.hosting, m.net.code) = ("host".into(), true, sig.code(OFFER));
        let items = m.items();
        assert!(items.contains(&Item::Button("Paste")) && !items.contains(&Item::Button("Public")), "{items:?}");
        m.sel = items.iter().position(|i| *i == Item::Button("Paste")).unwrap();
        assert_eq!(m.lobby_ok(), Some("Paste"));
        assert!(m.step(dev, ok).contains(&Effect::Online(Fx::Paste)));
        // the open seats' note fits its three lines
        assert!(super::super::wrap(HOST_LAN, 30).len() <= 3);
        // the guest's answer, before the host's room reaches it
        let mut g = Menu { screen: Screen::Lobby, ..default() };
        g.net.code = Sig { to: "abcd".into(), ..sig }.code(ANSWER);
        assert_eq!(g.items(), vec![Item::Button("Copy Link"), Item::Button("Leave")]);
        assert!(g.step(dev, ok).contains(&Effect::Online(Fx::Copy)));
    }

    /// M197: an unfinished match on offer: resuming, the settings and seats don't change and Start waits for the
    /// dropped player; the Match picker's New match frees them, the host's own court and rules again.
    #[test]
    fn a_saved_match_is_resumed_or_not() {
        let mut m = Menu { screen: Screen::Lobby, grid: super::super::Grid::fit(16.0 / 9.0), ..default() };
        sample(&mut m);
        let (dev, ok) = (super::super::Dev::Keys, Press { ok: true, ..default() });
        let r = m.net.room.as_mut().unwrap();
        r.picking.clear();
        let saved = Box::new(r.clone());
        r.seats[2] = None;
        r.resume = Some(crate::net::Resume { chip: "3-5 · 40-40 · MAYA to serve".into(), score: "3-5".into(), on: true, saved });
        let net = |fx: &[Effect]| fx.iter().filter_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None }).collect::<Vec<_>>();
        let at = |m: &Menu, it: Item| m.items().iter().position(|x| *x == it).unwrap();
        for it in [Item::Set(2), Item::Set(0), Item::Seat(1), Item::Button("Start")] {
            m.sel = at(&m, it);
            let fx = m.step(dev, ok);
            assert!(net(&fx).iter().all(|c| !matches!(c, Cmd::Start | Cmd::Venue(..))) && m.screen == Screen::Lobby, "{it:?}: {fx:?}");
        }
        m.sel = at(&m, Item::Button("Match"));
        assert_eq!(m.lobby_ok(), Some("New Match"));
        let sent = net(&m.step(dev, ok));
        assert!(matches!(sent[..], [Cmd::ResumeOn(false), Cmd::Venue(..), ..]), "{sent:?}");
        m.net.room.as_mut().unwrap().resume.as_mut().unwrap().on = false;
        assert_eq!(m.lobby_ok(), Some("Resume"));
        assert_eq!(net(&m.step(dev, ok)), vec![Cmd::ResumeOn(true)]);
    }
}
