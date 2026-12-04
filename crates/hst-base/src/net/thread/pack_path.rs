//! B912: mod packs stream only over a direct path. Through a relay one crawls (~0.12 MB/s on n0's: a 20 MB
//! character ~3 minutes, a 40-80 MB court never in a lobby wait), so the sender waits a little for hole punching to
//! find a direct path and, without one, says the pack can't come (`Msg::NoPack`) instead; the one waiting sees its
//! stand-in at once. A mod named by id is fetched from the mod store before any of this (`Net::want`).

use super::*;

/// How long a pack waits for a direct path: hole punching usually gets through in a few seconds after the join.
const DIRECT_WAIT: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 10 });

/// Whether `c` goes straight between the two machines, now or within `wait`.
pub(super) async fn direct_within(c: &Conn, wait: Duration) -> bool {
    let t = n0_future::time::Instant::now();
    loop {
        if c.path_kind() == Some(PathKind::Direct) {
            return true;
        }
        if t.elapsed() >= wait {
            return false;
        }
        n0_future::time::sleep(Duration::from_millis(250)).await;
    }
}

/// Mod `h`'s pack `b` to the other end of `c`: streamed once there's a direct path, else `Msg::NoPack` on `l`.
pub(super) fn offer(c: &Conn, l: &Link, h: u64, b: std::sync::Arc<Vec<u8>>) {
    let (c, l) = (c.clone(), l.clone());
    n0_future::task::spawn(async move {
        if direct_within(&c, DIRECT_WAIT).await {
            send_pack(&c, h, b);
        } else {
            bevy::log::info!("mod pack {h:016x} ({} KB) not sent: no direct path", b.len() / 1024);
            l.send(&Msg::NoPack(h));
        }
    });
}

/// The host heard from `from` that mod `h` can't come: everyone waiting for it is told (the host's own game too). Only
/// the mod's owner says so (a guest can't call off another's download).
pub(super) fn none(cx: &Ctx, from: &str, h: u64, room: &Room, joined: &[(String, Link, Conn)], wants: &mut std::collections::HashMap<u64, Vec<String>>) {
    if !room.mods().any(|(s, w)| w.looks == h && s.peer == from) {
        return;
    }
    for to in wants.remove(&h).unwrap_or_default() {
        if to == "host" {
            cx.say(Event::NoPack(h));
        } else if let Some((_, l, _)) = joined.iter().find(|(p, ..)| *p == to) {
            l.send(&Msg::NoPack(h));
        }
    }
}

#[cfg(test)]
mod tests;
