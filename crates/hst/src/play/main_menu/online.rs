//! The Online screens (M2f, `net.rs`): Host, Find, Quickplay, Join by Code and the relay setting. Find lists every open
//! lobby first (singles and doubles together); Host and Quickplay ask singles/doubles, Join by Code and a link take the
//! lobby's (B225). Then this
//! machine's 1–3 players take their controllers (no more than the lobby's open seats) and join (or open) the lobby on
//! placeholder picks, which holds their seats while they pick on the same character select as Local (B195; no
//! computer players: the open seats are for the other peers). The lobby: its seats (who, their name, picking or
//! ready), the code and link to share, Start (the open seats to the computer), Ready, Characters (pick again), Court
//! (the host's confirm screen: court, sets, games, umpire, until Start), Leave and taking a player out. The host adds a
//! computer player to an open seat and picks its character, costume and level on the select with its own cursor
//! (B216; □ removes it, B880); its pick goes into the room like a person's. The player's
//! name (Name, `online.txt`'s `name`) is typed on Join by Code's keys.

use bevy::prelude::*;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use super::osk::{self, Did};
use super::pointer::{Act, OK};
use super::{Draw, Effect, Menu, Press, Screen, Tex, WHITE, step_rows};

mod arrange;
mod cup;
mod cup_format;
mod lobby;
mod team;
mod draw;
mod events;
mod mod_fetch;
pub(super) use draw::*;
// F69: a team-up lobby's 1P and 2P cards only
mod team_cards;
// F55: Settings › Online & Mods' Name and Relay
mod settings;
pub(super) use settings::{RELAY_CHOICES, relay_hint};
// F27: Gauntlet's and Challenge's Open to online
mod open;
mod warm;
pub(super) use open::OPEN_TO_ONLINE;
// F57: the list menu's Online page
mod hosts;
// F77: the Find a lobby page
mod code_page;
mod find_page;
pub(super) use find_page::faces as lobby_faces;
// B831: the lobby's prompts keep its focus
#[cfg(test)]
mod popup_focus;
// B906: Online's Match asks Singles or Doubles; the pill switches while finding
mod quick_mode;
// B908: the lobby kept open across menus
mod kept;
// B932: a saved match's players in this machine's seats
mod resume;
pub(super) use kept::local_back;
#[cfg(test)]
mod quick_tests;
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
    /// F57: on the list menu's Online page (`hosts`), or in what it opened: the row it was opened from.
    pub hosts: Option<usize>,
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
    /// B920: mods playing as their stand-in because their pack had no direct path (taken if it comes late), and the
    /// ones the mod store couldn't be reached for.
    pub no_path: HashSet<u64>,
    pub store_down: HashSet<u64>,
    pub ask: Option<u64>,
    /// After a match, the mods it downloaded (folder, name) the lobby asks whether to keep (Keep Online Downloads),
    /// and the ones already kept or turned down, not asked about again.
    pub keep: Vec<(PathBuf, String)>,
    pub kept: HashSet<PathBuf>,
    /// The cursor of a prompt over the lobby (B831: Team up, Kick, Leave, Download, Keep) or (B484) over the select or
    /// the confirm; the screen's own cursor (`sel`) stays where it was under it.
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
    /// B323: the code screen types a relay URL (`naming` too: Save, not Join; F55: Settings' Relay › Own relay...).
    pub url: bool,
    /// M210: Join by code's keys were opened from Find a lobby: drawn over its list, and Back goes back there.
    pub from_find: bool,
    /// Find: the chosen lobby's open seats, the most players this machine may bring (0: no lobby chosen).
    pub fit: usize,
    /// Joining or opening a lobby: its first line-up opens the character select (B195).
    pub pick_next: bool,
    /// B906: a quick match's searches asked for and not started yet (`net::QUICK_LOOKING`), and whether the mode pill
    /// has switched one (`quick_mode`): once it has, a lobby that comes in while one waits is a dropped search's.
    pub quick: (u8, bool),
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
    /// F77: Join by code's lookup of the code typed (`code_page`), sent once per code.
    pub peek: Option<code_page::Peek>,
    /// M203: the listed lobbies' hosts' round trips (ms) by listing `id`, as Find's probes answer.
    pub pings: std::collections::HashMap<String, u32>,
    /// M120: a guest's players all ready on the select before the lobby's first line-up came: their picks go to the
    /// host as it comes (`poll`).
    pub early: bool,
    /// M126: joining to rejoin the match a refresh or crash left (`linked`): the seat this player had there.
    pub rejoin: Option<u8>,
    /// M199: a saved online match chosen to host again (Continue's Open lobby, `netplay::host_again`): the next lobby
    /// hosted skips the select and offers it once it's open (`poll`).
    pub host_save: bool,
    /// B932: resuming a saved match, this machine's seats already given the save's pick (`resume::take_saved_picks`).
    pub saved_seats: Vec<usize>,
    /// F34: the lobby's Team up (its menu, the host's run out to the lobby, a guest following it).
    pub team: team::Team,
    /// M205: Find a lobby's page shown while a pill is chosen: the first lobby on it (the last page a card was on).
    pub lobby_page: usize,
    /// B908: the lobby kept open while the player is on other menus: its select's state, set aside.
    pub away: Option<Box<kept::Kept>>,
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
    /// Read `online.txt` and look for lobbies (opening an online page).
    Load,
    /// F55: read `online.txt` only (Settings › Online & Mods shows its name and relay).
    Cfg,
    /// F27: Open to online from a Gauntlet or Challenge page: `online.txt` read, then a team-up lobby of that mode
    /// hosted.
    Open(u8),
}

/// The name's keys on the same grid, and its longest.
const NAME_MAX: usize = 16;
/// B323: a relay URL's keys (the rest typed or pasted), and its longest.
const URL_KEYS: &[u8; 40] = b"abcdefghijklmnopqrstuvwxyz0123456789.-:/";
const URL_MAX: usize = 120;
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

/// The lobby's buttons: the host's, a seated guest's (Ready shows "Not Ready" once ready), and with no lobby. B214:
/// no Vote button (B226 removes lobby voting).
/// B213: "Public" is the host's Public/Private switch (labelled with what the lobby is).
/// B370: "Code" is the invite box's code (OK copies the link, as Copy Link).
/// B526: a browser's LAN lobby (`lan_host`) has "Paste" (a guest's link back) where "Public" is: it's listed nowhere.
/// B396: in the side panel's invite box and the bottom bar; "Chat" (when chat's on) goes before Start / Ready; a
/// player's own seat card is where they pick again (no Characters button).
const HOST_BUTTONS: [&str; 4] = ["Code", "Copy Link", "Public", "Start"];
const GUEST_BUTTONS: [&str; 3] = ["Code", "Copy Link", "Ready"];

/// What a lobby selection is: a seat (the host's □ takes a guest out, a computer off) or a button.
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

    /// B831: a prompt over the lobby whose rows `ask_row` moves on (the lobby's prompts and the Team up menu).
    pub(in super::super) fn lobby_popup(&self) -> bool {
        self.screen == Screen::Lobby && (self.lobby_asking() || self.net.team.ask)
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
        let r = self.net.room.as_ref()?;
        r.seats.iter().position(Option::is_none).filter(|&i| i < 4 && i < team_cards::shown(r))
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
        // B824: a custom character's pack hashed on a thread first; the bare donor until then (`mod_picks_out` and
        // `rush_picks` send again)
        let cold = |p: usize| match self.pick(p) {
            (super::Who::Mod(i), costume) if i < self.own_mods() => (!warm::wire_ready(&self.mods[i], costume)).then(|| Pick {
                random: self.players[p].random,
                swap: self.players[p].swap,
                ..Pick::disc(self.mods[i].donor, costume)
            }),
            _ => None,
        };
        (0..self.players()).filter(|&p| self.seats[p].is_some()).map(|p| cold(p).unwrap_or_else(|| self.wire(p))).collect()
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
    /// The seat under the lobby cursor (its card shows the host's □ hint).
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
        // F69: a team-up lobby against the computer: 1P's and 2P's only
        let n = room.map_or(0, team_cards::shown);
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
        // B824: hashed on a thread first; no looks until then (`court_looks_out` sends them)
        self.court_mod_of(self.court_pick()).map(|c| match warm::court_ready(c) {
            true => mo::CourtWire::of(c),
            false => mo::CourtWire { id: c.id.clone(), name: c.name.clone(), looks: 0, dir: Some(c.dir.clone()) },
        })
    }

    /// B824: whether this machine's players' custom character picks have their wires built (`warm`); starts the
    /// ones that haven't.
    fn own_wires_warm(&self) -> bool {
        let own = self.own_mods();
        let cold = (0..self.players()).filter(|&p| self.seats[p].is_some()).filter(|&p| match self.pick(p) {
            (super::Who::Mod(i), costume) if i < own => !warm::wire_ready(&self.mods[i], costume),
            _ => false,
        });
        cold.count() == 0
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
        // B824: and hashed on their thread
        if !self.own_wires_warm() {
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
        if unread.filter(|&i| !crate::modfs::ready(&self.mods[i].dir)).count() > 0 || !self.own_wires_warm() {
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
    /// M14: in the lobby, whether ↑↓ and ←→ reach another pill from the chosen one.
    pub(super) fn pill_axes(&self) -> (bool, bool) {
        let rects = self.lobby_rects();
        let to = |f: fn(&mut Press) -> &mut bool| {
            let mut k = Press::default();
            *f(&mut k) = true;
            pill_step(&rects, self.sel, k) != self.sel
        };
        (to(|k| &mut k.up) || to(|k| &mut k.down), to(|k| &mut k.left) || to(|k| &mut k.right))
    }

    /// B449: the host's △ (B880) switches singles / doubles from anywhere in the lobby (refused while it can't). F9: on to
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
            Item::Seat(i) if self.can_rejoin(i) => "Join",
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

    /// M197: item `item` can't change while the lobby resumes a saved match: the settings are its (B932: its seats'
    /// players may change).
    fn resume_locked(&self, item: Item) -> bool {
        self.net.room.as_ref().is_some_and(|r| r.resuming()) && matches!(item, Item::Set(_) | Item::Mode)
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
        self.take_saved_picks(r, &mine);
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
        if self.start_waits_for_stepped_away(out) {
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
        // B908: another lobby opened (a page's Open to online) with one kept: the kept one is left first
        if self.lobby_kept() {
            self.kept_drop();
            out.push(Effect::Online(Fx::Net(Cmd::Leave)));
        }
        // F74: this game session's lobby code made the first time an Online option opens (kept until the game quits)
        crate::net::session_code();
        self.net.status.clear();
        self.net.room = None;
        self.net.started = false;
        // B321: no code from an earlier lobby, and the Online screen's search (if it was still going) is dropped
        (self.net.code, self.net.short, self.net.finding) = (String::new(), String::new(), 0);
        (self.net.ask, self.net.ready, self.net.hosting, self.net.prepared, self.net.deciding) = (None, None, false, false, false);
        self.net.wanted.clear();
        self.net.progress.clear();
        (self.net.no_path, self.net.store_down) = Default::default();
        self.net.fetching = None;
        self.net.pick_next = true;
        // B906: the quick match's first search waited for, none switched yet
        self.net.quick = (u8::from(go == Go::Quick), false);
        self.net.fail = None;
        (self.net.me, self.net.sent) = (if go == Go::Host { "host".into() } else { String::new() }, None);
        // M120: Host and every join go straight to the lobby's select (the code, or how the joining goes, comes into its
        // corner meanwhile)
        self.go(Screen::Chars, out);
        (self.net.first, self.net.joinable, self.net.early) = (true, false, false);
        let cmd = match go {
            Go::Host => {
                // the session dice for a random court (pinned by a bug recording; not the match's RNG)
                self.roll = crate::bug_record::dice();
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
            Screen::Online if self.net.daily.open => self.daily_step(k, out),
            // F57: the list menu's Online page
            Screen::Online if self.on_hosts() => self.hosts_step(k, out),
            // F55: no Online menu any more (its rows went to the Clubhouse and Settings): ○ home
            Screen::Online if k.back => self.online_home(out),
            // F34: the Team up menu over the lobby
            Screen::Lobby if self.net.team.ask => self.team_ask_step(k, out),
            Screen::Lobbies => self.lobbies_step(k, out),
            // B441: the name and the code type in the Mods page's keyboard popup (`osk`) (F55: the name over Settings)
            Screen::Code if !self.net.url => self.online_name_step(k, out),
            Screen::Code => self.code_step(k, out),
            Screen::Lobby if let Some(h) = self.net.ask.filter(|_| !k.back) => {
                // B831: the prompt's own cursor; the lobby's stays put under it
                step_rows(k, ASK_ROWS.len(), &mut self.net.ask_row, out);
                if k.ok {
                    self.answer_ask(h, self.net.ask_row.min(ASK_ROWS.len() - 1), out);
                }
            }
            Screen::Lobby if !self.net.keep.is_empty() => {
                step_rows(k, KEEP_ROWS.len(), &mut self.net.ask_row, out);
                if k.ok || k.back {
                    self.answer_keep(if k.back { NOT_NOW } else { self.net.ask_row.min(KEEP_ROWS.len() - 1) }, out);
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

    /// F53: the Clubhouse's online tile or pill `r`, its players set (`Menu::online_prep`): Match a quick singles
    /// match, Tournament a lobby already on Tournament, Challenge / Gauntlet / Daily a lobby teaming up in that mode,
    /// Find a lobby the open lobbies, Join by code its entry.
    pub(super) fn club_online(&mut self, r: super::home::Row, out: &mut Vec<Effect>) {
        use super::home::Row;
        // B908: a lobby kept open: any online tile opens it again
        if self.reopen_kept(out) {
            return;
        }
        match r {
            // B906: Singles or Doubles first
            Row::Local => self.quick_pick_open(out),
            Row::Tournament => {
                let cup = r == Row::Tournament;
                (self.net.go, self.net.fit, self.doubles) = (Some(if cup { Go::Host } else { Go::Quick }), 0, cup);
                self.online_enter(out);
                if cup {
                    out.push(Effect::Online(Fx::Net(Cmd::Tour(true))));
                    // B825: the lobby's page is the cup's Who's playing?
                    self.cup_open(out);
                    // F76: Singles or Doubles first, as the lobby's Tournament asks
                    self.cup_format_page_open();
                }
            }
            Row::Challenge => self.team_host(Cmd::TeamUp(crate::net::TEAM_CHALLENGE), out),
            Row::Gauntlet => self.team_host(Cmd::TeamUp(crate::net::TEAM_GAUNTLET), out),
            Row::Daily => self.team_host(Cmd::TeamUp(crate::net::daily::TEAM_DAILY), out),
            Row::FindLobby => {
                (self.net.go, self.net.fit) = (Some(Go::Find), 0);
                self.net.list.clear();
                self.net.lobby_page = 0;
                self.go(Screen::Lobbies, out);
                (self.net.finding, self.net.fail) = (crate::net::FINDS, None);
                out.push(Effect::Online(Fx::Net(Cmd::Find)));
            }
            Row::JoinCode => {
                (self.net.go, self.net.from_find) = (None, false);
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
        // F77: the cards and the pills laid out on the page: the arrows go to the nearest one that way
        if k.up || k.down || k.left || k.right {
            let to = find_page::walk(self, k);
            if to != self.sel {
                self.sel = to;
                out.push(Sound(0));
            }
        }
        if (k.ok && self.sel == n + 1) || k.page {
            // B496: discovery can lag or miss a lobby: Join by Code one press away (its row, or □)
            (self.net.go, self.net.from_find) = (None, true);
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
                        self.relay_changed(2, out);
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
        // B838: 3P and 4P of a Gauntlet lobby opened to online are the next rung's computer players, not to edit
        if bot.is_some_and(|i| self.open_held(i)) && (k.prev || k.next || k.page || k.ok || k.kind_prev || k.kind_next) {
            return out.push(Sound(1));
        }
        let rects = self.lobby_rects();
        // B449: a tap on a value's ‹ › halves (✕ with ← or →): back or on
        if let (Some(&Item::Set(i @ 2..)), true) = (items.get(self.sel), k.ok && (k.left || k.right) && !self.resume_locked(Item::Set(2))) {
            return self.change_setting(i, if k.right { 1 } else { -1 }, out);
        }
        // B449: the host's △ (B880: □ is Remove, as on every screen) switches singles / doubles; Start starts
        if k.card && self.net.hosting {
            return match self.net.room.as_ref() {
                // F34: on from Tournament or a team-up lobby, the Team up menu
                Some(_) if self.can_cycle() => self.mode_next(2, out),
                _ => out.push(Sound(1)),
            };
        }
        // B522: a guest's △ (B880) moves its player to the other team instead
        if k.card && !self.net.hosting {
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
        if let Some(i) = self.kickable().filter(|_| k.page) {
            // B523: □ (B880: Remove on every screen) on a guest's card: kick them, once confirmed
            self.ask_kick(i, out);
        } else if let Some(i) = bot.filter(|_| k.page) {
            // B216: □ (B880) takes the computer player off its seat
            out.extend([Sound(1), Effect::Online(Fx::Net(Cmd::Bot(i, None)))]);
        } else if k.back && self.seats[0].is_some_and(|d| d != super::Dev::Open) {
            // concept: ○ steps back one at a time: 1P's pick undone here, 1P off its seat on the select
            // (`step`), then out of the lobby
            self.pick_again(out);
        } else if (k.back || (k.ok && item == Item::Button("Leave"))) && !self.back_out(out) {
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
            } else if self.rejoin(i, out) {
                // B932: resuming, this machine's player back in a saved seat
            } else if self.guest(i).is_some() {
                // a guest's card: □ takes them out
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
            // a guest's pill is Swap team (its △)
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
        let did = code_page::keys_step(self, k, out);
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

    /// Out of the keys: the name's and the relay URL's back on their Settings row (F55; an unsaved URL leaves the relay
    /// as it was), Join by code's back to Find a lobby when opened there (M210), else home.
    fn code_back(&mut self, out: &mut Vec<Effect>) {
        if self.net.url || self.net.naming {
            return self.keys_to_settings(out);
        }
        self.net.status.clear();
        out.push(Effect::Sound(1));
        if self.code_to_find() {
            return;
        }
        // F57: opened from the list menu's Online page: back there
        if !self.hosts_back() {
            self.online_home(out);
        }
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

    /// Out of the lobby (or the select opening it): back to the Clubhouse tile that opened it, or the Gauntlet or
    /// Challenge page it was opened to online from (F55: else home).
    pub(super) fn back_to_online(&mut self, out: &mut Vec<Effect>) {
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
        // F56: opened to online from a page: back on that page, never home on an older Clubhouse tile's way back
        if opened != 0 {
            self.club.came = None;
        }
        // F53: opened from the Clubhouse: back there
        if self.home_from_online(out) {
            return;
        }
        // F27: opened to online from Gauntlet or Challenge: back on its page
        self.open_back(opened, out);
        // F57: opened from the list menu's Online page: back there
        if self.screen == Screen::Online && !self.hosts_back() {
            self.online_home(out);
        }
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
        // B906: and while a quick match still looks for its lobby
        self.quick_flips(dev) || self.screen == Screen::Chars && self.net.hosting && !self.net.started && self.net.edit.is_none() && self.seats[0] == Some(dev) && self.can_cycle()
    }

    /// B392: the host's □ / Tab (or a tap on the mode pill) on the online roster: the lobby to its next mode for
    /// everyone (B792: Singles → Doubles → Tournament → Singles, as the lobby's pill, `Menu::mode_cmd`) (its room comes back and `align` re-seats the select). False: not the host's roster.
    pub(super) fn online_swap(&mut self, dev: super::Dev, out: &mut Vec<Effect>) -> bool {
        // B906: a quick match still looking: the other mode, searched for again
        if self.quick_flips(dev) {
            self.quick_flip(out);
            return true;
        }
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
        // B838, B839: never onto a Gauntlet run's or Challenge match's computer players (a lobby opened to online)
        let r = self.net.room.as_ref()?;
        // F69: nor onto a team-up lobby's hidden 3P or 4P
        r.team_target(p).filter(|&q| q < team_cards::shown(r) && (!open::held_mode(r.team) || r.seats[q].as_ref().is_none_or(crate::net::Seat::human)))
    }

    /// B522: the guest's seat its □ / X moves on the online roster (`dev`'s own; the host's is singles / doubles).
    pub(super) fn online_team(&self, dev: super::Dev) -> Option<usize> {
        if self.screen != Screen::Chars || self.net.hosting || !self.online() {
            return None;
        }
        (0..4).find(|&p| self.seats[p] == Some(dev)).filter(|&p| self.team_target(p).is_some())
    }

    /// B522: the guest's seat its △ moves in the lobby (B880): the chosen card if it's this machine's, else its first.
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

}

/// M125: the id of the lobby's mod with the looks `h` (a pick's, or the host's court), what the store knows it by.
fn looks_id(room: &Room, h: u64) -> Option<&str> {
    room.mods().find(|(_, w)| w.looks == h).map(|(_, w)| w.id.as_str()).or_else(|| room.court_mod.as_ref().filter(|c| c.looks == h).map(|c| c.id.as_str()))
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

/// M22: a listed lobby's build id for the player, "an older version" from a build before the lobby list carried it.
fn other_build(l: &Listing) -> String {
    if l.build.is_empty() { "an older version".into() } else { l.build.clone() }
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
    // B908: the network let go (a local match, online quit): no lobby is kept any more
    if net.is_none() {
        menu.kept_drop();
    }
    if let Some(net) = net {
        for e in net.poll() {
            // B915b: a start while the lobby is kept: stopped, or the lobby left (never a launch from other menus)
            if menu.away_answer(&e, |c| net.send(c)) {
                continue;
            }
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
        // B908: a lobby kept open while on other menus: its events only, nothing of the menus' players sent to it (nor
        // its chat over them)
        net.set_away(menu.lobby_kept());
        if menu.lobby_kept() {
            return super::over::back(&mut menu, held);
        }
        // B281: once the host's wait is over, settled on any screen (stand-ins: no prompt, no cursor moved)
        // B484: on the select and the confirm too, so the other side's mod is fetched (or asked about) while this side
        // still picks, not only once it is back in the lobby
        if matches!(menu.screen, Screen::Lobby | Screen::Chars | Screen::Confirm) || menu.net.room.as_ref().is_some_and(|r| r.stand_in) {
            menu.settle(&args.iso, &net);
        }
        // F77: Join by code looks a full code up as soon as it's typed
        if let Some(code) = code_page::to_peek(&menu) {
            menu.net.peek = Some(code_page::Peek::out(code.clone()));
            net.send(Cmd::Peek(code));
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
    } else if let Some(code) = code_page::to_peek(&menu) {
        // M202: Join by code opened with no network running: the lookup starts one (as Find a lobby's search does)
        code_page::peek_offline(&mut menu, code, &args.iso, &mut commands);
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
/// B925: a pill in the nearest line that way that spans the whole from-pill across the move (a wide tile over both
/// columns) counts as straight on, though its centre sits between the columns.
pub(super) fn pill_step(rects: &[[f32; 4]], from: usize, k: Press) -> usize {
    let (dx, dy) = ((k.right as i32 - k.left as i32) as f32, (k.down as i32 - k.up as i32) as f32);
    let centre = |[x, y, w, h]: [f32; 4]| (x + w / 2.0, y + h / 2.0);
    let Some(&f) = rects.get(from) else { return 0 };
    let (fx, fy) = centre(f);
    // (along, sideways, spans the from-pill) of each pill that way
    let that_way = |&(i, &r): &(usize, &[f32; 4])| {
        let (ax, ay) = (centre(r).0 - fx, centre(r).1 - fy);
        let along = ax * dx + ay * dy;
        let o = if dy != 0.0 { 0 } else { 1 };
        let spans = r[o] <= f[o] + 0.5 && r[o] + r[o + 2] >= f[o] + f[o + 2] - 0.5;
        // ←→ keep to the row
        (along > 1.0 && (dx == 0.0 || ay.abs() < r[3])).then_some((along, (ax * dy - ay * dx).abs(), spans, i))
    };
    let ways: Vec<_> = rects.iter().enumerate().filter_map(|e| that_way(&e)).collect();
    let nearest = ways.iter().map(|w| w.0).fold(f32::INFINITY, f32::min);
    let cost = |&(along, side, spans, _): &(f32, f32, bool, usize)| along + if spans && along <= nearest + 1.0 { 0.0 } else { 2.0 * side };
    ways.iter().min_by(|a, b| cost(a).total_cmp(&cost(b))).map_or(from, |w| w.3)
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
    // F57: the list menu's Online page
    if menu == "online-hosts" {
        m.net.hosts = Some(0);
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
        (m.net.url, m.net.entry) = (true, "https://relay.example.org".into());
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
    // B936a: `HST_MODE_MENU=1` beside `HST_MENU=lobby`: the host's Mode (△) menu up over a Tournament lobby
    if menu == "lobby" && std::env::var_os("HST_MODE_MENU").is_some() {
        (m.net.hosting, m.net.room.as_mut().unwrap().tour) = (true, true);
        m.mode_next(2, &mut Vec::new());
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
        // B933: a saved match's lobby is hosted from the Continue screen
        m.club.came = Some(super::home::Row::Continue);
        m.sel = m.items().iter().position(|it| *it == Item::Button("Match")).unwrap_or(0);
    }
    // B838: a Gauntlet run opened to online, the buddy in 2P, 3P and 4P the next rung's computer players
    if menu == "lobby-gauntlet" {
        open::sample(m, crate::net::TEAM_GAUNTLET);
    }
    // B839: the same from a Challenge match
    if menu == "lobby-challenge" {
        open::sample(m, crate::net::TEAM_CHALLENGE);
    }
    // F69: a Daily challenge team-up lobby: 1P's and 2P's cards only
    if menu == "lobby-daily" {
        team_cards::sample(m);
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
    m.net.list = (0..3).map(|i| Listing { id: format!("{i}"), name: format!("Lobby {i}"), doubles: i != 1, court: i, taken: 1 + i % 2, seats: if i != 1 { 4 } else { 2 }, time: 0, code: String::new(), build: build(i), rules: String::new(), faces: vec![(3 * i) as u8, crate::net::NO_FACE], mods: (2 - i.min(2)) as u8, sets: (i % 2) as u8, games: 4, lone: false }).collect();
    // M203: the hosts' round trips, the last one's not measured
    m.net.pings = [("0".to_string(), 35), ("1".to_string(), 80)].into();
    // B236: the loading, empty and failed states
    match menu.as_str() {
        "lobbies-searching" | "lobbies-none" | "lobbies-failed" => m.net.list.clear(),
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
        // F77: Join by code with a whole code typed, its lookup answered: the listed lobby's card, or none under it
        "code-found" | "code-none" => {
            m.net.entry = "K7QX".into();
            let id = (menu == "code-found").then(|| "0".to_string());
            m.net.peek = Some(code_page::Peek { code: "K7QX".into(), id: Some(id), failed: None });
            m.sel = osk::DONE;
        }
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
        // F55: Settings' name and relay URL keys, no lobby up (they'd be locked)
        "name" | "relay-url" => m.net.room = None,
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
    // B905: the menu mode into the match debug report
    crate::debug_report::started_from(super::report_mode::online(&room));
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
                    (m.net.keep, m.net.ask_row) = (fetched, 0);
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

/// B823: the network this frame already started gets `c` (after the courts and seat, as a running one does for a
/// host or join); with none yet, one starts with `cfg` and gets all three.
fn start_or_send(w: &mut World, cfg: Online, [courts, seat, c]: [Cmd; 3]) {
    let started = w.get_resource::<Net>().is_none();
    if started {
        w.insert_resource(Net::start(cfg));
    }
    let n = w.resource::<Net>();
    if started || matches!(c, Cmd::Host(_) | Cmd::Join(..) | Cmd::Quick(_)) {
        n.send(courts);
        n.send(seat);
    }
    n.send(c);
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
                let (courts, seat) = (Cmd::Courts(menu.court_mod_ids()), Cmd::Seat(rejoin_seat(menu, &c)));
                // B823: the resource lands only when the commands run, so several network effects in one frame would
                // each start a network of their own; the first starts it, the rest of the frame's go to that one
                commands.queue(move |w: &mut World| start_or_send(w, cfg, [courts, seat, c]));
            }
        },
        Fx::Off => {
            // B908: online quit: a kept lobby ends with the network
            menu.kept_drop();
            commands.remove_resource::<Net>();
        }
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
        Fx::Cfg => {
            menu.net.cfg.get_or_insert_with(|| Online::load(iso));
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
mod tests;
#[cfg(test)]
mod back_pill_tests;
#[cfg(test)]
mod back_pill_local_tests;
#[cfg(test)]
mod kept_tests;
#[cfg(test)]
mod title_tab_tests;
#[cfg(test)]
mod resume_tests;
