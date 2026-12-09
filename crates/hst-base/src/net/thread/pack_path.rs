//! B912: mod packs stream only over a direct path. Through a relay one crawls (~0.12 MB/s on n0's: a 20 MB
//! character ~3 minutes, a 40-80 MB court never in a lobby wait), so the sender waits a little for hole punching to
//! find a direct path and, without one, says the pack can't come (`Msg::NoPack`) instead; the one waiting sees its
//! stand-in at once. A mod named by id is fetched from the mod store before any of this (`Net::want`). B920: a late
//! direct path still brings the pack, a stream whose path falls back stops, and a mod two seats share is asked of the
//! other owner before anyone hears it can't come.

use super::*;

/// How long a pack waits for a direct path: hole punching usually gets through in a few seconds after the join.
const DIRECT_WAIT: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 10 });

/// Whether `c` goes straight between the two machines now.
fn is_direct(c: &Conn) -> bool {
    c.path_kind() == Some(PathKind::Direct)
}

/// Whether `direct` says yes, now or within `wait` (asked every 250 ms).
async fn within(wait: Duration, direct: impl Fn() -> bool) -> bool {
    let t = n0_future::time::Instant::now();
    loop {
        if direct() {
            return true;
        }
        if t.elapsed() >= wait {
            return false;
        }
        n0_future::time::sleep(Duration::from_millis(250)).await;
    }
}

/// B920: after a refusal, how long a pack still watches for a direct path to turn up (hole punching can get through
/// late) and then streams after all; the connection closing ends it sooner.
const LATE_WAIT: Duration = Duration::from_secs(if cfg!(test) { 6 } else { 600 });

/// Pack bytes written between path checks while streaming (B920: a path that falls back to the relay stops the stream).
const CHUNK: usize = 64 << 10;

/// Whether `c` is still open.
fn open(c: &Conn) -> bool {
    match c {
        Conn::Quic(q) => q.close_reason().is_none(),
        #[cfg(target_arch = "wasm32")]
        Conn::Rtc(_) => true,
    }
}

/// B920: a match is on (this machine's network thread said its start, not yet back in the lobby): no pack streams, so
/// none takes bandwidth from the match; a late one isn't wanted then (the waiter keeps its stand-in).
static PLAYING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(super) fn playing(on: bool) {
    PLAYING.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// How one try at streaming a pack ended.
#[derive(Debug, PartialEq)]
pub(super) enum Sent {
    Whole,
    /// The path stopped being direct partway: the stream was reset (the receiver drops the part it got).
    FellBack,
    /// The connection ended.
    Gone,
    /// B1020: the receiver doesn't want it any more (`call_off`): the stream was reset, or never opened.
    Unwanted,
}

/// Mod `h`'s pack `b` over one uni stream of `c` (as `read_packs` reads it), `direct` asked between chunks: once it
/// says no, the stream is reset. B1020: and `stop`: once it says yes, likewise.
pub(super) async fn stream(c: &Conn, h: u64, b: &[u8], direct: impl Fn() -> bool, stop: impl Fn() -> bool) -> Sent {
    #[allow(irrefutable_let_patterns)]
    let Conn::Quic(q) = c else { return Sent::Gone };
    let Ok(mut s) = q.open_uni().await else { return Sent::Gone };
    if s.write_all(&h.to_le_bytes()).await.is_err() || s.write_all(&(b.len() as u64).to_le_bytes()).await.is_err() {
        return Sent::Gone;
    }
    for part in b.chunks(CHUNK) {
        if stop() {
            let _ = s.reset(0u32.into());
            return Sent::Unwanted;
        }
        if !direct() {
            let _ = s.reset(0u32.into());
            return Sent::FellBack;
        }
        if s.write_all(part).await.is_err() {
            return Sent::Gone;
        }
    }
    let _ = s.finish();
    Sent::Whole
}

/// Mod `h`'s pack `b` to the other end of `c` (as `when_direct_unless`, B1020: until called off): streamed once there's a direct path, else `Msg::NoPack` on `l`. B920:
/// a stream whose path falls back to the relay partway stops and says `NoPack` too; either way the path is watched
/// for `LATE_WAIT` more and the pack streamed if it turns direct (the one waiting takes it over its stand-in).
pub(super) fn offer(c: &Conn, l: &Link, h: u64, b: std::sync::Arc<Vec<u8>>) {
    Offer::new(c, h).send(c, l, b);
}

/// `offer`'s work, `direct` saying whether `c`'s path is direct now (and a pack may go); how it ended.
#[cfg(test)]
pub(super) async fn when_direct(c: &Conn, l: &Link, h: u64, b: &[u8], direct: impl Fn() -> bool) -> Sent {
    when_direct_unless(c, l, h, b, direct, || false).await
}

/// `when_direct`, given up once `stop` says the receiver doesn't want the pack any more (B1020): a stream under way
/// is reset, a wait for a direct path (or the late one after a refusal) ends, and nothing more is said.
pub(super) async fn when_direct_unless(c: &Conn, l: &Link, h: u64, b: &[u8], direct: impl Fn() -> bool, stop: impl Fn() -> bool) -> Sent {
    let t = n0_future::time::Instant::now();
    let mut refused = false;
    let mut wait = DIRECT_WAIT;
    loop {
        // the connection closing ends the wait too
        let go = within(wait, || !open(c) || stop() || direct()).await;
        if !open(c) {
            return Sent::Gone;
        }
        if stop() {
            return Sent::Unwanted;
        }
        if go {
            match stream(c, h, b, &direct, &stop).await {
                Sent::FellBack => bevy::log::info!("mod pack {h:016x}: the path fell back to the relay, stopped"),
                end => return end,
            }
        }
        if !refused {
            refused = true;
            bevy::log::info!("mod pack {h:016x} ({} KB) not sent: no direct path", b.len() / 1024);
            l.send(&Msg::NoPack { looks: h, theirs: false });
        }
        let left = (t + DIRECT_WAIT + LATE_WAIT).saturating_duration_since(n0_future::time::Instant::now());
        if left.is_zero() {
            return Sent::FellBack;
        }
        wait = left;
    }
}

/// B1020: the packs being offered (streamed, or waiting for a direct path), by receiver (its endpoint) and mod: each
/// one's stop flag, for `call_off`.
static OFFERS: std::sync::Mutex<Vec<(EndpointId, u64, std::sync::Arc<std::sync::atomic::AtomicBool>)>> = std::sync::Mutex::new(Vec::new());

/// The endpoint at the other end of `c` (none on the browser's LAN, which streams no packs).
fn receiver(c: &Conn) -> Option<EndpointId> {
    match c {
        Conn::Quic(q) => Some(q.remote_id()),
        #[cfg(target_arch = "wasm32")]
        Conn::Rtc(_) => None,
    }
}

/// B1020: an offer of mod `h`'s pack to the other end of a connection, open to `call_off` from the moment it's made:
/// an owner makes it before packing its mod, so a call-off while it packs counts too. Done with when dropped.
pub(super) struct Offer {
    key: Option<(EndpointId, u64)>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Offer {
    pub(super) fn new(c: &Conn, h: u64) -> Offer {
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let key = receiver(c).map(|id| (id, h));
        if let Some((id, h)) = key {
            OFFERS.lock().unwrap().push((id, h, stop.clone()));
        }
        Offer { key, stop }
    }

    /// Whether the receiver called this offer off.
    pub(super) fn stopped(&self) -> bool {
        self.stop.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// The pack `b` sent as `offer` sends it, unless called off first.
    pub(super) fn send(self, c: &Conn, l: &Link, b: std::sync::Arc<Vec<u8>>) {
        let (c, l) = (c.clone(), l.clone());
        n0_future::task::spawn(async move {
            let Some((_, h)) = self.key else { return };
            let end = when_direct_unless(&c, &l, h, &b, || is_direct(&c) && !PLAYING.load(std::sync::atomic::Ordering::Relaxed), || self.stopped()).await;
            if end == Sent::Unwanted {
                bevy::log::info!("mod pack {h:016x}: not wanted any more, stopped");
            }
        });
    }
}

impl Drop for Offer {
    fn drop(&mut self) {
        OFFERS.lock().unwrap().retain(|(.., s)| !std::sync::Arc::ptr_eq(s, &self.stop));
    }
}

/// B1020: the other end of `c` doesn't want mod `h`'s pack any more: every offer of it there stops; how many there were.
pub(super) fn call_off(c: &Conn, h: u64) -> usize {
    let Some(id) = receiver(c) else { return 0 };
    let offers = OFFERS.lock().unwrap();
    let mine: Vec<_> = offers.iter().filter(|(to, k, _)| *to == id && *k == h).collect();
    for (.., s) in &mine {
        s.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    mine.len()
}

/// B920: the host's record of packs that couldn't come: per mod, the owners that refused it and the ones told so
/// (they take it if it comes late).
#[derive(Default)]
pub(super) struct Refusals {
    owners: std::collections::HashMap<u64, Vec<String>>,
    told: std::collections::HashMap<u64, Vec<String>>,
}

impl Refusals {
    /// Everyone told mod `h` couldn't come, now that it came after all.
    pub(super) fn late(&mut self, h: u64) -> Vec<String> {
        self.told.remove(&h).unwrap_or_default()
    }

    /// `peer` is back on a new connection: what it refused is asked of it again.
    pub(super) fn forget(&mut self, peer: &str) {
        for r in self.owners.values_mut() {
            r.retain(|p| p != peer);
        }
    }
}

/// Mod `h`'s guest owners in `room` that haven't refused it, in seat order.
fn askable<'a>(room: &'a Room, h: u64, refused: &[String]) -> Vec<&'a str> {
    let mut v: Vec<&str> = Vec::new();
    for (s, _) in room.mods().filter(|(_, w)| w.looks == h) {
        if s.peer != "host" && s.peer != CPU && !refused.contains(&s.peer) && !v.contains(&s.peer.as_str()) {
            v.push(&s.peer);
        }
    }
    v
}

/// The host's copy of mod `h` if one of its own seats (or its computer players) has it.
fn hosts_own(room: &Room, h: u64) -> Option<std::sync::Arc<Vec<u8>>> {
    let own = room.mods().any(|(s, w)| w.looks == h && (s.peer == "host" || s.peer == CPU));
    own.then(|| own_pack(room.seats.iter().flatten().filter(|s| s.peer == "host" || s.peer == CPU).map(|s| s.pick.clone()), h)).flatten().map(std::sync::Arc::new)
}

/// `to` hears mod `h` can't come because its owners' links to the host are relayed: a guest's own link isn't to blame,
/// the host's (its link to the owner) is.
fn tell(cx: &Ctx, to: &str, h: u64, joined: &[(String, Link, Conn)]) {
    if to == "host" {
        cx.say(Event::NoPack { looks: h, theirs: false });
    } else if let Some((_, l, _)) = joined.iter().find(|(p, ..)| p == to) {
        l.send(&Msg::NoPack { looks: h, theirs: true });
    }
}

/// `to` wants mod `h`'s looks (`want`), but B920: once every owner has refused it, `to` hears so at once (and takes it
/// if it comes late) instead of an owner being asked again for a pack it can't send.
#[allow(clippy::too_many_arguments)]
pub(super) fn ask(cx: &Ctx, to: &str, h: u64, room: &Room, joined: &[(String, Link, Conn)], packs: &mut Packs, wants: &mut std::collections::HashMap<u64, Vec<String>>, refusals: &mut Refusals) -> Option<std::sync::Arc<Vec<u8>>> {
    let refused = refusals.owners.get(&h).filter(|r| !r.is_empty());
    if let Some(r) = refused
        && !packs.contains_key(&h)
        && !wants.contains_key(&h)
        && askable(room, h, r).is_empty()
        && hosts_own(room, h).is_none()
    {
        tell(cx, to, h, joined);
        refusals.told.entry(h).or_default().push(to.into());
        return None;
    }
    want(to, h, room, joined, packs, wants)
}

/// The host heard from `from` that mod `h` can't come. Only the mod's owner says so (a guest can't call off another's
/// download). B920: another seat with the same mod is asked first (the host's own copy goes out at once); with none
/// left, everyone waiting for it is told (the host's own game too).
#[allow(clippy::too_many_arguments)]
pub(super) fn none(cx: &Ctx, from: &str, h: u64, room: &Room, joined: &[(String, Link, Conn)], packs: &mut Packs, wants: &mut std::collections::HashMap<u64, Vec<String>>, refusals: &mut Refusals) {
    if !room.mods().any(|(s, w)| w.looks == h && s.peer == from) {
        return;
    }
    let refused = refusals.owners.entry(h).or_default();
    if !refused.iter().any(|p| p == from) {
        refused.push(from.into());
    }
    if !wants.contains_key(&h) {
        return;
    }
    if let Some(b) = hosts_own(room, h) {
        packs.insert(h, b.clone());
        for to in wants.remove(&h).unwrap_or_default() {
            deliver(cx, &to, h, &b, joined);
        }
        return;
    }
    if let Some((_, l, _)) = askable(room, h, refused).into_iter().find_map(|p| joined.iter().find(|(q, ..)| q == p)) {
        l.send(&Msg::Want(h));
        return;
    }
    for to in wants.remove(&h).unwrap_or_default() {
        tell(cx, &to, h, joined);
        refusals.told.entry(h).or_default().push(to);
    }
}

/// B1020: `from` doesn't want mod `h` any more (a guest's `Msg::Unwant`, the host's own `Cmd::Unwant`): a pack the
/// host streams it stops, and it leaves the wait (and the ones to take a late pack); nobody left waiting, the mod's
/// owners stop sending it to the host (and a later ask asks them again).
pub(super) fn unwant(from: &str, h: u64, room: &Room, joined: &[(String, Link, Conn)], wants: &mut std::collections::HashMap<u64, Vec<String>>, refusals: &mut Refusals) {
    if let Some((_, _, c)) = joined.iter().find(|(p, ..)| p == from) {
        call_off(c, h);
    }
    for waits in [&mut *wants, &mut refusals.told] {
        if let Some(w) = waits.get_mut(&h) {
            w.retain(|p| p != from);
            if w.is_empty() {
                waits.remove(&h);
            }
        }
    }
    if wants.contains_key(&h) || refusals.told.contains_key(&h) {
        return;
    }
    refusals.owners.remove(&h);
    let mut told: Vec<&str> = Vec::new();
    for (s, _) in room.mods().filter(|(_, w)| w.looks == h) {
        if let Some((p, l, _)) = joined.iter().find(|(p, ..)| *p == s.peer && !told.contains(&p.as_str())) {
            l.send(&Msg::Unwant(h));
            told.push(p);
        }
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod unwant_tests;
