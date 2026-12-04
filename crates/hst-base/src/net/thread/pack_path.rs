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
}

/// Mod `h`'s pack `b` over one uni stream of `c` (as `read_packs` reads it), `direct` asked between chunks: once it
/// says no, the stream is reset.
pub(super) async fn stream(c: &Conn, h: u64, b: &[u8], direct: impl Fn() -> bool) -> Sent {
    #[allow(irrefutable_let_patterns)]
    let Conn::Quic(q) = c else { return Sent::Gone };
    let Ok(mut s) = q.open_uni().await else { return Sent::Gone };
    if s.write_all(&h.to_le_bytes()).await.is_err() || s.write_all(&(b.len() as u64).to_le_bytes()).await.is_err() {
        return Sent::Gone;
    }
    for part in b.chunks(CHUNK) {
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

/// Mod `h`'s pack `b` to the other end of `c`: streamed once there's a direct path, else `Msg::NoPack` on `l`. B920:
/// a stream whose path falls back to the relay partway stops and says `NoPack` too; either way the path is watched
/// for `LATE_WAIT` more and the pack streamed if it turns direct (the one waiting takes it over its stand-in).
pub(super) fn offer(c: &Conn, l: &Link, h: u64, b: std::sync::Arc<Vec<u8>>) {
    let (c, l) = (c.clone(), l.clone());
    n0_future::task::spawn(async move { when_direct(&c, &l, h, &b, || is_direct(&c) && !PLAYING.load(std::sync::atomic::Ordering::Relaxed)).await });
}

/// `offer`'s work, `direct` saying whether `c`'s path is direct now (and a pack may go); how it ended.
pub(super) async fn when_direct(c: &Conn, l: &Link, h: u64, b: &[u8], direct: impl Fn() -> bool) -> Sent {
    let t = n0_future::time::Instant::now();
    let mut refused = false;
    let mut wait = DIRECT_WAIT;
    loop {
        // the connection closing ends the wait too
        let go = within(wait, || !open(c) || direct()).await;
        if !open(c) {
            return Sent::Gone;
        }
        if go {
            match stream(c, h, b, &direct).await {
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

#[cfg(test)]
mod tests;
