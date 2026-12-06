//! The network thread: lobby host/join/find flows, relay and board work (split out of `net.rs`, C48).

use super::*;

pub(super) mod warm;
pub(super) mod merge;
pub(super) mod pack_path;
pub(super) mod wake;

// ---------------------------------------------------------------- the network thread

pub(super) struct Ctx {
    /// None: the browser on the LAN, by WebRTC (`rtc.rs`).
    pub(super) ep: Option<Endpoint>,
    pub(super) dht: Dht,
    /// The lobbies heard on the LAN, kept current by mDNS.
    pub(super) lan: Lan,
    pub(super) ev: mpsc::Sender<Event>,
    /// This player's name (`Cmd::Name`).
    pub(super) name: String,
    /// B450: this machine's installed court mods (`Cmd::Courts`).
    pub(super) courts: Vec<String>,
    /// M95: this machine's platform and input (`Net::device`).
    pub(super) device: Shared,
    /// M126: the seat to rejoin (`Cmd::Seat`).
    pub(super) seat: Option<u8>,
    /// The relays are on (n0 or own): the codes need one, as browsers reach peers only through relays (B175).
    pub(super) relays: bool,
}

pub(super) type Lan = std::sync::Arc<std::sync::Mutex<std::collections::BTreeMap<EndpointId, Listing>>>;

#[cfg(not(target_arch = "wasm32"))]
/// Keep `lan` to the hosts mDNS hears now (a host's record updates when its seats change; gone when it stops); none
/// without mDNS (B536).
pub(super) fn watch_lan(mdns: Option<MdnsAddressLookup>) -> Lan {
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
pub(super) const DHT_REVIVE: Duration = Duration::from_secs(20);

/// The open lobbies on the LAN.
pub(super) fn lan_list(lan: &Lan) -> Vec<Listing> {
    lan.lock().unwrap().values().filter(|l| l.open() > 0).cloned().collect()
}

impl Ctx {
    fn say(&self, e: Event) {
        if let Event::Failed(why) = &e {
            bevy::log::info!("online: {why}");
        }
        // B920: no mod pack streams during a match (`pack_path::playing`)
        match &e {
            Event::Start(..) => pack_path::playing(true),
            Event::Me(_) | Event::Match(_, Msg::Lobby(_)) => pack_path::playing(false),
            _ => {}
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
pub(super) fn with_mdns(ep: &Endpoint, mdns: Result<MdnsAddressLookup, String>) -> Option<MdnsAddressLookup> {
    let added = mdns.and_then(|m| ep.address_lookup().map_err(|e| e.to_string()).map(|l| l.add(m.clone())).map(|_| m));
    added.inspect_err(|e| bevy::log::warn!("mDNS: {e}: no LAN lobbies on this device")).ok()
}

// The browser has no UDP: no DHT and no mDNS, only the relays. A code (ticket) carries the host's relay, so joining by
// code works; Find and Quickplay see lobbies through the slot listings (`find_slots`), not the DHT board.
#[cfg(target_arch = "wasm32")]
#[derive(Clone)]
pub(super) struct Dht;

#[cfg(target_arch = "wasm32")]
impl Dht {
    fn client() -> Result<Dht, String> {
        Ok(Dht)
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn watch_lan(_: ()) -> Lan {
    Lan::default()
}

#[cfg(target_arch = "wasm32")]
pub(super) async fn announce(_: &Ctx, _: u16, _: &Room) {}

/// B515: n0's relays without their hostnames' trailing dot (`use1-1.relay.n0.iroh.link.`): iOS Safari's fetch and
/// WebSocket never reach the dotted form, so its latency probes never finished and no home relay was ever picked
#[cfg(target_arch = "wasm32")]
pub(super) fn n0_relays() -> iroh::RelayMap {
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
pub(super) async fn bind(relay: &Relay) -> Result<(Option<Endpoint>, Option<MdnsAddressLookup>), String> {
    endpoint(relay).await.map(|(ep, m)| (Some(ep), m))
}

/// The browser with the relay off: no iroh at all, WebRTC on the LAN (M2k).
#[cfg(target_arch = "wasm32")]
pub(super) async fn bind(relay: &Relay) -> Result<(Option<Endpoint>, ()), String> {
    match relay {
        Relay::Off => Ok((None, ())),
        _ => endpoint(relay).await.map(|(ep, m)| (Some(ep), m)),
    }
}

pub(super) async fn run(cfg: Online, mut cmds: amp::UnboundedReceiver<Cmd>, ev: mpsc::Sender<Event>, device: Shared) {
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
    let dht = match warm::dht_for(&cfg.name) {
        Ok(d) => d,
        Err(e) => {
            refuse_peeks(&mut cmds, &ev, &format!("DHT: {e}"));
            let _ = ev.send(Event::Failed(format!("DHT: {e}")));
            return;
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    let mut dht_since = n0_future::time::Instant::now();
    // B909: the session code looked at now, so a lobby hosted later only puts it out (B907: put out already)
    warm::precheck(&dht, ep.as_ref(), cfg.relay != Relay::Off);
    // B951: back in the foreground, the endpoint looks at the network again; its home relay's state to the log
    if let Some(ep) = &ep {
        wake::watch(ep);
    }
    let lan = if warm::no_lan(&cfg.name) { Lan::default() } else { watch_lan(mdns) };
    let mut cx = Ctx { ep, dht, lan, ev, name: cfg.name.clone(), courts: Vec::new(), device, seat: None, relays: cfg.relay != Relay::Off };
    bevy::log::info!("online in {:?}", t0.elapsed());
    cx.say(Event::Status("Online.".into()));
    // B321: a Host, Join, Quickplay or Find that came in during a Find (dropped for it)
    let mut cut: Option<Cmd> = None;
    // M203: when Find last probed each listed host
    let mut pinged = std::collections::HashMap::new();
    // B907: the lobby list as the menu's searches last found it, and when: Quickplay picks from it at once
    let mut seen: Option<(n0_future::time::Instant, Vec<Listing>)> = None;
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
                // B907: the code put out ahead kept out while the menu looks
                warm::refresh(&cx.dht, cx.ep.as_ref(), cx.relays);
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
                                seen = Some((n0_future::time::Instant::now(), list.clone()));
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
                // B907: the menu's last search, if lately: its lobbies whose host answered its ping tried at once (a
                // listing that lingers after its host left costs a 30 s dial), and with none fitting a lobby
                // opened at once; else a search of its own, cut at `QUICK_WAIT` (a lobby found later is in the
                // menu's next search, for the next Quickplay)
                let mut warm_list = seen.as_ref().filter(|(at, _)| at.elapsed() < WARM_LIST).map(|(_, l)| match cx.ep {
                    Some(_) => warm::up_only(l),
                    // the browser's LAN (no endpoint) pings nobody
                    None => l.clone(),
                });
                let mut f = warm_list.is_none().then(|| Finding::start(&cx));
                let cut_at = n0_future::time::sleep(QUICK_WAIT);
                tokio::pin!(cut_at);
                bevy::log::info!("quickplay: {}", match &warm_list {
                    Some(l) => format!("the menu's last search ({} lobbies)", l.len()),
                    None => "searching".into(),
                });
                // B906: a Leave (the search given up) or a new search (the mode pill switched) cuts the lookup short;
                // the name, courts and seat are taken while it looks
                let (mut name, mut courts, mut seat, mut left) = (None, None, None, false);
                'look: loop {
                    let list = if let Some(l) = warm_list.take() {
                        l
                    } else if let Some(f) = f.as_mut() {
                        tokio::select! {
                        list = f.next(&cx) => match list {
                            Some(list) => {
                                seen = Some((n0_future::time::Instant::now(), list.clone()));
                                list
                            }
                            None => break,
                        },
                        _ = &mut cut_at => break,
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
                        }
                    } else {
                        break;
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
                    // B918: a lone Quickplay lobby merges with another one opened meanwhile
                    cut = merge::quick_host(&cx, room, &mut cmds).await;
                }
            }
            Cmd::Join(code, picks) => {
                join(&cx, &code, picks, &mut cmds).await;
            }
            // F77: one lookup (a code just rolled can be slow to show: Join itself asks again), cut by whatever comes next
            // M204: the name, courts and seat are taken while it waits; a cut one still answers (`PEEK_CUT`)
            Cmd::Peek(code) if is_short(&code) => {
                let key = code.clone();
                let lookup = code_lookup_for(&cx.dht, &key, PEEK_SECS);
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

/// B907: how old the menu's last search can be for Quickplay to pick from it instead of searching (the Clubhouse
/// searches every 30 s while Online is chosen).
pub(super) const WARM_LIST: Duration = Duration::from_secs(45);

/// B907: how long Quickplay's own search (no recent one from the menu) looks before it opens a lobby: the LAN's
/// wait (3 s), so a lobby on this network is still found.
pub(super) const QUICK_WAIT: Duration = Duration::from_secs(3);

/// M203: how long Find's probe of a listed host waits for it to answer, and how long the connection then settles (a
/// direct path found, its round trip measured) before its round trip is read.
pub(super) const PING_WAIT: Duration = Duration::from_secs(6);
pub(super) const PING_SETTLE: Duration = Duration::from_millis(1200);
/// M203: the most hosts one Find's answer probes, and how soon a host is probed again (Find runs again and again
/// under the Clubhouse's lobby count).
pub(super) const PING_MOST: usize = 24;
pub(super) const PING_AGAIN: Duration = Duration::from_secs(90);

/// M203: each lobby in `list` not probed in the last [`PING_AGAIN`] gets a probe in the background: a connection to its host,
/// closed as soon as its round trip is read (the host drops it unseen: it never opens the lobby's stream), the round
/// trip told as [`Event::Pinged`]. A host that can't be reached by its ID (a browser's) stays without one.
pub(super) fn ping_new(cx: &Ctx, list: &[Listing], pinged: &mut std::collections::HashMap<String, n0_future::time::Instant>) {
    let Some(ep) = &cx.ep else { return };
    let now = n0_future::time::Instant::now();
    let due: Vec<&Listing> = list.iter().filter(|l| pinged.get(&l.id).is_none_or(|&t| now.duration_since(t) >= PING_AGAIN)).take(PING_MOST).collect();
    for l in due {
        pinged.insert(l.id.clone(), now);
        let Ok(id) = l.id.parse::<EndpointId>() else { continue };
        let (ep, ev, key) = (ep.clone(), cx.ev.clone(), l.id.clone());
        n0_future::task::spawn(async move {
            if let Some(ms) = ping(&ep, id).await {
                // B907: up, for Quickplay's pick from the menu's last search
                warm::answered(&key);
                let _ = ev.send(Event::Pinged(key, ms));
            }
        });
    }
}

/// M203: the round trip to endpoint `id` in milliseconds, on the path its connection settles on.
pub(super) async fn ping(ep: &Endpoint, id: EndpointId) -> Option<u32> {
    let conn = n0_future::time::timeout(PING_WAIT, ep.connect(id, ALPN)).await.ok()?.ok()?;
    n0_future::time::sleep(PING_SETTLE).await;
    let rtt = conn.paths().iter().find(|p| p.is_selected()).map(|p| p.rtt());
    conn.close(0u32.into(), b"ping");
    rtt.map(|t| u32::try_from(t.as_millis()).unwrap_or(u32::MAX).max(1))
}

/// F77: how long a code's peek waits for the lookup.
pub(super) const PEEK_SECS: u64 = 15;

/// M204: why a peek answers [`Event::PeekFailed`] when another command cut it short (not the network's fault: ask again).
pub const PEEK_CUT: &str = "cut short";

/// M204: the network couldn't start: each code lookup already asked for answers that it failed, and why.
pub(super) fn refuse_peeks(cmds: &mut amp::UnboundedReceiver<Cmd>, ev: &mpsc::Sender<Event>, why: &str) {
    while let Ok(c) = cmds.try_recv() {
        if let Cmd::Peek(code) = c {
            let _ = ev.send(Event::PeekFailed(code, why.into()));
        }
    }
}

/// F77/M204: a code's lookup told: an open lobby under it (its host's ID), none, or (M204) why the lookup failed.
pub(super) fn peeked(code: String, r: Result<Option<(String, i64)>, String>) -> Event {
    match r {
        Ok(Some((t, seq))) if fresh(seq) => Event::Peeked(code, Some(ticket_id(&t).unwrap_or_default())),
        Ok(_) => Event::Peeked(code, None),
        Err(why) => Event::PeekFailed(code, why),
    }
}

/// F77: the endpoint ID a short code's record (a ticket, or a bare ID) dials, as a listing's `id`.
pub(super) fn ticket_id(t: &str) -> Option<String> {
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
pub(super) type Lookup<'a> = std::pin::Pin<Box<dyn Future<Output = (usize, Vec<Listing>, Option<String>)> + 'a>>;

/// B267: Find's lookups all running at once; `next` gives the open lobbies so far as each answers.
pub(super) struct Finding<'a> {
    pub(super) left: n0_future::FuturesUnordered<Lookup<'a>>,
    /// The DHT board's and the slots' answers.
    pub(super) dht: [Vec<Listing>; 2],
    /// B467: why a lookup came back short (the browser's pkarr relay refused or couldn't be reached), the last one.
    pub(super) trouble: Option<String>,
    /// How many lobbies the last answer listed.
    pub(super) last: usize,
    /// B910: which lookups have answered (0 the board, 1 the slots, 2 the LAN's wait).
    pub(super) answered: [bool; 3],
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
    pub(super) async fn next_find(&mut self, cx: &Ctx) -> Option<Vec<Listing>> {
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
    pub(super) fn failed(&self) -> Option<String> {
        (self.decided() && self.last == 0).then(|| self.trouble.clone()).flatten()
    }
}

/// `list` without the lobby listed by endpoint `me` (this machine's), so Find, the Online screen's card and Quickplay
/// never offer it.
pub(super) fn not_mine(mut list: Vec<Listing>, me: Option<String>) -> Vec<Listing> {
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
pub(super) async fn announce(cx: &Ctx, n: u16, room: &Room) {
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
pub(super) enum Guest {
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
pub(super) async fn read_packs(c: Conn, out: impl Fn(u64, Vec<u8>), got: impl Fn(u64, u64, u64)) {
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

pub(super) fn send_pack(c: &Conn, h: u64, b: std::sync::Arc<Vec<u8>>) {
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

pub(super) type Packs = std::collections::HashMap<u64, std::sync::Arc<Vec<u8>>>;

/// Peer `to` wants mod `h`'s looks: the pack if the host has it (its own mod's, or one passed through already), else
/// the mod's owner is asked (once) and `to` waits for it.
pub(super) fn want(to: &str, h: u64, room: &Room, joined: &[(String, Link, Conn)], packs: &mut Packs, wants: &mut std::collections::HashMap<u64, Vec<String>>) -> Option<std::sync::Arc<Vec<u8>>> {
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
pub(super) fn own_pack(picks: impl IntoIterator<Item = Pick>, h: u64) -> Option<Vec<u8>> {
    let w = picks.into_iter().filter_map(|p| p.r#mod).find(|w| w.looks == h)?;
    let b = crate::mods_online::pack(w.dir.as_deref()?).ok()?;
    (crate::mods_online::hash(&b) == h).then_some(b)
}

/// The host's clock for the round-trip probes, in µs.
pub(super) fn micros(t0: n0_future::time::Instant) -> u64 {
    t0.elapsed().as_micros() as u64
}

/// A guest's arrivals into the host task: its Hello first (else it's dropped), then what it says and sends, then gone.
pub(super) async fn guest(gtx: amp::UnboundedSender<Guest>, peer: String, conn: Conn, link: Link, mut inbox: Inbox) {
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
pub(super) async fn accept(ep: &Option<Endpoint>) -> Option<iroh::endpoint::Incoming> {
    match ep {
        Some(ep) => ep.accept().await,
        None => std::future::pending().await,
    }
}

/// The browser's LAN: a fresh WebRTC offer, its code shown.
pub(super) async fn new_offer(cx: &Ctx) -> Option<rtc::Offer> {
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
pub(super) fn refuse(link: &Link, conn: Conn, why: String) {
    link.send(&Msg::Refused(why));
    n0_future::task::spawn(async move {
        n0_future::time::sleep(Duration::from_secs(2) + Duration::from_millis(LAG_MS.load(std::sync::atomic::Ordering::Relaxed))).await;
        conn.close(b"refused");
    });
}

pub(super) async fn host(cx: &Ctx, room: Room, cmds: &mut amp::UnboundedReceiver<Cmd>) {
    pack_path::playing(false);
    hosted(cx, room, cmds, &[]).await;
}

/// `host`; B918: a lone Quickplay lobby (`Room::quick`) closes when it finds another one to merge with, not in
/// `passed`: that lobby and this one as it was, for the join (`merge::quick_host`).
pub(super) async fn hosted(cx: &Ctx, mut room: Room, cmds: &mut amp::UnboundedReceiver<Cmd>, passed: &[String]) -> Option<(Listing, Room)> {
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
    let (ctx_, mut rolled) = amp::unbounded_channel::<Option<(String, bool)>>();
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
    // B918: a lone Quickplay lobby's look for another one to merge with
    let mut look = None;
    loop {
        h.settle(cx);
        h.list(cx);
        if h.start(cx) {
            look = None;
            // B196: back from the match to this lobby with the players still in
            let (r, j, g) = relay(cx, std::mem::take(&mut h.room), std::mem::take(&mut h.joined), gtx.clone(), guests, cmds).await?;
            h.back(r, j);
            guests = g;
            continue;
        }
        merge::keep(&mut look, cx, &h.room, h.joined.is_empty(), passed);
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
            c = cmds.recv() => if !h.on_cmd(cx, c) { return None },
            to = merge::found(&mut look) => if let Some(m) = h.merge(cx, to) {
                return Some(m);
            } else {
                look = None;
            },
        }
    }
}

/// iroh: the ticket, and the short code rolled in the background (sent on `rolled`), its home relay as it
/// changes on `homes`.
pub(super) fn roll_code(cx: &Ctx, ep: &Endpoint, ctx_: amp::UnboundedSender<Option<(String, bool)>>, htx: amp::UnboundedSender<RelayUrl>) {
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
        // B909: a native host's code goes out at once with its direct addresses (LAN and native guests dial those),
        // and again with the relay once it's up (`Hosted::home`): joinable in a second or two instead of after the
        // relay's ~3 s and the roll. A browser host has no direct address anyone can dial: it still waits
        let wait = relays && warm::relay_first(&ep);
        if wait && ep.addr().relay_urls().next().is_none() {
            // B549: the stage a host stuck on "Connecting to the relay" is at
            bevy::log::info!("short code: waiting for a home relay");
        }
        // B951: said once, then waited on quietly (the log has each look)
        let mut said = false;
        while wait && ep.addr().relay_urls().next().is_none() {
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
                if !std::mem::replace(&mut said, true) {
                    let _ = ev.send(Event::Status(format!("Waiting for a relay to put the code online (no internet?): {why}. The game keeps trying.")));
                }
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
        // B907: the code put out ahead while the network warmed: joinable now; this lobby's own ticket goes out again
        // behind it (`Hosted::rolled` / `home`)
        if warm::put_out(&first, &ep).await {
            bevy::log::info!("short code {first} was out ahead: joinable in {:?}", t.elapsed());
            let _ = ctx_.send(Some((first, false)));
            return;
        }
        // B321: a put that fails (the pkarr relay answers 429 for a while after Find's slot reads, the first
        // host after a page load) is tried again; meanwhile the lobby shows its whole ticket as the link
        let shown = std::sync::Mutex::new(first);
        let mut pause = Duration::from_secs(2);
        // B951: why the code isn't out is said once; the tries after it go on quietly (the log has each)
        let mut said = false;
        let c = loop {
            let ticket = code_ticket(&ep, None);
            let code = shown.lock().unwrap().clone();
            bevy::log::info!("short code {code}: checking and publishing it ({:?} in)", t.elapsed());
            // B549: a put that never answers (a stalled request on Android) counts as a failed one: the ticket
            // instead, joinable, tried again
            // B909: a code looked at ahead (`warm::precheck`) and found free is only put out
            let c = async {
                if warm::prechecked_free(&code) {
                    return publish_code(&dht, code, &ticket).await;
                }
                roll(&dht, code, &ticket, |c| {
                    *shown.lock().unwrap() = c.into();
                    drop(ev.send(Event::Short(c.into())))
                })
                .await
            };
            let c = n0_future::time::timeout(ROLL_CAP, c).await.unwrap_or_else(|_| Err(format!("no answer in {} s", ROLL_CAP.as_secs())));
            let why = match c {
                Ok(c) => break Some((c, warm::ticket_has_relay(&ticket))),
                _ if !relays || ctx_.is_closed() => break None,
                Err(why) => why,
            };
            bevy::log::warn!("short code not out in {:?} ({why}): the ticket instead, again in {pause:?}", t.elapsed());
            bevy::log::info!("lobby link {}", link(&ticket));
            let _ = ev.send(Event::Short(String::new()));
            let _ = ev.send(Event::Code(ticket));
            let _ = ev.send(Event::Joinable);
            // B467: the reason too, so a host whose friend can't find the lobby sees what's wrong
            if !std::mem::replace(&mut said, true) {
                let _ = ev.send(Event::Status(format!("No short code yet ({why}): share the lobby's link meanwhile. The game keeps trying.")));
            }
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
pub(super) fn deliver(cx: &Ctx, to: &str, h: u64, b: &std::sync::Arc<Vec<u8>>, joined: &[(String, Link, Conn)]) {
    if to == "host" {
        cx.say(Event::Pack(h, b.to_vec()));
    } else if let Some((_, l, c)) = joined.iter().find(|(p, ..)| p == to) {
        pack_path::offer(c, l, h, b.clone());
    }
}

/// The host's lobby, kept across its loop's events (and its matches, B196).
pub(super) struct Hosted {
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
    /// B920: the mods' packs that couldn't come, who refused and who was told.
    refusals: pack_path::Refusals,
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
            refusals: Default::default(),
            ready: Default::default(),
            rates: Rates::default(),
            emoted: [None; 4],
        }
    }

    /// Started, everyone ready, and with mods everyone has their looks or stand-ins: a countdown, a last round trip;
    /// B281's wait for the players still choosing about a mod.
    fn settle(&mut self, cx: &Ctx) {
        // F9: a cup's matches start on the host's word only
        // B919: nor while the host is away from its own lobby it kept open (the guests all readying don't start it)
        if self.starting.is_none() && self.count.is_none() && !self.go && self.auto && !self.room.tour && self.room.team == 0 && self.room.all_set() && self.room.resume_ready() && self.room.stepped_away.is_empty() {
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
                                // after `STALE`): the host hears of it at the second miss in a row; B951: only then,
                                // the misses after it go on quietly until it's listed again
                                if unlisted.fetch_add(1, std::sync::atomic::Ordering::Relaxed) == 1 {
                                    cx2.say(Event::Status(format!("Others may not find this lobby: {why}. The game keeps trying every {} s.", REPUBLISH.as_secs())));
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
                    // B920: its packs are asked of it again
                    self.refusals.forget(&peer);
                    // B916: back on a new connection, on the lobby's select
                    self.room.stepped_away.remove(&peer);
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
            // B916: a guest away from the lobby it kept open isn't ready, and a start under way (its countdown, or the
            // last round trip before the match) stops for it
            Guest::Said(peer, Msg::SteppedAway(a)) => {
                let changed = if a { self.room.stepped_away.insert(peer.clone()) } else { self.room.stepped_away.remove(&peer) };
                if a {
                    self.room.ready.remove(&peer);
                    self.cancel();
                    (self.starting, self.go, self.room.held) = (None, false, false);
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
                if self.starting.is_none() && ok.is_ok() && self.room.repick(&peer, &p) {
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
                if let Some(b) = pack_path::ask(cx, &peer, h, &self.room, &self.joined, &mut self.packs, &mut self.wants, &mut self.refusals) {
                    deliver(cx, &peer, h, &b, &self.joined);
                }
            }
            Guest::Pack(h, b) if crate::mods_online::hash(&b) == h => {
                let b = std::sync::Arc::new(b);
                // B920: and those told it couldn't come take it now
                for to in self.wants.remove(&h).unwrap_or_default().into_iter().chain(self.refusals.late(h)) {
                    deliver(cx, &to, h, &b, &self.joined);
                }
                self.packs.insert(h, b);
            }
            // B912: the mod's owner can't stream it (no direct path): everyone waiting for it hears so
            Guest::Said(peer, Msg::NoPack { looks, .. }) => pack_path::none(cx, &peer, looks, &self.room, &self.joined, &mut self.packs, &mut self.wants, &mut self.refusals),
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
                self.room.resume = r.map(|r| Resume { on: false, ..r.drawn() });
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

    /// The short code rolled (or none), and whether the ticket it went out with had a relay.
    fn rolled(&mut self, cx: &Ctx, c: Option<(String, bool)>) {
        // B909: put out with direct addresses only, and the relay came while it went out: again, with the relay
        if c.as_ref().is_some_and(|(_, relay)| !relay) && self.home.is_some() {
            self.republish = true;
        }
        self.code = c.map(|(c, _)| c);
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
        // M197: resuming, the court, rules, teams and handicaps are the save's; B932: the players in its seats may
        // change (characters, costumes, hands, people or the computer), the match picks up at its score with them
        let locked = matches!(
            c,
            Some(Cmd::Venue(..) | Cmd::UmpireMod(_) | Cmd::CourtMod(_) | Cmd::RandomCourt(_) | Cmd::Doubles(_) | Cmd::Swap(..) | Cmd::Handicap(..) | Cmd::Vanilla(_) | Cmd::NoMarks(_) | Cmd::Team(_))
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
            Some(Cmd::Start) if self.count.is_none() && !self.room.held && !self.go && self.starting.is_none() && self.room.resume_ready() && self.room.stepped_away.is_empty() => {
                self.auto = false;
                self.count_or_hold();
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
            }
            Some(Cmd::Cancel) if self.cancel() => {
                broadcast(&self.joined, &Msg::Room(self.room.clone()));
                cx.say(Event::Room(self.room.clone()));
            }
            // B919: the host left its own lobby it kept open (or came back): marked away like a guest (B916), so a
            // start under way stops and the guests' ready can't start one without it
            Some(Cmd::SteppedAway(a)) => {
                let changed = if a { self.room.stepped_away.insert("host".into()) } else { self.room.stepped_away.remove("host") };
                if a {
                    self.cancel();
                    (self.starting, self.go, self.room.held) = (None, false, false);
                }
                if changed {
                    broadcast(&self.joined, &Msg::Room(self.room.clone()));
                    cx.say(Event::Room(self.room.clone()));
                }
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
                if let Some(b) = pack_path::ask(cx, "host", h, &self.room, &self.joined, &mut self.packs, &mut self.wants, &mut self.refusals) {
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
pub(super) fn deciding(cx: &Ctx, joined: &[(String, Link, Conn)], room: &mut Room, peer: String, d: bool) {
    if (d && room.names.contains_key(&peer) && room.deciding.insert(peer.clone())) || (!d && room.deciding.remove(&peer)) {
        broadcast(joined, &Msg::Room(room.clone()));
        cx.say(Event::Room(room.clone()));
    }
}

/// M122: `peer` downloading a mod's looks this far, or done: to everyone when it changes (shown only: no relisting,
/// no ready reset).
pub(super) fn fetching(cx: &Ctx, joined: &[(String, Link, Conn)], room: &mut Room, peer: String, f: Option<u8>) {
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
pub(super) fn left(end: Option<n0_future::time::Instant>) -> u32 {
    end.map_or(0, |e| e.saturating_duration_since(n0_future::time::Instant::now()).as_millis().div_ceil(1000) as u32)
}

/// B215: how long until the countdown's shown seconds drop (its end within the last second).
pub(super) fn next_second(end: Option<n0_future::time::Instant>) -> Duration {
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
pub(super) fn back_for(room: &Room, away: &[String], name: &str, seat: Option<u8>) -> Option<String> {
    let had = seat.and_then(|s| room.seats.get(s as usize)?.as_ref()).map(|s| s.peer.as_str());
    away.iter().find(|p| had == Some(p.as_str())).or_else(|| away.iter().find(|p| room.names.get(*p).is_some_and(|n| n == name))).or(away.first()).cloned()
}

/// B602: guest `peer`'s match message as the host passes it on, or `None`: only the host says who's away, sends its
/// state or a restart and ends the match into the lobby; a guest's pads count only for the seats it holds in `room`;
/// its keep-alive, loaded and switched-away words are about itself whatever name it puts in them.
pub(super) fn from_guest(room: &Room, peer: &str, m: Msg) -> Option<Msg> {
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
pub(super) type Back = (Room, Vec<(String, Link, Conn)>, amp::UnboundedReceiver<Guest>);

pub(super) async fn relay(cx: &Ctx, mut room: Room, mut joined: Vec<(String, Link, Conn)>, gtx: amp::UnboundedSender<Guest>, mut guests: amp::UnboundedReceiver<Guest>, cmds: &mut amp::UnboundedReceiver<Cmd>) -> Option<Back> {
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
                    pack_path::playing(false);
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
pub(super) fn datagram(peer: &str, data: &[u8]) -> Vec<u8> {
    let mut d = vec![peer.len() as u8];
    d.extend_from_slice(peer.as_bytes());
    d.extend_from_slice(data);
    d
}

pub(super) fn undatagram(d: &[u8]) -> Option<(String, &[u8])> {
    let n = *d.first()? as usize;
    Some((String::from_utf8(d.get(1..1 + n)?.to_vec()).ok()?, d.get(1 + n..)?))
}

/// Sends after [`LAG_MS`] (simulated latency); a datagram that doesn't fit or finds the connection gone is lost, as
/// datagrams are.
pub(super) fn send_datagram(c: &Conn, peer: &str, data: &[u8]) {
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
pub(super) type Rates = std::collections::HashMap<String, Vec<n0_future::time::Instant>>;

/// M20: peer `from`'s chat line (`"host"`: this machine's), cleaned and rate-limited (`chat::clean`, `chat::allow`;
/// one over the limit is dropped), to every other peer with the sender's lobby name, and a guest's to this app too.
pub(super) fn chat(cx: &Ctx, from: &str, text: &str, names: &std::collections::BTreeMap<String, String>, joined: &[(String, Link, Conn)], rates: &mut Rates) {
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
pub(super) fn emote(cx: &Ctx, from: &str, seat: u8, dir: u8, room: &Room, joined: &[(String, Link, Conn)], last: &mut [Option<n0_future::time::Instant>; 4]) {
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

pub(super) fn broadcast(to: &[(String, Link, Conn)], m: &Msg) {
    for (_, l, _) in to {
        l.send(m);
    }
}

pub(super) async fn wait_leave(cmds: &mut amp::UnboundedReceiver<Cmd>) {
    while let Some(c) = cmds.recv().await {
        if matches!(c, Cmd::Leave) {
            return;
        }
    }
}

/// This host's lobby number, from its (random) endpoint ID.
pub(super) fn lobby_number(id: EndpointId) -> u16 {
    // ponytail: 16 bits, two hosts on one number overwrite each other's listing (birthday odds, ~1 % at 36 hosts at
    // once); an IP-bound salt or an address index server if lobbies get that busy
    u16::from_le_bytes([id.as_bytes()[0], id.as_bytes()[1]]).max(1)
}

pub(super) fn short(id: &str) -> &str {
    &id[..id.len().min(8)]
}

/// Connect to the host by `code`: the connection, its link and arrivals, and this machine's peer name; None (the
/// failure said) if it didn't.
pub(super) async fn connect(cx: &Ctx, code: &str, cmds: &mut amp::UnboundedReceiver<Cmd>) -> Option<(Conn, Link, Inbox, String)> {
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
        let mut found = match rejoin::dial(code) {
            Some(t) => Ok(t),
            None => resolve(&cx.dht, code).await,
        };
        // B909: a native host's code goes out first with its direct addresses only, again with its relay a few
        // seconds later: a browser (which reaches hosts only through a relay) asks again for that one
        for _ in 0..3 {
            if !cfg!(target_arch = "wasm32") || found.as_ref().map_or(true, |t| warm::ticket_has_relay(t) || t.parse::<EndpointTicket>().is_err()) {
                break;
            }
            n0_future::time::sleep(Duration::from_secs(2)).await;
            found = resolve(&cx.dht, code).await;
        }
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
    // a home relay first, as when bind waited for it (B224 moved that here; bounded: a dead relay still leaves LAN);
    // B907: after the code's lookup, which runs while the relay connects (it waited ~3 s before the lookup)
    if cx.relays {
        let _ = n0_future::time::timeout(Duration::from_secs(10), ep.online()).await;
    }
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
pub(super) fn unreachable(addr: &EndpointAddr, relays: bool, ticket: bool) -> Option<&'static str> {
    if cfg!(target_arch = "wasm32") && addr.relay_urls().next().is_none() {
        return Some("That host has Relay off (LAN only), and a browser can only reach a host through a relay: ask them to set Relay (Online) to n0.");
    }
    (!relays && ticket && addr.ip_addrs().next().is_none())
        .then_some("That lobby can only be reached through a relay (a browser's?): set Relay (Online) to n0 to join it.")
}

/// B275: every mod in a seat's picks one this game can play.
pub(super) fn picks_ok(p: &[Pick]) -> Result<(), String> {
    p.iter().filter_map(|p| p.r#mod.as_deref()).try_for_each(crate::mods_online::Wire::check)
}

/// Join by code; true once seated (the lobby then runs until it starts or someone leaves).
pub(super) async fn join(cx: &Ctx, code: &str, picks: Vec<Pick>, cmds: &mut amp::UnboundedReceiver<Cmd>) -> bool {
    join_mode(cx, code, picks, cmds, None).await
}

/// B795: Quickplay's join: a lobby that turns out not `doubles` (its listing lagged a mode switch) is left before
/// its seat.
pub(super) async fn join_quick(cx: &Ctx, code: &str, picks: Vec<Pick>, cmds: &mut amp::UnboundedReceiver<Cmd>, doubles: bool) -> bool {
    join_mode(cx, code, picks, cmds, Some(doubles)).await
}

/// `join`, with Quickplay's mode in `quick`.
pub(super) async fn join_mode(cx: &Ctx, code: &str, picks: Vec<Pick>, cmds: &mut amp::UnboundedReceiver<Cmd>, quick: Option<bool>) -> bool {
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
pub(super) fn crossplay_send(hand: &Handshake, conn: &Conn) {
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
pub(super) fn off_thread(f: impl FnOnce() + Send + 'static) {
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
pub(super) const CROSSPLAY_WAIT: Duration = Duration::from_secs(60);

/// M171: a guest's side of crossplay: what it has of the host's data so far (the host's digest it waits for, 0: none;
/// whether it's laid over the disc).
#[derive(Default)]
pub(super) struct Crossplay {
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
pub(super) async fn join_as(cx: &Ctx, code: &str, picks: Vec<Pick>, cmds: &mut amp::UnboundedReceiver<Cmd>, hand: &Handshake) -> bool {
    join_in(cx, code, picks, cmds, hand, &std::sync::Arc::new(Crossplay::default()), None).await
}

/// `join_as`, with what it has of the host's data in `xp` (T24: `join` takes it off when it leaves).
pub(super) async fn join_in(cx: &Ctx, code: &str, mut picks: Vec<Pick>, cmds: &mut amp::UnboundedReceiver<Cmd>, hand: &Handshake, xp: &std::sync::Arc<Crossplay>, quick: Option<bool>) -> bool {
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
                    let (picks, conn, link) = (picks.clone(), conn.clone(), link.clone());
                    n0_future::task::spawn(async move {
                        if let Some(b) = own_pack(picks, h) {
                            pack_path::offer(&conn, &link, h, std::sync::Arc::new(b));
                        }
                    });
                }
                // B912: the mod asked for can't come here (its owner has no direct path)
                Ok(Msg::NoPack { looks, theirs }) => cx.say(Event::NoPack { looks, theirs }),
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
                Some(Cmd::SteppedAway(a)) => link.send(&Msg::SteppedAway(a)),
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

