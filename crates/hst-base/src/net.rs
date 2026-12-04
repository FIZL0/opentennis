//! Netplay transport and internet lobbies (M2f, `plan/M2.md` → *Hosting and finding games*).
//!
//! Peers are iroh endpoints (QUIC, encrypted, hole punching). No server of ours and none of n0's DNS:
//! - **Addresses** go on the mainline (BitTorrent) DHT as pkarr records (`iroh-mainline-address-lookup`), so a
//!   bare endpoint ID can be dialled.
//! - **Lobby list**: a host announces itself on the fixed infohash [`TOPIC`] (BEP 5, every DHT node supports it)
//!   with a random lobby number as the port, and puts its listing (endpoint ID, name, singles/doubles, court, seats,
//!   time) as a BEP 44 mutable item under the well-known [`BOARD`] key, salted with that number and signed again
//!   with its own endpoint key. Find = `get_peers(TOPIC)`, then each lobby number's listing; listings older than
//!   [`STALE`] are dropped. Republished every [`REPUBLISH`] and on change (B527: 60 s / 150 s, the Halo CE port's
//!   30 s / 90 s halved the requests on the pkarr relay; older builds' 90 s still counts a 60 s republish fresh).
//! - **LAN** (M2j): every endpoint also advertises itself by mDNS (service [`MDNS`]), so bare IDs resolve on a shared
//!   network with no internet (a router, or one phone's hotspot with no mobile data); a host puts its listing in the
//!   mDNS record's user data too, and Find lists those first, before the DHT has answered (or with no internet at all).
//! - **Board slots** (B116), which the browser reaches too: [`SLOTS`] well-known keys (public seeds, like the short
//!   codes') each hold one listing with its short code, read and written on the DHT natively and through the pkarr
//!   relay in the browser. A host takes the first slot that's free, stale or its own; Find reads them all.
//! - **Relay** for when hole punching fails: n0's public relays, your own `iroh-relay`, or none (LAN only).
//! - **Code / link**: the host's [`EndpointTicket`] (ID + relay + direct addresses, its LAN ones included), needs no
//!   discovery at all.
//!
//! The lobby protocol (ALPN [`ALPN`]): the joiner opens a stream and sends [`Msg::Hello`] (build, its 1–3 local
//! players' picks, its player's name); the host answers [`Msg::Room`] (seated) or [`Msg::Refused`], sends `Room` again
//! on every change (a guest's [`Msg::Prepared`] marks it ready) and [`Msg::Start`] at the end of a countdown (B215,
//! `Room::count`: every guest ready, or the host's Start; a peer's [`Msg::Cancel`] or un-ready stops it), the open
//! seats then to the computer ([`CPU`]). Mid-match, a joiner with the same build takes a seat whose
//! peer went silent ([`Msg::Away`]) and gets `Start` with `rejoin` set (B196, `play/recover.rs`); one
//! back from a refresh or crash says its old seat in the Hello (M126, [`rejoin`]). Messages are JSON, a u32 length before each.
//!
//! The app talks to this through [`Net`]: commands in, [`Event`]s out; the network runs on its own tokio thread (in the browser: a task on the page's event loop, relays only).
//! `hst net host|find|quick|join …` drives the same thing from a terminal (two machines, no menus).

use std::sync::mpsc;
use n0_future::time::{Duration, SystemTime};

#[cfg(not(target_arch = "wasm32"))]
use iroh::address_lookup::AddrFilter;
use iroh::endpoint::{Connection, RecvStream, SendStream, presets};
use iroh::{Endpoint, EndpointAddr, EndpointId, RelayMode, RelayUrl, SecretKey};
#[cfg(not(target_arch = "wasm32"))]
use iroh::Signature;
#[cfg(not(target_arch = "wasm32"))]
use iroh_mainline_address_lookup::DhtAddressLookup;
use iroh::endpoint_info::UserData;
#[cfg(not(target_arch = "wasm32"))]
use iroh_mdns_address_lookup::{DiscoveryEvent, MdnsAddressLookup};
use iroh_tickets::endpoint::EndpointTicket;
use n0_future::StreamExt;
#[cfg(not(target_arch = "wasm32"))]
use n0_mainline::{Dht, Id, MutableItem, SigningKey};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc as amp;

use crate::handshake::Handshake;

pub mod rtc;
pub mod keeper;
pub mod rejoin;
pub mod player;
/// F41: the Daily challenge's online leaderboard.
pub mod daily;

pub const ALPN: &[u8] = b"hst/lobby/1";
#[cfg(not(target_arch = "wasm32"))]
/// The lobby list's infohash (any 20 bytes; these spell it).
const TOPIC: &[u8; 20] = b"hst-remaster-lobby/1";
#[cfg(not(target_arch = "wasm32"))]
/// The listings' shared BEP 44 key (its secret is public on purpose: anyone may list; the endpoint signature inside
/// says who wrote a listing).
const BOARD: &[u8; 32] = b"hot-shots-tennis-remaster-lobby1";
#[cfg(not(target_arch = "wasm32"))]
/// The mDNS service name (`<id>._hst._udp.local`), so only our endpoints answer.
const MDNS: &str = "hst";
/// The LAN listing's prefix in the mDNS user data.
const LAN_TAG: &str = "hst1";
#[cfg(not(target_arch = "wasm32"))]
/// How long Find listens on the LAN before it shows what it has (mDNS answers come within a second or two).
const LAN_WAIT: Duration = Duration::from_secs(3);
const REPUBLISH: Duration = Duration::from_secs(60);
const STALE: u64 = 150;
/// B518: the shortest gap between two of a host's lobby listings outside a republish.
const LIST_GAP: Duration = Duration::from_secs(10);
/// The build peers must share (M22: the handshake's, version and commit; M142 checks the disc pack with it at the door).
fn our_build() -> &'static str {
    crate::handshake::build()
}

/// M22: why a guest of another build is turned away (at its Hello, before any seat or pick), for the guest to read.
pub fn version_differs(host: &str, you: &str) -> String {
    format!("a different version of the game (host {host}, you {you}). Update so you both have the same one.")
}

// ---------------------------------------------------------------- settings

/// Which relay to fall back on when hole punching fails.
#[derive(Clone, Debug, PartialEq)]
pub enum Relay {
    /// n0's free public relays.
    N0,
    /// Your own `iroh-relay` (README → *Online play*).
    Own(String),
    /// None: LAN only (and direct internet when both sides can hole punch).
    Off,
}

/// `online.txt` beside the disc image: `name = …` (this player's name, shown on their lobby seats; a host's lobby is
/// listed under it), `relay = n0 | own | off`, `relay_url = https://…`, `private = yes | no` (B213: Host's last choice),
/// `code_server = https://…` (B529: own pkarr relay for short codes, empty = [`OWN`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Online {
    pub name: String,
    pub relay: Relay,
    pub relay_url: String,
    /// B213: the host's last Public/Private choice (Host opens the lobby with it).
    pub private: bool,
    pub code_server: String,
}

impl Default for Online {
    fn default() -> Self {
        Online { name: "Player".into(), relay: Relay::N0, relay_url: String::new(), private: false, code_server: String::new() }
    }
}

impl Online {
    pub fn path(iso: &str) -> std::path::PathBuf {
        crate::store::path(iso, "online.txt")
    }

    pub fn load(iso: &str) -> Online {
        let o = Online::parse(&crate::store::read_to_string(Online::path(iso)).unwrap_or_default());
        *CODE_SERVER.write().unwrap() = o.code_server.trim_end_matches('/').to_string();
        o
    }

    pub fn parse(text: &str) -> Online {
        let mut o = Online::default();
        let mut relay = "n0".to_string();
        for (k, v) in text.lines().filter_map(|l| l.split('#').next()?.split_once('=')) {
            let v = v.trim().to_string();
            match k.trim() {
                "name" if !v.is_empty() => o.name = v.chars().take(24).collect(),
                "relay" => relay = v,
                "relay_url" => o.relay_url = v,
                "private" => o.private = v == "yes",
                "code_server" => o.code_server = v,
                _ => {}
            }
        }
        o.relay = match relay.as_str() {
            "off" => Relay::Off,
            "own" => Relay::Own(o.relay_url.clone()),
            _ => Relay::N0,
        };
        o
    }

    pub fn text(&self) -> String {
        let relay = match self.relay {
            Relay::N0 => "n0",
            Relay::Own(_) => "own",
            Relay::Off => "off",
        };
        let code = if self.code_server.is_empty() { String::new() } else { format!("code_server = {}\n", self.code_server) };
        format!("name = {}\nrelay = {relay}\nrelay_url = {}\nprivate = {}\n{code}", self.name, self.relay_url, if self.private { "yes" } else { "no" })
    }

    /// The next relay choice: n0, Off, then own only once a `relay_url` is set (the menu's Custom... comes after the
    /// last of them, B323).
    pub fn next_relay(&mut self) {
        self.relay = match self.relay {
            Relay::N0 => Relay::Off,
            Relay::Off if !self.relay_url.is_empty() => Relay::Own(self.relay_url.clone()),
            Relay::Off | Relay::Own(_) => Relay::N0,
        };
    }

    /// B323: this player's own relay from now on (`url` checked by [`relay_url`]).
    pub fn set_own(&mut self, url: String) {
        self.relay = Relay::Own(url.clone());
        self.relay_url = url;
    }
}

/// B323: a typed relay URL as the endpoint will dial it, or why it can't be one: http(s) with a host (iroh's
/// `RelayUrl` parsing, so what's accepted here binds).
pub fn relay_url(s: &str) -> Result<String, String> {
    let u = s.trim().parse::<RelayUrl>().map_err(|e| e.to_string())?;
    match u.scheme() {
        "http" | "https" if u.host_str().is_some_and(|h| !h.is_empty()) => Ok(u.to_string()),
        "http" | "https" => Err("no host".into()),
        s => Err(format!("{s}: not http or https")),
    }
}

// ---------------------------------------------------------------- lobby data

/// One local player's pick: disc character (a mod's donor) and costume, and a mod's gameplay data (M2i).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pick {
    pub char: usize,
    pub costume: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#mod: Option<Box<crate::mods_online::Wire>>,
    /// Drawn by the Random card: the lobby shows "Random", not who it drew (the mod still streams as any).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub random: bool,
    /// B370: the select's hand toggle (Select / −): the match plays the character with the other hand
    /// (`--swap-hands`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub swap: bool,
    /// B40g3: the player's Set Handicap (0 none, 1 or 2 weights, `--handicap`). Only the host sets it
    /// ([`Cmd::Handicap`]): the seat keeps it through its peer's new picks, and a guest's own picks come in without one.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub handicap: u8,
}

fn is_zero(h: &u8) -> bool {
    *h == 0
}

impl Pick {
    pub fn disc(char: usize, costume: usize) -> Pick {
        Pick { char, costume, r#mod: None, random: false, swap: false, handicap: 0 }
    }
}

/// A taken seat: whose peer (endpoint ID) and their pick.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Seat {
    pub peer: String,
    pub pick: Pick,
}

/// Serde's skip for a zero `u8`.
fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

/// The peer name of a seat the computer plays (the open seats when the host starts).
pub const CPU: &str = "cpu";

impl Seat {
    /// A person plays it (on some peer), not the computer.
    pub fn human(&self) -> bool {
        self.peer != CPU
    }
}

/// A lobby as the host keeps it: seats in menu order (1P..4P), `None` open.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Room {
    pub name: String,
    pub doubles: bool,
    pub court: usize,
    pub sets: usize,
    pub games: i32,
    pub umpire: u8,
    pub seats: Vec<Option<Seat>>,
    /// M8f3: the host's umpire mod (id, name); `umpire` is its donor, whose word lengths time the calls on every
    /// peer. A peer with the mod installed hears it (`--umpire-mod-id`), one without hears the donor. None in a
    /// vanilla lobby (`netplay::flags`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub umpire_mod: Option<(String, String)>,
    /// M8f8: the host's court mod; `court` is its layout court, the one the match plays on every peer (collision,
    /// judging, the chair). A peer with the mod installed draws and hears it (`--court-mod-id`), one without fetches
    /// its looks from the host as a pick's (or plays the plain disc court). None in a vanilla lobby (`netplay::flags`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub court_mod: Option<crate::mods_online::CourtWire>,
    /// The host picked Random: `court` (and `court_mod`) is what it drew, but every lobby shows Random.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub random: bool,
    /// Set by the host at the start (M2g): the match's seed (the weather generator's, `main.rs`) and the input delay
    /// in ticks, from the slowest guest's measured round trip.
    #[serde(default)]
    pub seed: u32,
    #[serde(default)]
    pub delay: u32,
    /// Lockstep (M2g) instead of rollback (M2h): the host's `HST_NET_LOCKSTEP`.
    #[serde(default)]
    pub lockstep: bool,
    /// Counts the line-up's changes: a peer's [`Msg::Ready`] is for one line-up.
    #[serde(default)]
    pub ver: u32,
    /// Each peer's player name (its Hello's), and the guests who said they're ready (the host always is).
    #[serde(default)]
    pub names: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub ready: std::collections::BTreeSet<String>,
    /// B195: peers seated but still on the lobby's character select (their seats hold placeholder picks).
    #[serde(default)]
    pub picking: std::collections::BTreeSet<String>,
    /// B196: this machine comes back into a match under way (its state follows in `Msg::Restart`).
    #[serde(default)]
    pub rejoin: bool,
    /// B201: each peer's players on the lobby's character select as they choose, in the order of the seats it holds.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub live: std::collections::BTreeMap<String, Vec<Live>>,
    /// B215: the start's countdown, seconds left (0: none running), as the host counts it.
    #[serde(default)]
    pub count: u32,
    /// B213: not listed (no DHT listing, no mDNS listing, so Find and Quickplay never see it): only a code joins.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub private: bool,
    /// B281: peers with a mod they haven't chosen to download or not; after Start, the seconds left for them to
    /// choose (0: no wait running), and the wait being over (a mod not chosen plays as its stand-in).
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub deciding: std::collections::BTreeSet<String>,
    #[serde(default)]
    pub wait: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stand_in: bool,
    /// A vanilla lobby: the host allows no mods, so every seat plays a disc character (mod picks are refused).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub vanilla: bool,
    /// The host turned the shot markers (the red and yellow landing marks) off for everyone.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_marks: bool,
    /// F32b: the match slot that serves first (`--first-server`), drawn by the host at the start
    /// (`Room::draw_first_server`) so every machine opens the match with the same server.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub first_server: u8,
    /// B322: the host's short code once it's online (empty until then, or with none), so a guest's lobby shows the
    /// same code and link as the host's and can pass the lobby on. Never the long ticket (B224).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub short: String,
    /// B370: each guest's last round trip to the host (ms, by peer), for the lobby's cards.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub ping: std::collections::BTreeMap<String, u32>,
    /// B733: how each guest's connection to the host goes (direct, or through a relay when hole punching failed),
    /// beside its `ping` on the lobby's cards.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub path: std::collections::BTreeMap<String, PathKind>,
    /// B450: each peer's installed court mods (ids, its Hello's): the host's court picker offers only those every
    /// peer has.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub courts: std::collections::BTreeMap<String, Vec<String>>,
    /// M95: each peer's platform and input (its Hello's, then its `Msg::Device`), for the icons by its name.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub devices: std::collections::BTreeMap<String, crate::device::Device>,
    /// M122: peers still downloading a mod's looks, and how far (percent, all of them together), so every player sees
    /// why one isn't ready yet.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub fetching: std::collections::BTreeMap<String, u8>,
    /// M161: the start (the host's Start, or everyone ready) waits for `fetching` to empty: no countdown until every
    /// player has their downloads; a download that begins during the countdown stops it and waits again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub held: bool,
    /// M171: the rules the lobby plays, its host's disc's (`handshake::rules`: "us", "jp", "eu"; empty: unknown), and
    /// the host's gameplay digest, which a guest's disc with the host's data over it must match (crossplay).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rules: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sim: Option<u64>,
    /// M176: the match's ticks a second, the host's Match Speed (`match_speed`; 0: the default 60).
    #[serde(default, skip_serializing_if = "hz_unset")]
    pub hz: u32,
    /// M197: an unfinished match the host saved when the players went back to the lobby after a drop, offered to resume.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resume: Option<Resume>,
    /// M197: each guest's player id (its Hello's, `net::player`), by peer: the host's own, never sent.
    #[serde(skip)]
    pub ids: std::collections::BTreeMap<String, String>,
    /// F9: the lobby plays a tournament (the host's Singles / Doubles / Tournament): its seats are the people entered.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tour: bool,
    /// F9: the tournament's cup as the host drew it (`play::tournament::Cup`'s text; empty: not drawn). Once drawn,
    /// nobody else joins.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cup: String,
    /// B829: the host's Who's playing? before its draw (the menu's own text; empty: none), so a guest sees the names
    /// the host typed and its rules. Unlike `cup`, it keeps the lobby open to joins.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub setup: String,
    /// F34: the lobby teams up against the computer (the host's Team up): 0 not, [`TEAM_GAUNTLET`] or
    /// [`TEAM_CHALLENGE`]. Its people play doubles on one side, sharing one run.
    #[serde(default, skip_serializing_if = "team_off")]
    pub team: u8,
    /// F34: the team-up run as the host's menu has it (its own text; empty: none under way).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub run: String,
}

/// F34: a team-up lobby's two modes (`Room::team`).
pub const TEAM_GAUNTLET: u8 = 1;
pub const TEAM_CHALLENGE: u8 = 2;
/// F69: the people a team-up lobby takes (one side of a doubles match).
pub const TEAM_PEOPLE: usize = 2;

fn team_off(t: &u8) -> bool {
    *t == 0
}

/// M197: the unfinished match a lobby can resume: the line-up it was saved with (seats, court, rules), how it stood,
/// and whether the host chose to resume it (on: the settings are the save's, locked, and Start waits for every player
/// of it back in their seats) or to play a new match.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Resume {
    /// How it stands, for the lobby's chip ("3-5 · 40-40 · Ace to serve").
    pub chip: String,
    /// The games of the set ("3-5"), for the picker's "Resume 3-5".
    pub score: String,
    pub on: bool,
    /// The lobby as the match had it (a rejoiner's peer moved over once it's back).
    pub saved: Box<Room>,
}

impl Resume {
    /// The saved line-up's seats a person played (seat, its player).
    fn people(&self) -> impl Iterator<Item = (usize, &Seat)> {
        self.saved.seats.iter().enumerate().filter_map(|(i, s)| Some((i, s.as_ref().filter(|s| s.human())?)))
    }

    /// The saved player `peer`'s name.
    pub fn name(&self, peer: &str) -> String {
        self.saved.names.get(peer).cloned().unwrap_or_else(|| short(peer).into())
    }
}

impl Room {
    /// M197: the host chose to resume the saved match.
    pub fn resuming(&self) -> bool {
        self.resume.as_ref().is_some_and(|r| r.on)
    }

    /// M197: the saved match's seats whose player isn't back in them yet (seat, the saved peer).
    pub fn waiting(&self) -> Vec<(usize, String)> {
        let Some(r) = self.resume.as_ref() else { return Vec::new() };
        r.people().filter(|(i, s)| self.seats.get(*i).and_then(Option::as_ref).is_none_or(|n| n.peer != s.peer)).map(|(i, s)| (i, s.peer.clone())).collect()
    }

    /// M197: the saved match's players back in their seats, of all its players (people, not the computer).
    pub fn back_of(&self) -> (usize, usize) {
        let all = self.resume.as_ref().map_or(0, |r| r.people().count());
        (all - self.waiting().len(), all)
    }

    /// M197: Start can go: not resuming, or every player of the saved match back in their seat.
    pub fn resume_ready(&self) -> bool {
        !self.resuming() || self.waiting().is_empty()
    }

    /// M197: the seats kept for the saved match's players not back yet (nobody else takes them).
    fn kept(&self) -> Vec<usize> {
        if self.resuming() { self.waiting().into_iter().map(|(i, _)| i).collect() } else { Vec::new() }
    }

    /// M197: resume the saved match or not; false (no change) with none, or for resuming with someone seated who
    /// wasn't in it. On: the save's court, rules and line-up (its computer seats; everyone of it still here in their
    /// own seat, with their own pick; the others' seats kept). Off: the save's computer seats open again.
    fn resume_on(&mut self, on: bool) -> bool {
        let Some(saved) = self.resume.as_ref().map(|r| (*r.saved).clone()) else { return false };
        if on {
            let theirs = |p: &str| saved.seats.iter().flatten().any(|s| s.peer == p);
            if self.seats.iter().flatten().any(|s| s.human() && !theirs(&s.peer)) {
                return false;
            }
            (self.doubles, self.court, self.court_mod, self.random) = (saved.doubles, saved.court, saved.court_mod.clone(), saved.random);
            (self.umpire, self.umpire_mod, self.sets, self.games) = (saved.umpire, saved.umpire_mod.clone(), saved.sets, saved.games);
            (self.vanilla, self.no_marks) = (saved.vanilla, saved.no_marks);
            self.seats = saved.seats.iter().map(|s| s.clone().filter(|s| !s.human() || self.names.contains_key(&s.peer))).collect();
            let seated: Vec<String> = self.seats.iter().flatten().map(|s| s.peer.clone()).collect();
            self.picking.retain(|p| !seated.contains(p));
        } else {
            for s in &mut self.seats {
                if s.as_ref().is_some_and(|s| !s.human()) {
                    *s = None;
                }
            }
        }
        self.resume.as_mut().unwrap().on = on;
        self.ready.clear();
        self.ver += 1;
        true
    }

    /// M197: `peer` (player id `id`, named `name`) joining while resuming: if it's a player of the saved match not
    /// here, it is that player back (the save's seats move over to it): the seats to give it back.
    fn returning(&mut self, peer: &str, id: Option<&str>, name: &str) -> Vec<usize> {
        let (Some(id), true) = (id, self.resuming()) else { return Vec::new() };
        let r = self.resume.as_ref().unwrap();
        let Some(old) = r.people().map(|(_, s)| s.peer.clone()).find(|p| r.saved.ids.get(p).is_some_and(|i| i == id) && !self.names.contains_key(p)) else { return Vec::new() };
        let r = self.resume.as_mut().unwrap();
        r.saved.rejoined(&old, peer, name);
        r.people().filter(|(_, s)| s.peer == peer).map(|(i, _)| i).collect()
    }

    /// M197: the returning `peer`'s seats that are its saved ones get its saved picks.
    fn saved_picks(&mut self, peer: &str) {
        let Some(r) = self.resume.as_ref() else { return };
        for (i, s) in self.seats.iter_mut().enumerate() {
            if let (Some(s), Some(Some(was))) = (s.as_mut(), r.saved.seats.get(i))
                && s.peer == peer
                && was.peer == peer
            {
                s.pick = was.pick.clone();
            }
        }
    }

    /// M197: the match's line-up at a resumed start: the save's seats, every player in their own.
    fn resume_seats(&mut self) {
        if let Some(r) = self.resume.as_ref().filter(|r| r.on) {
            self.seats = r.saved.seats.clone();
        }
    }
}

fn hz_unset(n: &u32) -> bool {
    *n == 0
}

/// B281: how long the host's Start waits for a player still choosing whether to download a mod (ms; tests shorten it).
pub static DECIDE_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(10_000);

/// B201: one player's place on the character select, live: the disc character hovered (a mod's donor, with the mod's
/// id and name), the costume, and whether they're ready on it. Only for showing; the match takes the seats' picks.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Live {
    pub char: usize,
    pub costume: usize,
    pub ready: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#mod: Option<String>,
    /// B234: the mod's own name, for peers that don't have it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// B370: the hand toggle and the Random card, as they change (the lobby's cards follow them).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub swap: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub random: bool,
    /// B371: the player's own name (`main_menu::names`), "" for none: shown in place of "1P".."4P".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub player: String,
}

impl Room {
    /// M176: the match's ticks a second (60 where the host sent none).
    pub fn match_hz(&self) -> u32 {
        if self.hz == 0 { 60 } else { crate::match_speed::valid(self.hz) }
    }

    pub fn open(&self) -> usize {
        self.seats.iter().filter(|s| s.is_none()).count()
    }

    /// F69: a team-up room takes two people at most (its other side is the computer's): whether `more` people more
    /// would pass that.
    pub fn team_full(&self, more: usize) -> bool {
        self.team != 0 && self.seats.iter().flatten().filter(|s| s.human()).count() + more > TEAM_PEOPLE
    }

    /// B201: seat `i`'s player's live place on the select (its peer's k-th held seat's), if its peer sent one.
    pub fn live_of(&self, i: usize) -> Option<&Live> {
        let peer = &self.seats.get(i)?.as_ref()?.peer;
        let k = self.seats[..i].iter().flatten().filter(|s| s.peer == *peer).count();
        self.live.get(peer)?.get(k)
    }

    /// B201: the host's computer player in open (or computer) seat `i`, or the seat opened again (`None`); false (no
    /// change) for a person's seat.
    fn bot(&mut self, i: usize, pick: Option<Pick>) -> bool {
        if self.seats.get(i).is_none_or(|s| s.as_ref().is_some_and(Seat::human)) {
            return false;
        }
        // B40g3: a computer picked again keeps its handicap
        let handicap = self.seats[i].as_ref().map_or(0, |s| s.pick.handicap);
        self.seats[i] = pick.map(|pick| Seat { peer: CPU.into(), pick: Pick { handicap, ..pick } });
        self.ver += 1;
        true
    }

    /// B523: seats `a` and `b` can trade players: two seats, not both open, not one peer's two (its players are its
    /// seats in order, so only their picks would trade), and every peer's seats keep their order (its k-th player
    /// stays in its k-th seat, as `live_of` and each peer's own players go by that).
    pub fn can_swap(&self, a: usize, b: usize) -> bool {
        let n = self.seats.len();
        if a == b || a >= n || b >= n {
            return false;
        }
        let (pa, pb) = (self.seats[a].as_ref().map(|s| s.peer.as_str()), self.seats[b].as_ref().map(|s| s.peer.as_str()));
        if pa.is_none() && pb.is_none() || pa == pb && pa.is_some_and(|p| p != CPU) {
            return false;
        }
        let mut after = self.seats.clone();
        after.swap(a, b);
        let order = |seats: &[Option<Seat>], peer: &str| seats.iter().flatten().filter(|s| s.peer == peer).map(|s| s.pick.clone()).collect::<Vec<_>>();
        [pa, pb].into_iter().flatten().filter(|p| *p != CPU).all(|p| order(&self.seats, p) == order(&after, p))
    }

    /// B40g3: the host's Set Handicap for the player in seat `i` (`h` 0..=2 weights); false (no change) for an open
    /// seat, a level past two or the one it has.
    fn set_handicap(&mut self, i: usize, h: u8) -> bool {
        match self.seats.get_mut(i).and_then(Option::as_mut) {
            Some(s) if h <= 2 && s.pick.handicap != h => {
                s.pick.handicap = h;
                self.ver += 1;
                true
            }
            _ => false,
        }
    }

    /// B523: seats `a` and `b`'s players traded (`can_swap`); false (no change) if they can't.
    fn swap(&mut self, a: usize, b: usize) -> bool {
        if !self.can_swap(a, b) {
            return false;
        }
        self.seats.swap(a, b);
        self.ver += 1;
        true
    }

    /// B201: singles or doubles, the taken seats (people and computer) first in order; false (no change) if they
    /// don't fit.
    fn set_doubles(&mut self, doubles: bool) -> bool {
        let taken: Vec<Seat> = self.seats.iter().flatten().cloned().collect();
        let n = if doubles { 4 } else { 2 };
        if doubles == self.doubles || taken.len() > n {
            return false;
        }
        self.doubles = doubles;
        self.seats = taken.into_iter().map(Some).chain(std::iter::repeat(None)).take(n).collect();
        self.ver += 1;
        true
    }

    /// F9: the lobby to a tournament (four seats, one per person entered) or out of one (back to singles when
    /// everyone seated fits in two); false if nothing changed.
    fn set_tour(&mut self, on: bool) -> bool {
        if on == self.tour {
            return false;
        }
        self.tour = on;
        self.set_doubles(on);
        if !on {
            self.cup.clear();
            self.setup.clear();
        }
        self.ver += 1;
        true
    }

    /// F34: the lobby to team-up mode `mode` (doubles, out of a tournament, no run yet) or out of it (`0`: back to
    /// singles when everyone seated fits in two); false if nothing changed.
    fn set_team(&mut self, mode: u8) -> bool {
        if mode == self.team {
            return false;
        }
        self.team = mode;
        self.run.clear();
        if mode != 0 {
            self.tour = false;
            self.cup.clear();
            self.setup.clear();
        }
        self.set_doubles(mode != 0);
        self.ver += 1;
        true
    }

    /// F34: out of team-up mode, as singles / doubles or Tournament take the lobby; false if it wasn't in it.
    fn leave_team(&mut self) -> bool {
        self.run.clear();
        std::mem::take(&mut self.team) != 0
    }

    /// F34: the team-up run's text (empty: none); false if unchanged. Once a run is under way only its line-ups say
    /// who's in a match, so nobody is left picking on the lobby's own select.
    fn set_run(&mut self, text: String) -> bool {
        if self.team == 0 {
            return false;
        }
        // a run's text (sent again with each line-up) ends the lobby's own picks
        let picks = !text.is_empty() && !self.picking.is_empty();
        if picks {
            self.picking.clear();
        }
        if text == self.run {
            return picks;
        }
        self.run = text;
        true
    }

    /// F9: the cup's text (empty: none); false if unchanged. At the draw the lobby's own picks are over: from then on
    /// only a match's line-up says who picks a character.
    fn set_cup(&mut self, text: String) -> bool {
        if text == self.cup {
            return false;
        }
        if self.cup.is_empty() {
            self.picking.clear();
        }
        self.cup = text;
        true
    }

    /// B829: the host's Who's playing? text before the draw (empty: none); false if unchanged or not a tournament.
    fn set_setup(&mut self, text: &str) -> bool {
        if !self.tour || text == self.setup {
            return false;
        }
        self.setup = text.to_string();
        true
    }

    /// F9: the cup's next match's line-up (`seats` as many as `doubles` has); false (no change) if they don't fit.
    fn lineup(&mut self, doubles: bool, seats: Vec<Option<Seat>>) -> bool {
        if seats.len() != if doubles { 4 } else { 2 } {
            return false;
        }
        (self.doubles, self.seats) = (doubles, seats);
        // a machine with one of its people in the match picks their character on its select first (the others wait);
        // who's back on the Standings (`ready`) stays so until the match starts
        let mut held = std::collections::BTreeMap::<&str, usize>::new();
        for s in self.seats.iter().flatten().filter(|s| s.human()) {
            *held.entry(&s.peer).or_default() += 1;
        }
        self.picking = held.into_iter().filter(|&(_, n)| n == 1).map(|(p, _)| p.to_string()).collect();
        self.ver += 1;
        true
    }

    /// F9: the peers in the lobby who hold no seat in its line-up (they watch the match).
    pub fn watchers(&self) -> Vec<String> {
        self.names.keys().filter(|p| !self.seats.iter().flatten().any(|s| s.peer == **p)).cloned().collect()
    }

    /// B522: the seat a person's player in seat `i` moves to on the other team (seats 0..half are one team, the rest
    /// the other): its first open seat, else its first computer player's (who comes over in trade); `None` if a
    /// person holds every seat there.
    pub fn team_target(&self, i: usize) -> Option<usize> {
        let n = self.seats.len();
        let half = (n / 2).max(1);
        self.seats.get(i)?.as_ref().filter(|s| s.human())?;
        let other: Vec<usize> = if i < half { (half..n).collect() } else { (0..half).collect() };
        let open = other.iter().copied().find(|&j| self.seats[j].is_none());
        open.or_else(|| other.iter().copied().find(|&j| self.seats[j].as_ref().is_some_and(|s| !s.human())))
    }

    /// B522: `peer`'s player in seat `i` to the other team (`team_target`); false (no change) if it isn't `peer`'s or
    /// there's no room.
    fn switch_team(&mut self, peer: &str, i: usize) -> bool {
        if self.seats.get(i).is_none_or(|s| s.as_ref().is_none_or(|s| s.peer != peer)) {
            return false;
        }
        let Some(j) = self.team_target(i) else { return false };
        self.seats.swap(i, j);
        self.ver += 1;
        true
    }

    #[cfg(not(target_arch = "wasm32"))]
    /// Seat `peer`'s picks in the first open seats; false (and no change) if they don't all fit.
    fn take(&mut self, peer: &str, picks: &[Pick]) -> bool {
        self.take_from(peer, picks, &[])
    }

    /// `take`, seats `first` (free ones) filled before the others.
    fn take_from(&mut self, peer: &str, picks: &[Pick], first: &[usize]) -> bool {
        if picks.is_empty() || picks.len() > self.open() {
            return false;
        }
        let rest = (0..self.seats.len()).filter(|i| !first.contains(i));
        let mut free = first.iter().copied().chain(rest).filter(|&i| self.seats[i].is_none()).collect::<Vec<_>>().into_iter();
        for pick in picks {
            // B40g3: the host sets handicaps, a joining peer brings none
            self.seats[free.next().unwrap()] = Some(Seat { peer: peer.into(), pick: Pick { handicap: 0, ..pick.clone() } });
        }
        self.ver += 1;
        true
    }

    /// B195: `peer`'s chosen picks into the seats it holds (same count), its placeholders replaced; false (no
    /// change) if the count differs.
    fn repick(&mut self, peer: &str, picks: &[Pick]) -> bool {
        // concept: one pick more than the seats held: another local player joined the lobby, into the first open seat
        // (the app picks the same one, `Menu::lobby_join_seat`)
        let held = self.seats.iter().flatten().filter(|s| s.peer == peer).count();
        if held > 0 && picks.len() == held + 1 && !self.team_full(1) && let Some(i) = self.seats.iter().position(Option::is_none) {
            self.seats[i] = Some(Seat { peer: peer.into(), pick: Pick { handicap: 0, ..picks[0].clone() } });
        }
        let mut held: Vec<&mut Seat> = self.seats.iter_mut().flatten().filter(|s| s.peer == peer).collect();
        if held.len() != picks.len() || picks.is_empty() {
            return false;
        }
        for (s, p) in held.iter_mut().zip(picks) {
            // B40g3: the seat's handicap is the host's, whatever the peer picks
            s.pick = Pick { handicap: s.pick.handicap, ..p.clone() };
        }
        self.picking.remove(peer);
        self.ready.remove(peer);
        self.ver += 1;
        true
    }

    /// Picks this lobby takes: playable mods (`picks_ok`), and none in a vanilla lobby.
    fn allowed(&self, p: &[Pick]) -> Result<(), String> {
        match self.vanilla && p.iter().any(|p| p.r#mod.is_some()) {
            true => Err("this lobby plays without mods".into()),
            false => picks_ok(p),
        }
    }

    /// Mods allowed or not (vanilla); going vanilla puts each seated mod's donor in its place. False: no change.
    fn set_vanilla(&mut self, vanilla: bool) -> bool {
        if vanilla == self.vanilla {
            return false;
        }
        self.vanilla = vanilla;
        for s in self.seats.iter_mut().flatten() {
            if let Some(w) = s.pick.r#mod.take() {
                // B520: a Random draw stays Random, the hand toggle stays
                s.pick = Pick { random: s.pick.random, swap: s.pick.swap, handicap: s.pick.handicap, ..Pick::disc(w.donor, 0) };
            }
        }
        self.ver += 1;
        true
    }

    /// The mods' looks (pack hashes) in the seats, and who brought each.
    pub fn mods(&self) -> impl Iterator<Item = (&Seat, &crate::mods_online::Wire)> {
        self.seats.iter().flatten().filter_map(|s| Some((s, s.pick.r#mod.as_deref()?)))
    }

    /// Every mod pick one this game can play.
    fn check(&self) -> Result<(), String> {
        self.mods().try_for_each(|(_, w)| w.check())
    }

    /// Every guest in the seats has said they're ready.
    pub fn all_ready(&self) -> bool {
        self.seats.iter().flatten().all(|s| s.peer == "host" || !s.human() || self.ready.contains(&s.peer))
    }

    /// B215: a guest in, every person's seat picked and ready: the countdown starts by itself. B292: only with no
    /// seat open (otherwise the host's Start, the open seats going to the computer).
    fn all_set(&self) -> bool {
        self.open() == 0 && self.picking.is_empty() && self.all_ready() && self.seats.iter().flatten().any(|s| s.peer != "host" && s.human())
    }

    /// F32b: the match slot that serves first, Random by `dice` among the players on court when both sides have a
    /// person (`first_serve::random`), else 1P (the original's). Online has no Offbeat rule to choose one.
    pub fn draw_first_server(&self, dice: u64) -> u8 {
        let human: Vec<bool> = self.seats.iter().map(|s| s.as_ref().is_some_and(Seat::human)).collect();
        crate::first_serve::random(&human, self.doubles, dice).map_or(0, |p| crate::first_serve::slot_of(p, self.doubles))
    }

    /// The open seats to the computer: disc characters nobody picked, drawn at random by the match's `seed`.
    fn bots(&mut self) {
        let taken: Vec<usize> = self.seats.iter().flatten().map(|s| s.pick.char).collect();
        let mut free: Vec<usize> = (0..14).filter(|c| !taken.contains(c)).collect();
        let mut x = self.seed as u64;
        for s in self.seats.iter_mut().filter(|s| s.is_none()) {
            // ponytail: an LCG step per seat is plenty for picking a stand-in
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let c = if free.is_empty() { 0 } else { free.swap_remove((x >> 33) as usize % free.len()) };
            *s = Some(Seat { peer: CPU.into(), pick: Pick::disc(c, 0) });
        }
    }

    /// B196: player `old` is back as peer `new` (named `name`): their seats and name move over.
    pub fn rejoined(&mut self, old: &str, new: &str, name: &str) {
        if let Some(id) = self.ids.remove(old) {
            self.ids.insert(new.into(), id);
        }
        for s in self.seats.iter_mut().flatten().filter(|s| s.peer == old) {
            s.peer = new.into();
        }
        self.names.remove(old);
        self.names.insert(new.into(), name.into());
        if let Some(c) = self.courts.remove(old) {
            self.courts.insert(new.into(), c);
        }
        if let Some(d) = self.devices.remove(old) {
            self.devices.insert(new.into(), d);
        }
    }

    /// B196: the lobby after the match, for the players still in: the computer's seats and `away`'s open again,
    /// everyone to say they're ready again.
    pub fn back_to_lobby(&mut self, away: &[String]) {
        for s in &mut self.seats {
            if s.as_ref().is_some_and(|s| s.peer == CPU || away.contains(&s.peer)) {
                *s = None;
            }
        }
        self.names.retain(|p, _| !away.contains(p));
        self.courts.retain(|p, _| !away.contains(p));
        self.devices.retain(|p, _| !away.contains(p));
        self.ids.retain(|p, _| !away.contains(p));
        self.picking.retain(|p| !away.contains(p));
        self.deciding.retain(|p| !away.contains(p));
        self.fetching.retain(|p, _| !away.contains(p));
        self.ready.clear();
        (self.rejoin, self.ver) = (false, self.ver + 1);
    }

    /// B279: the lobby again after a finished match: everyone's seats, picks and the court as they were, nobody ready.
    pub fn again(&mut self) {
        self.ready.clear();
        (self.rejoin, self.ver) = (false, self.ver + 1);
    }

    /// B551: `peer` back on a new connection while its old one still counts: everything of it gone (as `leave`),
    /// the seats it held returned, to be taken back first.
    fn reclaim(&mut self, peer: &str) -> Vec<usize> {
        let held = (0..self.seats.len()).filter(|&i| self.seats[i].as_ref().is_some_and(|s| s.peer == peer)).collect();
        self.leave(peer);
        held
    }

    fn leave(&mut self, peer: &str) {
        self.ver += 1;
        self.ids.remove(peer);
        self.names.remove(peer);
        self.courts.remove(peer);
        self.devices.remove(peer);
        self.ready.remove(peer);
        self.picking.remove(peer);
        self.deciding.remove(peer);
        self.fetching.remove(peer);
        self.live.remove(peer);
        self.held = false;
        for s in &mut self.seats {
            if s.as_ref().is_some_and(|s| s.peer == peer) {
                *s = None;
            }
        }
    }
}

/// A lobby on the list.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Listing {
    pub id: String,
    pub name: String,
    pub doubles: bool,
    pub court: usize,
    pub taken: usize,
    pub seats: usize,
    /// Unix seconds when the host wrote it.
    pub time: u64,
    /// Its short code, on a lobby only the board slots list (B116: a browser host has no DHT or mDNS address, so
    /// it's joined by the code); empty where the ID is dialled.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub code: String,
    /// M22: the host's build id (`handshake::build`); empty from a build before it. Find greys out the others.
    #[serde(default)]
    pub build: String,
    /// M171: the rules it plays (its host's disc's, `Room::rules`), for the list.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rules: String,
    /// M203: the taken seats' characters in menu order, the host's first, for their faces on the lobby's card: a disc
    /// character's number, or [`NO_FACE`] where the finder can't know it (still picking, Random, a mod character).
    #[serde(default, rename = "f", skip_serializing_if = "Vec::is_empty")]
    pub faces: Vec<u8>,
    /// M203: how many mods the lobby plays with (its court, its umpire, the players' mod characters), each fetched by
    /// itself on joining.
    #[serde(default, rename = "m", skip_serializing_if = "is_zero")]
    pub mods: u8,
    /// M206: the set length it plays, as `Room::sets` says it (the menu's choice of sets).
    #[serde(default, rename = "s", skip_serializing_if = "is_zero")]
    pub sets: u8,
    /// M206: the games in a set; 0 where the listing doesn't say (a build before it, or no room left on mDNS).
    #[serde(default, rename = "g", skip_serializing_if = "is_zero")]
    pub games: u8,
}

/// M203: a taken seat whose face a finder can't show ([`Listing::faces`]).
pub const NO_FACE: u8 = u8::MAX;

impl Listing {
    fn of(id: EndpointId, room: &Room) -> Listing {
        let (mut seats, mut taken) = (room.seats.len(), room.seats.len() - room.open());
        // F69: a team-up lobby lists the people's seats only
        if room.team != 0 {
            seats = seats.min(TEAM_PEOPLE);
            taken = room.seats.iter().flatten().filter(|s| s.human()).count().min(seats);
        }
        let (faces, mods) = (Listing::faces_of(room, seats), Listing::mods_of(room));
        Listing { id: id.to_string(), name: room.name.clone(), doubles: room.doubles, court: room.court, taken, seats, time: crate::unix_secs(), code: String::new(), build: our_build().into(), rules: room.rules.clone(), faces, mods, sets: u8::try_from(room.sets).unwrap_or(u8::MAX), games: u8::try_from(room.games.max(0)).unwrap_or(u8::MAX) }
    }

    /// M203: the taken seats' faces, menu order (a team-up lobby's people only, as it lists them), at most `seats`.
    fn faces_of(room: &Room, seats: usize) -> Vec<u8> {
        let face = |s: &Seat| match &s.pick {
            p if p.random || p.r#mod.is_some() || room.picking.contains(&s.peer) => NO_FACE,
            p => u8::try_from(p.char).unwrap_or(NO_FACE),
        };
        room.seats.iter().flatten().filter(|s| room.team == 0 || s.human()).take(seats).map(face).collect()
    }

    /// M203: the different mods the lobby plays with.
    fn mods_of(room: &Room) -> u8 {
        let mut ids: Vec<&str> = room.seats.iter().flatten().filter_map(|s| s.pick.r#mod.as_ref().map(|m| m.id.as_str())).collect();
        ids.extend(room.court_mod.as_ref().map(|c| c.id.as_str()));
        ids.extend(room.umpire_mod.as_ref().map(|u| u.0.as_str()));
        ids.sort_unstable();
        ids.dedup();
        u8::try_from(ids.len()).unwrap_or(u8::MAX)
    }

    /// M22: hosted by this same build, so joining it can work (else the host refuses at the Hello).
    pub fn same_build(&self) -> bool {
        self.build == our_build()
    }

    pub fn open(&self) -> usize {
        self.seats - self.taken
    }

    /// What to join it by: its ID, or a slot-only lobby's (a browser's) short code (B116).
    pub fn dial(&self) -> &str {
        if self.code.is_empty() { &self.id } else { &self.code }
    }
}

/// The Quickplay rule (the Halo CE port's Quick Match): the busiest open lobby that fits, newest first on a tie.
pub fn quick_pick(list: &[Listing], doubles: bool, need: usize) -> Vec<Listing> {
    let mut fit: Vec<_> = list.iter().filter(|l| l.doubles == doubles && l.open() >= need && l.same_build()).cloned().collect();
    fit.sort_by_key(|l| (std::cmp::Reverse(l.taken), std::cmp::Reverse(l.time)));
    fit
}

#[cfg(not(target_arch = "wasm32"))]
/// The salt of lobby number `n`.
fn salt(n: u16) -> Vec<u8> {
    format!("hst1/{n}").into_bytes()
}

#[cfg(not(target_arch = "wasm32"))]
/// A listing's DHT value: the endpoint's signature over salt + JSON, then the JSON.
fn seal(key: &SecretKey, n: u16, l: &Listing) -> Vec<u8> {
    let json = serde_json::to_vec(l).unwrap();
    let sig = key.sign(&[salt(n), json.clone()].concat());
    [sig.to_bytes().to_vec(), json].concat()
}

#[cfg(not(target_arch = "wasm32"))]
/// The listing in `value` if its endpoint signed it for lobby number `n`.
fn unseal(n: u16, value: &[u8]) -> Option<Listing> {
    let (sig, json) = value.split_at_checked(64)?;
    let l: Listing = serde_json::from_slice(json).ok()?;
    let id: EndpointId = l.id.parse().ok()?;
    id.verify(&[salt(n), json.to_vec()].concat(), &Signature::from_bytes(sig.try_into().ok()?)).ok()?;
    Some(l)
}

/// A listing as mDNS user data (≤ 245 bytes: the ID is the record's own, the time the finder's clock).
/// M203: one too long with its faces goes without them; M206: then without its set length too.
fn lan_data(l: &Listing) -> Option<UserData> {
    let data = |l: Listing| format!("{LAN_TAG}{}", serde_json::to_string(&l).ok()?).parse().ok();
    let bare = Listing { id: String::new(), time: 0, code: String::new(), ..l.clone() };
    let faceless = Listing { faces: Vec::new(), ..bare.clone() };
    data(bare).or_else(|| data(faceless.clone())).or_else(|| data(Listing { sets: 0, games: 0, ..faceless }))
}

#[cfg(not(target_arch = "wasm32"))]
/// The listing in endpoint `id`'s mDNS user data, if it's hosting.
fn lan_listing(id: EndpointId, data: Option<&UserData>) -> Option<Listing> {
    let l: Listing = serde_json::from_str(data?.as_ref().strip_prefix(LAN_TAG)?).ok()?;
    Some(Listing { id: id.to_string(), time: crate::unix_secs(), ..l })
}

// ---------------------------------------------------------------- wire

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Msg {
    Hello {
        build: String,
        picks: Vec<Pick>,
        #[serde(default)]
        name: String,
        /// B450: this machine's installed court mods (ids).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        courts: Vec<String>,
        /// M95: this machine's platform and input.
        #[serde(default)]
        device: crate::device::Device,
        /// M126: rejoining after a refresh or crash, the seat this player had (the host gives it back first).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        seat: Option<u8>,
        /// M142: its disc pack's hash (`handshake::Handshake::pack`), checked with the build at the door.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pack: Option<u64>,
        /// M151d: its generated tables' fingerprint (`handshake::Handshake::tables`), checked with the build.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tables: Option<u64>,
        /// M163b: its disc's gameplay digest (`handshake::Handshake::sim`), checked instead of the pack when both send one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sim: Option<u64>,
        /// M171: its disc's digest piece by piece (`handshake::Handshake::manifest`): a disc that plays differently is
        /// let in, and the host sends it its data for what differs (crossplay).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        manifest: Option<hst_data::digest::Manifest>,
        /// M197: this player's own id (`net::player`), so a host keeping an unfinished match's seats knows it again.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<String>,
    },
    Room(Room),
    Refused(String),
    Start(Room),
    /// The host's round-trip probe (its clock in µs) and the guest's echo.
    Ping(u64),
    Pong(u64),
    /// In the match (`play/netplay.rs`): seats' pads for one tick (`Pad` as `[buttons lo, hi, rx, ry, lx, ly]`), a
    /// peer's state hash before a tick, a pause opened or closed, a peer ending the match (why).
    Pads { tick: u32, seats: Vec<(u8, [u8; 6])> },
    /// The court intro's ticks before the match (B42e), as `Pads` (a seat's ✕ skips it for everyone).
    Intro { tick: u32, seats: Vec<(u8, [u8; 6])> },
    Hash { tick: u32, hash: u64 },
    Pause(bool),
    Bye(String),
    /// The lobby with mods (M2i): a peer asks the host for a mod's looks (its pack hash; the host asks the mod's
    /// owner in turn), and a peer has every mod's looks or stand-in settled for line-up `ver`.
    Want(u64),
    Ready(u32),
    /// B281: a peer has (or no longer has) a mod it hasn't chosen to download or not.
    Deciding(bool),
    /// In the lobby: a guest is ready to play (or not any more).
    Prepared(bool),
    /// B215: a guest stops the start's countdown.
    Cancel,
    /// In the lobby (B195): a guest's chosen picks for the seats it holds (it joined on placeholders).
    Picks(Vec<Pick>),
    /// B201: a guest's players' places on the select, as they move (`Room::live`).
    Live(Vec<Live>),
    /// After a desync (B154b, `play/resync.rs`): the host's match state before a tick in pieces (`last` ends it; a
    /// browser's data channel takes ~256 KB a message), and a peer having taken it (the tick it's in sync from).
    State { tick: u32, data: Vec<u8>, last: bool },
    Resynced(u32),
    /// A peer gone silent (B196, `play/recover.rs`): every peer's keep-alive; the host's word on who is away (peer
    /// names; empty: nobody), its countdown, and whether it asks what to do now; a peer's answer (true: a bot plays
    /// on, false: the match ends); the match going on from the host's state before `tick` with the line-up `room`
    /// (a bot in a seat, or a player back), in pieces (`end` closes it), `last` every seat's pads the tick before.
    Alive(String),
    Away { who: Vec<String>, left: u32, ask: bool },
    Choose(bool),
    Restart { round: u8, tick: u32, room: Room, last: [[u8; 6]; 4], data: Vec<u8>, end: bool },
    /// The host's network to its match only: player `old` came back as peer `new`.
    Rejoined { old: String, new: String, name: String },
    /// The players left chose to end it: everyone still in goes back to the lobby `Room` together (B196).
    Lobby(Room),
    /// B200: a peer's match is past its loading screen (the match starts once every peer's is).
    Loaded(String),
    /// B162: a peer whose player switched away (its frames stopped: a hidden tab, a minimised window), about once a
    /// second from its `keeper::Keeper`, not its frame loop. The others hold the match for it longer than for a silent one.
    Hidden(String),
    /// M20: a chat line (`chat.rs`), in the lobby and the match alike; never in the match's input. A guest's goes to
    /// the host with `from` and `name` empty; the host fills them in (the sender's peer and lobby name), cleans and
    /// rate-limits it and passes it to everyone else.
    Chat { from: String, name: String, text: String },
    /// B460: in the lobby, the player in `seat` emotes (`dir`: the right stick's flick, 0..3 up / down / left / right)
    /// on its card's model. A guest's goes to the host, which checks the seat is that guest's, rate-limits it
    /// ([`EMOTE_GAP`]) and passes it to everyone else; never in the match's input.
    Emote { seat: u8, dir: u8 },
    /// M95: a guest's input changed in the lobby (`Room::devices`).
    Device(crate::device::Device),
    /// B522: a guest's player in seat `.0` to the other team (`Room::team_target`).
    Team(u8),
    /// M122: a guest is downloading a mod's looks, this far (percent), or not any more (`Room::fetching`).
    Fetching(Option<u8>),
    /// B738: after a desync, a piece of this machine's state text (`snapshot::state_text`) for the bad tick, so each
    /// machine's desync report holds both; the pieces of one text go in order, `last` on the final one. `from`: the
    /// sending machine's peer name (the host relays a guest's to the others).
    Diverged { from: String, tick: u32, text: String, last: bool },
}

impl Msg {
    /// A match message (relayed to every peer).
    fn in_match(&self) -> bool {
        matches!(
            self,
            Msg::Pads { .. } | Msg::Intro { .. } | Msg::Hash { .. } | Msg::Pause(_) | Msg::Bye(_) | Msg::State { .. } | Msg::Resynced(_) | Msg::Alive(_) | Msg::Away { .. } | Msg::Choose(_) | Msg::Restart { .. } | Msg::Lobby(_) | Msg::Loaded(_) | Msg::Hidden(_) | Msg::Diverged { .. }
        )
    }
}

/// `HST_NET_LAG=ms`: every message waits this long before it goes out (simulated one-way latency, for tests).
pub static LAG_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// B215: the start's countdown (ms; tests shorten it).
pub static COUNTDOWN_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(4000);

/// The input delay for a round trip of `rtt`: enough ticks to cover one way, plus one for jitter (2..=15).
pub fn delay_for(rtt: Duration) -> u32 {
    delay_at(rtt, 60)
}

/// B732: a peer's round trip for the input delay: the lowest of its recent samples (ms), so one slow probe (a
/// retransmit, a moment still on the relay) doesn't raise the delay for the whole match; 250 ms if none came back.
fn best_rtt(recent: Option<&std::collections::VecDeque<u32>>) -> Duration {
    recent.and_then(|r| r.iter().min()).map_or(Duration::from_millis(250), |&ms| Duration::from_millis(ms as u64))
}

/// M176: [`delay_for`] in ticks of a match at `hz` ticks a second.
pub fn delay_at(rtt: Duration, hz: u32) -> u32 {
    ((rtt.as_secs_f64() / 2.0 * hz as f64).ceil() as u32 + 1).clamp(2, 15)
}

/// Messages out through one stream (or the browser's data channel, `rtc.rs`), each after [`LAG_MS`], in order.
#[derive(Clone)]
struct Link(amp::UnboundedSender<(n0_future::time::Instant, Msg)>);

/// A peer connection on either transport: datagrams out, and closing it (its messages go through a [`Link`]).
#[derive(Clone)]
enum Conn {
    Quic(Connection),
    /// The browser on the LAN (M2k).
    #[cfg(target_arch = "wasm32")]
    Rtc(rtc::Peer),
}

impl Conn {
    fn send_datagram(&self, d: Vec<u8>) {
        match self {
            Conn::Quic(c) => drop(c.send_datagram(d.into())),
            #[cfg(target_arch = "wasm32")]
            Conn::Rtc(p) => p.send_datagram(&d),
        }
    }

    fn close(&self, why: &[u8]) {
        match self {
            Conn::Quic(c) => c.close(0u32.into(), why),
            #[cfg(target_arch = "wasm32")]
            Conn::Rtc(p) => p.close(),
        }
    }
}

impl Conn {
    /// B733: the path the connection's packets take now (`None` before iroh has picked one).
    fn path_kind(&self) -> Option<PathKind> {
        match self {
            Conn::Quic(c) => quic_path(c),
            // the browser's LAN link is a WebRTC peer connection, no relay in between
            #[cfg(target_arch = "wasm32")]
            Conn::Rtc(_) => Some(PathKind::Direct),
        }
    }
}

/// B733: a QUIC connection's selected path: an IP one is direct, the relay's is relayed.
fn quic_path(c: &Connection) -> Option<PathKind> {
    c.paths().iter().find(|p| p.is_selected()).map(|p| if p.is_relay() { PathKind::Relayed } else { PathKind::Direct })
}

/// B733: how a peer's connection goes: straight between the two machines, or through a relay server (hole punching
/// failed), which can add a lot of round trip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PathKind {
    Direct,
    Relayed,
}

impl PathKind {
    /// The word the lobby shows next to the ping.
    pub fn label(self) -> &'static str {
        match self {
            PathKind::Direct => "Direct",
            PathKind::Relayed => "Relayed",
        }
    }
}

/// What arrives on a connection: messages (an `Err` ends it) and datagrams.
struct Inbox {
    msgs: amp::UnboundedReceiver<Result<Msg, String>>,
    dgrams: amp::UnboundedReceiver<Vec<u8>>,
}

/// A QUIC connection with its stream and datagrams read on their own tasks (`recv` isn't cancel-safe, so it can't sit
/// in a `select!`: a command mid-read lost bytes).
fn quic(conn: Connection, tx: SendStream, mut rx: RecvStream) -> (Conn, Link, Inbox) {
    let (mt, msgs) = amp::unbounded_channel();
    n0_future::task::spawn(async move {
        loop {
            let m = recv(&mut rx).await;
            let end = m.is_err();
            if mt.send(m).is_err() || end {
                return;
            }
        }
    });
    let (dt, dgrams) = amp::unbounded_channel();
    let c = conn.clone();
    n0_future::task::spawn(async move {
        while let Ok(d) = c.read_datagram().await {
            if dt.send(d.to_vec()).is_err() {
                return;
            }
        }
    });
    (Conn::Quic(conn), Link::new(tx), Inbox { msgs, dgrams })
}

impl Link {
    fn new(mut tx: SendStream) -> Link {
        let (s, mut r) = amp::unbounded_channel::<(n0_future::time::Instant, Msg)>();
        n0_future::task::spawn(async move {
            while let Some((due, m)) = r.recv().await {
                n0_future::time::sleep_until(due).await;
                if send(&mut tx, &m).await.is_err() {
                    break;
                }
            }
        });
        Link(s)
    }

    /// The same connection's link (B551: a peer's old connection told from its new one).
    fn same(&self, o: &Link) -> bool {
        self.0.same_channel(&o.0)
    }

    fn send(&self, m: &Msg) {
        let lag = Duration::from_millis(LAG_MS.load(std::sync::atomic::Ordering::Relaxed));
        let _ = self.0.send((n0_future::time::Instant::now() + lag, m.clone()));
    }
}

async fn send(s: &mut SendStream, m: &Msg) -> Result<(), String> {
    let b = serde_json::to_vec(m).unwrap();
    s.write_all(&(b.len() as u32).to_le_bytes()).await.map_err(|e| e.to_string())?;
    s.write_all(&b).await.map_err(|e| e.to_string())
}

async fn recv(r: &mut RecvStream) -> Result<Msg, String> {
    let mut n = [0; 4];
    r.read_exact(&mut n).await.map_err(|e| e.to_string())?;
    let n = u32::from_le_bytes(n) as usize;
    // a lobby message with mods carries their skeletons (~30 KB a mod)
    if n > 1 << 20 {
        return Err("message too long".into());
    }
    let mut b = vec![0; n];
    r.read_exact(&mut b).await.map_err(|e| e.to_string())?;
    serde_json::from_slice(&b).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- the app's handle

/// What the app asks for.
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    /// Host `room` (the host's own picks already seated, peer "host").
    Host(Room),
    /// List the open lobbies.
    Find,
    /// Join the busiest open lobby that fits these picks, else host `room`.
    Quick(Room),
    /// Join by code (a ticket, or a bare endpoint ID looked up on the DHT) with these picks.
    Join(String, Vec<Pick>),
    /// F77: look a short code up without joining (`Event::Peeked`), for Join by code to show the lobby first.
    Peek(String),
    /// This player's name for the lobby (sent in the Hello; before Host/Join/Quick).
    Name(String),
    /// B450: this machine's installed court mods (ids; sent in the Hello, before Host/Join/Quick like `Name`).
    Courts(Vec<String>),
    /// M126: the seat this player had in the match it rejoins (sent in the next Join's Hello; None: not rejoining).
    Seat(Option<u8>),
    /// Leave the lobby (or stop hosting, or leave the match).
    Leave,
    /// In the match: to every other peer.
    Send(Msg),
    /// In the match: a datagram (unreliable, unordered: rollback's messages) to one peer, through the host.
    Datagram(String, Vec<u8>),
    /// In the lobby: a mod's looks wanted (its pack hash), and this machine settled for the room's line-up `ver`.
    Want(u64),
    Ready(u32),
    /// B281: this machine has (or no longer has) a mod it hasn't chosen to download or not.
    Deciding(bool),
    /// In the lobby: a guest ready or not; the host starts the match (the open seats played by the computer) or takes a
    /// peer's players out.
    Prepared(bool),
    Start,
    Kick(String),
    /// B215: stop the start's countdown (Start begins it; the host's or a guest's).
    Cancel,
    /// In the lobby (B195): this machine's chosen picks for the seats it holds; the host's court, sets, games, umpire.
    Picks(Vec<Pick>),
    Venue(usize, usize, i32, u8),
    /// M8f3: the host's umpire mod (id, name) alongside `Venue`'s umpire (its donor), or none.
    UmpireMod(Option<(String, String)>),
    /// M8f8: the host's court mod alongside `Venue`'s court (its layout), or none.
    CourtMod(Option<crate::mods_online::CourtWire>),
    /// The host's court is a Random pick (`Room::random`).
    RandomCourt(bool),
    /// B201: this machine's players' places on the select; the host's computer player in a seat (`None` opens it);
    /// the host's singles (false) or doubles.
    Live(Vec<Live>),
    Bot(usize, Option<Pick>),
    Doubles(bool),
    /// B523: the host swaps two seats' players (an open seat: moves one there), rearranging the teams.
    Swap(usize, usize),
    /// B40g3: the host's Set Handicap (0..=2 weights) for the player in a seat, a person's or the computer's.
    Handicap(usize, u8),
    /// B213: the host's lobby private (unlisted) or public.
    Private(bool),
    /// The host's lobby vanilla (no mods) or not.
    Vanilla(bool),
    /// The host's shot markers off (true) or on, for everyone.
    NoMarks(bool),
    /// M20: a chat line to everyone else in the lobby or match.
    Chat(String),
    /// B460: this machine's player in seat `.0` emotes (`.1`: the flick) in the lobby.
    Emote(u8, u8),
    /// M95: this machine's platform and input (any time: the next Hello carries it; in a lobby everyone hears it).
    Device(crate::device::Device),
    /// B522: a guest's player in seat `.0` to the other team (the host's □ is singles / doubles instead).
    Team(usize),
    /// M122: this machine is downloading a mod's looks, this far (percent), or not any more: everyone in the lobby
    /// sees it on its seats.
    Fetching(Option<u8>),
    /// M197: the host's unfinished match to offer in the lobby (or none), and its choice to resume it or not.
    Resume(Option<Resume>),
    ResumeOn(bool),
    /// F9: the host's lobby plays a tournament (true; its seats are the entrants who joined) or not.
    Tour(bool),
    /// F9: the host's drawn cup as text (empty: none), sent to every machine; from then on nobody else joins.
    Cup(String),
    /// B829: the host's Who's playing? before the draw as text (empty: none), sent to every machine; the lobby stays
    /// open to joins.
    CupSetup(String),
    /// F9: the host's line-up for the cup's next match: singles or doubles, and the seats (a machine with no seat
    /// watches the match).
    Lineup(bool, Vec<Option<Seat>>),
    /// F34: the host's lobby teams up against the computer (`Room::team`'s mode; 0: not).
    TeamUp(u8),
    /// F34: the host's team-up run as text (empty: none), sent to every machine.
    TeamRun(String),
}

/// What the network tells the app.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Status(String),
    /// This machine hosts the lobby (Quickplay found none to join).
    Hosting,
    /// Hosting: the code (ticket) to share.
    Code(String),
    /// B201: this machine's peer name in the lobby's seats (a guest's endpoint ID; the host is "host").
    Me(String),
    /// Hosting: the short code that also finds the lobby (B104).
    Short(String),
    /// B519 (M120): hosting, friends can join now: the short code is on the DHT, or (its put still retried) the
    /// lobby's link carries a relay; a browser's LAN lobby once its first offer is out. Until then the code is shown
    /// but goes nowhere.
    Joinable,
    Found(Vec<Listing>),
    /// F77: a short code looked up (`Cmd::Peek`): whether an open lobby is under it, and its host's endpoint ID (as a
    /// listing's `id`) when it is.
    Peeked(String, Option<String>),
    /// M204: a short code's lookup (`Cmd::Peek`) that didn't answer: the code and why ([`PEEK_CUT`]: another command cut
    /// it short).
    PeekFailed(String, String),
    /// M203: a listed lobby's host answered Find's probe (its listing's `id`, the round trip in milliseconds).
    Pinged(String, u32),
    /// The lobby as it is now (host and joiners alike).
    Room(Room),
    /// The host started: the match's line-up and which peer this machine is (its seats' `peer`). The connections stay
    /// open for the match.
    Start(Room, String),
    Failed(String),
    /// In the match: another peer's message, with the peer it came from (B602): a guest hears everything from
    /// `"host"` (the host passes on other guests' messages, checked by [`from_guest`]), the host each guest's own.
    Match(String, Msg),
    /// In the match: a peer is gone (why).
    Dropped(String),
    /// In the match: a peer's datagram (`Cmd::Datagram`), with who sent it.
    Datagram(String, Vec<u8>),
    /// In the lobby: a mod's looks (`Cmd::Want`): its hash and the pack, as received (unchecked).
    Pack(u64, Vec<u8>),
    /// B537: a mod's looks on their way here: its hash, the bytes in so far and the pack's length.
    Progress(u64, u64, u64),
    /// M20: another peer's chat line (sender's peer, name, text), cleaned by the host. `Net::poll` keeps these for
    /// `Net::chats`.
    Chat { from: String, name: String, text: String },
    /// B460: another peer's player in a seat emoted in the lobby (`Msg::Emote`). `Net::poll` keeps these for
    /// `Net::emotes`.
    Emote { seat: u8, dir: u8 },
}

/// The network thread's handle (a Bevy resource in the menu).
#[derive(bevy::prelude::Resource)]
pub struct Net {
    cmd: amp::UnboundedSender<Cmd>,
    events: std::sync::Mutex<mpsc::Receiver<Event>>,
    /// M20: the chat lines `poll` took out, for `chats`; whether this machine is in a lobby or match (chat is open).
    chats: std::sync::Mutex<Vec<(String, String, String)>>,
    /// B460: the lobby emotes `poll` took out (seat, flick), for `emotes`.
    emotes: std::sync::Mutex<Vec<(u8, u8)>>,
    in_room: std::sync::atomic::AtomicBool,
    /// B908: the lobby is kept open while the player is on other menus (`set_away`): not counted as in it there.
    away: std::sync::atomic::AtomicBool,
    /// M95: this machine's platform and input, shared with the network task (`Ctx::device`).
    device: Shared,
    /// M125: into `events` from beside the network task (a mod's looks from the store); whether the store is asked.
    ev: mpsc::Sender<Event>,
    store: bool,
}

/// M95: this machine's `Device`, set from the app and read by the network task (its Hello).
type Shared = std::sync::Arc<std::sync::Mutex<crate::device::Device>>;

impl Net {
    pub fn start(cfg: Online) -> Net {
        if let Some(ms) = std::env::var("HST_NET_LAG").ok().and_then(|v| v.parse().ok()) {
            LAG_MS.store(ms, std::sync::atomic::Ordering::Relaxed);
        }
        let (cmd, cmd_rx) = amp::unbounded_channel();
        let (ev, events) = mpsc::channel();
        let device: Shared = std::sync::Arc::new((*crate::device::CURRENT.lock().unwrap()).into());
        let d = device.clone();
        let store = ev.clone();
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::Builder::new()
            .name("net".into())
            .spawn(move || {
                // its own runtime, not the shared `crate::runtime`: dropping it when the session ends cancels the
                // lobby's detached tasks (listings, pack readers) with it
                let rt = tokio::runtime::Builder::new_multi_thread().enable_all().worker_threads(2).build().unwrap();
                rt.block_on(run(cfg, cmd_rx, ev, d));
            })
            .unwrap();
        // the browser: a task on the page's event loop
        #[cfg(target_arch = "wasm32")]
        n0_future::task::spawn(run(cfg, cmd_rx, ev, d));
        Net { cmd, events: events.into(), chats: Default::default(), emotes: Default::default(), in_room: Default::default(), away: Default::default(), device, ev: store, store: true }
    }

    /// A `Net` with no network behind it: what it's told to send comes out of the receiver (tests).
    #[cfg(any(test, feature = "testing"))]
    pub fn wired() -> (Net, amp::UnboundedReceiver<Cmd>) {
        let (cmd, rx) = amp::unbounded_channel();
        let (ev, events) = mpsc::channel();
        (Net { cmd, events: events.into(), chats: Default::default(), emotes: Default::default(), in_room: Default::default(), away: Default::default(), device: Default::default(), ev, store: false }, rx)
    }

    /// This test `Net` in a lobby (`in_room`), as a `Room` or `Hosting` event would put it.
    #[cfg(any(test, feature = "testing"))]
    pub fn enter_room(&self) {
        self.in_room.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// B908: this machine's lobby kept open while the player is on other menus (true), or its screens up again: the
    /// lobby's chat (and whatever else follows [`Net::in_room`]) is off meanwhile.
    pub fn set_away(&self, away: bool) {
        self.away.store(away, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn send(&self, c: Cmd) {
        if matches!(c, Cmd::Leave | Cmd::Find | Cmd::Join(..) | Cmd::Quick(_)) {
            self.in_room.store(false, std::sync::atomic::Ordering::Relaxed);
        }
        if let Cmd::Device(d) = c {
            *self.device.lock().unwrap() = d;
        }
        let _ = self.cmd.send(c);
    }

    /// M125: mod `h`'s looks wanted (`Cmd::Want`). A mod the lobby names by id (`id`: a pick's, the host's court) comes
    /// from the mod store when it has that mod with these looks (`modstore::fetch_looks`, staged under `cache`), out
    /// as an `Event::Pack` and checked like a peer's; else, or when the store can't be reached, from its owner's
    /// device as before.
    pub fn want(&self, h: u64, id: Option<&str>, cache: &std::path::Path) {
        let Some(id) = id.filter(|_| self.store) else { return self.send(Cmd::Want(h)) };
        let (ev, p, cmd, name) = (self.ev.clone(), self.ev.clone(), self.cmd.clone(), id.to_string());
        let tell = move |got, len| drop(p.send(Event::Progress(h, got, len)));
        crate::modstore::fetch_looks(id.into(), h, cache.join(format!(".store-{h:016x}")), tell, move |got| match got {
            Ok(b) => drop(ev.send(Event::Pack(h, b))),
            Err(e) => {
                bevy::log::info!("online mod {name}: from its owner ({e})");
                drop(cmd.send(Cmd::Want(h)));
            }
        });
    }

    /// M108: sends `Cmd::Leave` when called, from any thread (an Android app gone to the background, its frames stopped).
    pub fn leaver(&self) -> impl Fn() + Send + 'static {
        let cmd = self.cmd.clone();
        move || {
            let _ = cmd.send(Cmd::Leave);
        }
    }

    /// B162: the match's keeper for this machine (peer `me`): `Msg::Hidden` while its player has switched away.
    pub fn keeper(&self, me: String) -> keeper::Keeper {
        keeper::Keeper::start(self.cmd.clone(), me, keeper::EVERY)
    }

    /// M20: the chat lines heard since the last call (`poll` takes them out of the events).
    pub fn chats(&self) -> Vec<(String, String, String)> {
        std::mem::take(&mut self.chats.lock().unwrap())
    }

    /// B460: the other peers' lobby emotes (seat, flick) heard since the last call.
    pub fn emotes(&self) -> Vec<(u8, u8)> {
        std::mem::take(&mut self.emotes.lock().unwrap())
    }

    /// M20: this machine is in a lobby or its match (seated or hosting).
    pub fn in_room(&self) -> bool {
        self.in_room.load(std::sync::atomic::Ordering::Relaxed) && !self.away.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// What came in, up to a `Start` (what follows it is the match's: B196, a rejoin's state right behind it).
    pub fn poll(&self) -> Vec<Event> {
        let rx = self.events.lock().unwrap();
        let mut v = Vec::new();
        while let Ok(e) = rx.try_recv() {
            let start = matches!(e, Event::Start(..));
            match &e {
                Event::Room(_) | Event::Start(..) | Event::Hosting => self.in_room.store(true, std::sync::atomic::Ordering::Relaxed),
                Event::Failed(_) | Event::Dropped(_) => self.in_room.store(false, std::sync::atomic::Ordering::Relaxed),
                _ => {}
            }
            if let Event::Chat { from, name, text } = e {
                self.chats.lock().unwrap().push((from, name, text));
                continue;
            }
            if let Event::Emote { seat, dir } = e {
                self.emotes.lock().unwrap().push((seat, dir));
                continue;
            }
            v.push(e);
            if start {
                break;
            }
        }
        v
    }
}

// ---------------------------------------------------------------- the network thread

struct Ctx {
    /// None: the browser on the LAN, by WebRTC (`rtc.rs`).
    ep: Option<Endpoint>,
    dht: Dht,
    /// The lobbies heard on the LAN, kept current by mDNS.
    lan: Lan,
    ev: mpsc::Sender<Event>,
    /// This player's name (`Cmd::Name`).
    name: String,
    /// B450: this machine's installed court mods (`Cmd::Courts`).
    courts: Vec<String>,
    /// M95: this machine's platform and input (`Net::device`).
    device: Shared,
    /// M126: the seat to rejoin (`Cmd::Seat`).
    seat: Option<u8>,
    /// The relays are on (n0 or own): the codes need one, as browsers reach peers only through relays (B175).
    relays: bool,
}

type Lan = std::sync::Arc<std::sync::Mutex<std::collections::BTreeMap<EndpointId, Listing>>>;

#[cfg(not(target_arch = "wasm32"))]
/// Keep `lan` to the hosts mDNS hears now (a host's record updates when its seats change; gone when it stops); none
/// without mDNS (B536).
fn watch_lan(mdns: Option<MdnsAddressLookup>) -> Lan {
    let lan = Lan::default();
    let Some(mdns) = mdns else { return lan };
    let l = lan.clone();
    n0_future::task::spawn(async move {
        let mut events = mdns.subscribe().await;
        while let Some(e) = events.next().await {
            let mut l = l.lock().unwrap();
            match e {
                DiscoveryEvent::Discovered { endpoint_info: i, .. } => match lan_listing(i.endpoint_id, i.data.user_data()) {
                    Some(listing) => l.insert(i.endpoint_id, listing),
                    None => l.remove(&i.endpoint_id),
                },
                DiscoveryEvent::Expired { endpoint_id } => l.remove(&endpoint_id),
                _ => None,
            };
        }
    });
    lan
}

#[cfg(not(target_arch = "wasm32"))]
impl Ctx {
    /// B455: a DHT node whose bootstrap names didn't resolve when it started (a phone's network still coming up)
    /// never gets a routing table and stays empty for good: Find listed nothing while a Host still went out through
    /// the relays. One still without a table `DHT_REVIVE` after it started (`since`) is replaced by a fresh node,
    /// which resolves them again; nothing waits for it (B321: a Host opens at once).
    async fn revive_dht(&mut self, since: &mut n0_future::time::Instant) {
        if since.elapsed() < DHT_REVIVE || self.dht.info().await.is_ok_and(|i| i.routing_table_size() > 0) {
            return;
        }
        bevy::log::warn!("DHT: no routing table after {:?} (no internet, or UDP blocked?): starting it again", since.elapsed());
        match Dht::client() {
            Ok(d) => (self.dht, *since) = (d, n0_future::time::Instant::now()),
            Err(e) => bevy::log::warn!("DHT: {e}"),
        }
    }
}

/// How long a DHT node gets to fill its routing table before `revive_dht` replaces it (bootstrapping takes ~1 s).
#[cfg(not(target_arch = "wasm32"))]
const DHT_REVIVE: Duration = Duration::from_secs(20);

/// The open lobbies on the LAN.
fn lan_list(lan: &Lan) -> Vec<Listing> {
    lan.lock().unwrap().values().filter(|l| l.open() > 0).cloned().collect()
}

impl Ctx {
    fn say(&self, e: Event) {
        if let Event::Failed(why) = &e {
            bevy::log::info!("online: {why}");
        }
        let _ = self.ev.send(e);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn endpoint(relay: &Relay) -> Result<(Endpoint, Option<MdnsAddressLookup>), String> {
    let mode = match relay {
        Relay::N0 => RelayMode::Default,
        Relay::Own(url) => RelayMode::Custom(url.parse::<RelayUrl>().map_err(|e| format!("relay_url {url}: {e}"))?.into()),
        Relay::Off => RelayMode::Disabled,
    };
    // the DHT record carries the direct addresses too, so a peer with relays off can still be dialled by ID
    let lookup = DhtAddressLookup::builder().addr_filter(AddrFilter::unfiltered());
    let mut b = Endpoint::builder(presets::Minimal).secret_key(SecretKey::generate()).alpns(vec![ALPN.to_vec()]).relay_mode(mode).address_lookup(lookup);
    if std::env::var_os("HST_RELAY_ONLY").is_some() {
        // testing: no direct UDP paths, everything through the relay
        b = b.clear_ip_transports();
    }
    // B224: no waiting for the home relay here (up to 10 s before Host could show a code): the short code's ticket
    // and a join wait for it themselves
    let ep = b.bind().await.map_err(|e| e.to_string())?;
    // LAN: bare IDs resolve by mDNS and hosts' listings ride on it (no internet needed)
    let mdns = with_mdns(&ep, MdnsAddressLookup::builder().service_name(MDNS).build(ep.id()).map_err(|e| e.to_string()));
    Ok((ep, mdns))
}

/// B536: mDNS added to the endpoint's lookups if it could be built. An iPhone app may not use multicast without
/// Apple's multicast entitlement, so its mDNS sockets can fail to bind: that used to fail the whole endpoint (no Host,
/// Find or Join at all); now it goes online through the relays and the DHT, without LAN lobbies.
#[cfg(not(target_arch = "wasm32"))]
fn with_mdns(ep: &Endpoint, mdns: Result<MdnsAddressLookup, String>) -> Option<MdnsAddressLookup> {
    let added = mdns.and_then(|m| ep.address_lookup().map_err(|e| e.to_string()).map(|l| l.add(m.clone())).map(|_| m));
    added.inspect_err(|e| bevy::log::warn!("mDNS: {e}: no LAN lobbies on this device")).ok()
}

// The browser has no UDP: no DHT and no mDNS, only the relays. A code (ticket) carries the host's relay, so joining by
// code works; Find and Quickplay see lobbies through the slot listings (`find_slots`), not the DHT board.
#[cfg(target_arch = "wasm32")]
#[derive(Clone)]
struct Dht;

#[cfg(target_arch = "wasm32")]
impl Dht {
    fn client() -> Result<Dht, String> {
        Ok(Dht)
    }
}

#[cfg(target_arch = "wasm32")]
fn watch_lan(_: ()) -> Lan {
    Lan::default()
}

#[cfg(target_arch = "wasm32")]
async fn announce(_: &Ctx, _: u16, _: &Room) {}

/// B515: n0's relays without their hostnames' trailing dot (`use1-1.relay.n0.iroh.link.`): iOS Safari's fetch and
/// WebSocket never reach the dotted form, so its latency probes never finished and no home relay was ever picked
#[cfg(target_arch = "wasm32")]
fn n0_relays() -> iroh::RelayMap {
    let urls: Vec<RelayUrl> = iroh::defaults::prod::default_relay_map().urls();
    let urls: Vec<String> = urls.iter().map(|u| u.to_string().replace("iroh.link./", "iroh.link/")).collect();
    iroh::RelayMap::try_from_iter(urls.iter().map(String::as_str)).expect("n0 relay urls")
}

#[cfg(target_arch = "wasm32")]
pub async fn endpoint(relay: &Relay) -> Result<(Endpoint, ()), String> {
    let mode = match relay {
        Relay::N0 => RelayMode::Custom(n0_relays()),
        Relay::Own(url) => RelayMode::Custom(url.parse::<RelayUrl>().map_err(|e| format!("relay_url {url}: {e}"))?.into()),
        Relay::Off => unreachable!("the browser's LAN is WebRTC (`bind`)"),
    };
    // the short code's ticket waits for the home relay (nothing else reaches a browser), not the bind (B224)
    let ep = Endpoint::builder(presets::Minimal).secret_key(SecretKey::generate()).alpns(vec![ALPN.to_vec()]).relay_mode(mode).bind().await.map_err(|e| e.to_string())?;
    Ok((ep, ()))
}

#[cfg(not(target_arch = "wasm32"))]
async fn bind(relay: &Relay) -> Result<(Option<Endpoint>, Option<MdnsAddressLookup>), String> {
    endpoint(relay).await.map(|(ep, m)| (Some(ep), m))
}

/// The browser with the relay off: no iroh at all, WebRTC on the LAN (M2k).
#[cfg(target_arch = "wasm32")]
async fn bind(relay: &Relay) -> Result<(Option<Endpoint>, ()), String> {
    match relay {
        Relay::Off => Ok((None, ())),
        _ => endpoint(relay).await.map(|(ep, m)| (Some(ep), m)),
    }
}

async fn run(cfg: Online, mut cmds: amp::UnboundedReceiver<Cmd>, ev: mpsc::Sender<Event>, device: Shared) {
    let _ = ev.send(Event::Status("Connecting...".into()));
    // timed (B151): binding with a home relay ~3 s; the short code ~1-2 s more (DHT), the pkarr relay's copy 5-20 s
    let t0 = n0_future::time::Instant::now();
    let (ep, mdns) = match bind(&cfg.relay).await {
        Ok(ep) => ep,
        Err(e) => {
            refuse_peeks(&mut cmds, &ev, &e);
            let _ = ev.send(Event::Failed(e));
            return;
        }
    };
    // ponytail: a second DHT node beside the address lookup's (its builder makes its own); one socket if it matters
    let dht = match Dht::client() {
        Ok(d) => d,
        Err(e) => {
            refuse_peeks(&mut cmds, &ev, &format!("DHT: {e}"));
            let _ = ev.send(Event::Failed(format!("DHT: {e}")));
            return;
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    let mut dht_since = n0_future::time::Instant::now();
    let mut cx = Ctx { ep, dht, lan: watch_lan(mdns), ev, name: cfg.name.clone(), courts: Vec::new(), device, seat: None, relays: cfg.relay != Relay::Off };
    bevy::log::info!("online in {:?}", t0.elapsed());
    cx.say(Event::Status("Online.".into()));
    // B321: a Host, Join, Quickplay or Find that came in during a Find (dropped for it)
    let mut cut: Option<Cmd> = None;
    // M203: when Find last probed each listed host
    let mut pinged = std::collections::HashMap::new();
    while let Some(c) = match cut.take() {
        Some(c) => Some(c),
        None => cmds.recv().await,
    } {
        #[cfg(not(target_arch = "wasm32"))]
        if matches!(c, Cmd::Host(_) | Cmd::Find | Cmd::Quick(_) | Cmd::Join(..) | Cmd::Peek(_)) {
            cx.revive_dht(&mut dht_since).await;
        }
        match c {
            Cmd::Host(room) => host(&cx, room, &mut cmds).await,
            Cmd::Find => {
                cx.say(Event::Status("Looking for lobbies...".into()));
                // B267: the LAN's wait and the DHT's lookups at once, each list shown as it answers
                let mut f = Finding::start(&cx);
                let (mut name, mut courts, mut seat) = (None, None, None);

                // B321: the Online screen's search (the browser's slot reads take 7-12 s) never holds up a Host
                // chosen meanwhile: the first host after a page load showed no code until it was over
                loop {
                    tokio::select! {
                        list = f.next_find(&cx) => match list {
                            // B467: none found because the lobby list couldn't be read: say why, not "none open"
                            Some(_) if f.failed().is_some() => cx.say(Event::Failed(format!("{LIST_UNREAD}: {}.", f.failed().unwrap()))),
                            Some(list) => {
                                ping_new(&cx, &list, &mut pinged);
                                cx.say(Event::Found(list));
                            }
                            None => break,
                        },
                        c = cmds.recv() => match c {
                            Some(Cmd::Name(n)) => name = Some(n),
                            Some(Cmd::Courts(c)) => courts = Some(c),
                            Some(Cmd::Seat(n)) => seat = Some(n),
                            Some(c @ (Cmd::Host(_) | Cmd::Join(..) | Cmd::Quick(_) | Cmd::Find | Cmd::Peek(_))) => {
                                cut = Some(c);
                                break;
                            }
                            Some(_) => {}
                            None => return,
                        },
                    }
                }
                drop(f);
                if let Some(n) = name {
                    cx.name = n;
                }
                if let Some(c) = courts {
                    cx.courts = c;
                }
                if let Some(n) = seat {
                    cx.seat = n;
                }
            }
            Cmd::Quick(room) => {
                cx.say(Event::Status(QUICK_LOOKING.into()));
                let mine: Vec<Pick> = room.seats.iter().flatten().map(|s| s.pick.clone()).collect();
                let mut joined = false;
                // B267: the first fitting lobby from whichever list answers first (each tried once)
                let mut tried: Vec<String> = Vec::new();
                let mut f = Finding::start(&cx);
                // B906: a Leave (the search given up) or a new search (the mode pill switched) cuts the lookup short;
                // the name, courts and seat are taken while it looks
                let (mut name, mut courts, mut seat, mut left) = (None, None, None, false);
                'look: loop {
                    let list = tokio::select! {
                        list = f.next(&cx) => match list {
                            Some(list) => list,
                            None => break,
                        },
                        c = cmds.recv() => match c {
                            Some(Cmd::Name(n)) => {
                                name = Some(n);
                                continue;
                            }
                            Some(Cmd::Courts(c)) => {
                                courts = Some(c);
                                continue;
                            }
                            Some(Cmd::Seat(n)) => {
                                seat = Some(n);
                                continue;
                            }
                            Some(Cmd::Leave) => {
                                left = true;
                                break;
                            }
                            Some(c @ (Cmd::Host(_) | Cmd::Join(..) | Cmd::Quick(_) | Cmd::Find | Cmd::Peek(_))) => {
                                cut = Some(c);
                                break;
                            }
                            Some(_) => continue,
                            None => return,
                        },
                    };
                    for l in quick_pick(&list, room.doubles, mine.len()) {
                        if tried.contains(&l.id) {
                            continue;
                        }
                        tried.push(l.id.clone());
                        if join_quick(&cx, l.dial(), mine.clone(), &mut cmds, room.doubles).await {
                            joined = true;
                            break 'look;
                        }
                    }
                }
                drop(f);
                if let Some(n) = name {
                    cx.name = n;
                }
                if let Some(c) = courts {
                    cx.courts = c;
                }
                if let Some(n) = seat {
                    cx.seat = n;
                }
                if !joined && !left && cut.is_none() {
                    host(&cx, room, &mut cmds).await;
                }
            }
            Cmd::Join(code, picks) => {
                join(&cx, &code, picks, &mut cmds).await;
            }
            // F77: one lookup (a code just rolled can be slow to show: Join itself asks again), cut by whatever comes next
            // M204: the name, courts and seat are taken while it waits; a cut one still answers (`PEEK_CUT`)
            Cmd::Peek(code) if is_short(&code) => {
                let key = code.clone();
                let lookup = lookup_for(&cx.dht, &key, PEEK_SECS);
                tokio::pin!(lookup);
                loop {
                    tokio::select! {
                        r = &mut lookup => {
                            cx.say(peeked(code, r));
                            break;
                        }
                        c = cmds.recv() => match c {
                            Some(Cmd::Name(n)) => cx.name = n,
                            Some(Cmd::Courts(c)) => cx.courts = c,
                            Some(Cmd::Seat(n)) => cx.seat = n,
                            Some(c) => {
                                cx.say(Event::PeekFailed(code, PEEK_CUT.into()));
                                cut = Some(c);
                                break;
                            }
                            None => return,
                        },
                    }
                }
            }
            Cmd::Name(n) => cx.name = n,
            Cmd::Courts(c) => cx.courts = c,
            Cmd::Seat(n) => cx.seat = n,
            _ => {}
        }
    }
    if let Some(ep) = &cx.ep {
        ep.close().await;
    }
}

/// B906: what a quick match's search says as it starts (each one, so the menu can tell a dropped search's lobby).
pub const QUICK_LOOKING: &str = "Looking for a lobby...";

/// M203: how long Find's probe of a listed host waits for it to answer, and how long the connection then settles (a
/// direct path found, its round trip measured) before its round trip is read.
const PING_WAIT: Duration = Duration::from_secs(6);
const PING_SETTLE: Duration = Duration::from_millis(1200);
/// M203: the most hosts one Find's answer probes, and how soon a host is probed again (Find runs again and again
/// under the Clubhouse's lobby count).
const PING_MOST: usize = 24;
const PING_AGAIN: Duration = Duration::from_secs(90);

/// M203: each lobby in `list` not probed in the last [`PING_AGAIN`] gets a probe in the background: a connection to its host,
/// closed as soon as its round trip is read (the host drops it unseen: it never opens the lobby's stream), the round
/// trip told as [`Event::Pinged`]. A host that can't be reached by its ID (a browser's) stays without one.
fn ping_new(cx: &Ctx, list: &[Listing], pinged: &mut std::collections::HashMap<String, n0_future::time::Instant>) {
    let Some(ep) = &cx.ep else { return };
    let now = n0_future::time::Instant::now();
    let due: Vec<&Listing> = list.iter().filter(|l| pinged.get(&l.id).is_none_or(|&t| now.duration_since(t) >= PING_AGAIN)).take(PING_MOST).collect();
    for l in due {
        pinged.insert(l.id.clone(), now);
        let Ok(id) = l.id.parse::<EndpointId>() else { continue };
        let (ep, ev, key) = (ep.clone(), cx.ev.clone(), l.id.clone());
        n0_future::task::spawn(async move {
            if let Some(ms) = ping(&ep, id).await {
                let _ = ev.send(Event::Pinged(key, ms));
            }
        });
    }
}

/// M203: the round trip to endpoint `id` in milliseconds, on the path its connection settles on.
async fn ping(ep: &Endpoint, id: EndpointId) -> Option<u32> {
    let conn = n0_future::time::timeout(PING_WAIT, ep.connect(id, ALPN)).await.ok()?.ok()?;
    n0_future::time::sleep(PING_SETTLE).await;
    let rtt = conn.paths().iter().find(|p| p.is_selected()).map(|p| p.rtt());
    conn.close(0u32.into(), b"ping");
    rtt.map(|t| u32::try_from(t.as_millis()).unwrap_or(u32::MAX).max(1))
}

/// F77: how long a code's peek waits for the lookup.
const PEEK_SECS: u64 = 15;

/// M204: why a peek answers [`Event::PeekFailed`] when another command cut it short (not the network's fault: ask again).
pub const PEEK_CUT: &str = "cut short";

/// M204: the network couldn't start: each code lookup already asked for answers that it failed, and why.
fn refuse_peeks(cmds: &mut amp::UnboundedReceiver<Cmd>, ev: &mpsc::Sender<Event>, why: &str) {
    while let Ok(c) = cmds.try_recv() {
        if let Cmd::Peek(code) = c {
            let _ = ev.send(Event::PeekFailed(code, why.into()));
        }
    }
}

/// F77/M204: a code's lookup told: an open lobby under it (its host's ID), none, or (M204) why the lookup failed.
fn peeked(code: String, r: Result<Option<(String, i64)>, String>) -> Event {
    match r {
        Ok(Some((t, seq))) if fresh(seq) => Event::Peeked(code, Some(ticket_id(&t).unwrap_or_default())),
        Ok(_) => Event::Peeked(code, None),
        Err(why) => Event::PeekFailed(code, why),
    }
}

/// F77: the endpoint ID a short code's record (a ticket, or a bare ID) dials, as a listing's `id`.
fn ticket_id(t: &str) -> Option<String> {
    match t.parse::<EndpointTicket>() {
        Ok(t) => Some(EndpointAddr::from(t).id.to_string()),
        Err(_) => t.parse::<EndpointId>().ok().map(|id| id.to_string()),
    }
}

/// B467: how a Find's failure (`Event::Failed`) starts: none found because the lobby list couldn't be read.
pub const LIST_UNREAD: &str = "Couldn't read the lobby list";

/// How many lists Find sends (`Event::Found`) before its answer is in: native the LAN's wait and the short-code
/// slots', each merged with those in so far; the browser only the slots'. B910: the DHT board's lookup (8-17 s) no
/// longer decides "none found": its list comes after them as one more `Found`, only when it lists any lobby.
pub const FINDS: u8 = if cfg!(target_arch = "wasm32") { 1 } else { 2 };

/// One of Find's lookups: which answer (0 the board, 1 the slots, 2 the LAN's wait), its lobbies and (B467) why some
/// of it couldn't be read.
type Lookup<'a> = std::pin::Pin<Box<dyn Future<Output = (usize, Vec<Listing>, Option<String>)> + 'a>>;

/// B267: Find's lookups all running at once; `next` gives the open lobbies so far as each answers.
struct Finding<'a> {
    left: n0_future::FuturesUnordered<Lookup<'a>>,
    /// The DHT board's and the slots' answers.
    dht: [Vec<Listing>; 2],
    /// B467: why a lookup came back short (the browser's pkarr relay refused or couldn't be reached), the last one.
    trouble: Option<String>,
    /// How many lobbies the last answer listed.
    last: usize,
    /// B910: which lookups have answered (0 the board, 1 the slots, 2 the LAN's wait).
    answered: [bool; 3],
}

impl<'a> Finding<'a> {
    fn start(cx: &'a Ctx) -> Finding<'a> {
        let mut left = n0_future::FuturesUnordered::<Lookup<'a>>::new();
        #[cfg(not(target_arch = "wasm32"))]
        {
            // the LAN's is mDNS's, heard meanwhile: this only says when it's had its time
            left.push(Box::pin(async {
                n0_future::time::sleep(LAN_WAIT).await;
                (2, vec![], None)
            }));
            left.push(Box::pin(async { (0, find(&cx.dht).await, None) }));
        }
        left.push(Box::pin(async {
            let (l, why) = find_slots(&cx.dht).await;
            (1, l, why)
        }));
        Finding { left, dht: Default::default(), trouble: None, last: 0, answered: [false; 3] }
    }

    /// The open lobbies on the LAN and the DHT once one more lookup answered (the LAN's copy of one listed on both);
    /// None once all have.
    async fn next(&mut self, cx: &Ctx) -> Option<Vec<Listing>> {
        let (i, l, why) = n0_future::StreamExt::next(&mut self.left).await?;
        self.answered[i] = true;
        self.trouble = why.or(self.trouble.take());
        // B455: which lookup came back with how many, so a phone's hst-log.txt says where an empty list came from
        let n = if i == 2 { lan_list(&cx.lan).len() } else { l.len() };
        bevy::log::info!("lobby find: {n} from {}", ["the DHT board", "the board slots", "the LAN"][i]);
        if let Some(d) = self.dht.get_mut(i) {
            *d = l;
        }
        let mut list = lan_list(&cx.lan);
        // the first copy of each: the LAN's (its full lobbies too), then the DHT board's (dialled by ID: a native host
        // may have no code, relays off), then a slot's (a browser's, joined by its code)
        let mut seen: Vec<String> = cx.lan.lock().unwrap().keys().map(|id| id.to_string()).collect();
        for l in self.dht.iter().flatten() {
            if !seen.contains(&l.id) {
                seen.push(l.id.clone());
                list.push(l.clone());
            }
        }
        // B332: never this machine's own lobby (its listing lingers on the DHT and the LAN after it stops hosting)
        let list = not_mine(list, cx.ep.as_ref().map(|ep| ep.id().to_string()));
        self.last = list.len();
        Some(list)
    }

    /// B910: the quick lookups (the slots' and, native, the LAN's wait) have answered: Find's answer is in.
    fn decided(&self) -> bool {
        self.answered[1] && (cfg!(target_arch = "wasm32") || self.answered[2])
    }

    /// B910: Find's next list to send ([`FINDS`] of them, then extras): the DHT board's answer is held back (merged
    /// into the next) while the quick lookups are out, and after them sent only when it lists any lobby; None once
    /// every lookup has answered.
    async fn next_find(&mut self, cx: &Ctx) -> Option<Vec<Listing>> {
        loop {
            let (was_in, board_was) = (self.decided(), self.answered[0]);
            let list = self.next(cx).await?;
            let board = self.answered[0] && !board_was;
            if !board || (was_in && !list.is_empty()) {
                return Some(list);
            }
        }
    }

    /// B467: once Find's answer is in with nothing listed, the reason some couldn't be read (else an empty list
    /// hides it).
    fn failed(&self) -> Option<String> {
        (self.decided() && self.last == 0).then(|| self.trouble.clone()).flatten()
    }
}

/// `list` without the lobby listed by endpoint `me` (this machine's), so Find, the Online screen's card and Quickplay
/// never offer it.
fn not_mine(mut list: Vec<Listing>, me: Option<String>) -> Vec<Listing> {
    list.retain(|l| Some(&l.id) != me.as_ref());
    list
}

#[cfg(not(target_arch = "wasm32"))]
/// The open lobbies on the DHT now.
pub async fn find(dht: &Dht) -> Vec<Listing> {
    let mut ports = std::collections::BTreeSet::new();
    if let Ok(mut s) = dht.get_peers(Id::from_bytes(TOPIC).unwrap()).await {
        // the query ends by itself once the closest nodes answered; a cap in case it doesn't
        let _ = n0_future::time::timeout(Duration::from_secs(30), async {
            while let Some(batch) = s.next().await {
                ports.extend(batch.iter().map(|a| a.port()));
            }
        })
        .await;
    }
    let board = SigningKey::from_bytes(BOARD).verifying_key().to_bytes();
    let mut gets = tokio::task::JoinSet::new();
    for n in ports {
        let dht = dht.clone();
        gets.spawn(async move { unseal(n, dht.get_mutable_most_recent(&board, Some(&salt(n))).await.ok().flatten()?.value()) });
    }
    let mut list: Vec<Listing> = gets.join_all().await.into_iter().flatten().filter(|l| crate::unix_secs().saturating_sub(l.time) <= STALE && l.open() > 0).collect();
    list.sort_by(|a, b| (&a.id, b.time).cmp(&(&b.id, a.time)));
    list.dedup_by(|a, b| a.id == b.id);
    list
}

#[cfg(not(target_arch = "wasm32"))]
/// Put `room`'s listing on the DHT under lobby number `n`.
async fn announce(cx: &Ctx, n: u16, room: &Room) {
    let Some(ep) = &cx.ep else { return };
    let mut l = Listing::of(ep.id(), room);
    if room.private {
        // B213: gone private: shown as full, which Find and Quickplay skip
        l.taken = l.seats;
    }
    let value = seal(ep.secret_key(), n, &l);
    // (µs: B213's Private / Public a second apart still overwrite each other)
    let seq = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_micros()) as i64;
    let item = MutableItem::new(&SigningKey::from_bytes(BOARD), &value, seq, Some(&salt(n)));
    if let Err(e) = cx.dht.put_mutable(item, None).await {
        bevy::log::warn!("lobby listing: {e}");
    }
    if let Err(e) = cx.dht.announce_peer(Id::from_bytes(TOPIC).unwrap(), Some(n)).await {
        bevy::log::warn!("lobby announce: {e}");
    }
}

/// A joiner's side, inside the host task.
#[allow(clippy::large_enum_variant)] // `Said` keeps its `Msg` by value so the host's match arms destructure it
enum Guest {
    In { peer: String, name: String, picks: Vec<Pick>, hand: Handshake, link: Link, conn: Conn, courts: Vec<String>, device: crate::device::Device, seat: Option<u8>, id: Option<String> },
    Said(String, Msg),
    /// B551: the peer's connection whose link this is ended (a newer one of the same peer's stays).
    Gone(String, Link),
    /// A datagram from the first peer for the second.
    Datagram(String, String, Vec<u8>),
    /// A mod's looks from its owner: hash, pack.
    Pack(u64, Vec<u8>),
    /// B537: how far a mod's looks from its owner are (hash, bytes so far, length).
    Progress(u64, u64, u64),
}

/// Mod packs (M2i) go on their own uni streams, one each: the hash (u64 LE), the pack's length (u64 LE, B537), then
/// the pack. Each received one goes to `out` as it was sent; `got` hears how far one is (hash, bytes so far, length),
/// once per whole percent.
async fn read_packs(c: Conn, out: impl Fn(u64, Vec<u8>), got: impl Fn(u64, u64, u64)) {
    // ponytail: QUIC only; the browser's LAN (M2k) gets stand-ins, add a pack channel to rtc.rs if wanted
    #[allow(irrefutable_let_patterns)]
    let Conn::Quic(c) = c else { return };
    let mut buf = vec![0u8; 64 << 10];
    while let Ok(mut r) = c.accept_uni().await {
        let mut head = [0u8; 16];
        if r.read_exact(&mut head).await.is_err() {
            continue;
        }
        let h = u64::from_le_bytes(head[..8].try_into().unwrap());
        let n = u64::from_le_bytes(head[8..].try_into().unwrap());
        if n > crate::mods_online::CAP as u64 {
            let _ = r.stop(0u32.into());
            continue;
        }
        let mut b = Vec::with_capacity(n as usize);
        let mut said = None;
        got(h, 0, n);
        while let Ok(Some(k)) = r.read(&mut buf).await {
            b.extend_from_slice(&buf[..k]);
            if b.len() as u64 > n {
                break;
            }
            let pct = b.len() as u64 * 100 / n.max(1);
            if said != Some(pct) {
                said = Some(pct);
                got(h, b.len() as u64, n);
            }
        }
        if b.len() as u64 == n {
            out(h, b);
        }
    }
}

fn send_pack(c: &Conn, h: u64, b: std::sync::Arc<Vec<u8>>) {
    #[allow(irrefutable_let_patterns)]
    let Conn::Quic(c) = c.clone() else { return };
    n0_future::task::spawn(async move {
        if let Ok(mut s) = c.open_uni().await {
            let _ = s.write_all(&h.to_le_bytes()).await;
            let _ = s.write_all(&(b.len() as u64).to_le_bytes()).await;
            let _ = s.write_all(&b).await;
            let _ = s.finish();
        }
    });
}

type Packs = std::collections::HashMap<u64, std::sync::Arc<Vec<u8>>>;

/// Peer `to` wants mod `h`'s looks: the pack if the host has it (its own mod's, or one passed through already), else
/// the mod's owner is asked (once) and `to` waits for it.
fn want(to: &str, h: u64, room: &Room, joined: &[(String, Link, Conn)], packs: &mut Packs, wants: &mut std::collections::HashMap<u64, Vec<String>>) -> Option<std::sync::Arc<Vec<u8>>> {
    if let Some(b) = packs.get(&h) {
        return Some(b.clone());
    }
    // the host's court mod
    if let Some(d) = room.court_mod.as_ref().filter(|c| c.looks == h).and_then(|c| c.dir.as_deref()) {
        let b = std::sync::Arc::new(crate::mods_online::pack(d).ok().filter(|b| crate::mods_online::hash(b) == h)?);
        packs.insert(h, b.clone());
        return Some(b);
    }
    let (seat, _) = room.mods().find(|(_, w)| w.looks == h)?;
    // B216: the host's computer players' mods are the host's own
    if seat.peer == "host" || seat.peer == CPU {
        let b = std::sync::Arc::new(own_pack(room.seats.iter().flatten().filter(|s| s.peer == "host" || s.peer == CPU).map(|s| s.pick.clone()), h)?);
        packs.insert(h, b.clone());
        return Some(b);
    }
    let waiting = wants.entry(h).or_default();
    if waiting.is_empty()
        && let Some((_, l, _)) = joined.iter().find(|(p, ..)| *p == seat.peer)
    {
        l.send(&Msg::Want(h));
    }
    waiting.push(to.into());
    None
}

/// Mod `h`'s pack, if this machine has the mod (its own pick).
fn own_pack(picks: impl IntoIterator<Item = Pick>, h: u64) -> Option<Vec<u8>> {
    let w = picks.into_iter().filter_map(|p| p.r#mod).find(|w| w.looks == h)?;
    let b = crate::mods_online::pack(w.dir.as_deref()?).ok()?;
    (crate::mods_online::hash(&b) == h).then_some(b)
}

/// The host's clock for the round-trip probes, in µs.
fn micros(t0: n0_future::time::Instant) -> u64 {
    t0.elapsed().as_micros() as u64
}

/// A guest's arrivals into the host task: its Hello first (else it's dropped), then what it says and sends, then gone.
async fn guest(gtx: amp::UnboundedSender<Guest>, peer: String, conn: Conn, link: Link, mut inbox: Inbox) {
    let Some(Ok(Msg::Hello { build, picks, name, courts, device, seat, pack, tables, sim, manifest, id })) = inbox.msgs.recv().await else {
        conn.close(b"no hello");
        return;
    };
    let g = gtx.clone();
    let p = gtx.clone();
    n0_future::task::spawn(read_packs(conn.clone(), move |h, b| drop(g.send(Guest::Pack(h, b))), move |h, got, n| drop(p.send(Guest::Progress(h, got, n)))));
    let _ = gtx.send(Guest::In { peer: peer.clone(), name, picks, hand: Handshake { build, pack, tables, sim, manifest }, link: link.clone(), conn, courts, device, seat, id });
    loop {
        tokio::select! {
            m = inbox.msgs.recv() => match m {
                Some(Ok(m)) => drop(gtx.send(Guest::Said(peer.clone(), m))),
                _ => break,
            },
            Some(d) = inbox.dgrams.recv() => if let Some((to, data)) = undatagram(&d) {
                let _ = gtx.send(Guest::Datagram(peer.clone(), to, data.to_vec()));
            },
        }
    }
    let _ = gtx.send(Guest::Gone(peer, link));
}

/// The next iroh connection (never, on the browser's LAN).
async fn accept(ep: &Option<Endpoint>) -> Option<iroh::endpoint::Incoming> {
    match ep {
        Some(ep) => ep.accept().await,
        None => std::future::pending().await,
    }
}

/// The browser's LAN: a fresh WebRTC offer, its code shown.
async fn new_offer(cx: &Ctx) -> Option<rtc::Offer> {
    match rtc::offer().await {
        Ok((o, code)) => {
            bevy::log::info!("LAN offer: {code}");
            cx.say(Event::Code(code));
            Some(o)
        }
        Err(e) => {
            cx.say(Event::Failed(e));
            None
        }
    }
}

/// Refuse a guest (`why`), closing once the refusal has had time to arrive.
fn refuse(link: &Link, conn: Conn, why: String) {
    link.send(&Msg::Refused(why));
    n0_future::task::spawn(async move {
        n0_future::time::sleep(Duration::from_secs(2) + Duration::from_millis(LAG_MS.load(std::sync::atomic::Ordering::Relaxed))).await;
        conn.close(b"refused");
    });
}

async fn host(cx: &Ctx, mut room: Room, cmds: &mut amp::UnboundedReceiver<Cmd>) {
    // M175: the lobby plays the Rules choice (held till it ends)
    let _rules = crate::rules_choice::Online::host();
    // M171: the lobby plays this disc's rules; a guest on another disc gets its data for what differs
    (room.rules, room.sim) = crate::rules_choice::lobby();
    // M176: and its host's Match Speed
    room.hz = match crate::match_speed::chosen() {
        60 => 0,
        hz => hz,
    };
    room.names.insert("host".into(), cx.name.clone());
    room.courts.insert("host".into(), cx.courts.clone());
    room.devices.insert("host".into(), *cx.device.lock().unwrap());
    cx.say(Event::Hosting);
    // the lobby first: the codes follow as they're ready (B151: the short code took ~30 s before the screen came up)
    cx.say(Event::Room(room.clone()));
    // iroh: the ticket, and the short code rolled in the background; the browser's LAN: a WebRTC offer per guest, a
    // fresh one each time one is answered
    let mut answers = rtc::answers();
    let mut offer = None;
    let (ctx_, mut rolled) = amp::unbounded_channel::<Option<String>>();
    // B266: the host's home relay as it changes
    let (htx, mut homes) = amp::unbounded_channel::<RelayUrl>();
    match &cx.ep {
        Some(ep) => roll_code(cx, ep, ctx_, htx),
        None => {
            offer = new_offer(cx).await;
            cx.say(Event::Joinable);
            cx.say(Event::Status("Players join with this lobby's link (Copy Link, send it: they open it or Paste it in Join by Code); then Paste the link they send back.".into()));
        }
    }
    let (gtx, mut guests) = amp::unbounded_channel::<Guest>();
    let mut tick = n0_future::time::interval(REPUBLISH);
    let mut ping = n0_future::time::interval(Duration::from_secs(1));
    let mut h = Hosted::new(room);
    loop {
        h.settle(cx);
        h.list(cx);
        if h.start(cx) {
            // B196: back from the match to this lobby with the players still in
            let Some((r, j, g)) = relay(cx, std::mem::take(&mut h.room), std::mem::take(&mut h.joined), gtx.clone(), guests, cmds).await else { return };
            h.back(r, j);
            guests = g;
            continue;
        }
        tokio::select! {
            Some(inc) = accept(&cx.ep) => {
                let gtx = gtx.clone();
                n0_future::task::spawn(async move {
                    let Ok(conn) = async { inc.accept()?.await.map_err(Into::into) }.await.map_err(|e: Box<dyn std::error::Error + Send + Sync>| e) else { return };
                    let peer = conn.remote_id().to_string();
                    let Ok((tx, rx)) = conn.accept_bi().await else { return };
                    let (conn, link, inbox) = quic(conn, tx, rx);
                    guest(gtx, peer, conn, link, inbox).await;
                });
            }
            Some(a) = answers.recv() => match offer.take() {
                Some(o) if o.answers(&a) => {
                    let (gtx, ev) = (gtx.clone(), cx.ev.clone());
                    n0_future::task::spawn(async move {
                        match o.accept(&a).await {
                            Ok((peer, conn, link, inbox)) => guest(gtx, peer, conn, link, inbox).await,
                            Err(e) => drop(ev.send(Event::Status(e))),
                        }
                    });
                    cx.say(Event::Status("Connecting a player...".into()));
                    offer = new_offer(cx).await;
                }
                o => {
                    offer = o;
                    cx.say(Event::Status("That link answers an older one: send them this lobby's link again (Copy Link).".into()));
                }
            },
            Some(g) = guests.recv() => h.on_guest(cx, g),
            _ = ping.tick() => h.ping(cx),
            // B215: the countdown's next second (shown on every peer), and at 0 the start
            _ = n0_future::time::sleep(next_second(h.count)), if h.count.is_some() => h.count_down(cx),
            // B281: the wait's next second, and at 0 the stand-ins for every mod still not chosen
            _ = n0_future::time::sleep(next_second(h.wait)), if h.wait.is_some() => h.wait_down(cx),
            _ = tick.tick() => (h.dirty, h.republish) = (true, true),
            Some(r) = homes.recv() => h.home(r),
            Some(c) = rolled.recv() => h.rolled(cx, c),
            c = cmds.recv() => if !h.on_cmd(cx, c) { return },
        }
    }
}

/// iroh: the ticket, and the short code rolled in the background (sent on `rolled`), its home relay as it
/// changes on `homes`.
fn roll_code(cx: &Ctx, ep: &Endpoint, ctx_: amp::UnboundedSender<Option<String>>, htx: amp::UnboundedSender<RelayUrl>) {
    cx.say(Event::Code(EndpointTicket::new(ep.addr()).to_string()));
    // B224: the short code shown at once, checked and published in the background (re-rolled if taken)
    let first = session_code();
    bevy::log::info!("short code {first} shown");
    cx.say(Event::Short(first.clone()));
    cx.say(Event::Status("Putting the code online...".into()));
    let mut addrs = iroh::Watcher::stream(ep.watch_addr());
    let (ep2, ev2) = (ep.clone(), cx.ev.clone());
    let (dht, ep, relays, ev) = (cx.dht.clone(), ep.clone(), cx.relays, cx.ev.clone());
    n0_future::task::spawn(async move {
        let t = n0_future::time::Instant::now();
        // B175: a browser dials only the ticket's relay, so a code without one (the relay slower than bind's
        // 10 s) would time out there; native joiners would still find the host by the DHT
        // B266: and never without one while the relays are on (the 30 s cap published a relay-less code,
        // which a browser read as Relay off): a code without a relay is a Relay off host's
        if relays && ep.addr().relay_urls().next().is_none() {
            // B549: the stage a host stuck on "Connecting to the relay" is at
            bevy::log::info!("short code: waiting for a home relay");
        }
        while relays && ep.addr().relay_urls().next().is_none() {
            if n0_future::time::timeout(Duration::from_secs(30), ep.online()).await.is_err() {
                if ctx_.is_closed() {
                    return;
                }
                // B515: why (iOS Safari reaches the relays, yet its host waited here for good): none picked
                // yet (the latency probes didn't finish) or the picked one's last error
                let st = iroh::Watcher::get(&mut ep.home_relay_status());
                bevy::log::warn!("no home relay yet: {st:?}");
                let why = match st.iter().find_map(|r| r.last_error()) {
                    Some(e) => format!("relay error: {e}"),
                    None if st.is_empty() => "no relay picked yet".into(),
                    None => "relay not connected yet".into(),
                };
                let _ = ev.send(Event::Status(format!("Waiting for a relay to put the code online (no internet?): {why}...")));
            }
        }
        // B114: relays off, right after bind the address can still be empty; a bare ID in the code fails
        // the join with "no addressing information" when the DHT has no record of the host yet
        for _ in 0..50 {
            if ep.addr().ip_addrs().next().is_some() || ep.addr().relay_urls().next().is_some() {
                break;
            }
            n0_future::time::sleep(Duration::from_millis(100)).await;
        }
        bevy::log::info!("ticket with its addresses in {:?}", t.elapsed());
        // B321: a put that fails (the pkarr relay answers 429 for a while after Find's slot reads, the first
        // host after a page load) is tried again; meanwhile the lobby shows its whole ticket as the link
        let shown = std::sync::Mutex::new(first);
        let mut pause = Duration::from_secs(2);
        let c = loop {
            let ticket = code_ticket(&ep, None);
            let code = shown.lock().unwrap().clone();
            bevy::log::info!("short code {code}: checking and publishing it ({:?} in)", t.elapsed());
            // B549: a put that never answers (a stalled request on Android) counts as a failed one: the ticket
            // instead, joinable, tried again
            let c = roll(&dht, code, &ticket, |c| {
                *shown.lock().unwrap() = c.into();
                drop(ev.send(Event::Short(c.into())))
            });
            let c = n0_future::time::timeout(ROLL_CAP, c).await.unwrap_or_else(|_| Err(format!("no answer in {} s", ROLL_CAP.as_secs())));
            let why = match c {
                Ok(c) => break Some(c),
                _ if !relays || ctx_.is_closed() => break None,
                Err(why) => why,
            };
            bevy::log::warn!("short code not out in {:?} ({why}): the ticket instead, again in {pause:?}", t.elapsed());
            bevy::log::info!("lobby link {}", link(&ticket));
            let _ = ev.send(Event::Short(String::new()));
            let _ = ev.send(Event::Code(ticket));
            let _ = ev.send(Event::Joinable);
            // B467: the reason too, so a host whose friend can't find the lobby sees what's wrong
            let _ = ev.send(Event::Status(format!("No short code yet (retrying: {why}): share the lobby's link meanwhile.")));
            n0_future::time::sleep(pause).await;
            pause = (pause * 2).min(Duration::from_secs(30));
        };
        bevy::log::info!("short code {c:?} in {:?}", t.elapsed());
        let _ = ctx_.send(c);
    });
    // B266: the home relay as it changes (a new one picked, or a net report without one), so the code's
    // record follows it at once instead of sending browsers to the old relay until the next REPUBLISH
    n0_future::task::spawn(async move {
        let mut last = None;
        while let Some(a) = addrs.next().await {
            // the long code (the lobby's Copy long code while the relay's down) carries the addresses found since
            let _ = ev2.send(Event::Code(code_ticket(&ep2, None)));
            let r = a.relay_urls().next().cloned();
            if let Some(url) = &r
                && r != last
            {
                bevy::log::info!("home relay {r:?}");
                if htx.send(url.clone()).is_err() {
                    return;
                }
                last = r;
            }
        }
    });
}

/// A mod's pack to `to`: the host's own game, or a guest.
fn deliver(cx: &Ctx, to: &str, h: u64, b: &std::sync::Arc<Vec<u8>>, joined: &[(String, Link, Conn)]) {
    if to == "host" {
        cx.say(Event::Pack(h, b.to_vec()));
    } else if let Some((.., c)) = joined.iter().find(|(p, ..)| p == to) {
        send_pack(c, h, b.clone());
    }
}

/// The host's lobby, kept across its loop's events (and its matches, B196).
struct Hosted {
    room: Room,
    joined: Vec<(String, Link, Conn)>,
    // the short code once out, and the host's home relay, last seen (B266: its code's record keeps it while a net
    // report has none)
    code: Option<String>,
    home: Option<RelayUrl>,
    dirty: bool,
    listed_at: Option<n0_future::time::Instant>,
    // B275: the code's record goes out every REPUBLISH, not on every lobby change (the pkarr relay allows 10 puts)
    republish: bool,
    listed: bool,
    // the board slot this lobby is listed in (B116; SLOTS: none yet)
    slot: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    // B467: the last code or board put failed (the lobby says why until one goes out again)
    // B518: republishes in a row that didn't go out
    unlisted: std::sync::Arc<std::sync::atomic::AtomicU8>,
    // the round trips: each guest's last, and (full) the guests not yet answered since the start's probe, until when
    t0: n0_future::time::Instant,
    rtt: std::collections::HashMap<String, Duration>,
    // the lobby cards' last 5 round trips a guest (ms): the cards show the lowest, steady through a slow probe
    recent: std::collections::HashMap<String, std::collections::VecDeque<u32>>,
    // a host with every seat (`HST_NET_SYNCTEST`) starts at once
    starting: Option<(Vec<String>, n0_future::time::Instant)>,
    // B215: the countdown's end (Start, or everyone ready), then the match starts once (with mods) everyone's settled;
    // `auto`: everyone being ready may start one (not again after a cancel until someone readies)
    go: bool,
    count: Option<n0_future::time::Instant>,
    auto: bool,
    // B281: after Start, until when the players still choosing about a mod may (then they get its stand-in)
    wait: Option<n0_future::time::Instant>,
    // mods (M2i): the packs passed through, who waits for which, who has settled every mod's looks for this line-up
    packs: Packs,
    wants: std::collections::HashMap<u64, Vec<String>>,
    ready: std::collections::HashSet<String>,
    rates: Rates,
    emoted: [Option<n0_future::time::Instant>; 4],
}

impl Hosted {
    fn new(room: Room) -> Hosted {
        let t0 = n0_future::time::Instant::now();
        Hosted {
            starting: room.seats.iter().all(Option::is_some).then(|| (Vec::new(), t0)),
            room,
            joined: Vec::new(),
            code: None,
            home: None,
            dirty: true,
            listed_at: None,
            republish: true,
            listed: false,
            slot: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(SLOTS)),
            unlisted: std::sync::Arc::new(std::sync::atomic::AtomicU8::new(0)),
            t0,
            rtt: Default::default(),
            recent: Default::default(),
            go: false,
            count: None,
            auto: true,
            wait: None,
            packs: Default::default(),
            wants: Default::default(),
            ready: Default::default(),
            rates: Rates::default(),
            emoted: [None; 4],
        }
    }

    /// Started, everyone ready, and with mods everyone has their looks or stand-ins: a countdown, a last round trip;
    /// B281's wait for the players still choosing about a mod.
    fn settle(&mut self, cx: &Ctx) {
        // F9: a cup's matches start on the host's word only
        if self.starting.is_none() && self.count.is_none() && !self.go && self.auto && !self.room.tour && self.room.team == 0 && self.room.all_set() && self.room.resume_ready() {
            self.auto = false;
            self.count_or_hold();
            broadcast(&self.joined, &Msg::Room(self.room.clone()));
            cx.say(Event::Room(self.room.clone()));
        }
        // M161: the downloads done, the held start counts down; one begun during the countdown holds it again
        let downloading = !self.room.fetching.is_empty();
        if (self.room.held && !downloading) || (self.count.is_some() && downloading) {
            self.count_or_hold();
            broadcast(&self.joined, &Msg::Room(self.room.clone()));
            cx.say(Event::Room(self.room.clone()));
        }
        if self.starting.is_none()
            && self.go
            && (self.room.mods().next().is_none() || std::iter::once("host").chain(self.joined.iter().map(|(p, ..)| p.as_str())).all(|p| self.ready.contains(p)))
        {
            // a fresh round trip from everyone before the input delay is picked (3 s at most)
            broadcast(&self.joined, &Msg::Ping(micros(self.t0)));
            self.starting = Some((self.joined.iter().map(|(p, ..)| p.clone()).collect(), n0_future::time::Instant::now() + Duration::from_secs(3)));
        }
        // B281: Start waits DECIDE_MS for the players still choosing about a mod; none left or no start: no wait
        let was = (self.room.wait, self.room.stand_in);
        if !self.go || self.room.deciding.is_empty() {
            self.wait = None;
            self.room.wait = 0;
        } else if self.wait.is_none() && !self.room.stand_in && self.starting.is_none() {
            self.wait = Some(n0_future::time::Instant::now() + Duration::from_millis(DECIDE_MS.load(std::sync::atomic::Ordering::Relaxed)));
            self.room.wait = left(self.wait);
        }
        self.room.stand_in &= self.go;
        if was != (self.room.wait, self.room.stand_in) {
            broadcast(&self.joined, &Msg::Room(self.room.clone()));
            cx.say(Event::Room(self.room.clone()));
        }
    }

    /// The lobby's listing: its code's record and board slot (in the background), LAN data.
    fn list(&mut self, cx: &Ctx) {
        // B518: a join changes the room a few times in a row (join, pick, ready) and each listing is a read and a put
        // on the pkarr relay, which with the guest's own lookups on the same Wi-Fi went past its rate limit: "Others
        // may not find this lobby" as someone joined. Between republishes a listing goes out at most every
        // `LIST_GAP`; the changes in between go with the next one (the next event, or the tick at the latest)
        if self.dirty && (self.republish || self.listed_at.is_none_or(|t: n0_future::time::Instant| t.elapsed() >= LIST_GAP)) {
            self.dirty = false;
            self.listed_at = Some(n0_future::time::Instant::now());
            // listing in the background: a slow DHT put never holds up a join
            if let Some(ep) = &cx.ep {
                let l = self.room.clone();
                // B213: a private lobby keeps only its short code; once, its public listing is overwritten as full
                let put = !l.private || std::mem::take(&mut self.listed);
                self.listed |= !l.private;
                ep.set_user_data_for_address_lookup(lan_data(&Listing::of(ep.id(), &l)).filter(|_| !l.private));
                let cx2 = Ctx { ep: cx.ep.clone(), dht: cx.dht.clone(), lan: cx.lan.clone(), ev: cx.ev.clone(), name: String::new(), courts: cx.courts.clone(), device: cx.device.clone(), seat: None, relays: cx.relays };
                let n = lobby_number(ep.id());
                let (code, ticket) = (self.code.clone(), code_ticket(ep, self.home.as_ref()));
                let (id, slot, unlisted) = (ep.id(), self.slot.clone(), self.unlisted.clone());
                let again = std::mem::take(&mut self.republish);
                n0_future::task::spawn(async move {
                    if let Some(c) = code {
                        let mut r = Ok(());
                        if again {
                            // B549: a stalled put is a missed one, not a republish task left hanging
                            r = n0_future::time::timeout(ROLL_CAP, publish_code(&cx2.dht, c.clone(), &ticket))
                                .await
                                .unwrap_or_else(|_| Err(format!("no answer in {} s", ROLL_CAP.as_secs())))
                                .map(|_| ())
                                .map_err(|e| format!("the code {c} didn't go out ({e})"));
                        }
                        if put && r.is_ok() {
                            // B213: a private lobby's board slot is overwritten as full, like its DHT listing
                            let full = Listing::of(id, &l);
                            let taken = if l.private { full.seats } else { full.taken };
                            r = list_in_slot(&cx2.dht, &slot, &Listing { code: c, taken, ..full }).await.map_err(|e| format!("it isn't on the lobby list ({e})"));
                        }
                        // B467: a host whose friend can't find the lobby sees why (and when it's fixed)
                        match r {
                            Err(why) => {
                                bevy::log::warn!("lobby: {why}");
                                // B518: one miss leaves the last republish's record standing (a code is stale only
                                // after `STALE`): the host hears of it from the second miss in a row on
                                if unlisted.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= 1 {
                                    cx2.say(Event::Status(format!("Others may not find this lobby: {why}. Trying again in {} s.", REPUBLISH.as_secs())));
                                }
                            }
                            Ok(()) if unlisted.swap(0, std::sync::atomic::Ordering::Relaxed) >= 2 => cx2.say(Event::Status("The lobby is listed again: Waiting for players...".into())),
                            Ok(()) => {}
                        }
                    }
                    if put {
                        announce(&cx2, n, &l).await
                    }
                });
            }
        }
    }

    /// Everyone's round trip in (or the probe's time up): the match starts. True if it did.
    fn start(&mut self, cx: &Ctx) -> bool {
        if let Some((waiting, until)) = &self.starting
            && (waiting.is_empty() || n0_future::time::Instant::now() >= *until)
        {
            // B732: each peer's best recent round trip (no answer in time counts as 250 ms); a slower peer just stalls
            // the match more
            let worst = self.joined.iter().map(|(p, ..)| best_rtt(self.recent.get(p))).max().unwrap_or_default();
            self.room.delay = delay_at(worst, self.room.match_hz());
            // F9: a machine watching a cup's match gets everyone's pads only over the lockstep (the host relays them)
            self.room.lockstep = std::env::var_os("HST_NET_LOCKSTEP").is_some() || ((self.room.tour || self.room.team != 0) && !self.room.watchers().is_empty());
            self.room.seed = (SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_nanos()) as u32) | 1;
            self.room.resume_seats();
            self.room.bots();
            // F32b: the host's own dice for who serves first (the match's seed is the match's)
            self.room.first_server = self.room.draw_first_server(std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), 0u8));
            if self.room.tour || self.room.team != 0 {
                // F9: back from this match, each machine says so again before the next one
                self.room.ready.clear();
            }
            broadcast(&self.joined, &Msg::Start(self.room.clone()));
            cx.say(Event::Status(format!("Round trip {} ms, input delay {} ticks.", worst.as_millis(), self.room.delay)));
            cx.say(Event::Start(self.room.clone(), "host".into()));
            if let Some(ep) = &cx.ep {
                ep.set_user_data_for_address_lookup(None);
            }
            return true;
        }
        false
    }

    /// Back from a match with the players still in.
    fn back(&mut self, room: Room, joined: Vec<(String, Link, Conn)>) {
        (self.room, self.joined, self.starting, self.go, self.count, self.auto) = (room, joined, None, false, None, true);
        // M197: a resumed match's offer is spent (a new save comes with the next drop)
        self.room.resume = None;
        self.ready.clear();
        self.dirty = true;
    }

    /// A guest's connection, message, pack or leaving.
    fn on_guest(&mut self, cx: &Ctx, g: Guest) {
        match g {
            Guest::In { peer, name, picks, hand, link, conn, courts, device, id, .. } => {
                // B551: the same peer on a new connection (it left and came back before its old one was seen to
                // drop): the old one goes, its seats free for it to take back
                let mut back = Vec::new();
                if let Some(i) = self.joined.iter().position(|(p, ..)| *p == peer) {
                    self.joined.remove(i).2.close(b"rejoined");
                    back = self.room.reclaim(&peer);
                    self.ready.clear();
                    (self.starting, self.go, self.count, self.room.count) = (None, false, None, 0);
                    broadcast(&self.joined, &Msg::Room(self.room.clone()));
                    cx.say(Event::Room(self.room.clone()));
                    self.dirty = true;
                }
                // M197: resuming, a player of the saved match back takes its own seats; nobody else takes them
                let ret = self.room.returning(&peer, id.as_deref(), &name);
                let kept = self.room.kept();
                if !ret.is_empty() {
                    back = ret.clone();
                }
                if !kept.is_empty() {
                    let free: Vec<usize> = (0..self.room.seats.len()).filter(|i| self.room.seats[*i].is_none() && !kept.contains(i) && !back.contains(i)).collect();
                    back.extend(free);
                }
                let spare = self.room.open() - kept.iter().filter(|i| !back.contains(i)).count();
                let why = if let Err(e) = hand.check(&Handshake::here()) {
                    Some(e)
                } else if let Err(e) = picks_ok(&picks) {
                    Some(e)
                } else if !self.room.cup.is_empty() {
                    Some("the tournament has started".into())
                } else if self.room.team_full(picks.len()) {
                    // F69: a team-up lobby's other side is the computer's
                    Some(format!("the team-up lobby is full ({TEAM_PEOPLE} players)"))
                } else if self.starting.is_some() || picks.len() > spare || !self.room.take_from(&peer, &picks, &back) {
                    Some(format!("not enough open seats ({} open, you bring {})", self.room.open(), picks.len()))
                } else {
                    None
                };
                if let Some(why) = why {
                    refuse(&link, conn, why);
                    return;
                }
                crossplay_send(&hand, &conn);
                let name = if name.trim().is_empty() { short(&peer).to_string() } else { name.chars().take(16).collect() };
                // B549: someone reached the lobby (board, LAN or link) before its short code went out: friends can
                // join, whatever stage the code is stuck at
                if cx.relays && self.code.is_none() {
                    bevy::log::info!("joinable: {name} joined before the short code went out");
                    cx.say(Event::Joinable);
                }
                cx.say(Event::Status(format!("{name} joined.")));
                self.room.names.insert(peer.clone(), name);
                self.room.courts.insert(peer.clone(), courts);
                self.room.devices.insert(peer.clone(), device);
                if let Some(id) = id {
                    self.room.ids.insert(peer.clone(), id);
                }
                // M197: a returning player plays its saved picks, nothing to choose
                if ret.is_empty() {
                    self.room.picking.insert(peer.clone());
                } else {
                    self.room.saved_picks(&peer);
                }
                link.send(&Msg::Ping(micros(self.t0)));
                self.joined.push((peer, link, conn));
                self.ready.clear();
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
                self.dirty = true;
            }
            Guest::Said(peer, Msg::Ready(v)) if v == self.room.ver => drop(self.ready.insert(peer)),
            Guest::Said(peer, Msg::Deciding(d)) => deciding(cx, &self.joined, &mut self.room, peer, d),
            Guest::Said(peer, Msg::Fetching(f)) => fetching(cx, &self.joined, &mut self.room, peer, f),
            Guest::Said(peer, Msg::Prepared(p)) => {
                let changed = if p { self.room.ready.insert(peer) } else { self.room.ready.remove(&peer) };
                self.auto |= p;
                if changed && !p && self.count.take().is_some() {
                    self.room.count = 0;
                }
                if changed {
                    broadcast(&self.joined, &Msg::Room(self.room.clone()));
                    cx.say(Event::Room(self.room.clone()));
                }
            }
            // B522: a guest's player to the other team (a line-up change, as the host's Doubles)
            Guest::Said(peer, Msg::Team(i)) => {
                if self.starting.is_none() && !self.room.resuming() && self.room.switch_team(&peer, i as usize) {
                    self.ready.clear();
                    broadcast(&self.joined, &Msg::Room(self.room.clone()));
                    cx.say(Event::Room(self.room.clone()));
                    self.dirty = true;
                }
            }
            Guest::Said(peer, Msg::Picks(p)) => {
                let ok = self.room.allowed(&p);
                // B275: a refused pick is a message to both, not a seat change (the guest stays)
                if let Err(why) = &ok {
                    let name = self.room.names.get(&peer).cloned().unwrap_or_else(|| short(&peer).into());
                    cx.say(Event::Status(format!("{name}'s pick was refused: {why}")));
                    if let Some((_, l, _)) = self.joined.iter().find(|(p, ..)| *p == peer) {
                        l.send(&Msg::Chat { from: "host".into(), name: "Lobby".into(), text: format!("Your pick was refused: {why}") });
                    }
                }
                if self.starting.is_none() && !self.room.resuming() && ok.is_ok() && self.room.repick(&peer, &p) {
                    self.ready.clear();
                    broadcast(&self.joined, &Msg::Room(self.room.clone()));
                    cx.say(Event::Room(self.room.clone()));
                    self.dirty = true;
                }
            }
            // B201: a guest's cursors, shown live to everyone (not a line-up change: no relisting, no ready reset)
            Guest::Said(peer, Msg::Live(l)) => {
                if self.starting.is_none() && self.room.names.contains_key(&peer) && self.room.live.get(&peer) != Some(&l) {
                    self.room.live.insert(peer, l);
                    broadcast(&self.joined, &Msg::Room(self.room.clone()));
                    cx.say(Event::Room(self.room.clone()));
                }
            }
            Guest::Said(_, Msg::Cancel) if self.cancel() => {
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
            }
            Guest::Said(peer, Msg::Want(h)) => {
                if let Some(b) = want(&peer, h, &self.room, &self.joined, &mut self.packs, &mut self.wants) {
                    deliver(cx, &peer, h, &b, &self.joined);
                }
            }
            Guest::Pack(h, b) if crate::mods_online::hash(&b) == h => {
                let b = std::sync::Arc::new(b);
                for to in self.wants.remove(&h).unwrap_or_default() {
                    deliver(cx, &to, h, &b, &self.joined);
                }
                self.packs.insert(h, b);
            }
            // B537: the host's own wait for a guest's mod shows how far it is
            Guest::Progress(h, got, n) if self.wants.get(&h).is_some_and(|w| w.iter().any(|p| p == "host")) => cx.say(Event::Progress(h, got, n)),
            Guest::Said(peer, Msg::Chat { text, .. }) => chat(cx, &peer, &text, &self.room.names, &self.joined, &mut self.rates),
            Guest::Said(peer, Msg::Emote { seat, dir }) => emote(cx, &peer, seat, dir, &self.room, &self.joined, &mut self.emoted),
            // M95: a guest's input changed (shown only: no relisting, no ready reset)
            Guest::Said(peer, Msg::Device(d)) => {
                if self.room.names.contains_key(&peer) && self.room.devices.get(&peer) != Some(&d) {
                    self.room.devices.insert(peer, d);
                    broadcast(&self.joined, &Msg::Room(self.room.clone()));
                    cx.say(Event::Room(self.room.clone()));
                }
            }
            Guest::Said(peer, Msg::Pong(sent)) => {
                self.rtt.insert(peer.clone(), Duration::from_micros(micros(self.t0).saturating_sub(sent)));
                let r = self.recent.entry(peer.clone()).or_default();
                r.push_back(self.rtt[&peer].as_millis() as u32);
                if r.len() > 5 {
                    r.pop_front();
                }
                if let Some((waiting, _)) = &mut self.starting {
                    waiting.retain(|p| *p != peer);
                }
            }
            Guest::Said(..) | Guest::Datagram(..) | Guest::Pack(..) | Guest::Progress(..) => {}
            Guest::Gone(peer, link) => {
                // B551: an old connection's end, the peer back on a newer one, frees nothing
                if !self.joined.iter().any(|(p, l, _)| *p == peer && l.same(&link)) {
                    return;
                }
                self.recent.remove(&peer);
                self.ready.clear();
                let name = self.room.names.get(&peer).cloned().unwrap_or_else(|| short(&peer).into());
                self.room.leave(&peer);
                self.joined.retain(|(p, ..)| *p != peer);
                (self.starting, self.go, self.count, self.room.count) = (None, false, None, 0);
                cx.say(Event::Status(format!("{name} left.")));
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
                self.dirty = true;
            }
        }
    }

    /// M197: the unfinished match offered (resumed if it says so), or the choice changed: everyone's lobby again.
    fn resume(&mut self, cx: &Ctx, c: Cmd) {
        if self.starting.is_some() || self.count.is_some() || self.go {
            return;
        }
        let changed = match c {
            Cmd::Resume(r) => {
                let on = r.as_ref().is_some_and(|r| r.on);
                self.room.resume = r.map(|r| Resume { on: false, ..r });
                self.room.ver += 1;
                if on && !self.room.resume_on(true) {
                    cx.say(Event::Status("Someone here wasn't in the unfinished match: New match.".into()));
                }
                true
            }
            Cmd::ResumeOn(on) if self.room.resuming() != on => {
                let ok = self.room.resume_on(on);
                if !ok && on {
                    cx.say(Event::Status("Someone here wasn't in the unfinished match: it can't be resumed with them.".into()));
                }
                ok
            }
            _ => false,
        };
        if changed {
            self.ready.clear();
            broadcast(&self.joined, &Msg::Room(self.room.clone()));
            cx.say(Event::Room(self.room.clone()));
            self.dirty = true;
        }
    }

    /// The round-trip probe, and the cards' round trips (B370).
    fn ping(&mut self, cx: &Ctx) {
        broadcast(&self.joined, &Msg::Ping(micros(self.t0)));
        // B370: the round trips the lobby's cards show (each guest's lowest of its last 5), to everyone when one
        // moves 10 ms or a guest comes or goes: a Room sent each small wobble queued the next probe behind it
        let ms: std::collections::BTreeMap<String, u32> = self.joined.iter().filter_map(|(p, ..)| Some((p.clone(), self.recent.get(p)?.iter().min()?.div_ceil(5) * 5))).collect();
        let moved = ms.len() != self.room.ping.len() || ms.iter().any(|(p, v)| self.room.ping.get(p).is_none_or(|o| v.abs_diff(*o) >= 10));
        // B733: and each guest's path (a relayed link turning direct once hole punching gets through, or back)
        let paths: std::collections::BTreeMap<String, PathKind> = self.joined.iter().filter_map(|(p, _, c)| Some((p.clone(), c.path_kind()?))).collect();
        let moved = moved || paths != self.room.path;
        if self.starting.is_none() && moved {
            self.room.ping = ms;
            self.room.path = paths;
            broadcast(&self.joined, &Msg::Room(self.room.clone()));
            cx.say(Event::Room(self.room.clone()));
        }
    }

    fn count_down(&mut self, cx: &Ctx) {
        self.room.count = left(self.count);
        if self.room.count == 0 {
            (self.count, self.go) = (None, true);
        }
        broadcast(&self.joined, &Msg::Room(self.room.clone()));
        cx.say(Event::Room(self.room.clone()));
    }

    /// M161: the start's countdown, or with anyone still downloading the hold until they're done (no countdown).
    fn count_or_hold(&mut self) {
        self.room.held = !self.room.fetching.is_empty();
        self.count = (!self.room.held).then(|| n0_future::time::Instant::now() + Duration::from_millis(COUNTDOWN_MS.load(std::sync::atomic::Ordering::Relaxed)));
        self.room.count = left(self.count);
    }

    /// B215 / M161: the start's countdown, its hold for the downloads, or (the countdown over) B281's wait for the
    /// players still choosing about a mod, stopped; false with none running. Too late once the start's probe is out.
    fn cancel(&mut self) -> bool {
        let go = self.starting.is_none() && std::mem::take(&mut self.go);
        let was = self.count.take().is_some() | std::mem::take(&mut self.room.held) | go;
        if was {
            (self.wait, self.room.count, self.room.wait, self.room.stand_in) = (None, 0, 0, false);
        }
        was
    }

    fn wait_down(&mut self, cx: &Ctx) {
        self.room.wait = left(self.wait);
        if self.room.wait == 0 {
            (self.wait, self.room.stand_in) = (None, true);
        }
        broadcast(&self.joined, &Msg::Room(self.room.clone()));
        cx.say(Event::Room(self.room.clone()));
    }

    fn home(&mut self, r: RelayUrl) {
        if self.code.is_some() && self.home.as_ref() != Some(&r) {
            (self.dirty, self.republish) = (true, true);
        }
        self.home = Some(r);
    }

    /// The short code rolled (or none).
    fn rolled(&mut self, cx: &Ctx, c: Option<String>) {
        self.code = c;
        cx.say(Event::Short(self.code.clone().unwrap_or_default()));
        // B322: the guests show it too
        self.room.short = self.code.clone().unwrap_or_default();
        broadcast(&self.joined, &Msg::Room(self.room.clone()));
        cx.say(Event::Room(self.room.clone()));
        if self.code.is_some() {
            cx.say(Event::Joinable);
        }
        cx.say(Event::Status(if self.code.is_some() { "Waiting for players..." } else { "No short code (no internet?): players on this network find the lobby with Find." }.into()));
        self.dirty = true;
    }

    /// The host's own command; false once it leaves.
    fn on_cmd(&mut self, cx: &Ctx, c: Option<Cmd>) -> bool {
        // M197: resuming, the line-up, court and rules are the save's
        let locked = matches!(
            c,
            Some(Cmd::Picks(_) | Cmd::Venue(..) | Cmd::UmpireMod(_) | Cmd::CourtMod(_) | Cmd::RandomCourt(_) | Cmd::Bot(..) | Cmd::Doubles(_) | Cmd::Swap(..) | Cmd::Handicap(..) | Cmd::Vanilla(_) | Cmd::NoMarks(_) | Cmd::Team(_))
        );
        if locked && self.room.resuming() && self.starting.is_none() {
            return true;
        }
        if let Some(c @ (Cmd::Resume(_) | Cmd::ResumeOn(_))) = c {
            self.resume(cx, c);
            return true;
        }
        match c {
            Some(Cmd::Ready(v)) if v == self.room.ver => drop(self.ready.insert("host".into())),
            Some(Cmd::Deciding(d)) => deciding(cx, &self.joined, &mut self.room, "host".into(), d),
            Some(Cmd::Fetching(f)) => fetching(cx, &self.joined, &mut self.room, "host".into(), f),
            Some(Cmd::Start) if self.count.is_none() && !self.room.held && !self.go && self.starting.is_none() && self.room.resume_ready() => {
                self.auto = false;
                self.count_or_hold();
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
            }
            Some(Cmd::Cancel) if self.cancel() => {
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
            }
            Some(Cmd::Picks(p)) if self.room.allowed(&p).is_err() => cx.say(Event::Status(format!("Pick refused: {}", self.room.allowed(&p).unwrap_err()))),
            Some(Cmd::Bot(_, Some(p))) if self.room.allowed(std::slice::from_ref(&p)).is_err() => {
                cx.say(Event::Status(format!("Pick refused: {}", self.room.allowed(std::slice::from_ref(&p)).unwrap_err())));
            }
            Some(Cmd::Picks(p)) if self.starting.is_none() && self.room.repick("host", &p) => {
                self.auto = true;
                self.ready.clear();
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
                self.dirty = true;
            }
            Some(Cmd::Live(l)) if self.starting.is_none() => {
                self.room.live.insert("host".into(), l);
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
            }
            Some(c @ (Cmd::Bot(..) | Cmd::Doubles(_) | Cmd::Swap(..) | Cmd::Handicap(..))) if self.starting.is_none() => {
                let changed = match c {
                    Cmd::Bot(i, p) => self.room.bot(i, p),
                    // F9: singles or doubles leaves a tournament
                    Cmd::Doubles(d) => std::mem::take(&mut self.room.tour) | self.room.leave_team() | self.room.set_doubles(d),
                    Cmd::Swap(a, b) => self.room.swap(a, b),
                    Cmd::Handicap(i, h) => self.room.set_handicap(i, h),
                    _ => false,
                };
                if changed {
                    self.ready.clear();
                    broadcast(&self.joined, &Msg::Room(self.room.clone()));
                    cx.say(Event::Room(self.room.clone()));
                    self.dirty = true;
                }
            }
            Some(c @ (Cmd::Tour(_) | Cmd::Cup(_) | Cmd::Lineup(..) | Cmd::TeamUp(_) | Cmd::TeamRun(_))) if self.starting.is_none() => {
                let changed = match c {
                    Cmd::Tour(on) => (on && self.room.leave_team()) | self.room.set_tour(on),
                    Cmd::TeamUp(m) => self.room.set_team(m),
                    Cmd::TeamRun(text) => self.room.set_run(text),
                    Cmd::Cup(text) => self.room.set_cup(text),
                    Cmd::Lineup(doubles, seats) => self.room.lineup(doubles, seats),
                    _ => false,
                };
                if changed {
                    self.ready.clear();
                    broadcast(&self.joined, &Msg::Room(self.room.clone()));
                    cx.say(Event::Room(self.room.clone()));
                    self.dirty = true;
                }
            }
            // B829: the host's setup shown to the guests, the lobby's ready and line-up as they were
            Some(Cmd::CupSetup(text)) if self.starting.is_none() && self.room.set_setup(&text) => {
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
                self.dirty = true;
            }
            Some(Cmd::Vanilla(v)) if self.starting.is_none() && self.room.set_vanilla(v) => {
                self.ready.clear();
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
                self.dirty = true;
            }
            Some(Cmd::NoMarks(v)) if self.starting.is_none() && v != self.room.no_marks => {
                self.room.no_marks = v;
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
                self.dirty = true;
            }
            Some(Cmd::Private(p)) if self.starting.is_none() && p != self.room.private => {
                self.room.private = p;
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
                // B518: the host's own Public/Private goes on (or off) the list at once
                (self.dirty, self.listed_at) = (true, None);
            }
            Some(Cmd::Venue(court, sets, games, umpire)) if self.starting.is_none() => {
                (self.room.court, self.room.sets, self.room.games, self.room.umpire) = (court, sets, games, umpire);
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
                self.dirty = true;
            }
            Some(Cmd::UmpireMod(u)) if self.starting.is_none() && u != self.room.umpire_mod => {
                self.room.umpire_mod = u;
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
                self.dirty = true;
            }
            Some(Cmd::CourtMod(c)) if self.starting.is_none() && c != self.room.court_mod => {
                self.room.court_mod = c;
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
                self.dirty = true;
            }
            Some(Cmd::RandomCourt(r)) if self.starting.is_none() && r != self.room.random => {
                self.room.random = r;
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
                self.dirty = true;
            }
            Some(Cmd::Kick(peer)) => {
                if let Some((_, l, c)) = self.joined.iter().find(|(p, ..)| *p == peer) {
                    refuse(l, c.clone(), "the host took you out of the lobby".into());
                    let name = self.room.names.get(&peer).cloned().unwrap_or_else(|| short(&peer).into());
                    self.ready.clear();
                    self.room.leave(&peer);
                    self.joined.retain(|(p, ..)| *p != peer);
                    (self.starting, self.go, self.count, self.room.count) = (None, false, None, 0);
                    cx.say(Event::Status(format!("{name} was taken out.")));
                    broadcast(&self.joined, &Msg::Room(self.room.clone()));
                    cx.say(Event::Room(self.room.clone()));
                    self.dirty = true;
                }
            }
            Some(Cmd::Chat(t)) => chat(cx, "host", &t, &self.room.names, &self.joined, &mut self.rates),
            Some(Cmd::Emote(seat, dir)) => emote(cx, "host", seat, dir, &self.room, &self.joined, &mut self.emoted),
            Some(Cmd::Device(d)) if self.room.devices.get("host") != Some(&d) => {
                self.room.devices.insert("host".into(), d);
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
            }
            Some(Cmd::Want(h)) => {
                if let Some(b) = want("host", h, &self.room, &self.joined, &mut self.packs, &mut self.wants) {
                    deliver(cx, "host", h, &b, &self.joined);
                }
            }
            Some(Cmd::Leave) | None => {
                for (_, _, conn) in &self.joined {
                    conn.close(b"host left");
                }
                if let Some(ep) = &cx.ep {
                    ep.set_user_data_for_address_lookup(None);
                }
                // an empty listing ages out in STALE; a full one isn't shown
                return false;
            }
            Some(_) => {}
        }
        true
    }
}

/// B281: `peer` still choosing about a mod (or not any more), shown to everyone.
fn deciding(cx: &Ctx, joined: &[(String, Link, Conn)], room: &mut Room, peer: String, d: bool) {
    if (d && room.names.contains_key(&peer) && room.deciding.insert(peer.clone())) || (!d && room.deciding.remove(&peer)) {
        broadcast(joined, &Msg::Room(room.clone()));
        cx.say(Event::Room(room.clone()));
    }
}

/// M122: `peer` downloading a mod's looks this far, or done: to everyone when it changes (shown only: no relisting,
/// no ready reset).
fn fetching(cx: &Ctx, joined: &[(String, Link, Conn)], room: &mut Room, peer: String, f: Option<u8>) {
    let changed = match f {
        Some(pct) if room.names.contains_key(&peer) => room.fetching.insert(peer, pct.min(100)) != Some(pct.min(100)),
        Some(_) => false,
        None => room.fetching.remove(&peer).is_some(),
    };
    if changed {
        broadcast(joined, &Msg::Room(room.clone()));
        cx.say(Event::Room(room.clone()));
    }
}

/// B215: the countdown ending at `end`: whole seconds left (rounded up; 0 when over or none).
fn left(end: Option<n0_future::time::Instant>) -> u32 {
    end.map_or(0, |e| e.saturating_duration_since(n0_future::time::Instant::now()).as_millis().div_ceil(1000) as u32)
}

/// B215: how long until the countdown's shown seconds drop (its end within the last second).
fn next_second(end: Option<n0_future::time::Instant>) -> Duration {
    let rest = end.map_or(Duration::ZERO, |e| e.saturating_duration_since(n0_future::time::Instant::now()));
    rest.saturating_sub(Duration::from_secs(left(end).saturating_sub(1) as u64))
}

/// The host in the match: every guest's match messages go to the app and the other guests, the app's to every guest;
/// a guest dropping ends the match for everyone.
/// The host in the match: passes the match's messages and datagrams on. B196: a guest's connection going away says
/// nothing (the match sees the silence, `play/recover.rs`); while the match says someone is away, a joiner (by the
/// same name first) takes their seats and gets the line-up to rejoin with.
/// Whose seats a mid-match joiner called `name` takes: (M126) the away peer in the seat it says it had (a refresh or
/// crash), else one away by that name, else the first away.
fn back_for(room: &Room, away: &[String], name: &str, seat: Option<u8>) -> Option<String> {
    let had = seat.and_then(|s| room.seats.get(s as usize)?.as_ref()).map(|s| s.peer.as_str());
    away.iter().find(|p| had == Some(p.as_str())).or_else(|| away.iter().find(|p| room.names.get(*p).is_some_and(|n| n == name))).or(away.first()).cloned()
}

/// B602: guest `peer`'s match message as the host passes it on, or `None`: only the host says who's away, sends its
/// state or a restart and ends the match into the lobby; a guest's pads count only for the seats it holds in `room`;
/// its keep-alive, loaded and switched-away words are about itself whatever name it puts in them.
fn from_guest(room: &Room, peer: &str, m: Msg) -> Option<Msg> {
    let held = |seats: Vec<(u8, [u8; 6])>| -> Option<Vec<(u8, [u8; 6])>> {
        let v: Vec<_> = seats.into_iter().filter(|(s, _)| room.seats.get(*s as usize).and_then(|s| s.as_ref()).is_some_and(|s| s.peer == peer)).collect();
        (!v.is_empty()).then_some(v)
    };
    match m {
        Msg::Away { .. } | Msg::Restart { .. } | Msg::State { .. } | Msg::Lobby(_) => None,
        Msg::Pads { tick, seats } => Some(Msg::Pads { tick, seats: held(seats)? }),
        Msg::Intro { tick, seats } => Some(Msg::Intro { tick, seats: held(seats)? }),
        Msg::Alive(_) => Some(Msg::Alive(peer.into())),
        Msg::Loaded(_) => Some(Msg::Loaded(peer.into())),
        Msg::Hidden(_) => Some(Msg::Hidden(peer.into())),
        m => m.in_match().then_some(m),
    }
}

/// The match; back to the lobby (B196): the lobby's room, the guests still in, their messages.
type Back = (Room, Vec<(String, Link, Conn)>, amp::UnboundedReceiver<Guest>);

async fn relay(cx: &Ctx, mut room: Room, mut joined: Vec<(String, Link, Conn)>, gtx: amp::UnboundedSender<Guest>, mut guests: amp::UnboundedReceiver<Guest>, cmds: &mut amp::UnboundedReceiver<Cmd>) -> Option<Back> {
    let mut away: Vec<String> = Vec::new();
    let mut rates = Rates::default();
    loop {
        let to = |peer: &str| joined.iter().find(|(p, ..)| p == peer).map(|(_, _, c)| c.clone());
        tokio::select! {
            Some(inc) = accept(&cx.ep) => {
                let gtx = gtx.clone();
                n0_future::task::spawn(async move {
                    let Ok(conn) = async { inc.accept()?.await.map_err(Into::into) }.await.map_err(|e: Box<dyn std::error::Error + Send + Sync>| e) else { return };
                    let peer = conn.remote_id().to_string();
                    let Ok((tx, rx)) = conn.accept_bi().await else { return };
                    let (conn, link, inbox) = quic(conn, tx, rx);
                    guest(gtx, peer, conn, link, inbox).await;
                });
            }
            Some(g) = guests.recv() => match g {
                Guest::Said(peer, Msg::Chat { text, .. }) => chat(cx, &peer, &text, &room.names, &joined, &mut rates),
                // only the host says who's away and restarts the match
                Guest::Said(peer, m) if m.in_match() => {
                    if let Some(m) = from_guest(&room, &peer, m) {
                        joined.iter().filter(|(p, ..)| *p != peer).for_each(|(_, l, _)| l.send(&m));
                        cx.say(Event::Match(peer, m));
                    }
                }
                Guest::Gone(peer, link) => joined.retain(|(p, l, _)| !(*p == peer && l.same(&link))),
                Guest::In { peer, name, hand, link, conn, seat, .. } => {
                    // ponytail: the rejoiner plays the seat's old picks (a mod pick it lacks shows its stand-in)
                    let back = back_for(&room, &away, &name, seat);
                    match back {
                        Some(_) if let Err(e) = hand.check(&Handshake::here()) => refuse(&link, conn, e),
                        Some(old) => {
                            bevy::log::info!("{name} ({}) rejoins for {}", short(&peer), short(&old));
                            // M178: a rejoiner on another disc gets this disc's data too; it holds the Start until
                            // that's laid over its disc and checked (`Crossplay::holds`)
                            crossplay_send(&hand, &conn);
                            away.retain(|p| *p != old);
                            if let Some(i) = joined.iter().position(|(p, ..)| *p == old) {
                                joined.remove(i).2.close(b"rejoined");
                            }
                            let mut r = room.clone();
                            r.rejoined(&old, &peer, &name);
                            r.rejoin = true;
                            link.send(&Msg::Start(r));
                            joined.push((peer.clone(), link, conn));
                            cx.say(Event::Match("host".into(), Msg::Rejoined { old, new: peer, name }));
                        }
                        _ => refuse(&link, conn, "the match has started".into()),
                    }
                }
                Guest::Datagram(from, to_, data) if to_ == "host" => cx.say(Event::Datagram(from, data)),
                Guest::Datagram(from, to_, data) => {
                    if let Some(c) = to(&to_) {
                        send_datagram(&c, &from, &data);
                    }
                }
                Guest::Said(..) | Guest::Pack(..) | Guest::Progress(..) => {}
            },
            c = cmds.recv() => match c {
                Some(Cmd::Send(Msg::Lobby(r))) => {
                    for (_, _, conn) in joined.iter().filter(|(p, ..)| away.contains(p)) {
                        conn.close(b"away");
                    }
                    joined.retain(|(p, ..)| !away.contains(p));
                    broadcast(&joined, &Msg::Lobby(r.clone()));
                    return Some((r, joined, guests));
                }
                Some(Cmd::Send(m)) => {
                    match &m {
                        Msg::Away { who, .. } => away.clone_from(who),
                        Msg::Restart { room: r, .. } => room.clone_from(r),
                        _ => {}
                    }
                    broadcast(&joined, &m)
                }
                Some(Cmd::Datagram(peer, data)) => {
                    if let Some(c) = to(&peer) {
                        send_datagram(&c, "host", &data);
                    }
                }
                Some(Cmd::Chat(t)) => chat(cx, "host", &t, &room.names, &joined, &mut rates),
                Some(Cmd::Leave) | None => {
                    // the goodbyes go out with the lag, then the connections close
                    n0_future::time::sleep(Duration::from_millis(LAG_MS.load(std::sync::atomic::Ordering::Relaxed) + 200)).await;
                    for (_, _, conn) in &joined {
                        conn.close(b"host left");
                    }
                    return None;
                }
                Some(_) => {}
            },
        }
    }
}

/// B198: the biggest datagram that surely gets through (QUIC's 1200-byte minimum path MTU less its headers; iroh
/// drops a bigger one, silently).
pub const DATAGRAM_MAX: usize = 1100;

/// Whether `data` fits in a datagram with its peer name (an endpoint id, 64 characters) in front.
pub fn fits(data: &[u8]) -> bool {
    data.len() + 65 <= DATAGRAM_MAX
}

/// A datagram on the wire: the other end's peer name (the sender's from the host, the receiver's to it), then the data.
fn datagram(peer: &str, data: &[u8]) -> Vec<u8> {
    let mut d = vec![peer.len() as u8];
    d.extend_from_slice(peer.as_bytes());
    d.extend_from_slice(data);
    d
}

fn undatagram(d: &[u8]) -> Option<(String, &[u8])> {
    let n = *d.first()? as usize;
    Some((String::from_utf8(d.get(1..1 + n)?.to_vec()).ok()?, d.get(1 + n..)?))
}

/// Sends after [`LAG_MS`] (simulated latency); a datagram that doesn't fit or finds the connection gone is lost, as
/// datagrams are.
fn send_datagram(c: &Conn, peer: &str, data: &[u8]) {
    let d = datagram(peer, data);
    let lag = LAG_MS.load(std::sync::atomic::Ordering::Relaxed);
    if lag == 0 {
        c.send_datagram(d);
    } else {
        let c = c.clone();
        n0_future::task::spawn(async move {
            n0_future::time::sleep(Duration::from_millis(lag)).await;
            c.send_datagram(d);
        });
    }
}

/// M20: each peer's recent chat lines, for the rate limit.
type Rates = std::collections::HashMap<String, Vec<n0_future::time::Instant>>;

/// M20: peer `from`'s chat line (`"host"`: this machine's), cleaned and rate-limited (`chat::clean`, `chat::allow`;
/// one over the limit is dropped), to every other peer with the sender's lobby name, and a guest's to this app too.
fn chat(cx: &Ctx, from: &str, text: &str, names: &std::collections::BTreeMap<String, String>, joined: &[(String, Link, Conn)], rates: &mut Rates) {
    let Some(text) = crate::chat::clean(text) else { return };
    if !crate::chat::allow(rates.entry(from.into()).or_default(), n0_future::time::Instant::now()) {
        return;
    }
    let name = names.get(from).and_then(|n| crate::chat::clean(n)).unwrap_or_else(|| short(from).into());
    let m = Msg::Chat { from: from.into(), name, text };
    joined.iter().filter(|(p, ..)| p != from).for_each(|(_, l, _)| l.send(&m));
    if from != "host"
        && let Msg::Chat { from, name, text } = m
    {
        cx.say(Event::Chat { from, name, text });
    }
}

/// B460: the least time between two emotes of one seat the host passes on (shorter than any emote's motion, so it
/// only drops a flood: the app's own limit is the motion's length, as in a match).
pub const EMOTE_GAP: Duration = Duration::from_millis(500);

/// B460: peer `from`'s player in `seat` emotes `dir` (`"host"`: this machine's): only a seat that peer holds, a
/// flick 0..3, at most one per seat each [`EMOTE_GAP`] (`last`: each seat's last), to every other peer, and a
/// guest's to this app too.
fn emote(cx: &Ctx, from: &str, seat: u8, dir: u8, room: &Room, joined: &[(String, Link, Conn)], last: &mut [Option<n0_future::time::Instant>; 4]) {
    let held = room.seats.get(seat as usize).and_then(Option::as_ref).is_some_and(|s| s.peer == from);
    let now = n0_future::time::Instant::now();
    let Some(l) = last.get_mut(seat as usize).filter(|_| held && dir < 4) else { return };
    if l.is_some_and(|t| now.saturating_duration_since(t) < EMOTE_GAP) {
        return;
    }
    *l = Some(now);
    let m = Msg::Emote { seat, dir };
    joined.iter().filter(|(p, ..)| p != from).for_each(|(_, l, _)| l.send(&m));
    if from != "host" {
        cx.say(Event::Emote { seat, dir });
    }
}

fn broadcast(to: &[(String, Link, Conn)], m: &Msg) {
    for (_, l, _) in to {
        l.send(m);
    }
}

async fn wait_leave(cmds: &mut amp::UnboundedReceiver<Cmd>) {
    while let Some(c) = cmds.recv().await {
        if matches!(c, Cmd::Leave) {
            return;
        }
    }
}

/// This host's lobby number, from its (random) endpoint ID.
fn lobby_number(id: EndpointId) -> u16 {
    // ponytail: 16 bits, two hosts on one number overwrite each other's listing (birthday odds, ~1 % at 36 hosts at
    // once); an IP-bound salt or an address index server if lobbies get that busy
    u16::from_le_bytes([id.as_bytes()[0], id.as_bytes()[1]]).max(1)
}

fn short(id: &str) -> &str {
    &id[..id.len().min(8)]
}

/// Connect to the host by `code`: the connection, its link and arrivals, and this machine's peer name; None (the
/// failure said) if it didn't.
async fn connect(cx: &Ctx, code: &str, cmds: &mut amp::UnboundedReceiver<Cmd>) -> Option<(Conn, Link, Inbox, String)> {
    let code = code.trim();
    if rtc::is_offer(code) {
        // the browser's LAN: our answer shared back to the host (Copy Link), then wait for them (or a Leave)
        let (pending, answer) = match rtc::answer(code).await {
            Ok(p) => p,
            Err(e) => {
                cx.say(Event::Failed(e));
                return None;
            }
        };
        let me = pending.me();
        bevy::log::info!("LAN answer: {answer}");
        cx.say(Event::Code(answer));
        cx.say(Event::Status("Send this lobby's link back to the host (Copy Link): they Paste it in their lobby.".into()));
        let open = pending.open();
        n0_future::pin!(open);
        loop {
            tokio::select! {
                r = &mut open => return match r {
                    Ok((conn, link, inbox)) => {
                        cx.say(Event::Code(String::new()));
                        Some((conn, link, inbox, me))
                    }
                    Err(e) => {
                        cx.say(Event::Failed(e));
                        None
                    }
                },
                c = cmds.recv() => if matches!(c, Some(Cmd::Leave) | None) {
                    return None;
                },
            }
        }
    }
    let resolved;
    // B268: "Joining" names the short code that was dialled, not the first letters of the host's endpoint ID
    let shown = is_short(code).then(|| code.to_string());
    let code = if is_short(code) {
        cx.say(Event::Status(format!("Looking up {code}...")));
        // B643: a rejoin dials the ticket its record kept (the host stops publishing the code once the match starts)
        let found = match rejoin::dial(code) {
            Some(t) => Ok(t),
            None => resolve(&cx.dht, code).await,
        };
        resolved = match found {
            Ok(t) => {
                rejoin::resolved(code, &t);
                t
            }
            Err(why) => {
                bevy::log::warn!("join {code}: {why}");
                cx.say(Event::Failed(why));
                return None;
            }
        };
        resolved.as_str()
    } else {
        code
    };
    let Some(ep) = &cx.ep else {
        cx.say(Event::Failed("That's an internet lobby code: set Relay (Online) to n0 or your own relay to join it.".into()));
        return None;
    };
    let addr: EndpointAddr = match code.parse::<EndpointTicket>() {
        Ok(t) => t.into(),
        Err(_) => match code.parse::<EndpointId>() {
            Ok(id) => id.into(),
            Err(_) => {
                cx.say(Event::Failed("That code isn't a lobby code.".into()));
                return None;
            }
        },
    };
    bevy::log::info!("dialling {addr:?}");
    if let Some(why) = unreachable(&addr, cx.relays, code.parse::<EndpointTicket>().is_ok()) {
        cx.say(Event::Failed(why.into()));
        return None;
    }
    cx.say(Event::Status(format!("Joining {}...", shown.unwrap_or_else(|| short(&addr.id.to_string()).into()))));
    let conn = match n0_future::time::timeout(Duration::from_secs(30), ep.connect(addr, ALPN)).await {
        Ok(Ok(c)) => c,
        Ok(Err(iroh::endpoint::ConnectError::Connect { source: iroh::endpoint::ConnectWithOptsError::NoAddress { .. }, .. })) => {
            cx.say(Event::Failed("Couldn't find the host's address: the lobby may have closed, or the host has Relay off on another network (ask them to set Relay (Online) to n0).".into()));
            return None;
        }
        Ok(Err(e)) => {
            cx.say(Event::Failed(format!("Couldn't reach the host: {e}")));
            return None;
        }
        Err(_) => {
            cx.say(Event::Failed("Couldn't reach the host (timed out).".into()));
            return None;
        }
    };
    let Ok((tx, rx)) = conn.open_bi().await else {
        cx.say(Event::Failed("The host closed the connection.".into()));
        return None;
    };
    let (conn, link, inbox) = quic(conn, tx, rx);
    Some((conn, link, inbox, ep.id().to_string()))
}

/// Why a ticket's host can't be dialled from here, before a 30 s timeout says so (B175): a browser reaches peers
/// only through the ticket's relay; with the relays off only the ticket's direct addresses (or, for a bare ID, the
/// LAN's and the DHT's).
fn unreachable(addr: &EndpointAddr, relays: bool, ticket: bool) -> Option<&'static str> {
    if cfg!(target_arch = "wasm32") && addr.relay_urls().next().is_none() {
        return Some("That host has Relay off (LAN only), and a browser can only reach a host through a relay: ask them to set Relay (Online) to n0.");
    }
    (!relays && ticket && addr.ip_addrs().next().is_none())
        .then_some("That lobby can only be reached through a relay (a browser's?): set Relay (Online) to n0 to join it.")
}

/// B275: every mod in a seat's picks one this game can play.
fn picks_ok(p: &[Pick]) -> Result<(), String> {
    p.iter().filter_map(|p| p.r#mod.as_deref()).try_for_each(crate::mods_online::Wire::check)
}

/// Join by code; true once seated (the lobby then runs until it starts or someone leaves).
async fn join(cx: &Ctx, code: &str, picks: Vec<Pick>, cmds: &mut amp::UnboundedReceiver<Cmd>) -> bool {
    join_mode(cx, code, picks, cmds, None).await
}

/// B795: Quickplay's join: a lobby that turns out not `doubles` (its listing lagged a mode switch) is left before
/// its seat.
async fn join_quick(cx: &Ctx, code: &str, picks: Vec<Pick>, cmds: &mut amp::UnboundedReceiver<Cmd>, doubles: bool) -> bool {
    join_mode(cx, code, picks, cmds, Some(doubles)).await
}

/// `join`, with Quickplay's mode in `quick`.
async fn join_mode(cx: &Ctx, code: &str, picks: Vec<Pick>, cmds: &mut amp::UnboundedReceiver<Cmd>, quick: Option<bool>) -> bool {
    // M175: the host's rules, never this app's Rules setting (laid again once out of the lobby)
    let _own = crate::rules_choice::Online::join();
    let xp = std::sync::Arc::new(Crossplay::default());
    let seated = join_in(cx, code, picks, cmds, &Handshake::here(), &xp, quick).await;
    // M171: out of the host's lobby: the disc plays as itself again (T24: only if this lobby laid the host's data
    // over it, so leaving one lobby never takes another's off)
    xp.leave();
    seated
}

/// M171: the host's side of crossplay: a guest whose disc plays differently (`Handshake::needs_data`) gets this disc's
/// data for what differs, worked out off the network's thread, on a pack stream keyed by the host's digest.
fn crossplay_send(hand: &Handshake, conn: &Conn) {
    let here = Handshake::here();
    let (Some(key), Some(peer)) = (here.sim, hand.manifest.clone().filter(|_| hand.needs_data(&here))) else { return };
    let conn = conn.clone();
    off_thread(move || {
        if let Some(b) = crate::handshake::patch_for(&peer) {
            bevy::log::info!("crossplay: sending a guest {} KB of this disc's game data", b.len() / 1024);
            send_pack(&conn, key, std::sync::Arc::new(b));
        }
    });
}

/// `f` on a thread of its own (the browser: now, it has no threads). M178: in the caller's runtime, so it can spawn
/// network work (`send_pack`).
fn off_thread(f: impl FnOnce() + Send + 'static) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let rt = tokio::runtime::Handle::try_current().ok();
        std::thread::spawn(move || {
            let _in = rt.as_ref().map(|rt| rt.enter());
            f()
        });
    }
    #[cfg(target_arch = "wasm32")]
    f();
}

/// M178: how long a rejoiner on another disc waits for the host's data before it gives up.
const CROSSPLAY_WAIT: Duration = Duration::from_secs(60);

/// M171: a guest's side of crossplay: what it has of the host's data so far (the host's digest it waits for, 0: none;
/// whether it's laid over the disc).
#[derive(Default)]
struct Crossplay {
    want: std::sync::atomic::AtomicU64,
    done: std::sync::atomic::AtomicBool,
    /// M178: told when the host's data has been tried (laid over the disc, or refused), for a held Start.
    tried: tokio::sync::Notify,
    /// T24: the lobby is over (`leave`): data that lands after that comes off again at once.
    left: std::sync::atomic::AtomicBool,
}

impl Crossplay {
    /// The host's data (`b`, a pack stream keyed `h`, the host's digest): laid over the disc and checked, off the
    /// network's thread.
    fn take(self: &std::sync::Arc<Self>, h: u64, b: Vec<u8>, ev: &mpsc::Sender<Event>, link: &Link, conn: &Conn) {
        let (me, ev, link, conn) = (self.clone(), ev.clone(), link.clone(), conn.clone());
        off_thread(move || match crate::handshake::take_patch(&b, h) {
            Ok(()) => {
                me.done.store(true, std::sync::atomic::Ordering::SeqCst);
                if me.left.load(std::sync::atomic::Ordering::SeqCst) {
                    crate::handshake::end_crossplay();
                }
                link.send(&Msg::Fetching(None));
                let _ = ev.send(Event::Status("The host's game data is here: you play by their disc's rules.".into()));
                me.tried.notify_one();
            }
            Err(e) => {
                let _ = ev.send(Event::Failed(format!("Couldn't play by the host's disc: {e}")));
                conn.close(b"crossplay");
                me.tried.notify_one();
            }
        });
    }

    /// M178: whether a `Start` with line-up `r` waits for the host's data (a rejoiner on another disc gets the Start
    /// without a lobby first, the data right behind it); if so, the data is now awaited as a lobby's would be.
    fn holds(&self, r: &Room, hand: &Handshake, link: &Link) -> bool {
        let wait = r.sim.is_some_and(|h| hand.sim.is_some_and(|s| s != h) && hand.manifest.is_some()) && !self.done();
        if wait {
            self.room(r, hand, link);
        }
        wait
    }

    /// T24: out of the lobby: the host's data this lobby laid over the disc comes off (none: the disc is left alone,
    /// whatever another lobby laid over it).
    fn leave(&self) {
        self.left.store(true, std::sync::atomic::Ordering::SeqCst);
        if self.done.load(std::sync::atomic::Ordering::SeqCst) {
            crate::handshake::end_crossplay();
        }
    }

    /// Whether the host's data is laid over the disc.
    fn done(&self) -> bool {
        self.done.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// How far the host's data is (bytes so far of `n`, stream keyed `h`): told to the host as a download.
    fn progress(&self, h: u64, got: u64, n: u64, link: &Link) -> bool {
        if h == 0 || h != self.want.load(std::sync::atomic::Ordering::Relaxed) {
            return false;
        }
        if !self.done.load(std::sync::atomic::Ordering::Relaxed) {
            link.send(&Msg::Fetching(Some((got * 100 / n.max(1)).min(99) as u8)));
        }
        true
    }

    /// The lobby's line-up `r` came: a lobby on another disc's data waits for it (the start holds for a download).
    fn room(&self, r: &Room, hand: &Handshake, link: &Link) {
        let Some(host) = r.sim.filter(|&h| hand.sim.is_some_and(|s| s != h) && hand.manifest.is_some()) else { return };
        if self.want.swap(host, std::sync::atomic::Ordering::Relaxed) != host && !self.done.load(std::sync::atomic::Ordering::Relaxed) {
            link.send(&Msg::Fetching(Some(0)));
        }
    }
}

/// `join`, with handshake `hand` (M22's and M142's tests play another build and disc).
#[cfg(test)]
async fn join_as(cx: &Ctx, code: &str, picks: Vec<Pick>, cmds: &mut amp::UnboundedReceiver<Cmd>, hand: &Handshake) -> bool {
    join_in(cx, code, picks, cmds, hand, &std::sync::Arc::new(Crossplay::default()), None).await
}

/// `join_as`, with what it has of the host's data in `xp` (T24: `join` takes it off when it leaves).
async fn join_in(cx: &Ctx, code: &str, mut picks: Vec<Pick>, cmds: &mut amp::UnboundedReceiver<Cmd>, hand: &Handshake, xp: &std::sync::Arc<Crossplay>, quick: Option<bool>) -> bool {
    // a home relay first, as when bind waited for it (B224 moved that here; bounded: a dead relay still leaves LAN)
    if let Some(ep) = cx.ep.as_ref().filter(|_| cx.relays) {
        let _ = n0_future::time::timeout(Duration::from_secs(10), ep.online()).await;
    }
    let Some((conn, link, inbox, me)) = connect(cx, code, cmds).await else { return false };
    link.send(&Msg::Hello { build: hand.build.clone(), picks: picks.clone(), name: cx.name.clone(), courts: cx.courts.clone(), device: *cx.device.lock().unwrap(), seat: cx.seat, pack: hand.pack, tables: hand.tables, sim: hand.sim, manifest: hand.manifest.clone(), id: player::id() });
    cx.say(Event::Me(me.clone()));
    let Inbox { msgs: mut inbox, mut dgrams } = inbox;
    let ev = cx.ev.clone();
    let p = cx.ev.clone();
    // M171: the host's data (crossplay) comes on a pack stream too
    let (x1, x2, l1, l2, c1) = (xp.clone(), xp.clone(), link.clone(), link.clone(), conn.clone());
    n0_future::task::spawn(read_packs(
        conn.clone(),
        move |h, b| {
            if b.starts_with(hst_data::crossplay::MAGIC) {
                x1.take(h, b, &ev, &l1, &c1);
            } else {
                drop(ev.send(Event::Pack(h, b)));
            }
        },
        move |h, got, n| {
            if !x2.progress(h, got, n, &l2) {
                drop(p.send(Event::Progress(h, got, n)))
            }
        },
    ));
    let mut seated = false;
    let mut playing = false;
    // M178: a rejoiner's Start held for the host's data (crossplay), until when, and what came behind it meanwhile
    let mut held: Option<(Room, n0_future::time::Instant)> = None;
    let mut behind: Vec<Msg> = Vec::new();
    // B114: connected but no seat from the host by then: give up instead of "Joining..." for ever
    let handshake = n0_future::time::sleep(Duration::from_secs(20));
    n0_future::pin!(handshake);
    cx.say(Event::Status("Connected: waiting for the host's lobby...".into()));
    loop {
        tokio::select! {
            _ = &mut handshake, if !seated => {
                cx.say(Event::Failed("The host didn't answer (no lobby after 20 s).".into()));
                conn.close(b"left");
                return false;
            }
            m = inbox.recv() => match m.unwrap_or_else(|| Err("closed".into())) {
                Ok(Msg::Refused(_)) | Err(_) if held.is_some() => {
                    cx.say(Event::Failed("The host left before you could rejoin.".into()));
                    conn.close(b"left");
                    return seated;
                }
                Ok(m) if held.is_some() => behind.push(m),
                // B795: Quickplay found this lobby as the mode it asked for, but the list lags a host's mode switch: a
                // lobby that's now the other mode is left before taking its seat, and Quickplay tries the next one
                Ok(Msg::Room(r)) if !seated && quick.is_some_and(|d| d != r.doubles) => {
                    conn.close(b"left");
                    return false;
                }
                // B275: a pick this game can't play only ends the link at the start; in the lobby it's a message
                Ok(Msg::Room(r)) if r.check().is_err() => {
                    cx.say(Event::Status(format!("A pick this game can't play: {}", r.check().unwrap_err())));
                    seated = true;
                    cx.say(Event::Room(r));
                }
                // M176: a lobby at a speed this app can't play (50 Hz without the European disc)
                Ok(Msg::Room(r) | Msg::Start(r)) if crate::match_speed::refused(r.hz).is_some() => {
                    cx.say(Event::Failed(crate::match_speed::refused(r.hz).unwrap_or_default()));
                    conn.close(b"left");
                    return seated;
                }
                Ok(Msg::Start(r)) if r.check().is_err() => {
                    cx.say(Event::Failed(format!("Left: {}", r.check().unwrap_err())));
                    conn.close(b"left");
                    return seated;
                }
                Ok(Msg::Room(r)) => {
                    xp.room(&r, hand, &link);
                    if !seated {
                        // B114: the last status was "Joining...", which read as still trying
                        cx.say(Event::Status("Joined: pick your character, then choose Ready.".into()));
                    }
                    seated = true;
                    cx.say(Event::Room(r));
                }
                Ok(Msg::Want(h)) => {
                    // the host passes on a peer's ask for this machine's mod
                    let (picks, conn) = (picks.clone(), conn.clone());
                    n0_future::task::spawn(async move {
                        if let Some(b) = own_pack(picks, h) {
                            send_pack(&conn, h, std::sync::Arc::new(b));
                        }
                    });
                }
                Ok(Msg::Lobby(r)) if playing => {
                    playing = false;
                    cx.say(Event::Match("host".into(), Msg::Lobby(r)));
                }
                Ok(Msg::Start(r)) if xp.holds(&r, hand, &link) => {
                    cx.say(Event::Status("Getting the host's game data to rejoin...".into()));
                    held = Some((r, n0_future::time::Instant::now() + CROSSPLAY_WAIT));
                }
                Ok(Msg::Start(r)) => {
                    // a rejoiner (B196) gets Start without a Room first
                    (playing, seated) = (true, true);
                    cx.say(Event::Start(r, me.clone()));
                }
                Ok(Msg::Ping(t)) => link.send(&Msg::Pong(t)),
                Ok(Msg::Chat { from, name, text }) if seated => cx.say(Event::Chat { from, name, text }),
                Ok(Msg::Emote { seat, dir }) if seated && !playing => cx.say(Event::Emote { seat, dir }),
                Ok(m) if playing && m.in_match() => cx.say(Event::Match("host".into(), m)),
                Ok(Msg::Refused(why)) => {
                    cx.say(Event::Failed(format!("Refused: {why}")));
                    conn.close(b"refused");
                    return false;
                }
                Ok(Msg::Hello { .. }) | Err(_) => {
                    if playing {
                        cx.say(Event::Dropped("The host left.".into()));
                        wait_leave(cmds).await;
                    } else {
                        cx.say(Event::Failed(if seated { "The host left." } else { "The host closed the connection." }.into()));
                    }
                    return seated;
                }
                Ok(_) => {}
            },
            _ = xp.tried.notified(), if held.is_some() => {
                let Some((r, _)) = held.take().filter(|_| xp.done()) else {
                    // refused: it said why and closed the connection
                    return seated;
                };
                (playing, seated) = (true, true);
                cx.say(Event::Start(r, me.clone()));
                for m in behind.drain(..) {
                    match m {
                        Msg::Ping(t) => link.send(&Msg::Pong(t)),
                        Msg::Chat { from, name, text } => cx.say(Event::Chat { from, name, text }),
                        m if m.in_match() => cx.say(Event::Match("host".into(), m)),
                        _ => {}
                    }
                }
            }
            _ = n0_future::time::sleep(held.as_ref().map_or(Duration::ZERO, |h| h.1.saturating_duration_since(n0_future::time::Instant::now()))), if held.is_some() => {
                cx.say(Event::Failed(format!("The host's game data didn't come in {} s: couldn't rejoin.", CROSSPLAY_WAIT.as_secs())));
                conn.close(b"left");
                return seated;
            }
            Some(d) = dgrams.recv(), if held.is_none() => if playing && let Some((from, data)) = undatagram(&d) {
                cx.say(Event::Datagram(from, data.to_vec()));
            },
            c = cmds.recv() => match c {
                Some(Cmd::Send(m)) => link.send(&m),
                Some(Cmd::Want(h)) => link.send(&Msg::Want(h)),
                Some(Cmd::Ready(v)) => link.send(&Msg::Ready(v)),
                Some(Cmd::Deciding(d)) => link.send(&Msg::Deciding(d)),
                Some(Cmd::Fetching(f)) if !playing => link.send(&Msg::Fetching(f)),
                Some(Cmd::Prepared(p)) => link.send(&Msg::Prepared(p)),
                Some(Cmd::Cancel) => link.send(&Msg::Cancel),
                Some(Cmd::Live(l)) => link.send(&Msg::Live(l)),
                Some(Cmd::Chat(text)) => link.send(&Msg::Chat { from: String::new(), name: String::new(), text }),
                Some(Cmd::Emote(seat, dir)) if !playing => link.send(&Msg::Emote { seat, dir }),
                Some(Cmd::Device(d)) if !playing => link.send(&Msg::Device(d)),
                Some(Cmd::Team(i)) if !playing => link.send(&Msg::Team(i as u8)),
                Some(Cmd::Picks(p)) => {
                    link.send(&Msg::Picks(p.clone()));
                    picks = p;
                }
                Some(Cmd::Datagram(to, data)) => send_datagram(&conn, &to, &data),
                Some(Cmd::Leave) | None => {
                    n0_future::time::sleep(Duration::from_millis(if playing { LAG_MS.load(std::sync::atomic::Ordering::Relaxed) + 200 } else { 0 })).await;
                    conn.close(b"left");
                    return true;
                }
                Some(_) => {}
            },
        }
    }
}

// ---------------------------------------------------------------- terminal

#[cfg(not(target_arch = "wasm32"))]
/// `hst net host [doubles] [players] [--bots] | find | quick [doubles] [players] | join <code> [players]`, with `online.txt`'s
/// relay (or `--relay n0|off|<url>`): the lobby flow without menus, for testing across machines. Prints the events.
/// With `play`, returns once everyone's in: the lobby, the room and this machine's peer name, for the match.
pub fn cli(mut a: Vec<String>, play: bool) -> Option<(Net, Room, String)> {
    let mut cfg = Online::default();
    if let Some(i) = a.iter().position(|x| x == "--relay") {
        let v = a.get(i + 1).cloned().unwrap_or_default();
        cfg.relay = match v.as_str() {
            "off" => Relay::Off,
            "n0" => Relay::N0,
            url => Relay::Own(url.into()),
        };
        a.drain(i..(i + 2).min(a.len()));
    }
    let mut games = 4;
    if let Some(i) = a.iter().position(|x| x == "--games") {
        games = a.get(i + 1).and_then(|g| g.parse().ok()).unwrap_or(games);
        a.drain(i..(i + 2).min(a.len()));
    }
    let doubles = a.iter().any(|x| x == "doubles");
    // start once a guest is in and ready, the open seats to the computer (else once every seat is taken)
    let bots = a.iter().any(|x| x == "--bots");
    let players = a.iter().filter_map(|x| x.parse::<usize>().ok()).next().unwrap_or(1);
    let picks: Vec<Pick> = (0..players).map(|i| Pick::disc(i, 0)).collect();
    let mut room = Room { name: cfg.name.clone(), doubles, court: 0, sets: 0, games, umpire: 4, seats: vec![None; if doubles { 4 } else { 2 }], ..Default::default() };
    room.take("host", &picks);
    let net = Net::start(cfg);
    let cmd = match a.first().map(String::as_str) {
        Some("host") => Cmd::Host(room),
        Some("find") => Cmd::Find,
        Some("quick") => Cmd::Quick(room),
        Some("join") => Cmd::Join(a.get(1).cloned().unwrap_or_default(), picks),
        _ => {
            eprintln!("usage: hst net host|find|quick [doubles] [players] | join <code> [players]  [--relay n0|off|<url>] [--games N] [--bots] [--play [disc] [flags]]");
            return None;
        }
    };
    // Find answers once per lookup (B267)
    let mut finds = if matches!(cmd, Cmd::Find) { FINDS } else { 0 };
    let mut board_by: Option<std::time::Instant> = None;
    let host = matches!(cmd, Cmd::Host(_) | Cmd::Quick(_));
    net.send(cmd);
    let t0 = std::time::Instant::now();
    let mut said_ready = false;
    let mut settled = None;
    loop {
        for e in net.poll() {
            println!("{:6.2}s {e:?}", t0.elapsed().as_secs_f32());
            // B688: no looks to fetch here (`--play` draws a mod from the mods folder, else its donor): every line-up
            // is settled at once, or a line-up with a mod waits on this peer for ever
            if let Event::Room(r) = &e
                && settled != Some(r.ver)
            {
                settled = Some(r.ver);
                net.send(Cmd::Ready(r.ver));
            }
            match e {
                // no menus: a guest is ready once seated, the host starts once every seat is taken and everyone's ready
                Event::Room(_) if !host && !said_ready => {
                    said_ready = true;
                    net.send(Cmd::Prepared(true));
                }
                Event::Room(r) if host && (r.open() == 0 || bots && r.seats.iter().flatten().any(|s| s.peer != "host")) && r.all_ready() => net.send(Cmd::Start),
                // B910: the answer is in after FINDS lists; the slow DHT board's comes after them only with a lobby,
                // so it's waited for up to its own cap
                Event::Found(_) if finds > 0 => {
                    finds -= 1;
                    if finds == 0 {
                        board_by = Some(std::time::Instant::now() + Duration::from_secs(20));
                    }
                }
                Event::Found(_) if board_by.is_some() => return None,
                Event::Start(r, me) if play => return Some((net, r, me)),
                Event::Start(..) | Event::Failed(_) => return None,
                _ => {}
            }
        }
        if board_by.is_some_and(|t| std::time::Instant::now() > t) {
            return None;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// `code` is a join code: a host's ticket, a bare endpoint ID or a short code.
pub fn is_code(code: &str) -> bool {
    is_short(code) || rtc::is_offer(code) || code.parse::<EndpointTicket>().is_ok() || code.parse::<EndpointId>().is_ok()
}

/// `code` is a host's whole ticket.
pub fn is_ticket(code: &str) -> bool {
    code.parse::<EndpointTicket>().is_ok()
}

/// The join code in pasted or typed text: the code itself, or a lobby link's `?code=` (short codes in capitals).
pub fn code_in(text: &str) -> Option<String> {
    let t = text.trim();
    let t = t.split_once("code=").map_or(t, |(_, c)| c.split(['&', '#']).next().unwrap_or(""));
    let up = t.to_ascii_uppercase();
    if is_short(&up) {
        Some(up)
    } else {
        is_code(t).then(|| t.to_string())
    }
}

// ---------------------------------------------------------------- short codes (B104)
//
// A hosted lobby also gets a [`SHORT`]-symbol code that people can read out and type. The code names a well-known
// ed25519 key (its seed is the code, [`code_key`]); the host puts its ticket under that key as a BEP 44 mutable item
// on the mainline DHT (no salt; seq = unix µs), as a one-TXT-record DNS packet so the same item is also a pkarr record.
// The browser has no DHT and goes through a pkarr relay ([`PKARR`], an HTTP gateway onto the same DHT items; native hosts put
// there too, as the relay's own lookup can miss a fresh DHT put). A host
// re-rolls a code someone wrote less than [`STALE`] ago and republishes with its listing; once it stops (match
// started, left), the code goes stale and is free again. Anyone may overwrite a code's item (the key is public):
// the joiner still dials the ticket's endpoint, authenticated by QUIC.

/// The short codes' symbols: digits and capitals without the look-alikes 0/O and 1/I (32^4 ≈ 1M codes).
pub const SYMBOLS: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
pub const SHORT: usize = 4;
/// The browser build's page: a lobby link is this with `?code=<short code>`. Every published build links to
/// opentennis.dev; `HST_SITE=<url>` at build time points a test build's links at another copy of the site.
pub const SITE: &str = match option_env!("HST_SITE") {
    Some(s) if !s.is_empty() => s,
    _ => "https://opentennis.dev/",
};
/// The pkarr relay the browser reads and writes short codes through (it allows the site's origin); native hosts put
/// theirs there too.
const PKARR: &str = "https://relay.pkarr.org";
/// B528: our own pkarr relay (the user's server, `tools/pkarr-relay/`), asked first: [`PKARR`]'s rate limit (10 at
/// once per network, then ~2 a second) is shared by everyone behind the same address. Down or slow, the public one is
/// used for [`OWN_PAUSE`]; both put to the same DHT, so a record written through either is read through the other.
const OWN: &str = "https://pkarr.opentennis.dev";
/// B529: `code_server` from `online.txt`, asked instead of [`OWN`] when set.
static CODE_SERVER: std::sync::RwLock<String> = std::sync::RwLock::new(String::new());
fn own_url() -> String {
    Some(CODE_SERVER.read().unwrap().clone()).filter(|u| !u.is_empty()).unwrap_or_else(|| OWN.into())
}
const OWN_PAUSE: i64 = 60_000_000;
static OWN_DOWN_UNTIL: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

/// `ask` on [`OWN`] with `secs` to answer (a PUT waits for the relay's own DHT put, 5-20 s: B151): None (and OWN
/// skipped for [`OWN_PAUSE`]) if it didn't.
async fn own<T>(secs: u64, ask: impl std::future::Future<Output = Result<T, String>>) -> Option<T> {
    use std::sync::atomic::Ordering::Relaxed;
    if unix_micros() < OWN_DOWN_UNTIL.load(Relaxed) {
        return None;
    }
    let why = match n0_future::time::timeout(Duration::from_secs(secs), ask).await {
        Ok(Ok(t)) => return Some(t),
        Ok(Err(e)) => e,
        Err(_) => format!("no answer in {secs} s"),
    };
    bevy::log::warn!("{}: {why}; {PKARR} for a minute", own_url());
    OWN_DOWN_UNTIL.store(unix_micros() + OWN_PAUSE, Relaxed);
    None
}

/// A relay's answer to a GET: signature, seq (big-endian), the packet.
fn relay_record(b: &[u8]) -> Option<(String, i64)> {
    let seq = b.get(64..72).and_then(|s| s.try_into().ok()).map(i64::from_be_bytes)?;
    Some((b.get(72..).and_then(txt_of)?, seq))
}

pub fn is_short(code: &str) -> bool {
    code.len() == SHORT && code.bytes().all(|b| SYMBOLS.contains(&b))
}

/// The link that opens `short`'s lobby in the browser build.
pub fn link(short: &str) -> String {
    format!("{SITE}?code={short}")
}

/// F74: the short code this game session hosts under, once one went out, and the tickets it wrote under it: every
/// lobby it hosts after that (another lobby, a mode, the Online menu left and opened again) reuses it rather than
/// putting a new one on the code server; a new game session rolls a new one.
static SESSION_CODE: std::sync::Mutex<Option<(String, Vec<String>)>> = std::sync::Mutex::new(None);

/// This game session's short code, made the first time it's asked for (the player opening an Online option) and
/// the one every lobby it hosts shows first. Nothing goes to the code server until a lobby is hosted.
pub fn session_code() -> String {
    SESSION_CODE.lock().unwrap().get_or_insert_with(|| (new_short(), Vec::new())).0.clone()
}

/// Whether `code` is this session's own.
fn session_code_is(code: &str) -> bool {
    SESSION_CODE.lock().unwrap().as_ref().is_some_and(|(c, _)| c == code)
}

/// Whether `ticket` is one this session wrote under its code (its record still ours, not someone else's since).
fn session_wrote(ticket: &str) -> bool {
    SESSION_CODE.lock().unwrap().as_ref().is_some_and(|(_, t)| t.iter().any(|t| t == ticket))
}

/// `ticket` written under `code`: this session's code from now on (a code before it let go).
fn keep_session_code(code: &str, ticket: &str) {
    let mut s = SESSION_CODE.lock().unwrap();
    match s.as_mut() {
        Some((c, t)) if c == code => {
            if !t.iter().any(|x| x == ticket) {
                t.push(ticket.to_string());
            }
        }
        _ => *s = Some((code.to_string(), vec![ticket.to_string()])),
    }
}

/// A lobby's short code `code` put out with `ticket` (F74: from then on this session's code). Ok: the code.
async fn publish_code(dht: &Dht, code: String, ticket: &str) -> Result<String, String> {
    publish(dht, &code, ticket).await?;
    keep_session_code(&code, ticket);
    Ok(code)
}

/// A random short code.
fn new_short() -> String {
    // ponytail: a fresh key's bytes as the randomness (no rand dependency); 5 bits of each of the first 4
    SecretKey::generate().to_bytes()[..SHORT].iter().map(|b| SYMBOLS[(b & 31) as usize] as char).collect()
}

/// The (public) key a short code's record is written under.
fn code_key(code: &str) -> SecretKey {
    let mut seed = [0u8; 32];
    let s = format!("hst-lobby-code/1/{code}");
    seed[..s.len()].copy_from_slice(s.as_bytes());
    SecretKey::from_bytes(&seed)
}

/// `text` as a DNS response with one TXT record `_hst` (strings of ≤ 255 bytes): a pkarr relay only takes DNS packets.
fn dns_txt(text: &str) -> Vec<u8> {
    let mut rdata = Vec::new();
    for c in text.as_bytes().chunks(255) {
        rdata.push(c.len() as u8);
        rdata.extend(c);
    }
    let mut p = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 0, 4, b'_', b'h', b's', b't', 0, 0, 16, 0, 1, 0, 0, 1, 44];
    p.extend((rdata.len() as u16).to_be_bytes());
    p.extend(rdata);
    p
}

/// The first answer's TXT strings, joined (`dns_txt` read back).
fn txt_of(p: &[u8]) -> Option<String> {
    let mut i = 12;
    loop {
        match *p.get(i)? {
            0 => break i += 1,
            l if l >= 0xc0 => break i += 2,
            l => i += 1 + l as usize,
        }
    }
    let n = u16::from_be_bytes(p.get(i + 8..i + 10)?.try_into().ok()?) as usize;
    let mut r = p.get(i + 10..i + 10 + n)?;
    let mut out = Vec::new();
    while let Some((&l, rest)) = r.split_first() {
        out.extend(rest.get(..l as usize)?);
        r = &rest[l as usize..];
    }
    String::from_utf8(out).ok()
}

fn unix_micros() -> i64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_micros() as i64)
}

/// Written less than `STALE` ago.
fn fresh(seq: i64) -> bool {
    unix_micros().saturating_sub(seq) <= STALE as i64 * 1_000_000
}

/// The ticket under `code` and when it was written; Ok(None): nobody wrote it; Err: why it couldn't be read (B467).
#[cfg(not(target_arch = "wasm32"))]
async fn lookup(dht: &Dht, code: &str) -> Result<Option<(String, i64)>, String> {
    let item = dht.get_mutable_most_recent(code_key(code).public().as_bytes(), None).await.map_err(|e| format!("the DHT: {e}"))?;
    Ok(item.and_then(|i| Some((txt_of(i.value())?, i.seq()))))
}

#[cfg(target_arch = "wasm32")]
async fn lookup(_: &Dht, code: &str) -> Result<Option<(String, i64)>, String> {
    relay_get(code).await
}

/// B467: the pkarr relay's refusals and errors in words a player can act on (they end up on the lobby screens).
fn relay_trouble(status: Option<u16>, err: &str) -> String {
    match status {
        Some(429) => "the code server (relay.pkarr.org) is refusing this network for now (too many requests, maybe from other devices on the same Wi-Fi): wait a minute and try again".into(),
        Some(s) => format!("the code server (relay.pkarr.org) answered HTTP {s}: try again in a minute"),
        // the relay's 429s carry no CORS headers, so a browser's fetch fails ("Load failed" in Safari, "Failed to
        // fetch" in Chrome) just as for a blocked or dropped request: it can't tell which
        None if cfg!(target_arch = "wasm32") => format!("couldn't get an answer from the code server (relay.pkarr.org: {err}): it may be refusing this network for a minute (too many requests, maybe from other devices on the same Wi-Fi), or there's no internet, or a content blocker, VPN or iCloud Private Relay blocks it"),
        None => format!("couldn't reach the code server (relay.pkarr.org: {err}): check the internet connection, and that no firewall or VPN blocks it"),
    }
}

/// B467: a refused request's wait before asking the pkarr relay again, spread out by up to 2 s so the requests turned
/// away together don't all come back in the same second. B524: 2, 4, then 8 s after the `k`th refusal: a guest asking
/// every second or two while refused spent the network's whole allowance itself, and the host's code never went out
fn relay_pause(k: u32) -> Duration {
    Duration::from_millis((2000 << k.min(2)) + SecretKey::generate().to_bytes()[0] as u64 * 8)
}

/// The record under `code` on the pkarr relay (the browser's [`lookup`]): Ok(None) if it has none.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
async fn relay_get(code: &str) -> Result<Option<(String, i64)>, String> {
    #[cfg(not(target_arch = "wasm32"))]
    let _ = rustls::crypto::ring::default_provider().install_default();
    // B467: the relay lets one address make 10 requests at once, then about one a second (429, Retry-After: 1); two
    // phones on one Wi-Fi (a host's slot reads and puts, a guest's Find) share that, so a refusal waits and asks again
    // (the callers' timeouts end it sooner). In the browser a refusal is a failed fetch (`relay_trouble`): those too.
    let path = format!("{}?t={}", code_key(code).public().to_z32(), unix_micros());
    let ours = own(8, async {
        let r = crate::modstore::client().get(format!("{}/{path}", own_url())).send().await.map_err(|e| e.to_string())?;
        match r.status().as_u16() {
            404 => Ok(None),
            s if (200..300).contains(&s) => Ok(relay_record(&r.bytes().await.map_err(|e| e.to_string())?)),
            s => Err(format!("HTTP {s}")),
        }
    });
    if let Some(r) = ours.await {
        return Ok(r);
    }
    let mut why = relay_trouble(Some(429), "");
    // B524: four tries (2 + 4 + 8 s of pauses) end inside `resolve`'s lookups, so it hears why
    for k in 0..4 {
        // B275: the relay answers with max-age=300, so a browser's second lookup (a rejoin) got its cached copy, by
        // then older than STALE: "No open lobby has the code"; the query makes each lookup a fresh request
        let url = format!("{PKARR}/{}?t={}", code_key(code).public().to_z32(), unix_micros());
        let r = match crate::modstore::client().get(url).send().await {
            Ok(r) => r,
            Err(e) => {
                why = relay_trouble(None, &e.to_string());
                n0_future::time::sleep(relay_pause(k)).await;
                continue;
            }
        };
        match r.status().as_u16() {
            404 => return Ok(None),
            429 => {
                why = relay_trouble(Some(429), "");
                n0_future::time::sleep(relay_pause(k)).await;
            }
            s if !(200..300).contains(&s) => return Err(relay_trouble(Some(s), "")),
            _ => {
                let b = r.bytes().await.map_err(|e| relay_trouble(None, &e.to_string()))?;
                return Ok(relay_record(&b));
            }
        }
    }
    Err(why)
}

/// Put `ticket` under `code`: Ok once it went out (on the DHT, or the relay when the DHT put fails), else why not.
#[cfg(not(target_arch = "wasm32"))]
async fn publish(dht: &Dht, code: &str, ticket: &str) -> Result<(), String> {
    // ponytail: the relay's own DHT lookup misses our put now and then, so browsers read it from the relay directly;
    // its put takes 5-20 s (B151), so it goes out alongside the DHT put, in the background (native joiners read the
    // DHT). B513: it used to start only once the DHT put was done, which with the roll's lookup left a browser guest's
    // 20 s of lookups (`resolve`) finding nothing for a code already on the host's screen (not from the tests: their
    // DHT is a local testnet)
    let relay = (!cfg!(test)).then(|| {
        let (code, ticket) = (code.to_string(), ticket.to_string());
        n0_future::task::spawn(async move { relay_put(&code, &ticket).await })
    });
    let item = MutableItem::new(&SigningKey::from_bytes(&code_key(code).to_bytes()), &dns_txt(ticket), unix_micros(), None);
    let put = dht.put_mutable(item, None).await.map_err(|e| bevy::log::warn!("lobby code {code}: {e}")).is_ok();
    match relay {
        _ if put => Ok(()),
        Some(r) => r.await.map_err(|e| e.to_string())?,
        None => relay_put(code, ticket).await,
    }
}

#[cfg(target_arch = "wasm32")]
async fn publish(_: &Dht, code: &str, ticket: &str) -> Result<(), String> {
    relay_put(code, ticket).await
}

/// Puts the code's record on the pkarr relay (which also puts it on the DHT); Err: why it didn't take it.
async fn relay_put(code: &str, ticket: &str) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let key = code_key(code);
    let (v, seq) = (dns_txt(ticket), unix_micros());
    // BEP 44's signed form: bencoded seq and v
    let sig = key.sign(&[format!("3:seqi{seq}e1:v{}:", v.len()).into_bytes(), v.clone()].concat());
    let body = [sig.to_bytes().to_vec(), seq.to_be_bytes().to_vec(), v].concat();
    let ours = own(25, async {
        let r = crate::modstore::client().put(format!("{}/{}", own_url(), key.public().to_z32())).body(body.clone()).send().await.map_err(|e| e.to_string())?;
        let s = r.status().as_u16();
        if (200..300).contains(&s) { Ok(()) } else { Err(format!("HTTP {s}")) }
    });
    if ours.await.is_some() {
        return Ok(());
    }
    // B467: a refusal for too many requests (`relay_get`) waits and tries again
    let mut why = String::new();
    for k in 0..5 {
        let r = crate::modstore::client().put(format!("{PKARR}/{}", key.public().to_z32())).body(body.clone()).send().await;
        match r.map(|r| r.status().as_u16()) {
            Ok(s) if (200..300).contains(&s) => return Ok(()),
            Ok(429) => why = relay_trouble(Some(429), ""),
            Ok(s) => why = relay_trouble(Some(s), ""),
            Err(e) => why = relay_trouble(None, &e.to_string()),
        }
        bevy::log::warn!("lobby code {code}: {why}");
        // (a browser's failed fetch may be a refusal too)
        if !why.contains("too many") && !cfg!(target_arch = "wasm32") {
            break;
        }
        n0_future::time::sleep(relay_pause(k)).await;
    }
    Err(why)
}

/// B549: the longest a host's short code check and put may take before it counts as failed (the ticket shown, the
/// lobby joinable, the put tried again): the relay's put takes 5-20 s (B151), a taken code's lookup up to 15 s.
const ROLL_CAP: Duration = Duration::from_secs(60);

/// A short code for the lobby with `ticket`, `code` first: a free one, published (Err: why the DHT or relay
/// didn't take it). Each code tried after a taken one goes to `show`.
async fn roll(dht: &Dht, mut code: String, ticket: &str, show: impl Fn(&str)) -> Result<String, String> {
    // F74: this session's own code: written over with this lobby's ticket, unless someone else's live lobby took it
    // since ours closed (then a new one, as for any taken code); the browser doesn't check (below)
    if session_code_is(&code) && !cfg!(target_arch = "wasm32") {
        match n0_future::time::timeout(Duration::from_secs(15), lookup(dht, &code)).await {
            Ok(Ok(Some((t, seq)))) if fresh(seq) && !session_wrote(&t) => {
                code = new_short();
                show(&code);
            }
            _ => return publish_code(dht, code, ticket).await,
        }
    }
    // ponytail: B527: the browser doesn't check (a relay request each, on its rate limit): a fresh code is one of
    // 32^4 ≈ 1M, so with a few hundred open lobbies a clash is ~1 in 3000 hosts; check here again if that grows
    if cfg!(target_arch = "wasm32") {
        return publish_code(dht, code, ticket).await;
    }
    for _ in 0..5 {
        match n0_future::time::timeout(Duration::from_secs(15), lookup(dht, &code)).await {
            Ok(Ok(Some((_, seq)))) if fresh(seq) => {
                code = new_short();
                show(&code);
            }
            _ => return publish_code(dht, code, ticket).await,
        }
    }
    Err("five codes in a row were taken".into())
}

/// How many board slots there are: the browser reads every one through the pkarr relay, which answers about 10
/// requests at once before it rate-limits (HTTP 429), and a slot nobody wrote takes it ~7 s.
// ponytail: 8 lobbies listed in the browser (native Find also has the DHT board, unbounded); a bigger board needs
// a server of ours or paced reads
const SLOTS: usize = 8;

/// Board slot `i`'s record name (its key's seed, as a short code's); the tests' own, as a testnet's items can
/// reach the real DHT.
fn slot_name(i: usize) -> String {
    format!("{}{i}", if cfg!(test) { "tslot" } else { "slot" })
}

/// What a short code's or slot's lookup says, `secs` at most: Ok(None) nobody wrote it, Err why it couldn't be read.
async fn lookup_for(dht: &Dht, code: &str, secs: u64) -> Result<Option<(String, i64)>, String> {
    let r = n0_future::time::timeout(Duration::from_secs(secs), lookup(dht, code)).await;
    let where_ = if cfg!(target_arch = "wasm32") { "the code server (relay.pkarr.org)" } else { "the DHT" };
    r.unwrap_or_else(|_| Err(format!("{where_} didn't answer in {secs} s")))
}

/// The listing in board slot `i` and when it was written (Ok(None): an empty slot, or one that isn't a listing).
async fn read_slot(dht: &Dht, i: usize) -> Result<Option<(Listing, i64)>, String> {
    let r = lookup_for(dht, &slot_name(i), 12).await?;
    Ok(r.and_then(|(t, seq)| Some((serde_json::from_str(&t).ok()?, seq))))
}

async fn read_slots(dht: &Dht) -> Vec<Result<Option<(Listing, i64)>, String>> {
    n0_future::join_all((0..SLOTS).map(|i| read_slot(dht, i))).await
}

/// The open lobbies in the board slots, each with its short code, and (B467) why some slots couldn't be read.
async fn find_slots(dht: &Dht) -> (Vec<Listing>, Option<String>) {
    // B527: the browser reads every slot through the pkarr relay (SLOTS requests of its ~10 per network): a Find, the
    // Online screen's list and Quick play within FIND_CACHE share one read
    #[cfg(target_arch = "wasm32")]
    let all = {
        thread_local!(static LAST: std::cell::RefCell<Option<(n0_future::time::Instant, Vec<Result<Option<(Listing, i64)>, String>>)>> = const { std::cell::RefCell::new(None) });
        const FIND_CACHE: Duration = Duration::from_secs(15);
        match LAST.with_borrow(|l| l.clone().filter(|(t, all)| t.elapsed() < FIND_CACHE && all.iter().all(Result::is_ok))) {
            Some((_, all)) => all,
            None => {
                let all = read_slots(dht).await;
                LAST.set(Some((n0_future::time::Instant::now(), all.clone())));
                all
            }
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    let all = read_slots(dht).await;
    slots_list(all)
}

/// The open lobbies in `all` (the board slots' answers) and why some couldn't be read.
fn slots_list(all: Vec<Result<Option<(Listing, i64)>, String>>) -> (Vec<Listing>, Option<String>) {
    let bad: Vec<&String> = all.iter().filter_map(|r| r.as_ref().err()).collect();
    let why = bad.first().map(|e| if bad.len() == SLOTS { e.to_string() } else { format!("{} of its {SLOTS} slots unread, {e}", bad.len()) });
    if let Some(w) = &why {
        bevy::log::warn!("lobby find: {w}");
    }
    let mut list: Vec<Listing> =
        all.into_iter().filter_map(|r| r.ok().flatten()).filter(|(l, seq)| fresh(*seq) && l.open() > 0 && is_short(&l.code)).map(|(l, _)| l).collect();
    // one host in two slots (it moved to a freed one): its newest
    list.sort_by(|a, b| (&a.id, b.time).cmp(&(&b.id, a.time)));
    list.dedup_by(|a, b| a.id == b.id);
    (list, why)
}

/// Put `l` (with its short code) in a board slot: `slot`'s if it's still ours, else the first free, stale or ours
/// from the one its ID picks; `slot` remembers it (`SLOTS`: the board is full, listed again next time). Err: why
/// it isn't on the board (B467).
async fn list_in_slot(dht: &Dht, slot: &std::sync::atomic::AtomicUsize, l: &Listing) -> Result<(), String> {
    use std::sync::atomic::Ordering::Relaxed;
    // ponytail: a slot that didn't answer (timeout, 429) counts as free, and two hosts claiming one at once both
    // write it; the next republish's check moves the loser on
    let ours = |r: &Result<Option<(Listing, i64)>, String>| r.as_ref().ok().and_then(|r| r.as_ref()).is_none_or(|(o, seq)| o.id == l.id || !fresh(*seq));
    let mut i = slot.load(Relaxed);
    if i >= SLOTS || !ours(&read_slot(dht, i).await) {
        // B527: one slot at a time from the one its ID picks, not all of them at once: usually a single request on
        // the pkarr relay instead of SLOTS
        let start = l.id.parse().map_or(0, |id| lobby_number(id) as usize);
        i = SLOTS;
        for k in (0..SLOTS).map(|k| (start + k) % SLOTS) {
            if ours(&read_slot(dht, k).await) {
                i = k;
                break;
            }
        }
        slot.store(i, Relaxed);
    }
    if i < SLOTS {
        // B321: the browser's put right after the slot reads is often refused (the pkarr relay's rate limit), which
        // left the lobby off the board until the next REPUBLISH: tried again a few seconds on
        let mut r = Ok(());
        for pause in [0, 3, 6] {
            n0_future::time::sleep(Duration::from_secs(pause)).await;
            r = publish(dht, &slot_name(i), &serde_json::to_string(l).unwrap()).await;
            if r.is_ok() {
                break;
            }
        }
        r
    } else {
        bevy::log::warn!("lobby board full: listed on the DHT only");
        Err(format!("all {SLOTS} lobby list slots are taken"))
    }
}

/// The ticket the short code `code` stands for, if its lobby is open; else (B467) what the lookup found instead.
async fn resolve(dht: &Dht, code: &str) -> Result<String, String> {
    // B114: asked again until 40 s are up, as a code just rolled can take a while to reach the relay or DHT nodes
    // this machine asks (B514: the relay's put alone takes up to 20 s)
    let until = n0_future::time::Instant::now() + Duration::from_secs(40);
    loop {
        let left = until.saturating_duration_since(n0_future::time::Instant::now()).as_secs().max(1);
        let r = lookup_for(dht, code, left).await;
        if let Ok(Some((t, seq))) = &r
            && fresh(*seq)
        {
            return Ok(t.clone());
        }
        // B524: no lookup starts with under 20 s left, so the last one ends by itself and its reason (the relay
        // refusing this network…) is what the player reads, not "didn't answer in 2 s"
        if n0_future::time::Instant::now() + Duration::from_secs(20) >= until {
            return Err(missed(code, r.map(|r| r.map(|(_, seq)| seq))));
        }
        // B527: every 5 s, not 3 (each a request on the pkarr relay in the browser)
        n0_future::time::sleep(Duration::from_secs(5)).await;
    }
}

/// B467: why the short code `code` led to no lobby, from its last lookup: the written time of a record that went
/// stale, nothing under it, or the lookup's own failure.
fn missed(code: &str, last: Result<Option<i64>, String>) -> String {
    match last {
        Ok(Some(seq)) => {
            let m = unix_micros().saturating_sub(seq) / 60_000_000;
            let ago = if m < 2 { "about a minute".into() } else if m < 120 { format!("{m} minutes") } else { "hours".into() };
            format!("The lobby {code} stopped answering {ago} ago: the host left it, or their game was closed or went to the background (on a phone the host's game has to stay open on screen). Ask for the code their lobby shows now.")
        }
        Ok(None) => format!("No open lobby has the code {code}: check it against the host's screen (the code in its lobby)."),
        Err(e) => format!("Couldn't look up {code}: {e}."),
    }
}

/// The ticket put under a short code: the endpoint's whole address if it fits a DHT item (1000 bytes), else its ID
/// and relay; `home` if the address has no relay just now (B266).
fn code_ticket(ep: &Endpoint, home: Option<&RelayUrl>) -> String {
    let mut addr = ep.addr();
    if let Some(h) = home.filter(|_| addr.relay_urls().next().is_none()) {
        addr = addr.with_relay_url(h.clone());
    }
    let t = EndpointTicket::new(addr.clone()).to_string();
    if t.len() <= 900 {
        return t;
    }
    let mut a = EndpointAddr::new(addr.id);
    for u in addr.relay_urls() {
        a = a.with_relay_url(u.clone());
    }
    EndpointTicket::new(a).to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn delay_from_best_rtt() {
        let low: std::collections::VecDeque<u32> = [40, 42, 38, 41].into();
        let spiky: std::collections::VecDeque<u32> = [40, 42, 900, 38, 41].into();
        assert_eq!(best_rtt(Some(&spiky)), Duration::from_millis(38));
        assert_eq!(delay_at(best_rtt(Some(&spiky)), 60), delay_at(best_rtt(Some(&low)), 60));
        assert!(delay_at(best_rtt(Some(&spiky)), 60) < delay_at(Duration::from_millis(900), 60));
        assert_eq!(best_rtt(None), Duration::from_millis(250));
        assert_eq!(best_rtt(Some(&Default::default())), Duration::from_millis(250));
    }

    use super::*;

    fn room(doubles: bool) -> Room {
        // B215: a shorter start countdown for the tests (each starts one)
        COUNTDOWN_MS.store(1000, std::sync::atomic::Ordering::Relaxed);
        Room { name: "t".into(), doubles, court: 0, sets: 0, games: 4, umpire: 4, seats: vec![None; if doubles { 4 } else { 2 }], ..Default::default() }
    }

    /// M126: a rejoiner gets the away seat it says it had, before one away by its name (two players can share a name),
    /// else the first away; a seat it names that isn't away is no claim.
    #[test]
    fn a_rejoiner_gets_its_own_seat_back() {
        let mut r = room(true);
        r.take("host", &[Pick::disc(0, 0)]);
        r.take("a", &[Pick::disc(1, 0)]);
        r.take("b", &[Pick::disc(2, 0)]);
        r.names.extend([("a".into(), "Sam".into()), ("b".into(), "Sam".into())]);
        let away = vec!["a".to_string(), "b".to_string()];
        let at = |p: &str| r.seats.iter().position(|s| s.as_ref().is_some_and(|s| s.peer == p)).unwrap() as u8;
        assert_eq!(back_for(&r, &away, "Sam", Some(at("b"))).as_deref(), Some("b"));
        assert_eq!(back_for(&r, &away, "Sam", Some(at("a"))).as_deref(), Some("a"));
        assert_eq!(back_for(&r, &away, "Sam", None).as_deref(), Some("a"), "by name: the first");
        assert_eq!(back_for(&r, &["b".into()], "Sam", Some(at("host"))).as_deref(), Some("b"), "the host's seat isn't away");
        assert_eq!(back_for(&r, &["b".into()], "Alex", Some(9)).as_deref(), Some("b"));
        assert_eq!(back_for(&r, &[], "Sam", Some(at("a"))), None);
    }

    /// B602: the host passes on none of a guest's host-only match messages, a guest's pads only for its own seats,
    /// and its keep-alive / loaded / switched-away words under its own name.
    #[test]
    fn the_host_drops_a_guests_forged_match_messages() {
        let mut r = room(true);
        r.take("host", &[Pick::disc(0, 0)]);
        r.take("a", &[Pick::disc(1, 0)]);
        r.take("b", &[Pick::disc(2, 0)]);
        let at = |p: &str| r.seats.iter().position(|s| s.as_ref().is_some_and(|s| s.peer == p)).unwrap() as u8;
        let (a, b, host) = (at("a"), at("b"), at("host"));
        let pass = |m: Msg| from_guest(&r, "a", m);
        for m in [
            Msg::Away { who: vec!["b".into()], left: 9, ask: true },
            Msg::State { tick: 3, data: vec![1; 8], last: true },
            Msg::Lobby(r.clone()),
            Msg::Restart { round: 1, tick: 3, room: r.clone(), last: [[0; 6]; 4], data: Vec::new(), end: true },
            Msg::Pads { tick: 5, seats: vec![(b, [1; 6]), (host, [1; 6])] },
            Msg::Intro { tick: 5, seats: vec![(9, [1; 6])] },
            Msg::Chat { from: "a".into(), name: String::new(), text: "hi".into() },
        ] {
            assert_eq!(pass(m.clone()), None, "{m:?}");
        }
        assert_eq!(pass(Msg::Pads { tick: 5, seats: vec![(b, [1; 6]), (a, [2; 6])] }), Some(Msg::Pads { tick: 5, seats: vec![(a, [2; 6])] }));
        assert_eq!(pass(Msg::Intro { tick: 5, seats: vec![(a, [2; 6])] }), Some(Msg::Intro { tick: 5, seats: vec![(a, [2; 6])] }));
        assert_eq!(pass(Msg::Alive("b".into())), Some(Msg::Alive("a".into())));
        assert_eq!(pass(Msg::Loaded("b".into())), Some(Msg::Loaded("a".into())));
        assert_eq!(pass(Msg::Hidden("b".into())), Some(Msg::Hidden("a".into())));
        for m in [Msg::Hash { tick: 4, hash: 7 }, Msg::Pause(true), Msg::Bye("x".into()), Msg::Resynced(4), Msg::Choose(true)] {
            assert_eq!(pass(m.clone()), Some(m));
        }
    }

    /// B292: every person in ready doesn't count down while a seat is open; a full lobby does.
    #[test]
    fn no_autostart_with_open_seats() {
        let mut r = room(true);
        r.take("host", &[Pick::disc(0, 0)]);
        r.take("g", &[Pick::disc(1, 0)]);
        r.picking.clear();
        r.ready.insert("g".into());
        assert!(r.all_ready() && !r.all_set(), "two seats open");
        r.take("h", &[Pick::disc(2, 0), Pick::disc(3, 0)]);
        r.picking.clear();
        r.ready.insert("h".into());
        assert!(r.all_set(), "full and ready");
    }

    /// M197: resuming a saved match: its court and line-up back, its dropped player's seat kept for that player (known
    /// by its player id on a new peer), nobody else's to take, and Start waiting until it's back.
    #[test]
    fn a_resumed_lobby_keeps_the_dropped_seat() {
        let mut r = room(true);
        r.take("host", &[Pick::disc(0, 0)]);
        r.take("h", &[Pick::disc(4, 0)]);
        r.take("g", &[Pick::disc(1, 0)]);
        r.seats[3] = Some(Seat { peer: CPU.into(), pick: Pick::disc(9, 0) });
        r.court = 3;
        for (p, n) in [("host", "Host"), ("h", "Hal"), ("g", "Gil")] {
            r.names.insert(p.into(), n.into());
        }
        r.ids = [("g".to_string(), "id-g".to_string()), ("h".into(), "id-h".into())].into();
        let saved = r.clone();
        r.back_to_lobby(&["g".into()]);
        r.court = 0;
        assert!(!r.resume_on(true), "nothing to resume");
        r.resume = Some(Resume { chip: "3-5".into(), score: "3-5".into(), on: false, saved: Box::new(saved.clone()) });
        assert!(r.resume_ready(), "a new match starts as usual");
        assert!(r.resume_on(true));
        assert_eq!((r.court, r.seats[3].as_ref().map(|s| s.pick.char)), (3, Some(9)), "the save's court and computer seat");
        assert_eq!(r.waiting(), vec![(2, "g".to_string())]);
        assert_eq!((r.back_of(), r.resume_ready(), r.kept()), ((2, 3), false, vec![2]));
        assert_eq!(r.resume.as_ref().unwrap().name("g"), "Gil");
        assert!(r.returning("x", Some("other"), "Xan").is_empty(), "a stranger isn't the dropped player");
        assert!(r.returning("x", None, "Xan").is_empty());
        assert_eq!(r.returning("g2", Some("id-g"), "Gil"), vec![2], "the dropped player on a new peer");
        assert!(r.take_from("g2", &[Pick::disc(5, 0)], &[2]));
        r.saved_picks("g2");
        assert_eq!(r.seats[2].as_ref().map(|s| (s.peer.as_str(), s.pick.char)), Some(("g2", 1)), "its own seat and saved pick");
        assert!(r.resume_ready() && r.waiting().is_empty());
        r.resume_seats();
        assert_eq!(r.seats.iter().flatten().map(|s| s.pick.char).collect::<Vec<_>>(), vec![0, 4, 1, 9]);
        assert!(r.resume_on(false));
        assert!(r.seats[3].is_none() && !r.resuming(), "a new match: the computer's seat open");
        r.take("x", &[Pick::disc(7, 0)]);
        assert!(!r.resume_on(true), "someone not in the save is seated");
    }

    /// B523: the host's swaps trade two seats' players (or move one to an open seat), never one peer's two and never
    /// out of a peer's order.
    #[test]
    fn seats_swap_keeping_each_peers_order() {
        let mut r = room(true);
        r.take("host", &[Pick::disc(0, 0)]);
        r.take("g", &[Pick::disc(1, 0), Pick::disc(2, 0)]);
        r.seats[3] = Some(Seat { peer: CPU.into(), pick: Pick::disc(3, 0) });
        let peers = |r: &Room| r.seats.iter().map(|s| s.as_ref().map_or("", |s| s.peer.as_str()).to_string()).collect::<Vec<_>>();
        let ver = r.ver;
        assert!(r.swap(1, 0) && peers(&r) == ["g", "host", "g", CPU] && r.ver == ver + 1, "{:?}", peers(&r));
        assert!(!r.can_swap(0, 2), "one peer's two");
        assert!(!r.can_swap(0, 3), "g's first player would go after its second");
        assert!(r.swap(2, 3) && peers(&r) == ["g", "host", CPU, "g"]);
        assert!(r.swap(2, 1) && peers(&r) == ["g", CPU, "host", "g"], "host and computer");
        assert!(!r.can_swap(1, 1) && !r.can_swap(1, 4));
        r.seats[1] = None;
        assert!(r.swap(2, 1) && peers(&r) == ["g", "host", "", "g"], "onto an open seat");
        assert!(r.can_swap(2, 1) && !r.can_swap(2, 2));
        r.seats[2] = None;
        r.seats[0] = None;
        assert!(!r.can_swap(0, 2), "two open seats");
    }

    #[test]
    fn relay_off_fails_fast_on_relay_only_tickets() {
        let id = SecretKey::from_bytes(&[7; 32]).public();
        let relay = EndpointAddr::new(id).with_relay_url("https://use1-1.relay.n0.iroh.link./".parse().unwrap());
        let direct = EndpointAddr::new(id).with_ip_addr("192.168.1.2:4000".parse().unwrap());
        // a browser host's ticket: only its relay
        assert!(unreachable(&relay, false, true).is_some());
        assert!(unreachable(&relay, true, true).is_none());
        // a relay-off host on the LAN, and bare IDs (found by mDNS/DHT)
        assert!(unreachable(&direct, false, true).is_none());
        assert!(unreachable(&EndpointAddr::new(id), false, false).is_none());
    }

    /// B266: a code's record keeps the last home relay while the address has none (a net report without one), so a
    /// browser isn't told the host has Relay off.
    #[test]
    fn code_ticket_keeps_the_last_relay() {
        tokio::runtime::Runtime::new().unwrap().block_on(async {
            let ep = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled).bind().await.unwrap();
            let home: RelayUrl = "https://use1-1.relay.n0.iroh.link./".parse().unwrap();
            let relay = |t: String| EndpointAddr::from(t.parse::<EndpointTicket>().unwrap()).relay_urls().next().cloned();
            assert_eq!(relay(code_ticket(&ep, None)), None);
            assert_eq!(relay(code_ticket(&ep, Some(&home))), Some(home));
        });
    }

    #[test]
    fn seats_fill_and_free() {
        let mut r = room(true);
        assert!(r.take("a", &[Pick::disc(1, 0), Pick::disc(2, 0)]));
        assert!(!r.take("b", &vec![Pick::disc(3, 0); 3]));
        assert!(r.take("b", &[Pick::disc(3, 0)]));
        assert_eq!(r.open(), 1);
        r.leave("a");
        assert_eq!(r.open(), 3);
        assert_eq!(r.seats[2].as_ref().unwrap().peer, "b");
    }

    /// B195: a joiner's placeholder seats take its chosen picks (same count only), no longer picking or ready.
    /// A vanilla lobby refuses mod picks, and going vanilla puts the seated mods' donors in.
    #[test]
    fn vanilla_lobby_has_no_mods() {
        let w = crate::mods_online::Wire {
            id: "x".into(), name: "X".into(), donor: 5, hand: 1.0, base: 5, overrides: vec![], ai_row: 5,
            names: vec!["a".into()], parent: vec![None], rest: vec![[0; 16]], looks: 1, emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, dir: None,
        };
        let modded = Pick { r#mod: Some(Box::new(w)), swap: true, random: true, ..Pick::disc(5, 2) };
        let mut r = room(false);
        assert!(r.take("host", std::slice::from_ref(&modded)));
        assert!(r.allowed(std::slice::from_ref(&modded)).is_ok());
        let v = r.ver;
        assert!(r.set_vanilla(true) && !r.set_vanilla(true));
        assert_eq!((r.seats[0].as_ref().unwrap().pick.clone(), r.ver), (Pick { swap: true, random: true, ..Pick::disc(5, 0) }, v + 1), "B520: Random and the hand kept");
        assert!(r.allowed(&[modded]).is_err() && r.allowed(&[Pick::disc(1, 0)]).is_ok());
    }

    #[test]
    fn repick_fills_held_seats() {
        let mut r = room(true);
        assert!(r.take("host", &[Pick::disc(0, 0)]));
        assert!(r.take("g", &[Pick::disc(0, 0), Pick::disc(0, 0)]));
        (r.picking, r.ready) = (["g".into()].into(), ["g".into()].into());
        let v = r.ver;
        assert!(!r.repick("g", &[Pick::disc(3, 1)]), "two seats held");
        assert!(r.repick("g", &[Pick::disc(3, 1), Pick::disc(5, 0)]));
        let chars: Vec<_> = r.seats.iter().flatten().map(|s| s.pick.char).collect();
        assert_eq!((chars, r.picking.is_empty(), r.ready.is_empty(), r.ver), (vec![0, 3, 5], true, true, v + 1));
        // a third local player joins: the first open seat
        assert!(r.repick("g", &[Pick::disc(3, 1), Pick::disc(5, 0), Pick::disc(7, 0)]));
        assert_eq!(r.seats.iter().map(|s| s.as_ref().map(|s| (s.peer.as_str(), s.pick.char))).collect::<Vec<_>>(), [Some(("host", 0)), Some(("g", 3)), Some(("g", 5)), Some(("g", 7))]);
    }

    /// F69: a team-up room takes two people: a second local player past them doesn't join, and the list shows two seats.
    #[test]
    fn team_up_takes_two_people() {
        let mut r = room(true);
        r.team = TEAM_GAUNTLET;
        assert!(r.take("host", &[Pick::disc(0, 0)]));
        assert!(!r.team_full(1) && r.team_full(2));
        assert!(r.take("g", &[Pick::disc(3, 0)]));
        assert!(r.team_full(1), "a third person is turned away");
        assert!(!r.repick("g", &[Pick::disc(3, 0), Pick::disc(5, 0)]), "a second local player past two doesn't join");
        assert_eq!(r.seats.iter().flatten().count(), 2);
        let l = Listing::of(iroh::SecretKey::generate().public(), &r);
        assert_eq!((l.taken, l.seats, l.open()), (2, 2, 0));
        r.team = 0;
        assert!(!r.team_full(2), "versus: the seats are the limit");
    }

    /// B40g3: the host's handicaps stay on their seats through a peer's new picks, a computer's new pick, a trade of
    /// seats and going vanilla; a guest's picks bring none, and the room carries them to every peer.
    #[test]
    fn handicaps_are_the_hosts_and_stay_on_their_seats() {
        let mut r = room(true);
        let two = Pick { handicap: 2, ..Pick::disc(0, 0) };
        assert!(r.take("host", &[Pick::disc(0, 0)]));
        assert!(r.take("g", &[two.clone(), Pick::disc(4, 0)]), "seated");
        let levels = |r: &Room| r.seats.iter().map(|s| s.as_ref().map_or(9, |s| s.pick.handicap)).collect::<Vec<_>>();
        assert_eq!(levels(&r), [0, 0, 0, 9], "a joining guest brings no handicap");
        let v = r.ver;
        assert!(r.set_handicap(1, 1) && r.set_handicap(0, 2) && r.ver == v + 2);
        assert!(!r.set_handicap(1, 1) && !r.set_handicap(3, 1) && !r.set_handicap(2, 3), "no change, an open seat, past two");
        assert!(r.repick("g", &[two, Pick::disc(5, 0)]));
        assert_eq!(levels(&r), [2, 1, 0, 9], "the guest's own picks don't change them");
        assert!(r.bot(3, Some(Pick::disc(6, 0))) && r.set_handicap(3, 2) && r.bot(3, Some(Pick::disc(7, 1))));
        assert_eq!(r.seats[3].as_ref().unwrap().pick.handicap, 2, "a computer picked again keeps it");
        assert!(r.swap(0, 3));
        assert_eq!(levels(&r), [2, 1, 0, 2]);
        assert!(r.set_vanilla(true) && levels(&r) == [2, 1, 0, 2]);
        let wire: Room = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(levels(&wire), [2, 1, 0, 2]);
        assert!(!serde_json::to_string(&Pick::disc(0, 0)).unwrap().contains("handicap"), "none: not on the wire");
    }

    /// F32b: the host's first server: Random over the four by its dice with a person on each team (the computer
    /// partner too), 1P's with a team all computer players; it rides the room to every guest.
    #[test]
    fn the_hosts_first_server_is_random_with_a_person_each_side() {
        let mut r = room(true);
        assert!(r.take("host", &[Pick::disc(3, 0)]));
        r.bots();
        assert!((0..64u64).all(|d| r.draw_first_server(d << 24) == 0), "the other team all computer: 1P serves");
        r.seats[2].as_mut().unwrap().peer = "g".into();
        let drawn: std::collections::BTreeSet<u8> = (0..64u64).map(|d| r.draw_first_server(d << 24)).collect();
        assert_eq!(drawn, [0, 1, 2, 3].into());
        r.first_server = 3;
        let wire: Room = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(wire.first_server, 3);
        r.first_server = 0;
        assert!(!serde_json::to_string(&r).unwrap().contains("first_server"), "1P: not on the wire");
    }

    /// Start's open seats go to random disc characters nobody holds, not always the first (Ashley).
    #[test]
    fn start_bots_are_random() {
        let drawn = |seed| {
            let mut r = room(true);
            assert!(r.take("host", &[Pick::disc(3, 0)]));
            r.seed = seed;
            r.bots();
            r.seats.iter().map(|s| s.as_ref().unwrap().pick.char).collect::<Vec<_>>()
        };
        let all: Vec<_> = (1..40).map(drawn).collect();
        for d in &all {
            let mut u = d.clone();
            u.sort();
            u.dedup();
            assert_eq!((u.len(), d.iter().filter(|&&c| c == 3).count()), (4, 1), "{d:?}");
        }
        assert!(all.iter().any(|d| !d.contains(&0)) && all.iter().any(|d| d != &all[0]), "{all:?}");
    }

    /// B522: a guest's player to the other team: its first open seat, else a computer's (who trades places); never a
    /// person's, never someone else's player.
    #[test]
    fn a_guest_swaps_team() {
        let mut r = room(true);
        assert!(r.take("host", &[Pick::disc(0, 0)]) && r.take("g", &[Pick::disc(1, 0)]));
        assert!(r.bot(3, Some(Pick::disc(4, 0))));
        assert_eq!(r.team_target(1), Some(2), "the open seat first");
        assert!(!r.switch_team("h", 1) && !r.switch_team("g", 0), "only its own player");
        let v = r.ver;
        assert!(r.switch_team("g", 1) && r.ver == v + 1);
        assert_eq!(r.seats.iter().map(|s| s.as_ref().map(|s| s.peer.as_str())).collect::<Vec<_>>(), [Some("host"), None, Some("g"), Some(CPU)]);
        assert!(r.bot(1, Some(Pick::disc(5, 0))) && r.switch_team("g", 2), "onto the computer's, which comes over");
        assert_eq!(r.seats.iter().map(|s| s.as_ref().map(|s| s.pick.char)).collect::<Vec<_>>(), [Some(0), Some(1), Some(5), Some(4)]);
        let mut s = room(false);
        assert!(s.take("host", &[Pick::disc(0, 0)]) && s.take("g", &[Pick::disc(1, 0)]));
        assert_eq!(s.team_target(1), None, "singles against the host: nowhere to go");
        assert!(!s.switch_team("g", 1));
    }

    /// B201: the host's computer players (open and people's seats only), singles/doubles (the taken seats first, if
    /// they fit), and each seat's live place by its peer's held-seat order.
    #[test]
    fn host_bots_mode_and_live_places() {
        let mut r = room(true);
        assert!(r.take("host", &[Pick::disc(0, 0)]) && r.take("g", &[Pick::disc(1, 0), Pick::disc(2, 0)]));
        assert!(!r.bot(1, Some(Pick::disc(4, 0))), "a person's seat");
        assert!(!r.bot(9, None));
        let v = r.ver;
        assert!(r.bot(3, Some(Pick::disc(4, 2))) && r.bot(3, Some(Pick::disc(5, 1))));
        assert_eq!((r.seats[3].as_ref().map(|s| (s.peer.as_str(), s.pick.char)), r.ver), (Some((CPU, 5)), v + 2));
        assert!(!r.set_doubles(false), "four taken");
        assert!(r.bot(3, None) && r.seats[3].is_none());
        r.live.insert("g".into(), vec![Live { char: 7, ..Default::default() }, Live { char: 8, ready: true, ..Default::default() }]);
        assert_eq!((r.live_of(1).map(|l| l.char), r.live_of(2).map(|l| l.char), r.live_of(0)), (Some(7), Some(8), None));
        r.leave("g");
        assert!(r.live.is_empty() && r.set_doubles(false) && !r.set_doubles(false));
        assert_eq!((r.doubles, r.seats.len(), r.seats[0].as_ref().map(|s| s.peer.as_str())), (false, 2, Some("host")));
        assert!(r.set_doubles(true) && r.seats.len() == 4);
        // a guest in singles becomes the host's partner in doubles (seats 0-1 are one team)
        let mut r = room(false);
        assert!(r.take("host", &[Pick::disc(0, 0)]) && r.take("g", &[Pick::disc(1, 0)]) && r.set_doubles(true));
        assert_eq!(r.seats.iter().map(|s| s.as_ref().map(|s| s.peer.as_str())).collect::<Vec<_>>(), [Some("host"), Some("g"), None, None]);
    }

    /// F9a: the draw ends the lobby's own picks (guests still on its select were left "picking", which held the
    /// Standings' line and nobody's line-up); later cup texts leave a match's pickers alone.
    #[test]
    fn the_draw_ends_lobby_picks() {
        let mut r = room(false);
        r.picking.extend(["g".to_string(), "w".into()]);
        assert!(r.set_cup("drawn".into()) && !r.set_cup("drawn".into()));
        assert!(r.picking.is_empty());
        r.picking.insert("g".into());
        assert!(r.set_cup("a result".into()));
        assert_eq!(r.picking, ["g".to_string()].into(), "mid-cup: the line-up's pickers stay");
    }

    /// F34: a team-up lobby: doubles, out of a tournament; its run's text clears the lobby's own picks, and singles /
    /// doubles or Tournament take it out of team-up mode (its run gone).
    #[test]
    fn team_up_lobby_and_run() {
        let mut r = room(false);
        assert!(r.take("host", &[Pick::disc(0, 0)]) && r.take("g", &[Pick::disc(1, 0)]));
        assert!(!r.set_run("early".into()), "no run outside team-up mode");
        r.tour = true;
        r.cup = "drawn".into();
        let v = r.ver;
        assert!(r.set_team(TEAM_GAUNTLET) && !r.set_team(TEAM_GAUNTLET));
        assert_eq!((r.team, r.tour, r.cup.as_str(), r.doubles, r.seats.len(), r.ver > v), (TEAM_GAUNTLET, false, "", true, 4, true));
        r.picking.insert("g".into());
        assert!(r.set_run("run".into()) && !r.set_run("run".into()));
        assert!(r.picking.is_empty());
        assert!(r.set_team(TEAM_CHALLENGE));
        assert_eq!((r.team, r.run.as_str(), r.doubles), (TEAM_CHALLENGE, "", true), "the other mode starts with no run");
        assert!(r.set_run("run".into()) && r.leave_team());
        assert_eq!((r.team, r.run.as_str()), (0, ""));
        assert!(!r.leave_team());
        assert!(r.set_team(TEAM_GAUNTLET) && r.set_team(0));
        assert_eq!((r.team, r.doubles, r.seats.len()), (0, false, 2), "off: back to singles when the seats fit");
        let text = serde_json::to_string(&r).unwrap();
        assert!(!text.contains("\"team\"") && !text.contains("\"run\""), "off and empty: not on the wire");
    }

    /// F9: a Tournament lobby: four seats (doubles-shaped) for the entrants, back to singles when they fit; a match's
    /// line-up replaces the seats (its size by singles or doubles) and the people left out watch it.
    #[test]
    fn tournament_lobby_and_lineup() {
        let mut r = room(false);
        assert!(r.take("host", &[Pick::disc(0, 0)]) && r.take("g", &[Pick::disc(1, 0)]));
        r.names.extend([("host".to_string(), "Ann".to_string()), ("g".into(), "Bo".into()), ("w".into(), "Cy".into())]);
        let v = r.ver;
        assert!(r.set_tour(true) && !r.set_tour(true));
        assert_eq!((r.tour, r.doubles, r.seats.len(), r.ver > v), (true, true, 4, true));
        let seat = |p: &str| Some(Seat { peer: p.into(), pick: Pick::disc(3, 1) });
        assert!(!r.lineup(false, vec![seat("host")]), "singles is two seats");
        r.ready.insert("g".into());
        assert!(r.lineup(false, vec![seat("host"), seat(CPU)]));
        assert_eq!((r.doubles, r.seats.len(), r.ready.len()), (false, 2, 1), "who's back stays back");
        assert_eq!(r.picking, ["host".to_string()].into(), "the host picks its player");
        assert!(r.lineup(false, vec![seat("host"), seat("host")]));
        assert!(r.picking.is_empty(), "two on one machine: neither picks (both drawn)");
        assert!(r.lineup(false, vec![seat("host"), seat(CPU)]));
        assert_eq!(r.watchers(), ["g", "w"]);
        r.cup = "drawn".into();
        assert!(r.set_tour(false) && r.cup.is_empty() && !r.tour);
    }

    /// B829: the host's Who's playing? text rides on a Tournament lobby only, and goes with it.
    #[test]
    fn cup_setup_rides_on_a_tournament_lobby() {
        let mut r = Room { seats: vec![None; 2], ..Default::default() };
        assert!(!r.set_setup("names"), "not a tournament");
        assert!(r.set_tour(true) && r.set_setup("names") && !r.set_setup("names"));
        assert!(r.cup.is_empty(), "the lobby stays open to joins");
        assert!(r.set_tour(false) && r.setup.is_empty());
        assert!(r.set_tour(true) && r.set_setup("names") && r.set_team(TEAM_GAUNTLET) && r.setup.is_empty());
    }

    /// B321: Host chosen while the Online screen's search still runs (its LAN wait alone is 3 s) opens the lobby at
    /// once, the search dropped (~1 s).
    #[test]
    fn host_cuts_a_running_find() {
        let net = Net::start(Online { relay: Relay::Off, ..Default::default() });
        net.send(Cmd::Find);
        std::thread::sleep(Duration::from_millis(200));
        let t = std::time::Instant::now();
        net.send(Cmd::Name("h".into()));
        net.send(Cmd::Host(room(false)));
        let mut found = false;
        while t.elapsed() < LAN_WAIT - Duration::from_millis(500) {
            for e in net.poll() {
                found |= matches!(e, Event::Found(_));
                if let Event::Room(r) = e {
                    assert!(!found, "the search ran on");
                    assert_eq!(r.names.get("host").map(String::as_str), Some("h"), "the name sent during the search");
                    return;
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("no lobby in {:?}: Host waited for the search", t.elapsed());
    }

    /// M204: a code's lookup keeps going through the name, courts and seat sent meanwhile, and one cut short by another
    /// command still answers (Join by code spun on "Looking up" for good); a lookup that fails says why, not "none".
    #[test]
    fn a_cut_peek_still_answers() {
        let net = Net::start(Online { relay: Relay::Off, ..Default::default() });
        net.send(Cmd::Peek("AB23".into()));
        net.send(Cmd::Name("h".into()));
        net.send(Cmd::Courts(Vec::new()));
        net.send(Cmd::Leave);
        let t = std::time::Instant::now();
        while t.elapsed() < Duration::from_secs(PEEK_SECS / 3) {
            for e in net.poll() {
                match e {
                    Event::Peeked(c, _) | Event::PeekFailed(c, _) if c == "AB23" => return,
                    _ => {}
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("the cut lookup never answered");
    }

    #[test]
    fn a_failed_peek_says_why() {
        assert_eq!(peeked("AB23".into(), Err("the DHT didn't answer in 15 s".into())), Event::PeekFailed("AB23".into(), "the DHT didn't answer in 15 s".into()));
        assert_eq!(peeked("AB23".into(), Ok(None)), Event::Peeked("AB23".into(), None));
        assert_eq!(peeked("AB23".into(), Ok(Some(("x".into(), 0)))), Event::Peeked("AB23".into(), None), "a stale record is no lobby");
        // the network not starting: the lookups already asked answer why
        let (tx, mut rx) = amp::unbounded_channel();
        let (ev, heard) = mpsc::channel();
        for c in [Cmd::Name("h".into()), Cmd::Peek("AB23".into())] {
            tx.send(c).unwrap();
        }
        refuse_peeks(&mut rx, &ev, "DHT: down");
        assert_eq!(heard.try_iter().collect::<Vec<_>>(), [Event::PeekFailed("AB23".into(), "DHT: down".into())]);
    }

    /// B201 over a local connection: a guest's live place reaches the host, the host's computer player and court reach
    /// the guest, and Start carries them (~2 s).
    #[test]
    fn live_places_and_a_hosts_bot_reach_everyone() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = || async {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            };
            async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
                for _ in 0..1500 {
                    while let Ok(e) = ev.try_recv() {
                        if want(&e) {
                            return e;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out")
            }
            let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
            let (hcmd, mut hrx) = amp::unbounded_channel();
            let (gcmd, mut grx) = amp::unbounded_channel();
            let mut r = room(true);
            r.take("host", &[Pick::disc(0, 0)]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
            tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
            let Event::Me(me) = next(&gev, |e| matches!(e, Event::Me(_))).await else { unreachable!() };
            next(&gev, |e| matches!(e, Event::Room(r) if r.seats[1].as_ref().is_some_and(|s| s.peer == me))).await;
            let l = Live { char: 6, costume: 3, ..Default::default() };
            gcmd.send(Cmd::Live(vec![l.clone()])).unwrap();
            hcmd.send(Cmd::Live(vec![Live { char: 2, ready: true, ..Default::default() }])).unwrap();
            let Event::Room(seen) = next(&hev, |e| matches!(e, Event::Room(r) if r.live.len() == 2)).await else { unreachable!() };
            assert_eq!(seen.live_of(1), Some(&l));
            hcmd.send(Cmd::Bot(2, Some(Pick::disc(9, 4)))).unwrap();
            hcmd.send(Cmd::Bot(1, None)).unwrap();
            hcmd.send(Cmd::Venue(5, 1, 4, 2)).unwrap();
            // M8f8: the host's court mod rides along with its layout court
            let court = crate::mods_online::CourtWire { id: "gag_c01_yamate".into(), name: "Yamate".into(), looks: 5, dir: None };
            hcmd.send(Cmd::CourtMod(Some(court.clone()))).unwrap();
            let Event::Room(seen) = next(&gev, |e| matches!(e, Event::Room(r) if r.court == 5 && r.court_mod.is_some())).await else { unreachable!() };
            assert_eq!(seen.seats[2].as_ref().map(|s| (s.human(), s.pick.char, s.pick.costume)), Some((false, 9, 4)));
            assert_eq!(seen.seats[1].as_ref().map(|s| s.peer.as_str()), Some(me.as_str()), "the guest's seat isn't the host's to clear");
            assert_eq!(seen.live_of(0).map(|l| l.char), Some(2));
            gcmd.send(Cmd::Picks(vec![Pick::disc(6, 3)])).unwrap();
            gcmd.send(Cmd::Prepared(true)).unwrap();
            next(&hev, |e| matches!(e, Event::Room(r) if r.ready.len() == 1)).await;
            hcmd.send(Cmd::Start).unwrap();
            let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
            let seats: Vec<_> = r.seats.iter().flatten().map(|s| (s.pick.char, s.pick.costume)).collect();
            assert_eq!(seats[..3], [(0, 0), (6, 3), (9, 4)], "the match has the lobby's picks and the host's computer player");
            assert_eq!((r.court, r.court_mod), (5, Some(court)));
        });
    }

    /// B215 over a local connection: the host's Start counts down with the guest not ready and the guest's Cancel
    /// stops it for both; everyone ready counts down by itself to the start; un-ready during it cancels (~4 s).
    #[test]
    fn ready_up_countdown() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = || async {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            };
            async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
                for _ in 0..1500 {
                    while let Ok(e) = ev.try_recv() {
                        if want(&e) {
                            return e;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out")
            }
            let started = |ev: &mpsc::Receiver<Event>| ev.try_iter().any(|e| matches!(e, Event::Start(..)));
            let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
            let (hcmd, mut hrx) = amp::unbounded_channel();
            let (gcmd, mut grx) = amp::unbounded_channel();
            let mut r = room(false);
            r.take("host", &[Pick::disc(0, 0)]);
            r.picking.clear();
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
            tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
            next(&gev, |e| matches!(e, Event::Room(r) if r.open() == 0)).await;
            gcmd.send(Cmd::Picks(vec![Pick::disc(1, 0)])).unwrap();
            next(&hev, |e| matches!(e, Event::Room(r) if r.picking.is_empty())).await;
            // the host's Start with the guest not ready: a countdown on both; the guest's Cancel stops it for both
            hcmd.send(Cmd::Start).unwrap();
            next(&gev, |e| matches!(e, Event::Room(r) if r.count > 0)).await;
            gcmd.send(Cmd::Cancel).unwrap();
            next(&gev, |e| matches!(e, Event::Room(r) if r.count == 0)).await;
            next(&hev, |e| matches!(e, Event::Room(r) if r.count == 0)).await;
            tokio::time::sleep(Duration::from_millis(1200)).await;
            assert!(!started(&gev) && !started(&hev), "started after the guest's cancel");
            // the guest ready: everyone is, the countdown starts by itself; un-ready during it cancels
            gcmd.send(Cmd::Prepared(true)).unwrap();
            next(&gev, |e| matches!(e, Event::Room(r) if r.count > 0)).await;
            gcmd.send(Cmd::Prepared(false)).unwrap();
            next(&hev, |e| matches!(e, Event::Room(r) if r.count == 0 && r.ready.is_empty())).await;
            tokio::time::sleep(Duration::from_millis(1200)).await;
            assert!(!started(&gev) && !started(&hev), "started after the guest un-readied");
            // the host's Start with the guest still not ready runs out and starts on both, no countdown in the line-up
            hcmd.send(Cmd::Start).unwrap();
            let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
            assert!(matches!(next(&hev, |e| matches!(e, Event::Start(..))).await, Event::Start(h, _) if h == r));
            assert_eq!((r.count, r.ready.len(), r.seats[1].as_ref().map(|s| s.pick.char)), (0, 0, Some(1)));
            // back in the lobby (B196): the guest ready makes everyone ready, and that counts down to the start by itself
            let mut back = r.clone();
            back.back_to_lobby(&[]);
            hcmd.send(Cmd::Send(Msg::Lobby(back))).unwrap();
            next(&gev, |e| matches!(e, Event::Match(_, Msg::Lobby(_)))).await;
            gcmd.send(Cmd::Prepared(true)).unwrap();
            next(&gev, |e| matches!(e, Event::Room(r) if r.count > 0)).await;
            let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
            assert!(matches!(next(&hev, |e| matches!(e, Event::Start(..))).await, Event::Start(h, _) if h == r));
            assert_eq!((r.count, r.ready.len()), (0, 1));
        });
    }

    /// M161 over a local connection: with the guest still downloading, the host's Start holds (no countdown) until the
    /// download is done, and the hold can be cancelled; a download begun during the countdown holds it again (~3 s).
    #[test]
    fn downloads_hold_the_start() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = || async {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            };
            async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
                for _ in 0..1500 {
                    while let Ok(e) = ev.try_recv() {
                        if want(&e) {
                            return e;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out")
            }
            let counted = |ev: &mpsc::Receiver<Event>| ev.try_iter().any(|e| matches!(e, Event::Start(..)) || matches!(e, Event::Room(r) if r.count > 0));
            let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
            let (hcmd, mut hrx) = amp::unbounded_channel();
            let (gcmd, mut grx) = amp::unbounded_channel();
            let mut r = room(false);
            r.take("host", &[Pick::disc(0, 0)]);
            r.picking.clear();
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
            tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
            next(&gev, |e| matches!(e, Event::Room(r) if r.open() == 0)).await;
            gcmd.send(Cmd::Picks(vec![Pick::disc(1, 0)])).unwrap();
            next(&hev, |e| matches!(e, Event::Room(r) if r.picking.is_empty())).await;
            // the guest downloading: Start holds on both, no countdown; the guest's Cancel drops the hold
            gcmd.send(Cmd::Fetching(Some(40))).unwrap();
            next(&hev, |e| matches!(e, Event::Room(r) if !r.fetching.is_empty())).await;
            hcmd.send(Cmd::Start).unwrap();
            next(&gev, |e| matches!(e, Event::Room(r) if r.held && r.count == 0)).await;
            tokio::time::sleep(Duration::from_millis(1200)).await;
            assert!(!counted(&gev) && !counted(&hev), "counted down while the guest was downloading");
            gcmd.send(Cmd::Cancel).unwrap();
            next(&hev, |e| matches!(e, Event::Room(r) if !r.held)).await;
            gcmd.send(Cmd::Fetching(Some(80))).unwrap();
            next(&hev, |e| matches!(e, Event::Room(r) if r.fetching.values().eq([&80]))).await;
            assert!(!counted(&hev), "the cancelled hold counted down");
            // Start again, then the download done: the countdown begins on its own
            hcmd.send(Cmd::Start).unwrap();
            next(&hev, |e| matches!(e, Event::Room(r) if r.held)).await;
            gcmd.send(Cmd::Fetching(None)).unwrap();
            next(&gev, |e| matches!(e, Event::Room(r) if !r.held && r.count > 0)).await;
            // a download begun during the countdown stops it and holds again
            gcmd.send(Cmd::Fetching(Some(0))).unwrap();
            next(&gev, |e| matches!(e, Event::Room(r) if r.held && r.count == 0)).await;
            gcmd.send(Cmd::Fetching(None)).unwrap();
            let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
            assert!(!r.held && r.fetching.is_empty());
        });
    }

    #[test]
    fn quickplay_takes_the_busiest_that_fits() {
        let l = |id: &str, taken, seats, time| Listing { id: id.into(), name: String::new(), doubles: seats == 4, court: 0, taken, seats, time, code: String::new(), build: our_build().into(), rules: String::new(), ..Default::default() };
        let list = [l("a", 1, 4, 5), l("b", 2, 4, 1), l("c", 3, 4, 9), l("d", 1, 2, 9)];
        assert_eq!(quick_pick(&list, true, 2).iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), ["b", "a"]);
        assert_eq!(quick_pick(&list, true, 1)[0].id, "c");
        assert_eq!(quick_pick(&list, false, 1)[0].id, "d");
    }

    #[test]
    fn find_never_lists_our_own_lobby() {
        let l = |id: &str| Listing { id: id.into(), name: String::new(), doubles: false, court: 0, taken: 1, seats: 2, time: 0, code: String::new(), build: our_build().into(), rules: String::new(), ..Default::default() };
        let ids = |v: Vec<Listing>| v.into_iter().map(|l| l.id).collect::<Vec<_>>();
        assert_eq!(ids(not_mine(vec![l("me"), l("a"), l("b")], Some("me".into()))), ["a", "b"]);
        // B332: Quickplay would otherwise dial itself
        assert!(quick_pick(&not_mine(vec![l("me")], Some("me".into())), false, 1).is_empty());
        assert_eq!(ids(not_mine(vec![l("a")], None)), ["a"]);
    }

    #[test]
    fn listing_signature_binds_the_lobby_number() {
        let key = SecretKey::generate();
        let l = Listing::of(key.public(), &room(false));
        let v = seal(&key, 7, &l);
        assert_eq!(unseal(7, &v), Some(l));
        assert_eq!(unseal(8, &v), None);
        let mut bad = v.clone();
        *bad.last_mut().unwrap() ^= 1;
        assert_eq!(unseal(7, &bad), None);
    }

    #[test]
    fn online_txt_round_trips() {
        let o = Online::parse("name = Court 1\nrelay = own\nrelay_url = https://relay.example.org\n");
        assert_eq!(o.relay, Relay::Own("https://relay.example.org".into()));
        assert_eq!(Online::parse(&o.text()), o);
        assert_eq!(Online::parse("").relay, Relay::N0);
        let o = Online::parse("code_server = https://codes.example.org\n");
        assert!(o.code_server == "https://codes.example.org" && Online::parse(&o.text()) == o);
        let o = Online::parse("private = yes\n");
        assert!(o.private && Online::parse(&o.text()) == o);
    }

    /// B323: the menu's relay cycle (n0, Off, own once set) and what a typed relay URL may be.
    #[test]
    fn relay_cycle_and_urls() {
        let mut o = Online::default();
        let mut seen = vec![];
        for _ in 0..3 {
            o.next_relay();
            seen.push(o.relay.clone());
        }
        assert_eq!(seen, [Relay::Off, Relay::N0, Relay::Off]);
        o.set_own("https://relay.example.org/".into());
        assert_eq!(Online::parse(&o.text()), o);
        o.relay = Relay::Off;
        o.next_relay();
        assert_eq!(o.relay, Relay::Own("https://relay.example.org/".into()));
        o.next_relay();
        assert_eq!(o.relay, Relay::N0);
        assert_eq!(relay_url(" HTTPS://Relay.Example.org "), Ok("https://relay.example.org/".into()));
        assert_eq!(relay_url("http://10.0.0.2:3340"), Ok("http://10.0.0.2:3340/".into()));
        for bad in ["", "https://", "relay.example.org", "ftp://relay.example.org", "https://exa mple.org"] {
            assert!(relay_url(bad).is_err(), "{bad}");
        }
    }

    /// B116: the board slots on a local DHT testnet: two hosts take different slots, keep theirs on republish,
    /// and a third node finds both with their codes; a full board lists no more.
    #[test]
    fn slots_on_a_testnet() {
        use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let net = n0_mainline::Testnet::new(10).await.unwrap();
            let dht = |b: &[String]| Dht::builder().bootstrap(b).build().unwrap();
            let (a, b, c) = (dht(&net.bootstrap), dht(&net.bootstrap), dht(&net.bootstrap));
            let mut r = room(false);
            r.take("host", &[Pick::disc(0, 0)]);
            let listing = |code: &str| Listing { code: code.into(), ..Listing::of(SecretKey::generate().public(), &r) };
            let (la, lb) = (listing("AAAA"), listing("BBBB"));
            let (sa, sb) = (AtomicUsize::new(SLOTS), AtomicUsize::new(SLOTS));
            list_in_slot(&a, &sa, &la).await.unwrap();
            list_in_slot(&b, &sb, &lb).await.unwrap();
            let first = sa.load(Relaxed);
            assert!(first < SLOTS && sb.load(Relaxed) < SLOTS && first != sb.load(Relaxed));
            list_in_slot(&a, &sa, &la).await.unwrap();
            assert_eq!(sa.load(Relaxed), first);
            let (found, why) = find_slots(&c).await;
            assert_eq!(why, None);
            let mut found: Vec<String> = found.into_iter().map(|l| l.code).collect();
            found.sort();
            assert_eq!(found, ["AAAA", "BBBB"]);
            // the rest of the board taken: one more host isn't listed
            let json = serde_json::to_string(&listing("CCCC")).unwrap();
            let free = (0..SLOTS).filter(|&i| i != first && i != sb.load(Relaxed)).map(slot_name).collect::<Vec<_>>();
            n0_future::join_all(free.iter().map(|n| publish(&c, n, &json))).await;
            let full = AtomicUsize::new(SLOTS);
            assert!(list_in_slot(&c, &full, &listing("DDDD")).await.unwrap_err().contains("taken"));
            assert_eq!(full.load(Relaxed), SLOTS);
        });
    }

    /// B467: a short code that leads nowhere says why: never written, written by a host that stopped (its age), or
    /// the code server's refusal or absence; Find's "none" turns into the reason when the slots couldn't be read.
    #[test]
    fn why_a_code_or_find_came_up_empty() {
        assert!(missed("K7QX", Ok(None)).starts_with("No open lobby has the code K7QX"));
        let stale = missed("K7QX", Ok(Some(unix_micros() - 5 * 60_000_000)));
        assert!(stale.contains("stopped answering 5 minutes ago") && stale.contains("background"), "{stale}");
        assert!(missed("K7QX", Ok(Some(unix_micros() - 100_000_000))).contains("about a minute ago"));
        let busy = missed("K7QX", Err(relay_trouble(Some(429), "")));
        assert!(busy.starts_with("Couldn't look up K7QX: ") && busy.contains("too many"), "{busy}");
        assert!(relay_trouble(None, "Load failed").contains("couldn't reach the code server (relay.pkarr.org: Load failed)"));
        assert!(relay_trouble(Some(502), "").contains("HTTP 502"));
        // Find: a short answer with a reason only fails once every lookup is in and nothing was listed
        let mut f = Finding { left: Default::default(), dht: Default::default(), trouble: Some("x".into()), last: 0, answered: [false, true, true] };
        assert_eq!(f.failed().as_deref(), Some("x"));
        f.last = 1;
        assert_eq!(f.failed(), None);
        f.last = 0;
        // B910: the board still out doesn't hold it up; the slots still out do
        f.left.push(Box::pin(async { (0, vec![], None) }));
        assert_eq!(f.failed().as_deref(), Some("x"));
        f.answered[1] = false;
        assert_eq!(f.failed(), None);
    }

    /// B910: Find's answer is in once the slots and the LAN's wait have answered; the DHT board's list, slower, is
    /// merged into theirs when it comes first and sent after them only when it lists a lobby.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn find_decides_without_the_board() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let (tx, _rx) = mpsc::channel();
            let cx = Ctx { ep: None, dht: Dht::builder().no_bootstrap().build().unwrap(), lan: Lan::default(), ev: tx, name: String::new(), courts: Vec::new(), device: Default::default(), seat: None, relays: false };
            let lobby = Listing { code: "BRD1".into(), ..Listing::of(SecretKey::generate().public(), &room(false)) };
            // `order`: (lookup, its lobbies) in the order they answer
            let run = |order: Vec<(usize, Vec<Listing>)>| {
                let cx = &cx;
                async move {
                    let mut f = Finding { left: Default::default(), dht: Default::default(), trouble: None, last: 0, answered: [false; 3] };
                    for (k, (i, l)) in order.into_iter().enumerate() {
                        f.left.push(Box::pin(async move {
                            n0_future::time::sleep(Duration::from_millis(20 * k as u64)).await;
                            (i, l, None)
                        }));
                    }
                    let mut sent = Vec::new();
                    while let Some(l) = f.next_find(cx).await {
                        sent.push(l.iter().map(|l| l.code.clone()).collect::<Vec<_>>());
                    }
                    sent
                }
            };
            let none: Vec<String> = vec![];
            // the board last and empty: two answers, the second says none found; nothing after
            assert_eq!(run(vec![(1, vec![]), (2, vec![]), (0, vec![])]).await, [none.clone(), none.clone()]);
            // the board last with a lobby: one more answer after the two
            assert_eq!(run(vec![(2, vec![]), (1, vec![]), (0, vec![lobby.clone()])]).await, [none.clone(), none.clone(), vec!["BRD1".to_string()]]);
            // the board first: held back, its lobby in the quick lookups' answers
            assert_eq!(run(vec![(0, vec![lobby.clone()]), (1, vec![]), (2, vec![])]).await, [vec!["BRD1".to_string()], vec!["BRD1".to_string()]]);
            assert_eq!(FINDS, 2);
        });
    }

    /// B116: a listing through the pkarr relay, as the browser reads and writes the board (a test name, not a real
    /// slot: no fake lobby on the live board). Needs the internet: `tools/check.sh -p hst slot_through_the_pkarr_relay -- --ignored`.
    #[test]
    #[ignore]
    fn slot_through_the_pkarr_relay() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let mut r = room(true);
            r.name = "🎾".repeat(24);
            r.take("host", &[Pick::disc(0, 0)]);
            let l = Listing { code: "TEST".into(), ..Listing::of(SecretKey::generate().public(), &r) };
            let name = format!("t{}", crate::unix_secs() % 1_000_000_000);
            relay_put(&name, &serde_json::to_string(&l).unwrap()).await.unwrap();
            let (t, seq) = relay_get(&name).await.unwrap().expect("read back");
            assert!(fresh(seq));
            assert_eq!(serde_json::from_str::<Listing>(&t).unwrap(), l);
            // B467: a name nobody wrote is "none", not a failure, and 12 reads at once (over the relay's 10) still
            // all answer (each refusal waits and asks again; 15 at once left one refused after 8 tries now and then)
            let reads = (0..12).map(|i| relay_get(if i == 0 { "tnobody" } else { &name }));
            let all = n0_future::join_all(reads).await;
            assert_eq!(all[0], Ok(None));
            assert!(all[1..].iter().all(|r| matches!(r, Ok(Some(_)))), "{all:?}");
        });
    }

    /// The lobby list on a local DHT testnet: a host's announce + listing, found and verified.
    #[test]
    fn find_on_a_testnet() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let net = n0_mainline::Testnet::new(10).await.unwrap();
            let dht = |b: &[String]| Dht::builder().bootstrap(b).build().unwrap();
            let (a, b) = (dht(&net.bootstrap), dht(&net.bootstrap));
            let ep = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled).bind().await.unwrap();
            let cx = Ctx { ep: Some(ep), dht: a, lan: Lan::default(), ev: mpsc::channel().0, name: String::new(), courts: Vec::new(), device: Default::default(), seat: None, relays: false };
            let mut r = room(true);
            r.take("host", &[Pick::disc(0, 0)]);
            announce(&cx, 4242, &r).await;
            let list = find(&b).await;
            assert_eq!(list.len(), 1);
            assert_eq!((list[0].id.clone(), list[0].taken, list[0].seats), (cx.ep.as_ref().unwrap().id().to_string(), 1, 4));
        });
    }

    /// B213 on a local DHT testnet, through the host task: a private lobby isn't in Find but joins by code; Public
    /// lists it on the next refresh, Private again takes it off (shown full) (~3 s).
    #[test]
    fn private_lobby_joins_by_code_only() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let net = n0_mainline::Testnet::new(10).await.unwrap();
            let dht = |b: &[String]| Dht::builder().bootstrap(b).build().unwrap();
            let finder = dht(&net.bootstrap);
            let cx = || async {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: dht(&net.bootstrap), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            };
            let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
            let id = hcx.ep.as_ref().unwrap().id().to_string();
            let (hcmd, mut hrx) = amp::unbounded_channel();
            let (_gcmd, mut grx) = amp::unbounded_channel();
            let mut r = room(true);
            r.take("host", &[Pick::disc(0, 0)]);
            r.private = true;
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let code = loop {
                if let Ok(Event::Code(c)) = hev.recv_timeout(Duration::from_secs(5)) {
                    break c;
                }
            };
            // listed or not, waiting up to 5 s for it to settle
            let listed = |want: bool| {
                let (finder, id) = (finder.clone(), id.clone());
                async move {
                    for _ in 0..10 {
                        if find(&finder).await.iter().any(|l| l.id == id) == want {
                            return true;
                        }
                        tokio::time::sleep(Duration::from_millis(500)).await;
                    }
                    false
                }
            };
            tokio::time::sleep(Duration::from_secs(1)).await;
            assert!(find(&finder).await.iter().all(|l| l.id != id), "a private lobby is in Find");
            tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
            let mut joined = false;
            for _ in 0..250 {
                tokio::time::sleep(Duration::from_millis(20)).await;
                if gev.try_iter().any(|e| matches!(e, Event::Room(r) if r.private && r.open() == 2)) {
                    joined = true;
                    break;
                }
            }
            assert!(joined, "the code didn't join the private lobby");
            hcmd.send(Cmd::Private(false)).unwrap();
            assert!(listed(true).await, "Public didn't list it");
            hcmd.send(Cmd::Private(true)).unwrap();
            assert!(listed(false).await, "Private again didn't take it off");
        });
    }

    #[test]
    fn lan_listing_fits_mdns() {
        let mut r = room(true);
        // the longest name: 24 four-byte characters
        r.name = "🎾".repeat(24);
        r.take("host", &[Pick::disc(0, 0)]);
        let id = SecretKey::generate().public();
        // M22: with a long build id (a pre-release's version, a dirty build's commit)
        let data = lan_data(&Listing { build: "10.10.10-rc.10 2e28939+".into(), ..Listing::of(id, &r) }).expect("fits in 245 bytes");
        let l = lan_listing(id, Some(&data)).unwrap();
        assert_eq!((l.id, l.name, l.taken, l.seats), (id.to_string(), r.name, 1, 4));
        assert_eq!(lan_listing(id, Some(&"other app".parse().unwrap())), None);
    }

    /// M203: a listing carries its taken seats' faces (none for a seat still picking, a Random draw or a mod
    /// character) and how many different mods the lobby plays with; on mDNS it drops the faces when they don't fit.
    #[test]
    fn a_listing_has_faces_and_mods() {
        let wire = |id: &str| {
            Some(Box::new(crate::mods_online::Wire {
                id: id.into(), name: "X".into(), donor: 5, hand: 1.0, base: 5, overrides: vec![], ai_row: 5,
                names: vec![], parent: vec![], rest: vec![], looks: 1, emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, dir: None,
            }))
        };
        let seat = |peer: &str, pick: Pick| Some(Seat { peer: peer.into(), pick });
        let mut r = room(true);
        r.seats = vec![seat("host", Pick::disc(3, 0)), seat("g1", Pick::disc(5, 0)), seat("g1", Pick { random: true, ..Pick::disc(1, 0) }), seat("g2", Pick { r#mod: wire("m1"), ..Pick::disc(2, 0) })];
        r.picking.insert("g1".into());
        let id = SecretKey::generate().public();
        let l = Listing::of(id, &r);
        assert_eq!((l.taken, l.faces.clone()), (4, vec![3, NO_FACE, NO_FACE, NO_FACE]));
        r.picking.clear();
        assert_eq!(Listing::of(id, &r).faces, vec![3, 5, NO_FACE, NO_FACE]);
        assert_eq!(l.mods, 1);
        r.umpire_mod = Some(("u1".into(), "U".into()));
        r.seats[0].as_mut().unwrap().pick.r#mod = wire("m1");
        assert_eq!(Listing::of(id, &r).mods, 2, "the same mod twice counts once");
        // a vanilla lobby's listing is as it was on the wire
        let plain = Listing::of(id, &room(false));
        let json = serde_json::to_string(&plain).unwrap();
        assert!(!json.contains("\"f\"") && !json.contains("\"m\""), "{json}");
        // the longest name with every face: mDNS keeps the lobby, without its faces
        r.name = "🎾".repeat(24);
        let data = lan_data(&Listing { build: "10.10.10-rc.10 2e28939+".into(), ..Listing::of(id, &r) }).expect("fits without its faces");
        let back = lan_listing(id, Some(&data)).unwrap();
        assert_eq!((back.taken, back.mods), (4, 2));
        let short = lan_listing(id, Some(&lan_data(&Listing { name: "Kai".into(), ..Listing::of(id, &r) }).unwrap())).unwrap();
        assert_eq!(short.faces.len(), 4, "a short one keeps them");
    }

    /// M206: a listing carries the lobby's set length (its sets choice and games), on mDNS too: the longest name and
    /// build keep it once the faces are dropped; one that can't keep it still lists the lobby.
    #[test]
    fn a_listing_has_its_set_length() {
        let id = SecretKey::generate().public();
        let mut r = room(true);
        (r.sets, r.games) = (1, 6);
        r.name = "🎾".repeat(24);
        for k in 0..4 {
            r.take(&format!("p{k}"), &[Pick::disc(k, 0)]);
        }
        let l = Listing { build: "10.10.10-rc.10 2e28939+".into(), ..Listing::of(id, &r) };
        assert_eq!((l.sets, l.games), (1, 6));
        let back = lan_listing(id, Some(&lan_data(&Listing { mods: 9, ..l.clone() }).expect("fits"))).unwrap();
        assert_eq!((back.sets, back.games), (1, 6), "the longest name and build keep it");
        for n in 0..=60 {
            let back = lan_listing(id, Some(&lan_data(&Listing { build: "x".repeat(n), ..l.clone() }).expect("listed"))).unwrap();
            assert!(back.faces.is_empty() || back.games == 6, "the faces go first ({n})");
        }
        let short = lan_listing(id, Some(&lan_data(&Listing { name: "Kai".into(), ..l.clone() }).unwrap())).unwrap();
        assert_eq!((short.sets, short.games, short.faces.len()), (1, 6, 4));
        let long = Listing { build: "x".repeat(60), ..l };
        let back = lan_listing(id, Some(&lan_data(&long).expect("still listed"))).unwrap();
        assert_eq!((back.sets, back.games), (0, 0), "no room: no length");
        // a listing from a build before it says no length
        let old: Listing = serde_json::from_str(r#"{"id":"","name":"a","doubles":false,"court":0,"taken":1,"seats":2,"time":0}"#).unwrap();
        assert_eq!((old.sets, old.games), (0, 0));
    }

    /// B536: mDNS that can't bind (an iPhone app without the multicast entitlement) leaves the endpoint up, with
    /// no LAN list, instead of failing it; one that builds is kept.
    #[test]
    fn no_mdns_still_goes_online() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let (ep, m) = endpoint(&Relay::Off).await.unwrap();
            assert!(m.is_some(), "mDNS binds here");
            assert!(with_mdns(&ep, Err("Cannot bind to IPv4 or IPv6".into())).is_none());
            assert!(lan_list(&watch_lan(None)).is_empty());
            let built = MdnsAddressLookup::builder().service_name(MDNS).build(ep.id()).map_err(|e| e.to_string());
            assert!(with_mdns(&ep, built).is_some());
            ep.close().await;
        });
    }

    /// LAN play with relays off and no DHT: a host's lobby heard by mDNS, then joined by bare ID (mDNS lookup) and
    /// by its code (whose direct addresses need no lookup at all).
    /// B733: a guest on the LAN reaches the host directly; one with no direct UDP (`HST_RELAY_ONLY`'s setting) goes
    /// through the relay, and the lobby says which.
    #[test]
    fn path_kind_reported() {
        tokio::runtime::Runtime::new().unwrap().block_on(async {
            let (map, url, _relay) = iroh::test_utils::run_relay_server().await.unwrap();
            let insecure = || iroh::tls::CaTlsConfig::insecure_skip_verify();
            let builder = || Endpoint::builder(presets::Minimal).alpns(vec![ALPN.to_vec()]).relay_mode(RelayMode::Custom(map.clone())).ca_tls_config(insecure());
            let host = builder().bind().await.unwrap();
            let accept = tokio::spawn({
                let host = host.clone();
                async move {
                    for _ in 0..2 {
                        let c = host.accept().await.unwrap().await.unwrap();
                        tokio::spawn(async move { c.closed().await });
                    }
                }
            });
            // waits for the selected path to show up (iroh picks it right after the handshake)
            async fn path(c: &Connection) -> Option<PathKind> {
                let t = tokio::time::Instant::now();
                while Conn::Quic(c.clone()).path_kind().is_none() && t.elapsed() < Duration::from_secs(5) {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                Conn::Quic(c.clone()).path_kind()
            }
            let lan = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled).bind().await.unwrap();
            let t = tokio::time::Instant::now();
            while host.addr().ip_addrs().next().is_none() && t.elapsed() < Duration::from_secs(5) {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            let addrs = EndpointAddr::from_parts(host.id(), host.addr().ip_addrs().map(|a| iroh::TransportAddr::Ip(*a)));
            let c = lan.connect(addrs, ALPN).await.unwrap();
            assert_eq!(path(&c).await, Some(PathKind::Direct));
            c.close(0u32.into(), b"");
            let relayed = builder().clear_ip_transports().bind().await.unwrap();
            let via = EndpointAddr::from_parts(host.id(), [iroh::TransportAddr::Relay(url.clone())]);
            let c = tokio::time::timeout(Duration::from_secs(20), relayed.connect(via, ALPN)).await.expect("relay connect timed out").unwrap();
            assert_eq!(path(&c).await, Some(PathKind::Relayed));
            // the lobby's room carries it beside the ping, and a room from an older build (no paths) still reads
            let mut r = room(false);
            r.path.insert("guest".into(), PathKind::Relayed);
            let back: Room = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
            assert_eq!(back.path.get("guest"), Some(&PathKind::Relayed));
            assert!(!serde_json::to_string(&room(false)).unwrap().contains("path"));
            c.close(0u32.into(), b"");
            accept.abort();
        });
    }

    #[test]
    fn lan_lobby_by_mdns() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let (host, _) = endpoint(&Relay::Off).await.unwrap();
            let (host2, _) = endpoint(&Relay::Off).await.unwrap();
            let (guest, _) = endpoint(&Relay::Off).await.unwrap();
            // its own mDNS service: mDNS answers only ~2 peers a cycle across a whole service, so among the dozens of
            // endpoints that parallel test runs put under `MDNS` these two took over 15 s to be heard
            let service = format!("{MDNS}{}", data_encoding::HEXLOWER.encode(&SecretKey::generate().public().as_bytes()[..4]));
            let own = |ep: &Endpoint| with_mdns(ep, MdnsAddressLookup::builder().service_name(&service).build(ep.id()).map_err(|e| e.to_string()));
            let (_hm, _hm2) = (own(&host), own(&host2));
            let lan = watch_lan(own(&guest));
            let mut r = room(false);
            r.take("host", &[Pick::disc(0, 0)]);
            host.set_user_data_for_address_lookup(lan_data(&Listing::of(host.id(), &r)));
            // B195: a doubles lobby beside it; Find lists both
            let mut r2 = room(true);
            r2.take("host", &[Pick::disc(0, 0)]);
            host2.set_user_data_for_address_lookup(lan_data(&Listing::of(host2.id(), &r2)));
            let t = tokio::time::Instant::now();
            // (only these hosts': other tests' hosts are on the LAN too)
            let ids = [host.id().to_string(), host2.id().to_string()];
            let mine = || lan_list(&lan).into_iter().filter(|l| ids.contains(&l.id)).collect::<Vec<_>>();
            while mine().len() < 2 && t.elapsed() < Duration::from_secs(15) {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            let mut list = mine();
            list.sort_by_key(|l| l.doubles);
            assert_eq!(list.len(), 2, "no LAN listings in 15 s (is multicast blocked?)");
            assert_eq!((list[0].id.clone(), list[0].doubles, list[0].open()), (host.id().to_string(), false, 1));
            assert_eq!((list[1].id.clone(), list[1].doubles, list[1].open()), (host2.id().to_string(), true, 3));
            let accept = tokio::spawn({
                let host = host.clone();
                async move {
                    for _ in 0..2 {
                        let c = host.accept().await.unwrap().await.unwrap();
                        tokio::spawn(async move { c.closed().await });
                    }
                }
            });
            // by ID: the address from mDNS
            let c = guest.connect(list[0].id.parse::<EndpointId>().unwrap(), ALPN).await.unwrap();
            c.close(0u32.into(), b"");
            // by code: the ticket carries the LAN addresses
            let ticket = EndpointTicket::new(host.addr());
            assert!(host.addr().ip_addrs().next().is_some(), "no direct address in the code");
            // (an endpoint with no address lookup at all)
            let fresh = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled).bind().await.unwrap();
            let c = fresh.connect(EndpointAddr::from(ticket), ALPN).await.unwrap();
            c.close(0u32.into(), b"");
            accept.await.unwrap();
            // stopped hosting: off the list once its record updates
            host.set_user_data_for_address_lookup(None);
        });
    }

    /// B275 on loopback: a mod pick this game can't play is a message, not a dropped guest. A host's (an older
    /// build's) bad COM pick: the guest stays seated with a status; a guest's bad pick: the host says so to both.
    #[test]
    fn a_refused_mod_pick_keeps_the_guest() {
        let bad = crate::mods_online::Wire {
            id: "x".into(), name: "X".into(), donor: 3, hand: 1.0, base: 3, overrides: vec![("nope".into(), "1".into())], ai_row: 3,
            names: vec!["a".into()], parent: vec![None], rest: vec![[0; 16]], looks: 1, emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, dir: None,
        };
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = || async {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            };
            let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
            let (_hcmd, mut hrx) = amp::unbounded_channel();
            let (gcmd, mut grx) = amp::unbounded_channel();
            let mut r = room(true);
            r.take("host", &[Pick::disc(3, 0), Pick { r#mod: Some(Box::new(bad.clone())), ..Pick::disc(3, 0) }]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
                for _ in 0..1500 {
                    while let Ok(e) = ev.try_recv() {
                        assert!(!matches!(e, Event::Failed(_)), "{e:?}");
                        if want(&e) {
                            return e;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out")
            }
            let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
            tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
            let Event::Status(s) = next(&gev, |e| matches!(e, Event::Status(s) if s.contains("can't play"))).await else { unreachable!() };
            assert!(s.contains("nope"), "{s}");
            next(&gev, |e| matches!(e, Event::Room(_))).await;
            gcmd.send(Cmd::Picks(vec![Pick { r#mod: Some(Box::new(bad)), ..Pick::disc(1, 0) }])).unwrap();
            next(&hev, |e| matches!(e, Event::Status(s) if s.contains("pick was refused"))).await;
            next(&gev, |e| matches!(e, Event::Chat { text, .. } if text.starts_with("Your pick was refused"))).await;
        });
    }

    /// B551 on loopback, singles: a guest leaves and joins again (seated, not "not enough open seats"); a guest back on
    /// a new connection while the host still has its old one (its leave never arrived) is seated too, on its old
    /// seat, and that old connection's end later doesn't free it.
    #[test]
    fn a_guest_who_left_joins_again() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let dht = || Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap();
            let cx = |ep: &Endpoint| {
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep.clone()), dht: dht(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            };
            let ((hep, _), (gep, _)) = (endpoint(&Relay::Off).await.unwrap(), endpoint(&Relay::Off).await.unwrap());
            let (hcx, hev) = cx(&hep);
            let (_hcmd, mut hrx) = amp::unbounded_channel();
            let mut r = room(false);
            r.take("host", &[Pick::disc(3, 0)]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
                for _ in 0..1500 {
                    while let Ok(e) = ev.try_recv() {
                        assert!(!matches!(e, Event::Failed(_)), "{e:?}");
                        if want(&e) {
                            return e;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out")
            }
            let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
            let me = gep.id().to_string();
            let seated = |e: &Event| matches!(e, Event::Room(r) if r.seats[1].as_ref().is_some_and(|s| s.peer == me));
            // each join from the same machine (endpoint), on its own connection
            let joins = |pick: usize| {
                let (gcx, gev) = cx(&gep);
                let (gcmd, mut grx) = amp::unbounded_channel();
                let code = code.clone();
                tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(pick, 0)], &mut grx).await });
                (gcmd, gev)
            };
            // join, leave, join again
            let (g1, e1) = joins(1);
            next(&e1, seated).await;
            next(&hev, seated).await;
            g1.send(Cmd::Leave).unwrap();
            next(&hev, |e| matches!(e, Event::Status(s) if s.ends_with("left."))).await;
            let (g2, e2) = joins(2);
            next(&e2, seated).await;
            // back on a third connection, the second's leave unseen: seated on the same seat with its new pick
            let (_g3, e3) = joins(4);
            let back = |e: &Event| matches!(e, Event::Room(r) if r.seats[1].as_ref().is_some_and(|s| s.peer == me && s.pick.char == 4));
            next(&e3, back).await;
            next(&hev, back).await;
            // the second connection closed by the host (its join over: the Leave goes nowhere) frees nothing
            let _ = g2.send(Cmd::Leave);
            tokio::time::sleep(Duration::from_millis(500)).await;
            while let Ok(e) = hev.try_recv() {
                assert!(!matches!(&e, Event::Status(s) if s.ends_with("left.")), "{e:?}");
                assert!(!matches!(&e, Event::Room(r) if r.seats[1].is_none()), "{e:?}");
            }
        });
    }

    /// B795: Quickplay for singles reaches a lobby whose listing still said singles, but its host has since made it
    /// doubles: the joiner leaves before taking a seat (Quickplay goes on to the next lobby or hosts). Asking for
    /// doubles, the same lobby takes it.
    #[test]
    fn online_singles_quickplay_leaves_a_lobby_gone_doubles() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = || async {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            };
            let (hcx, hev) = cx().await;
            let (_hcmd, mut hrx) = amp::unbounded_channel();
            let mut r = room(true);
            r.take("host", &[Pick::disc(3, 0)]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let code = loop {
                if let Ok(Event::Code(c)) = hev.try_recv() {
                    break c;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            };
            let try_in = |quick: bool| {
                let code = code.clone();
                let cx = cx();
                async move {
                    let (gcx, gev) = cx.await;
                    let join = tokio::spawn(async move {
                        let (_gcmd, mut grx) = amp::unbounded_channel();
                        let xp = std::sync::Arc::new(Crossplay::default());
                        join_in(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx, &Handshake::here(), &xp, Some(quick)).await
                    });
                    // the lobby shown, or the join over (false: left without a seat)
                    let t = tokio::time::Instant::now();
                    loop {
                        if std::iter::from_fn(|| gev.try_recv().ok()).any(|e| matches!(e, Event::Room(_))) {
                            join.abort();
                            break Some(true);
                        }
                        if join.is_finished() {
                            break Some(join.await.unwrap());
                        }
                        assert!(t.elapsed() < Duration::from_secs(8), "the join neither showed the lobby nor ended");
                        tokio::time::sleep(Duration::from_millis(20)).await;
                    }
                }
            };
            assert_eq!(try_in(false).await, Some(false), "singles Quickplay showed or stayed in a doubles lobby");
            assert_eq!(try_in(true).await, Some(true), "doubles Quickplay didn't take the doubles lobby's seat");
        });
    }

    /// M22: a guest of another build is refused at its Hello, saying both builds, before any seat; Find greys out
    /// such a host's lobby and Quickplay passes it by. M142: so is one on another disc.
    #[test]
    fn another_build_is_refused_at_the_door() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = || async {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            };
            let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
            let (_hcmd, mut hrx) = amp::unbounded_channel();
            let (_gcmd, mut grx) = amp::unbounded_channel();
            let mut r = room(false);
            r.take("host", &[Pick::disc(3, 0)]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let code = loop {
                if let Ok(Event::Code(c)) = hev.try_recv() {
                    break c;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            };
            let code2 = code.clone();
            let seated = tokio::spawn(async move { join_as(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx, &Handshake { build: "0.0.0 1a2b3c4".into(), pack: None, tables: None, sim: None, manifest: None }).await });
            let why = loop {
                match gev.try_recv() {
                    Ok(Event::Failed(w)) => break w,
                    Ok(Event::Room(_)) => panic!("seated in another build's lobby"),
                    _ => tokio::time::sleep(Duration::from_millis(20)).await,
                }
            };
            assert!(why.starts_with("Refused: a different version"), "{why}");
            assert!(why.contains(&format!("host {}, you 0.0.0 1a2b3c4", our_build())) && why.contains("Update"), "{why}");
            assert!(!seated.await.unwrap(), "never seated");
            // M142: the same build on another imported disc is refused too (this process's disc is the host's; a
            // guest from an ISO, as every other test's, still passes it)
            crate::handshake::set_pack(Some(1));
            let (gcx, gev) = cx().await;
            let (_gcmd, mut grx) = amp::unbounded_channel();
            let code = code2;
            let other = Handshake { build: our_build().into(), pack: Some(2), tables: None, sim: None, manifest: None };
            let seated = tokio::spawn(async move { join_as(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx, &other).await });
            let why = loop {
                match gev.try_recv() {
                    Ok(Event::Failed(w)) => break w,
                    Ok(Event::Room(_)) => panic!("seated with another disc"),
                    _ => tokio::time::sleep(Duration::from_millis(20)).await,
                }
            };
            assert!(why.starts_with("Refused: your imported disc (0000000000000002) isn't the same as the host's (0000000000000001)"), "{why}");
            assert!(!seated.await.unwrap(), "never seated");
        });
        let l = |build: &str| Listing { id: build.into(), name: String::new(), doubles: false, court: 0, taken: 1, seats: 2, time: 0, code: String::new(), build: build.into(), rules: String::new(), ..Default::default() };
        let (ours, other, old) = (l(our_build()), l("0.0.0 1a2b3c4"), l(""));
        assert!(ours.same_build() && !other.same_build() && !old.same_build());
        assert_eq!(quick_pick(&[other, old, ours], false, 1).iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), [our_build()]);
        // a listing from before M22 has no build: read as another build's
        let before: Listing = serde_json::from_str(r#"{"id":"x","name":"","doubles":false,"court":0,"taken":1,"seats":2,"time":0}"#).unwrap();
        assert!(!before.same_build());
    }

    /// M178: a guest on the Japanese disc playing a US host's match (crossplay) drops out and a new process for it
    /// (its disc as itself again) rejoins: the host sends its data with the Start, and the rejoiner holds the Start
    /// until that data is laid over its disc and checked; what the host sent behind the Start (its state) follows it.
    #[test]
    fn a_crossplay_guest_rejoins_on_the_hosts_data() {
        use hst_data::{crossplay, digest, iso::Iso};
        let jp = hst_data::fixture::path("fixtures/discs/SCPS-15113.iso");
        if !hst_data::fixture::has_iso() || !jp.exists() {
            // the Japanese disc isn't the user's: skipped even under HST_REQUIRE_DISC
            return eprintln!("skipped: no ISO or fixtures/discs/SCPS-15113.iso");
        }
        // this process's disc (the host's, and the guests', with the host's data over it) under a path of its own,
        // so the overlay goes over it and no other test's
        let dir = std::env::temp_dir().join(format!("hst-m178-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let link = dir.join("disc.iso");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(std::fs::canonicalize(hst_data::fixture::path(hst_data::fixture::ISO)).unwrap(), &link).unwrap();
        crate::handshake::set_disc_path(&link.to_string_lossy());
        let mut iso = Iso::open_own(&jp).unwrap();
        let (sim, manifest) = digest::survey(|f| iso.read_unlogged(f).ok()).unwrap();
        let here = Handshake::here();
        assert_ne!(here.sim, Some(sim), "the two discs play alike");
        let japan = Handshake { build: our_build().into(), pack: None, tables: Some(crate::handshake::tables()), sim: Some(sim), manifest: Some(manifest) };
        assert!(japan.check(&here).is_ok() && japan.needs_data(&here));
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = |seat: Option<u8>| {
                let bootstrap = testnet.bootstrap.clone();
                async move {
                    let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                    let id = ep.id().to_string();
                    let (tx, rx) = mpsc::channel();
                    (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat, relays: false }, rx, id)
                }
            };
            /// The events up to the first `want` gives true for (that one last); a Failed fails the test.
            async fn until(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Vec<Event> {
                let mut seen = Vec::new();
                for _ in 0..3000 {
                    while let Ok(e) = ev.try_recv() {
                        assert!(!matches!(e, Event::Failed(_)), "{e:?}");
                        let done = want(&e);
                        seen.push(e);
                        if done {
                            return seen;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out, after {seen:?}")
            }
            let data_here = |e: &Event| matches!(e, Event::Status(s) if s.starts_with("The host's game data is here"));
            let (hcx, hev, _) = cx(None).await;
            let (hcmd, mut hrx) = amp::unbounded_channel();
            let mut r = room(false);
            r.take("host", &[Pick::disc(3, 0)]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let Event::Code(code) = until(&hev, |e| matches!(e, Event::Code(_))).await.pop().unwrap() else { unreachable!() };
            // the first guest: the host's data in the lobby, then the match
            let (gcx, gev, g1) = cx(None).await;
            let (gcmd, mut grx) = amp::unbounded_channel();
            let (c, hand) = (code.clone(), japan.clone());
            tokio::spawn(async move { join_as(&gcx, &c, vec![Pick::disc(1, 0)], &mut grx, &hand).await });
            until(&gev, data_here).await;
            gcmd.send(Cmd::Prepared(true)).unwrap();
            until(&hev, |e| matches!(e, Event::Room(r) if r.ready.len() == 1 && r.fetching.is_empty())).await;
            hcmd.send(Cmd::Start).unwrap();
            until(&hev, |e| matches!(e, Event::Start(..))).await;
            until(&gev, |e| matches!(e, Event::Start(..))).await;
            // it drops out; the new process's disc plays as itself
            hcmd.send(Cmd::Send(Msg::Away { who: vec![g1.clone()], left: 60, ask: false })).unwrap();
            assert!(crossplay::remove(&link));
            // the rejoiner: the host's data first, then the Start, then the state the host sends right behind it
            let (rcx, rev, g2) = cx(Some(1)).await;
            let (_rcmd, mut rrx) = amp::unbounded_channel();
            let hand = japan.clone();
            tokio::spawn(async move { join_as(&rcx, &code, vec![Pick::disc(1, 0)], &mut rrx, &hand).await });
            let back = until(&hev, |e| matches!(e, Event::Match(_, Msg::Rejoined { .. }))).await.pop().unwrap();
            assert!(matches!(&back, Event::Match(_, Msg::Rejoined { old, new, .. }) if *old == g1 && *new == g2), "{back:?}");
            hcmd.send(Cmd::Send(Msg::State { tick: 7, data: vec![1, 2, 3], last: true })).unwrap();
            let seen = until(&rev, |e| matches!(e, Event::Start(..))).await;
            assert!(crossplay::installed(&link), "started before the host's data was laid over the disc");
            let Some(Event::Start(r, me)) = seen.last() else { unreachable!() };
            assert!(r.rejoin && *me == g2 && r.seats[1].as_ref().is_some_and(|s| s.peer == g2), "{r:?}");
            assert!(seen.iter().any(|e| matches!(e, Event::Status(s) if s.starts_with("Getting the host's game data"))), "never held: {seen:?}");
            assert!(seen.iter().any(data_here), "{seen:?}");
            until(&rev, |e| matches!(e, Event::Match(_, Msg::State { tick: 7, .. }))).await;
            hcmd.send(Cmd::Leave).unwrap();
        });
        crossplay::remove(&link); // T24: as above
        let _ = std::fs::remove_file(&link);
        let _ = std::fs::remove_dir(&dir);
    }

    /// B549 on loopback: a host with the relays on whose code never goes out (here: no home relay, ever) isn't
    /// joinable by the code, but a guest who reaches it anyway (its ticket, the board, the LAN) makes it so.
    #[test]
    fn a_joined_guest_makes_a_stuck_host_joinable() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = |relays| {
                let bootstrap = testnet.bootstrap.clone();
                async move {
                    let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                    let (tx, rx) = mpsc::channel();
                    (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays }, rx)
                }
            };
            let ((hcx, hev), (gcx, gev)) = (cx(true).await, cx(false).await);
            let (_hcmd, mut hrx) = amp::unbounded_channel();
            let (_gcmd, mut grx) = amp::unbounded_channel();
            let mut r = room(false);
            r.take("host", &[Pick::disc(3, 0)]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let mut joinable = false;
            let code = loop {
                match hev.try_recv() {
                    Ok(Event::Code(c)) => break c,
                    Ok(Event::Joinable) => joinable = true,
                    _ => tokio::time::sleep(Duration::from_millis(20)).await,
                }
            };
            // (stuck: no relay, so neither a code nor a failed one says Joinable)
            tokio::time::sleep(Duration::from_millis(500)).await;
            joinable |= std::iter::from_fn(|| hev.try_recv().ok()).any(|e| matches!(e, Event::Joinable));
            assert!(!joinable, "joinable with no code out and nobody in");
            tokio::spawn(async move { join_as(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx, &Handshake::here()).await });
            let t = tokio::time::Instant::now();
            while !matches!(gev.try_recv(), Ok(Event::Room(_))) {
                assert!(t.elapsed() < Duration::from_secs(10), "the guest never got in");
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            joinable = std::iter::from_fn(|| hev.try_recv().ok()).any(|e| matches!(e, Event::Joinable));
            assert!(joinable, "still connecting with a guest in the lobby");
        });
    }

    /// M2i on loopback: the host brings a mod (and a court mod); the guest sees its wire, asks for its looks and gets
    /// the folder's pack; the match waits until both have said they're settled for this line-up.
    #[test]
    fn mod_looks_peer_to_peer_and_the_ready_gate() {
        let dir = std::env::temp_dir().join(format!("hst-m2i-net-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mod.json"), "{}").unwrap();
        let pack = crate::mods_online::pack(&dir).unwrap();
        let h = crate::mods_online::hash(&pack);
        let court_dir = dir.with_extension("court");
        std::fs::create_dir_all(&court_dir).unwrap();
        std::fs::write(court_dir.join("mod.json"), r#"{"kind": "court"}"#).unwrap();
        let court_pack = crate::mods_online::pack(&court_dir).unwrap();
        let hc = crate::mods_online::hash(&court_pack);
        let wire = crate::mods_online::Wire {
            id: "x".into(), name: "X".into(), donor: 3, hand: 1.0, base: 3, overrides: vec![], ai_row: 3,
            names: vec!["a".into()], parent: vec![None], rest: vec![[0; 16]], looks: h, emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, dir: Some(dir.clone()),
        };
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = || async {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            };
            let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
            let (hcmd, mut hrx) = amp::unbounded_channel();
            let (gcmd, mut grx) = amp::unbounded_channel();
            let mut r = room(false);
            r.take("host", &[Pick { r#mod: Some(Box::new(wire.clone())), ..Pick::disc(3, 0) }]);
            r.court_mod = Some(crate::mods_online::CourtWire { id: "c".into(), name: "C".into(), looks: hc, dir: Some(court_dir.clone()) });
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            // the next event `want` matches (30 s at most: the DHT testnet is slow under parallel load)
            async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
                for _ in 0..1500 {
                    while let Ok(e) = ev.try_recv() {
                        if want(&e) {
                            return e;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out")
            }
            let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
            tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
            let Event::Room(seen) = next(&gev, |e| matches!(e, Event::Room(r) if r.open() == 0)).await else { unreachable!() };
            let (_, w) = seen.mods().next().expect("the mod's wire");
            assert_eq!((w.looks, w.dir.is_none(), &w.names), (h, true, &wire.names));
            gcmd.send(Cmd::Want(h)).unwrap();
            // B537: how far it is, the whole of it last, then the pack
            let n = pack.len() as u64;
            assert_eq!(next(&gev, |e| matches!(e, Event::Progress(_, got, _) if got > &0)).await, Event::Progress(h, n, n));
            assert_eq!(next(&gev, |e| matches!(e, Event::Pack(..))).await, Event::Pack(h, pack));
            // the host's court mod, the same way
            assert_eq!(seen.court_mod.as_ref().map(|c| (c.looks, c.dir.is_none())), Some((hc, true)));
            gcmd.send(Cmd::Want(hc)).unwrap();
            assert_eq!(next(&gev, |e| matches!(e, Event::Pack(..))).await, Event::Pack(hc, court_pack));
            // M122: how far the guest's download is reaches everyone (the host's own too), and its end clears it
            gcmd.send(Cmd::Fetching(Some(40))).unwrap();
            let fetching = |pcts: &'static [u8]| move |e: &Event| matches!(e, Event::Room(r) if r.fetching.values().copied().eq(pcts.iter().copied()));
            next(&hev, fetching(&[40])).await;
            next(&gev, fetching(&[40])).await;
            hcmd.send(Cmd::Fetching(Some(5))).unwrap();
            let Event::Room(both) = next(&gev, |e| matches!(e, Event::Room(r) if r.fetching.len() == 2)).await else { unreachable!() };
            assert_eq!(both.fetching.get("host"), Some(&5));
            gcmd.send(Cmd::Fetching(None)).unwrap();
            hcmd.send(Cmd::Fetching(None)).unwrap();
            next(&gev, fetching(&[])).await;
            // ready and started, but the mods aren't settled yet
            gcmd.send(Cmd::Prepared(true)).unwrap();
            hcmd.send(Cmd::Start).unwrap();
            // the guest settled, the host not yet: no start
            gcmd.send(Cmd::Ready(seen.ver)).unwrap();
            tokio::time::sleep(Duration::from_secs(1)).await;
            assert!(gev.try_iter().all(|e| !matches!(e, Event::Start(..))), "started before everyone was ready");
            hcmd.send(Cmd::Ready(seen.ver)).unwrap();
            let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
            assert_eq!(r.seats[0].as_ref().unwrap().pick.r#mod.as_ref().unwrap().looks, h);
        });
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&court_dir);
    }

    /// B281 on loopback: the guest hasn't chosen about the host's mod; Start shows them deciding with the wait
    /// counting down, and at its end the stand-ins: the guest settles and the match starts.
    #[test]
    fn start_waits_for_a_mod_choice_then_gives_stand_ins() {
        DECIDE_MS.store(2000, std::sync::atomic::Ordering::Relaxed);
        let wire = crate::mods_online::Wire {
            id: "x".into(), name: "X".into(), donor: 3, hand: 1.0, base: 3, overrides: vec![], ai_row: 3,
            names: vec!["a".into()], parent: vec![None], rest: vec![[0; 16]], looks: 9, emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, dir: None,
        };
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = || async {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            };
            async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
                for _ in 0..1500 {
                    while let Ok(e) = ev.try_recv() {
                        if want(&e) {
                            return e;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out")
            }
            let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
            let (hcmd, mut hrx) = amp::unbounded_channel();
            let (gcmd, mut grx) = amp::unbounded_channel();
            let mut r = room(false);
            r.take("host", &[Pick { r#mod: Some(Box::new(wire)), ..Pick::disc(3, 0) }]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
            tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
            let Event::Room(seen) = next(&gev, |e| matches!(e, Event::Room(r) if r.open() == 0)).await else { unreachable!() };
            let guest = seen.seats[1].as_ref().unwrap().peer.clone();
            gcmd.send(Cmd::Deciding(true)).unwrap();
            next(&hev, |e| matches!(e, Event::Room(r) if r.deciding.contains(&guest))).await;
            hcmd.send(Cmd::Ready(seen.ver)).unwrap();
            hcmd.send(Cmd::Start).unwrap();
            // the countdown, then the wait shown to the guest; no start meanwhile
            next(&gev, |e| matches!(e, Event::Room(r) if r.wait > 0 && !r.stand_in)).await;
            let Event::Room(over) = next(&gev, |e| matches!(e, Event::Room(r) if r.stand_in) || matches!(e, Event::Start(..))).await else {
                panic!("started before the wait was over")
            };
            assert_eq!(over.wait, 0);
            // the guest takes the stand-in (the menu's `settle`) and says so
            gcmd.send(Cmd::Deciding(false)).unwrap();
            gcmd.send(Cmd::Ready(over.ver)).unwrap();
            next(&gev, |e| matches!(e, Event::Start(..))).await;
        });
    }

    /// B216 on loopback: the host's computer player on a mod (in costume 2): the guest sees its wire, gets its looks
    /// from the host (the host's own mod, though the seat is the computer's) and the match starts with it.
    #[test]
    fn a_hosts_computer_player_on_a_mod_reaches_the_guest() {
        let dir = std::env::temp_dir().join(format!("hst-b216-net-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mod.json"), "{}").unwrap();
        let pack = crate::mods_online::pack(&dir).unwrap();
        let h = crate::mods_online::hash(&pack);
        let wire = crate::mods_online::Wire {
            id: "x".into(), name: "X".into(), donor: 3, hand: 1.0, base: 3, overrides: vec![], ai_row: 3,
            names: vec!["a".into()], parent: vec![None], rest: vec![[0; 16]], looks: h, emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, dir: Some(dir.clone()),
        };
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = || async {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            };
            async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
                for _ in 0..1500 {
                    while let Ok(e) = ev.try_recv() {
                        if want(&e) {
                            return e;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out")
            }
            let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
            let (hcmd, mut hrx) = amp::unbounded_channel();
            let (gcmd, mut grx) = amp::unbounded_channel();
            let mut r = room(true);
            r.take("host", &[Pick::disc(0, 0)]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
            tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
            next(&hev, |e| matches!(e, Event::Room(r) if r.open() == 2)).await;
            hcmd.send(Cmd::Bot(3, Some(Pick { r#mod: Some(Box::new(wire.clone())), ..Pick::disc(3, 2) }))).unwrap();
            let Event::Room(seen) = next(&gev, |e| matches!(e, Event::Room(r) if r.seats[3].is_some())).await else { unreachable!() };
            let s = seen.seats[3].as_ref().unwrap();
            assert_eq!((s.human(), s.pick.costume, s.pick.r#mod.as_ref().map(|w| w.looks)), (false, 2, Some(h)));
            gcmd.send(Cmd::Want(h)).unwrap();
            assert_eq!(next(&gev, |e| matches!(e, Event::Pack(..))).await, Event::Pack(h, pack));
            gcmd.send(Cmd::Prepared(true)).unwrap();
            gcmd.send(Cmd::Ready(seen.ver)).unwrap();
            hcmd.send(Cmd::Ready(seen.ver)).unwrap();
            next(&hev, |e| matches!(e, Event::Room(r) if r.ready.len() == 1)).await;
            hcmd.send(Cmd::Start).unwrap();
            let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
            let s = r.seats[3].as_ref().unwrap();
            assert_eq!((s.peer.as_str(), s.pick.char, s.pick.costume, s.pick.r#mod.as_ref().map(|w| w.id.as_str())), (CPU, 3, 2, Some("x")));
        });
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// F9: an online cup over the network: the host's Tournament lobby takes two machines, its cup goes to both, a
    /// machine joining after the draw is refused, and a match between the host and one guest starts on every machine
    /// as the host's line-up, over the lockstep for the guest watching it.
    #[test]
    fn tournament_cup_lineup_and_watcher() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = || async {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            };
            async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
                for _ in 0..1500 {
                    while let Ok(e) = ev.try_recv() {
                        if want(&e) {
                            return e;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out")
            }
            let ((hcx, hev), (acx, aev), (bcx, bev), (ccx, cev)) = (cx().await, cx().await, cx().await, cx().await);
            let (hcmd, mut hrx) = amp::unbounded_channel();
            let (_acmd, mut arx) = amp::unbounded_channel();
            let (_bcmd, mut brx) = amp::unbounded_channel();
            let (_ccmd, mut crx) = amp::unbounded_channel();
            let mut r = room(true);
            r.take("host", &[Pick::disc(0, 0)]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
            hcmd.send(Cmd::Tour(true)).unwrap();
            next(&hev, |e| matches!(e, Event::Room(r) if r.tour)).await;
            let (c2, c3) = (code.clone(), code.clone());
            tokio::spawn(async move { join(&acx, &code, vec![Pick::disc(1, 0)], &mut arx).await });
            next(&aev, |e| matches!(e, Event::Room(_))).await;
            tokio::spawn(async move { join(&bcx, &c2, vec![Pick::disc(2, 0)], &mut brx).await });
            let Event::Room(r) = next(&hev, |e| matches!(e, Event::Room(r) if r.names.len() == 3)).await else { unreachable!() };
            let a = r.seats[1].as_ref().unwrap().peer.clone();
            hcmd.send(Cmd::Cup("the cup".into())).unwrap();
            next(&aev, |e| matches!(e, Event::Room(r) if r.cup == "the cup")).await;
            next(&bev, |e| matches!(e, Event::Room(r) if r.cup == "the cup")).await;
            // drawn: nobody else comes in
            tokio::spawn(async move { join(&ccx, &c3, vec![Pick::disc(3, 0)], &mut crx).await });
            let Event::Failed(why) = next(&cev, |e| matches!(e, Event::Failed(_))).await else { unreachable!() };
            assert!(why.contains("tournament"), "{why}");
            let seat = |p: &str, c: usize| Some(Seat { peer: p.into(), pick: Pick::disc(c, 1) });
            hcmd.send(Cmd::Lineup(false, vec![seat("host", 5), seat(&a, 6)])).unwrap();
            next(&bev, |e| matches!(e, Event::Room(r) if !r.doubles)).await;
            hcmd.send(Cmd::Start).unwrap();
            for ev in [&hev, &aev, &bev] {
                let Event::Start(r, _) = next(ev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
                let peers: Vec<&str> = r.seats.iter().map(|s| s.as_ref().unwrap().peer.as_str()).collect();
                assert_eq!((peers, r.seats[1].as_ref().unwrap().pick.char, r.cup.as_str()), (vec!["host", a.as_str()], 6, "the cup"));
                assert!(r.lockstep && r.watchers().len() == 1, "the guest left out watches over the lockstep");
            }
        });
    }

    #[test]
    fn three_peers_see_the_hosts_court_and_start_on_it() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = || async {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            };
            async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
                for _ in 0..1500 {
                    while let Ok(e) = ev.try_recv() {
                        if want(&e) {
                            return e;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out")
            }
            let ((hcx, hev), (acx, aev), (bcx, bev)) = (cx().await, cx().await, cx().await);
            let (hcmd, mut hrx) = amp::unbounded_channel();
            let (acmd, mut arx) = amp::unbounded_channel();
            let (bcmd, mut brx) = amp::unbounded_channel();
            let mut r = room(true);
            r.take("host", &[Pick::disc(0, 0)]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
            let c2 = code.clone();
            tokio::spawn(async move { join(&acx, &code, vec![Pick::disc(1, 0)], &mut arx).await });
            next(&aev, |e| matches!(e, Event::Room(_))).await;
            tokio::spawn(async move { join(&bcx, &c2, vec![Pick::disc(2, 0)], &mut brx).await });
            next(&hev, |e| matches!(e, Event::Room(r) if r.open() == 1)).await;
            // the host alone picks the court: every peer sees it
            hcmd.send(Cmd::Venue(7, 0, 4, 4)).unwrap();
            next(&aev, |e| matches!(e, Event::Room(r) if r.court == 7)).await;
            next(&bev, |e| matches!(e, Event::Room(r) if r.court == 7)).await;
            acmd.send(Cmd::Prepared(true)).unwrap();
            bcmd.send(Cmd::Prepared(true)).unwrap();
            next(&hev, |e| matches!(e, Event::Room(r) if r.ready.len() == 2)).await;
            hcmd.send(Cmd::Start).unwrap();
            let mut first = Vec::new();
            for ev in [&hev, &aev, &bev] {
                let Event::Start(r, _) = next(ev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
                assert_eq!(r.court, 7);
                first.push(r.first_server);
            }
            // F32b: the guests open with the host's first server
            assert!(first.iter().all(|&f| f == first[0]), "{first:?}");
        });
    }

    /// M20: chat through the host in the lobby and in the match: everyone else hears a line with the sender's lobby
    /// name (a guest can't say it's someone else), cleaned, and a burst past the limit is dropped.
    #[test]
    fn chat_in_the_lobby_and_the_match() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = |name: &str| {
                let name = name.to_string();
                let bootstrap = testnet.bootstrap.clone();
                async move {
                    let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                    let (tx, rx) = mpsc::channel();
                    (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name, courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
                }
            };
            async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
                for _ in 0..1500 {
                    while let Ok(e) = ev.try_recv() {
                        if want(&e) {
                            return e;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out")
            }
            /// The chat lines heard within `ms` (name, text).
            async fn heard(ev: &mpsc::Receiver<Event>, ms: u64) -> Vec<(String, String)> {
                tokio::time::sleep(Duration::from_millis(ms)).await;
                // two senders' lines can cross on the way: order doesn't matter here
                let mut v: Vec<_> = ev.try_iter().filter_map(|e| if let Event::Chat { name, text, .. } = e { Some((name, text)) } else { None }).collect();
                v.sort();
                v
            }
            let ((hcx, hev), (acx, aev), (bcx, bev)) = (cx("Host").await, cx("Ann").await, cx("Bob").await);
            let (hcmd, mut hrx) = amp::unbounded_channel();
            let (acmd, mut arx) = amp::unbounded_channel();
            let (bcmd, mut brx) = amp::unbounded_channel();
            let mut r = room(true);
            r.take("host", &[Pick::disc(0, 0)]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
            let c2 = code.clone();
            tokio::spawn(async move { join(&acx, &code, vec![Pick::disc(1, 0)], &mut arx).await });
            next(&aev, |e| matches!(e, Event::Room(_))).await;
            tokio::spawn(async move { join(&bcx, &c2, vec![Pick::disc(2, 0)], &mut brx).await });
            next(&hev, |e| matches!(e, Event::Room(r) if r.open() == 1)).await;
            next(&bev, |e| matches!(e, Event::Room(_))).await;
            // the lobby: a guest's line (claiming to be the host, with a bell and a newline) and the host's
            acmd.send(Cmd::Send(Msg::Chat { from: "host".into(), name: "Host".into(), text: "hi\u{7} all\n".into() })).unwrap();
            hcmd.send(Cmd::Chat("welcome".into())).unwrap();
            let ann = ("Ann".to_string(), "hi all".to_string());
            let host = ("Host".to_string(), "welcome".to_string());
            assert_eq!(heard(&bev, 1500).await, [ann.clone(), host.clone()]);
            assert_eq!(heard(&hev, 0).await, std::slice::from_ref(&ann));
            assert_eq!(heard(&aev, 0).await, std::slice::from_ref(&host));
            // a burst: only the first few get through
            for i in 0..8 {
                bcmd.send(Cmd::Chat(format!("spam {i}"))).unwrap();
            }
            assert_eq!(heard(&aev, 1500).await.len(), crate::chat::BURST);
            // the match
            acmd.send(Cmd::Prepared(true)).unwrap();
            bcmd.send(Cmd::Prepared(true)).unwrap();
            next(&hev, |e| matches!(e, Event::Room(r) if r.ready.len() == 2)).await;
            hcmd.send(Cmd::Start).unwrap();
            for ev in [&hev, &aev, &bev] {
                next(ev, |e| matches!(e, Event::Start(..))).await;
            }
            acmd.send(Cmd::Chat("good luck".into())).unwrap();
            hcmd.send(Cmd::Chat("you too".into())).unwrap();
            let (ann, host) = (("Ann".to_string(), "good luck".to_string()), ("Host".to_string(), "you too".to_string()));
            assert_eq!(heard(&bev, 1500).await, [ann.clone(), host.clone()]);
            assert_eq!(heard(&hev, 0).await, [ann]);
            assert_eq!(heard(&aev, 0).await, [host]);
        });
    }

    /// B460: lobby emotes through the host: everyone else sees a seat's emote; a guest can't emote for a seat it
    /// doesn't hold, a flick past 3 is dropped, and a second within `EMOTE_GAP` of the seat's last is too.
    #[test]
    fn emotes_in_the_lobby() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = |name: &str| {
                let name = name.to_string();
                let bootstrap = testnet.bootstrap.clone();
                async move {
                    let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                    let (tx, rx) = mpsc::channel();
                    (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name, courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
                }
            };
            async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
                for _ in 0..1500 {
                    while let Ok(e) = ev.try_recv() {
                        if want(&e) {
                            return e;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out")
            }
            /// The emotes heard within `ms` (seat, flick).
            async fn seen(ev: &mpsc::Receiver<Event>, ms: u64) -> Vec<(u8, u8)> {
                tokio::time::sleep(Duration::from_millis(ms)).await;
                ev.try_iter().filter_map(|e| if let Event::Emote { seat, dir } = e { Some((seat, dir)) } else { None }).collect()
            }
            let ((hcx, hev), (acx, aev), (bcx, bev)) = (cx("Host").await, cx("Ann").await, cx("Bob").await);
            let (hcmd, mut hrx) = amp::unbounded_channel();
            let (acmd, mut arx) = amp::unbounded_channel();
            let (_bcmd, mut brx) = amp::unbounded_channel();
            let mut r = room(true);
            r.take("host", &[Pick::disc(0, 0)]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
            let c2 = code.clone();
            tokio::spawn(async move { join(&acx, &code, vec![Pick::disc(1, 0)], &mut arx).await });
            next(&aev, |e| matches!(e, Event::Room(_))).await;
            tokio::spawn(async move { join(&bcx, &c2, vec![Pick::disc(2, 0)], &mut brx).await });
            let Event::Room(r) = next(&hev, |e| matches!(e, Event::Room(r) if r.open() == 1)).await else { unreachable!() };
            next(&bev, |e| matches!(e, Event::Room(_))).await;
            let seat = |name: &str| r.seats.iter().position(|s| s.as_ref().is_some_and(|s| r.names.get(&s.peer).map(String::as_str) == Some(name))).unwrap() as u8;
            let (ann, host) = (seat("Ann"), seat("Host"));
            // Ann's own seat; her forged one for the host's seat, a flick out of range, the same seat again at once
            acmd.send(Cmd::Emote(ann, 2)).unwrap();
            acmd.send(Cmd::Send(Msg::Emote { seat: host, dir: 0 })).unwrap();
            acmd.send(Cmd::Emote(ann, 7)).unwrap();
            acmd.send(Cmd::Emote(ann, 1)).unwrap();
            hcmd.send(Cmd::Emote(host, 3)).unwrap();
            let mut b = seen(&bev, 1500).await;
            b.sort();
            let mut want = vec![(ann, 2), (host, 3)];
            want.sort();
            assert_eq!(b, want);
            assert_eq!(seen(&hev, 0).await, [(ann, 2)]);
            assert_eq!(seen(&aev, 0).await, [(host, 3)]);
            // past the gap the seat's next one goes through
            acmd.send(Cmd::Emote(ann, 1)).unwrap();
            assert_eq!(seen(&bev, 1500).await, [(ann, 1)]);
        });
    }

    /// M95: each peer's platform and input reach everyone from its Hello, and a switch mid-lobby follows.
    #[test]
    fn devices_in_the_lobby() {
        use crate::device::{Device, Input, Platform};
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(3).await.unwrap();
            let cx = |name: &str, d: Device| {
                let name = name.to_string();
                let bootstrap = testnet.bootstrap.clone();
                async move {
                    let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                    let (tx, rx) = mpsc::channel();
                    let device = std::sync::Arc::new(std::sync::Mutex::new(d));
                    (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name, courts: Vec::new(), device, seat: None, relays: false }, rx)
                }
            };
            async fn room_where(ev: &mpsc::Receiver<Event>, want: impl Fn(&Room) -> bool) -> Room {
                for _ in 0..1500 {
                    while let Ok(e) = ev.try_recv() {
                        if let Event::Room(r) = e
                            && want(&r)
                        {
                            return r;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out")
            }
            let desk = Device { platform: Platform::Desktop, input: Input::Controller };
            let phone = Device { platform: Platform::Android, input: Input::Touch };
            let ((hcx, hev), (gcx, gev)) = (cx("Host", desk).await, cx("Phone", phone).await);
            let (hcmd, mut hrx) = amp::unbounded_channel();
            let (gcmd, mut grx) = amp::unbounded_channel();
            let mut r = room(false);
            r.take("host", &[Pick::disc(0, 0)]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            let code = loop {
                match hev.try_recv() {
                    Ok(Event::Code(c)) => break c,
                    Ok(_) => {}
                    Err(_) => tokio::time::sleep(Duration::from_millis(20)).await,
                }
            };
            tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
            let r = room_where(&gev, |r| r.devices.len() == 2).await;
            let guest = r.names.iter().find(|(_, n)| *n == "Phone").map(|(p, _)| p.clone()).unwrap();
            assert_eq!((r.devices.get("host"), r.devices.get(&guest)), (Some(&desk), Some(&phone)));
            // the phone's player picks up a pad, the host's puts theirs down for the keyboard
            let pad = Device { input: Input::Controller, ..phone };
            gcmd.send(Cmd::Device(pad)).unwrap();
            room_where(&hev, |r| r.devices.get(&guest) == Some(&pad)).await;
            let keys = Device { input: Input::Keyboard, ..desk };
            hcmd.send(Cmd::Device(keys)).unwrap();
            let r = room_where(&gev, |r| r.devices.get("host") == Some(&keys)).await;
            assert_eq!(r.devices.get(&guest), Some(&pad));
        });
    }

    #[test]
    fn short_code_parts() {
        let t = "endpointabc".repeat(60);
        assert_eq!(txt_of(&dns_txt(&t)).as_deref(), Some(t.as_str()));
        assert_eq!(code_in(" k7qx "), Some("K7QX".into()));
        assert_eq!(code_in(&link("K7QX")), Some("K7QX".into()));
        assert_eq!(code_in("https://fizl0.github.io/opentennis/?code=k7qx&x=1"), Some("K7QX".into()));
        assert_eq!(code_in("https://opentennis.dev/?code=k7qx&x=1"), Some("K7QX".into()));
        assert_eq!(code_in("K0QX"), None, "0 isn't a symbol");
        assert_eq!(code_in("K7QXY"), None);
        let c = new_short();
        assert!(is_short(&c), "{c}");
        assert_ne!(code_key("AAAA").public(), code_key("AAAB").public());
        assert!(fresh(unix_micros() - 140_000_000) && !fresh(unix_micros() - 160_000_000));
    }

    /// F74: once a lobby's code went out, every lobby this game session hosts shows it first and writes over its own
    /// record rather than rolling past it as taken.
    #[test]
    fn one_short_code_per_session() {
        let kept = SESSION_CODE.lock().unwrap().take();
        let c = session_code();
        assert!(is_short(&c) && session_code_is(&c) && !session_wrote("ticket1"), "made once, nothing written yet");
        assert_eq!(session_code(), c, "the same code each time it's asked for");
        keep_session_code("K7QX", "ticket1");
        keep_session_code("K7QX", "ticket2");
        assert_eq!((session_code(), session_code_is("K7QX"), session_code_is("K7QY")), ("K7QX".into(), true, false));
        assert!(session_wrote("ticket1") && session_wrote("ticket2") && !session_wrote("someone else's"));
        *SESSION_CODE.lock().unwrap() = kept;
    }

    /// A local DHT testnet, two lobbies through a short code (~20 s): `tools/check.sh -p hst short_code_on_a_testnet
    /// -- --ignored` after touching the DHT or short codes.
    #[test]
    #[ignore]
    fn short_code_on_a_testnet() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let testnet = n0_mainline::Testnet::new(10).await.unwrap();
            let cx = || async {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            };
            async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
                for _ in 0..1500 {
                    while let Ok(e) = ev.try_recv() {
                        if want(&e) {
                            return e;
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                panic!("timed out")
            }
            let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
            let (hcmd, mut hrx) = amp::unbounded_channel();
            let (gcmd, mut grx) = amp::unbounded_channel();
            let mut r = room(true);
            r.take("host", &[Pick::disc(3, 0)]);
            tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
            // the host's short code, read off its lobby, typed into the second instance
            let Event::Short(code) = next(&hev, |e| matches!(e, Event::Short(_))).await else { unreachable!() };
            assert!(is_short(&code), "no short code: {code:?}");
            // a code no lobby has
            let (_, mut nrx) = amp::unbounded_channel();
            let other = if code == "2222" { "3333" } else { "2222" };
            assert!(connect(&gcx, other, &mut nrx).await.is_none());
            assert!(matches!(next(&gev, |e| matches!(e, Event::Failed(_))).await, Event::Failed(f) if f.contains(other)));
            let joining = format!("Joining {code}...");
            let shown = code.clone();
            tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
            // B268: the status names the dialled code, not the host's endpoint ID
            next(&gev, |e| matches!(e, Event::Status(s) if *s == joining)).await;
            // doubles with two seats open: the guest's ready starts it, the computer takes the open seats
            let Event::Room(seen) = next(&hev, |e| matches!(e, Event::Room(r) if r.open() == 2)).await else { unreachable!() };
            let guest = seen.seats[1].as_ref().unwrap().peer.clone();
            // B114: seated, the guest's status moves on from "Joining..."
            next(&gev, |e| matches!(e, Event::Status(s) if s.starts_with("Joined"))).await;
            assert_eq!(seen.names.get(&guest).map(String::as_str), Some("g"), "the guest's name from its Hello");
            // B195: the guest's seat held while it picks; its picks and the host's court change reach everyone
            assert!(seen.picking.contains(&guest));
            gcmd.send(Cmd::Picks(vec![Pick::disc(5, 1)])).unwrap();
            hcmd.send(Cmd::Venue(2, 1, 4, 3)).unwrap();
            let Event::Room(seen) = next(&gev, |e| matches!(e, Event::Room(r) if r.court == 2 && r.picking.is_empty())).await else { unreachable!() };
            assert_eq!((seen.seats[1].as_ref().unwrap().pick.char, seen.seats[1].as_ref().unwrap().pick.costume, seen.umpire), (5, 1, 3));
            // B322: the guest's lobby has the host's short code to pass on
            assert_eq!(seen.short, shown);
            // B215: everyone ready; B292: two seats still open, so no countdown until the host's Start
            gcmd.send(Cmd::Prepared(true)).unwrap();
            next(&hev, |e| matches!(e, Event::Room(r) if r.ready.contains(&guest))).await;
            tokio::time::sleep(Duration::from_millis(1200)).await;
            assert!(gev.try_iter().all(|e| !matches!(e, Event::Start(..)) && !matches!(e, Event::Room(r) if r.count > 0)), "counted down with open seats");
            hcmd.send(Cmd::Start).unwrap();
            let Event::Start(r, me) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
            assert_eq!(me, guest);
            assert_eq!(r.open(), 0);
            let cpus: Vec<usize> = r.seats.iter().flatten().filter(|s| !s.human()).map(|s| s.pick.char).collect();
            // the open seats to the computer: disc characters nobody picked, drawn at random (`start_bots_are_random`)
            let picked: Vec<usize> = r.seats.iter().flatten().filter(|s| s.human()).map(|s| s.pick.char).collect();
            assert!(cpus.len() == 2 && cpus[0] != cpus[1] && cpus.iter().all(|c| *c < 14 && !picked.contains(c)), "{cpus:?} beside {picked:?}");
            assert_eq!((r.court, r.seats[1].as_ref().unwrap().pick.char), (2, 5), "the match has the lobby's last picks");
            assert!(matches!(next(&hev, |e| matches!(e, Event::Start(..))).await, Event::Start(_, h) if h == "host"));
            // B196: back to the lobby together (the computer's seats open again), ready again, and a new start
            let mut back = r.clone();
            back.back_to_lobby(&[]);
            hcmd.send(Cmd::Send(Msg::Lobby(back))).unwrap();
            let Event::Match(_, Msg::Lobby(l)) = next(&gev, |e| matches!(e, Event::Match(_, Msg::Lobby(_)))).await else { unreachable!() };
            assert_eq!(l.open(), 2);
            gcmd.send(Cmd::Prepared(true)).unwrap();
            hcmd.send(Cmd::Start).unwrap();
            let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
            assert_eq!(r.open(), 0);
        });
    }
}
