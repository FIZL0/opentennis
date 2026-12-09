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
pub mod account;
/// F114: the account's cloud save.
pub mod cloud_save;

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
    /// K23: the player's handicap grades and assist (`--handicap`'s word). The host's alone ([`Cmd::Grades`]), kept on
    /// the seat as `handicap` is; a set one stands in for `handicap` in the match.
    #[serde(default, skip_serializing_if = "crate::grades::Handicap::is_none")]
    pub grades: crate::grades::Handicap,
}

fn is_zero(h: &u8) -> bool {
    *h == 0
}

impl Pick {
    pub fn disc(char: usize, costume: usize) -> Pick {
        Pick { char, costume, r#mod: None, random: false, swap: false, handicap: 0, grades: Default::default() }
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
    /// B916: guests away from the lobby they kept open (on other menus, or playing a local match): the host's Start
    /// waits for them.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub stepped_away: std::collections::BTreeSet<String>,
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
    /// B918: opened by Quickplay (none was found to join): while only its host's players are in, it keeps looking
    /// for another such lobby to merge with ([`Listing::lone`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub quick: bool,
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
    /// F107: the host's Instant Replays (`replay_choice::Replays::byte`; 0: On, the game's own).
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub replays: u8,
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
    /// B932: the offer as the lobby shows it: each saved seat on the character it played (a Random pick's draw,
    /// not the ? card), so the seats open filled with the save's players.
    pub fn drawn(mut self) -> Self {
        for s in self.saved.seats.iter_mut().flatten() {
            s.pick.random = false;
        }
        self
    }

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

    /// M197: the saved match's seats whose player isn't back in them yet (seat, the saved peer). B932: a seat the
    /// host gave to someone else or to the computer meanwhile waits for nobody.
    pub fn waiting(&self) -> Vec<(usize, String)> {
        let Some(r) = self.resume.as_ref() else { return Vec::new() };
        let seated = |p: &str| self.seats.iter().flatten().any(|s| s.peer == p);
        r.people().filter(|(i, s)| self.seats.get(*i).is_some_and(Option::is_none) && !seated(&s.peer)).map(|(i, s)| (i, s.peer.clone())).collect()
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
            // B932: the host's own players not in it give their seats up (its pad may take a saved one back, `repick`)
            let theirs = |p: &str| p == "host" || saved.seats.iter().flatten().any(|s| s.peer == p);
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

    /// B932: resuming, `peer` with no seat (only the host's pad, pressing ✕ on a saved seat nobody is back in: a
    /// guest comes back by its player id, `returning`) takes the first seat the save keeps open, else the first open
    /// one (`rejoin_seat`), on that seat's saved pick (else `pick`); false: none
    /// open.
    fn rejoin_saved(&mut self, peer: &str, pick: &Pick) -> bool {
        let Some(i) = self.rejoin_seat() else { return false };
        let saved = self.resume.as_ref().and_then(|r| r.saved.seats.get(i).cloned().flatten()).map(|s| s.pick);
        self.seats[i] = Some(Seat { peer: peer.into(), pick: saved.unwrap_or_else(|| Pick { handicap: 0, grades: Default::default(), ..pick.clone() }) });
        self.picking.remove(peer);
        self.ready.remove(peer);
        self.ver += 1;
        true
    }

    /// B932: the seat a seatless host's pad takes while resuming (`rejoin_saved`).
    pub fn rejoin_seat(&self) -> Option<usize> {
        self.kept().into_iter().chain(self.seats.iter().position(Option::is_none)).next()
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

    /// B918: opened by Quickplay, public, and nobody in but its host's players (no guest, no computer seat).
    pub fn lone(&self) -> bool {
        self.quick && !self.private && self.seats.iter().flatten().all(|s| s.peer == "host")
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
        let (handicap, grades) = self.seats[i].as_ref().map_or((0, Default::default()), |s| (s.pick.handicap, s.pick.grades));
        self.seats[i] = pick.map(|pick| Seat { peer: CPU.into(), pick: Pick { handicap, grades, ..pick } });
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

    /// K23: the host's handicap grades and assist for the player in seat `i`; false (no change) for an open seat or
    /// the ones it has.
    fn set_grades(&mut self, i: usize, h: crate::grades::Handicap) -> bool {
        match self.seats.get_mut(i).and_then(Option::as_mut) {
            Some(s) if s.pick.grades != h => {
                s.pick.grades = h;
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
            self.seats[free.next().unwrap()] = Some(Seat { peer: peer.into(), pick: Pick { handicap: 0, grades: Default::default(), ..pick.clone() } });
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
        if held == 0 && picks.len() == 1 && self.resuming() && peer == "host" {
            return self.rejoin_saved(peer, &picks[0]);
        }
        if held > 0 && picks.len() == held + 1 && !self.team_full(1) && let Some(i) = self.seats.iter().position(Option::is_none) {
            self.seats[i] = Some(Seat { peer: peer.into(), pick: Pick { handicap: 0, grades: Default::default(), ..picks[0].clone() } });
        }
        let mut held: Vec<&mut Seat> = self.seats.iter_mut().flatten().filter(|s| s.peer == peer).collect();
        if held.len() != picks.len() || picks.is_empty() {
            return false;
        }
        for (s, p) in held.iter_mut().zip(picks) {
            // B40g3: the seat's handicap is the host's, whatever the peer picks
            s.pick = Pick { handicap: s.pick.handicap, grades: s.pick.grades, ..p.clone() };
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
                s.pick = Pick { random: s.pick.random, swap: s.pick.swap, handicap: s.pick.handicap, grades: s.pick.grades, ..Pick::disc(w.donor, 0) };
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
        self.stepped_away.remove(peer);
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
    /// B918: a lone Quickplay lobby ([`Room::lone`]): one of two such lobbies of a mode leaves its own and joins the
    /// other (`merge_target`).
    #[serde(default, rename = "q", skip_serializing_if = "std::ops::Not::not")]
    pub lone: bool,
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
        Listing { id: id.to_string(), name: room.name.clone(), doubles: room.doubles, court: room.court, taken, seats, time: crate::unix_secs(), code: String::new(), build: our_build().into(), rules: room.rules.clone(), faces, mods, sets: u8::try_from(room.sets).unwrap_or(u8::MAX), games: u8::try_from(room.games.max(0)).unwrap_or(u8::MAX), lone: room.lone() }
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

    /// B918: the lobby this lone Quickplay host (`me`, its endpoint ID; lobby `room`) leaves its own for, from
    /// `list`: another lone Quickplay lobby of its mode, with a higher endpoint ID, that its players fit in (then the
    /// other's fit here too: same mode, same seats). Never one in `passed` (a join that failed). Both hosts work it
    /// out alike, so only the lower ID leaves.
    pub fn merge_target(list: &[Listing], me: &str, room: &Room, passed: &[String]) -> Option<Listing> {
        let mine = room.seats.len() - room.open();
        quick_pick(list, room.doubles, mine).into_iter().find(|l| l.lone && me < l.id.as_str() && !passed.contains(&l.id))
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
    /// peer's state hash before a tick, a pause opened or closed (F108: with the seat that opened it, in a match of
    /// more than one person), a peer ending the match (why).
    Pads { tick: u32, seats: Vec<(u8, [u8; 6])> },
    /// The court intro's ticks before the match (B42e), as `Pads` (a seat's ✕ skips it for everyone).
    Intro { tick: u32, seats: Vec<(u8, [u8; 6])> },
    Hash { tick: u32, hash: u64 },
    Pause(bool, Option<u8>),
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
    /// B916: a guest left the lobby it kept open for other menus (true) or came back to it (`Room::stepped_away`).
    /// B919: the host's own goes only to its network loop, as a `Cmd`.
    SteppedAway(bool),
    /// B912: mod `h`'s looks can't come over this connection (no direct path in time; a relay crawls at ~0.12 MB/s):
    /// its owner says so instead of streaming, and the host passes it on to whoever waited for it. B920: `theirs`: the
    /// slow link is the owner's to the host, not the receiver's own.
    NoPack { looks: u64, theirs: bool },
    /// B1020: mod `h`'s looks aren't wanted any more by the sender (a guest to the host; the host to the mod's owner once
    /// nobody waits for them): a stream of them under way, or a wait for a direct path to send them, stops.
    Unwant(u64),
}

impl Msg {
    /// A match message (relayed to every peer).
    fn in_match(&self) -> bool {
        matches!(
            self,
            Msg::Pads { .. } | Msg::Intro { .. } | Msg::Hash { .. } | Msg::Pause(..) | Msg::Bye(_) | Msg::State { .. } | Msg::Resynced(_) | Msg::Alive(_) | Msg::Away { .. } | Msg::Choose(_) | Msg::Restart { .. } | Msg::Lobby(_) | Msg::Loaded(_) | Msg::Hidden(_) | Msg::Diverged { .. }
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
    /// K23: the host's handicap grades and assist for the player in a seat, a person's or the computer's.
    Grades(usize, crate::grades::Handicap),
    /// B213: the host's lobby private (unlisted) or public.
    Private(bool),
    /// The host's lobby vanilla (no mods) or not.
    Vanilla(bool),
    /// The host's shot markers off (true) or on, for everyone.
    NoMarks(bool),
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
    /// B916: a guest's lobby kept open while it's on other menus (true), or back on it (`Msg::SteppedAway`). B919: the
    /// host's too: it marks itself away in its own room (as "host"), so its guests' ready doesn't start the match.
    SteppedAway(bool),
    /// B1020: in the lobby, mod `h`'s looks (`Want`) not wanted any more: the download from its owner, or through the
    /// host, stops (`Net::unwant` stops a mod store fetch too).
    Unwant(u64),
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
    /// B918: this machine's lone Quickplay lobby closed to join another one found meanwhile (`Listing::merge_target`):
    /// a guest's join follows (its `Room`, or a `Failed` and the lobby open again with `Hosting`).
    Merging,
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
    /// B460: another peer's player in a seat emoted in the lobby (`Msg::Emote`). `Net::poll` keeps these for
    /// `Net::emotes`.
    Emote { seat: u8, dir: u8 },
    /// B912: mod `h`'s looks (`Cmd::Want`) won't come: neither the mod store nor a direct path to its owner had them.
    /// B920: `theirs`: the relayed link is the owner's to the host, not this machine's own.
    NoPack { looks: u64, theirs: bool },
    /// B920: the mod store couldn't be reached for mod `h`'s looks (no answer, a failed download), so its owner is
    /// asked instead: a later `NoPack` isn't because the store lacks it.
    StoreDown(u64),
}

/// The network thread's handle (a Bevy resource in the menu).
#[derive(bevy::prelude::Resource)]
pub struct Net {
    cmd: amp::UnboundedSender<Cmd>,
    events: std::sync::Mutex<mpsc::Receiver<Event>>,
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
    /// B1020: the mod store fetches under way (`want`), by looks: each one's stop flag, for `unwant`.
    fetches: Fetches,
}

/// B1020: `Net::fetches`.
type Fetches = std::sync::Arc<std::sync::Mutex<std::collections::HashMap<u64, std::sync::Arc<std::sync::atomic::AtomicBool>>>>;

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
        Net { cmd, events: events.into(), emotes: Default::default(), in_room: Default::default(), away: Default::default(), device, ev: store, store: true, fetches: Default::default() }
    }

    /// A `Net` with no network behind it: what it's told to send comes out of the receiver (tests).
    #[cfg(any(test, feature = "testing"))]
    pub fn wired() -> (Net, amp::UnboundedReceiver<Cmd>) {
        let (cmd, rx) = amp::unbounded_channel();
        let (ev, events) = mpsc::channel();
        (Net { cmd, events: events.into(), emotes: Default::default(), in_room: Default::default(), away: Default::default(), device: Default::default(), ev, store: false, fetches: Default::default() }, rx)
    }

    /// This test `Net` in a lobby (`in_room`), as a `Room` or `Hosting` event would put it.
    #[cfg(any(test, feature = "testing"))]
    pub fn enter_room(&self) {
        self.in_room.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// This test `Net` hears `e` as if from the network (`poll` returns it next).
    #[cfg(any(test, feature = "testing"))]
    pub fn hear(&self, e: Event) {
        let _ = self.ev.send(e);
    }

    /// B908: this machine's lobby kept open while the player is on other menus (true), or its screens up again: the
    /// lobby's emotes (and whatever else follows [`Net::in_room`]) is off meanwhile.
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
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.fetches.lock().unwrap().insert(h, stop.clone());
        let (fetches, mine) = (self.fetches.clone(), stop.clone());
        // this fetch's own flag only (the looks wanted again since start a new fetch)
        let done = move || {
            let mut f = fetches.lock().unwrap();
            if f.get(&h).is_some_and(|s| std::sync::Arc::ptr_eq(s, &mine)) {
                f.remove(&h);
            }
        };
        crate::modstore::fetch_looks_until(id.into(), h, cache.join(format!(".store-{h:016x}")), stop, tell, move |got| match (done(), got) {
            ((), Ok(b)) => drop(ev.send(Event::Pack(h, b))),
            ((), Err(e)) => {
                bevy::log::info!("online mod {name}: from its owner ({})", e.why);
                if e.store_down {
                    drop(ev.send(Event::StoreDown(h)));
                }
                drop(cmd.send(Cmd::Want(h)));
            }
        });
    }

    /// B1020: mod `h`'s looks not wanted any more (`want` asked for them): a mod store fetch of them stops, and
    /// `Cmd::Unwant` stops the download from its owner or through the host.
    pub fn unwant(&self, h: u64) {
        if let Some(stop) = self.fetches.lock().unwrap().remove(&h) {
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.send(Cmd::Unwant(h));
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

mod thread;
pub use thread::*;

// ---------------------------------------------------------------- terminal

#[cfg(not(target_arch = "wasm32"))]
/// `hst net host [doubles] [players] [--bots] | find | quick [doubles] [players] | join <code> [players]`, with `online.txt`'s
/// relay (or `--relay n0|off|<url>`): the lobby flow without menus, for testing across machines. Prints the events.
/// With `play`, returns once everyone's in: the lobby, the room and this machine's peer name, for the match.
pub fn cli(mut a: Vec<String>, play: bool) -> Option<(Net, Room, String)> {
    // B909: `HST_NET_LOG=1`: the network thread's own log lines (its stages' timings) on stderr too
    if std::env::var_os("HST_NET_LOG").is_some() {
        let _ = bevy::log::tracing_subscriber::fmt().with_env_filter(bevy::log::tracing_subscriber::EnvFilter::new("hst_base=info")).with_writer(std::io::stderr).try_init();
    }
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
    // B909: `--warm N`: the network up and searching (as the Clubhouse's lobby count does) N s before the command,
    // as when the main menu has been up a while before the player presses Online
    let mut warm = 0.0;
    if let Some(i) = a.iter().position(|x| x == "--warm") {
        warm = a.get(i + 1).and_then(|g| g.parse().ok()).unwrap_or(warm);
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
            eprintln!("usage: hst net host|find|quick [doubles] [players] | join <code> [players]  [--relay n0|off|<url>] [--games N] [--bots] [--warm SECS] [--play [disc] [flags]]");
            return None;
        }
    };
    // Find answers once per lookup (B267)
    let mut finds = if matches!(cmd, Cmd::Find) { FINDS } else { 0 };
    let mut board_by: Option<std::time::Instant> = None;
    let host = matches!(cmd, Cmd::Host(_) | Cmd::Quick(_));
    if warm > 0.0 {
        net.send(Cmd::Find);
        let t = std::time::Instant::now();
        while t.elapsed().as_secs_f32() < warm {
            for e in net.poll() {
                println!("{:6.2}s (warm) {e:?}", t.elapsed().as_secs_f32() - warm);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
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

/// B917: the first fresh record among a lookup's answers as they come in, else (all in) the newest one.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
async fn first_fresh(answers: impl n0_future::Stream<Item = (String, i64)>) -> Option<(String, i64)> {
    let mut answers = std::pin::pin!(answers);
    let mut newest: Option<(String, i64)> = None;
    while let Some((t, seq)) = answers.next().await {
        if fresh(seq) {
            return Some((t, seq));
        }
        if newest.as_ref().is_none_or(|n| seq > n.1) {
            newest = Some((t, seq));
        }
    }
    newest
}

/// B917: a short code's record for joining it: the first fresh answer from the DHT's nodes or from the code server,
/// whichever comes first, not the DHT's whole most-recent query (3-20 s on the real DHT). With no fresh one, the
/// newer of the two once both are in (an error only if neither could be read).
#[cfg(not(target_arch = "wasm32"))]
async fn lookup_code(dht: &Dht, code: &str) -> Result<Option<(String, i64)>, String> {
    let on_dht = async {
        let items = dht.get_mutable(code_key(code).public().as_bytes(), None, None).await.map_err(|e| format!("the DHT: {e}"))?;
        Ok(first_fresh(items.filter_map(|i| Some((txt_of(i.value())?, i.seq())))).await)
    };
    // the tests' codes live on a local testnet only
    let on_server = async { if cfg!(test) { Ok(None) } else { relay_get(code).await } };
    let (mut on_dht, mut on_server) = (std::pin::pin!(on_dht), std::pin::pin!(on_server));
    let (mut d, mut s): (Option<Result<Option<(String, i64)>, String>>, Option<Result<Option<(String, i64)>, String>>) = (None, None);
    let is_fresh = |r: &Result<Option<(String, i64)>, String>| matches!(r, Ok(Some((_, seq))) if fresh(*seq));
    // the DHT's answer in with nothing fresh: the code server gets `SERVER_GRACE` more (refused, it would ask again
    // till the caller's timeout and the DHT's answer would be lost)
    let grace = std::pin::pin!(tokio::time::sleep(Duration::MAX));
    let mut grace = grace;
    while d.is_none() || s.is_none() {
        tokio::select! {
            r = &mut on_dht, if d.is_none() => {
                if is_fresh(&r) {
                    return r;
                }
                d = Some(r);
                grace.as_mut().reset(tokio::time::Instant::now() + SERVER_GRACE);
            }
            _ = grace.as_mut(), if d.is_some() => s = Some(Err("the code server didn't answer".into())),
            r = &mut on_server, if s.is_none() => {
                if is_fresh(&r) {
                    return r;
                }
                s = Some(r);
            }
        }
    }
    match (d.unwrap(), s.unwrap()) {
        (Ok(Some(a)), Ok(Some(b))) => Ok(Some(if b.1 > a.1 { b } else { a })),
        (Ok(Some(a)), _) | (_, Ok(Some(a))) => Ok(Some(a)),
        (Ok(None), _) | (_, Ok(None)) => Ok(None),
        (Err(e), Err(_)) => Err(e),
    }
}

/// B917: how long a code's lookup still waits for the code server once the DHT has answered with nothing fresh.
#[cfg(not(target_arch = "wasm32"))]
const SERVER_GRACE: Duration = Duration::from_secs(3);

#[cfg(target_arch = "wasm32")]
async fn lookup_code(dht: &Dht, code: &str) -> Result<Option<(String, i64)>, String> {
    lookup(dht, code).await
}

/// B917: a short code's [`lookup_code`], `secs` at most (as [`lookup_for`]).
async fn code_lookup_for(dht: &Dht, code: &str, secs: u64) -> Result<Option<(String, i64)>, String> {
    let r = n0_future::time::timeout(Duration::from_secs(secs), lookup_code(dht, code)).await;
    let where_ = if cfg!(target_arch = "wasm32") { "the code server (relay.pkarr.org)" } else { "the DHT" };
    r.unwrap_or_else(|_| Err(format!("{where_} didn't answer in {secs} s")))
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
    relay_get_at(&code_key(code).public()).await
}

/// F113: the record under public key `key` on the pkarr relay (an account's own records; [`relay_get`]'s lookup).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
async fn relay_get_at(key: &iroh::PublicKey) -> Result<Option<(String, i64)>, String> {
    #[cfg(not(target_arch = "wasm32"))]
    let _ = rustls::crypto::ring::default_provider().install_default();
    // B467: the relay lets one address make 10 requests at once, then about one a second (429, Retry-After: 1); two
    // phones on one Wi-Fi (a host's slot reads and puts, a guest's Find) share that, so a refusal waits and asks again
    // (the callers' timeouts end it sooner). In the browser a refusal is a failed fetch (`relay_trouble`): those too.
    let path = format!("{}?t={}", key.to_z32(), unix_micros());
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
        let url = format!("{PKARR}/{}?t={}", key.to_z32(), unix_micros());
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

/// B951: the network may have changed under the game (the app back in the foreground): the online endpoint looks
/// again (its sockets, net report and relay connection) instead of failing on what the OS took away meanwhile.
pub fn network_maybe_changed() {
    thread::wake::POKE.notify_one();
}

/// B951 tests: the hosts (by endpoint) whose code servers (ours and the pkarr relay) are unreachable in [`relay_put`].
#[cfg(test)]
static CODE_SERVER_DOWN: std::sync::Mutex<Vec<EndpointId>> = std::sync::Mutex::new(Vec::new());

/// Puts the code's record on the pkarr relay (which also puts it on the DHT); Err: why it didn't take it.
async fn relay_put(code: &str, ticket: &str) -> Result<(), String> {
    #[cfg(test)]
    if ticket.parse::<EndpointTicket>().is_ok_and(|t| CODE_SERVER_DOWN.lock().unwrap().contains(&EndpointAddr::from(t).id)) {
        return Err(relay_trouble(None, "unreachable (test)"));
    }
    relay_put_as(&code_key(code), &format!("lobby code {code}"), ticket).await
}

/// F113: puts `text` on the pkarr relay under `key` (an account's own record; [`relay_put`]'s put), `what` naming it
/// in the log.
async fn relay_put_as(key: &SecretKey, what: &str, text: &str) -> Result<(), String> {
    let ticket = text;
    #[cfg(not(target_arch = "wasm32"))]
    let _ = rustls::crypto::ring::default_provider().install_default();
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
        bevy::log::warn!("{what}: {why}");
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
        let r = code_lookup_for(dht, code, left).await;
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
mod tests;
#[cfg(test)]
mod stepped_away_tests;
#[cfg(test)]
mod host_stepped_away_tests;
#[cfg(test)]
mod code_lookup_tests;
#[cfg(test)]
mod relay_trouble_tests;
#[cfg(test)]
mod unwant_tests;
