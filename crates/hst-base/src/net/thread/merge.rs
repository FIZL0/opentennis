//! B918: two players pressing Online's Match about the same time, with no lobby open, each opened their own lobby
//! and waited alone (Quickplay hosts at once, and a host doesn't search). Now a lone Quickplay lobby keeps looking
//! for another one of its mode; of two such lobbies one leaves its own and joins the other, by a rule both work out
//! alike (`Listing::merge_target`). Its menu hears `Event::Merging` and carries on as a guest's search; a join that
//! fails opens its lobby again.

use super::*;

/// How long a lone Quickplay lobby waits between its looks for another one (each look: the board slots, the DHT
/// board and the LAN's listings, as Find's).
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
const LOOK_PAUSE: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 10 });

/// A lone Quickplay lobby's look under way: the lobby it found to merge with (only once its host answered a ping).
#[cfg(not(target_arch = "wasm32"))]
pub(super) type Look<'a> = std::pin::Pin<Box<dyn Future<Output = Listing> + Send + 'a>>;
#[cfg(target_arch = "wasm32")]
pub(super) type Look<'a> = std::pin::Pin<Box<dyn Future<Output = Listing> + 'a>>;

/// The look kept to the lobby as it is: running while it's a lone Quickplay lobby on an endpoint (the browser's
/// lobby doesn't look: every look is a request on the pkarr relay's small allowance), started again when its open
/// seats change (the rule weighs them), dropped otherwise.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn keep<'a>(
    look: &mut Option<(usize, Look<'a>)>,
    cx: &'a Ctx,
    room: &Room,
    alone: bool,
    passed: &[String],
) {
    let Some(ep) = cx.ep.as_ref().filter(|_| alone && room.lone()) else {
        *look = None;
        return;
    };
    if look.as_ref().is_some_and(|(open, _)| *open == room.open()) {
        return;
    }
    let (room, me, passed) = (room.clone(), ep.id().to_string(), passed.to_vec());
    let ep = ep.clone();
    // the LAN's listings as heard so far, then with the board slots' and the DHT board's as each answers
    let boards = move || -> Vec<Board<'a>> {
        vec![
            Box::pin(async { Vec::new() }),
            Box::pin(async { find_slots(&cx.dht).await.0 }),
            Box::pin(find(&cx.dht)),
        ]
    };
    // only a host that answers is joined, and by the ID it answered on, not a board slot's short code: a code is
    // looked up again and can lead elsewhere by then (T124: two hosts of one game session share its code)
    let answers = move |id: String| {
        let ep = ep.clone();
        async move {
            match id.parse::<EndpointId>() {
                Ok(id) => ping(&ep, id).await.is_some(),
                Err(_) => false,
            }
        }
    };
    *look = Some((
        room.open(),
        Box::pin(looks(me, room, passed, boards, move || lan_list(&cx.lan), answers)),
    ));
}

/// One of a look's list sources (a board, or nothing for the LAN's listings alone).
#[cfg(not(target_arch = "wasm32"))]
pub(super) type Board<'a> = std::pin::Pin<Box<dyn Future<Output = Vec<Listing>> + Send + 'a>>;

/// Looks, `LOOK_PAUSE` apart, until a lone lobby to merge with answers: each look takes the LAN's listings heard
/// (`lan`) with each of `boards`' as it comes, and asks the lobby the rule picks whether its host is there
/// (`answers`, by its ID).
#[cfg(not(target_arch = "wasm32"))]
pub(super) async fn looks<'a, B, L, A, F>(
    me: String,
    room: Room,
    passed: Vec<String>,
    mut boards: B,
    lan: L,
    mut answers: A,
) -> Listing
where
    B: FnMut() -> Vec<Board<'a>>,
    L: Fn() -> Vec<Listing>,
    A: FnMut(String) -> F,
    F: Future<Output = bool>,
{
    loop {
        // a listing lingers after its host left (`STALE`), but a host on a slow network can miss a ping too: one
        // that didn't answer is skipped for the rest of this look only, and asked again on the next (B1048; only a
        // lobby whose join failed is passed over for good, in `passed`)
        let mut skipped = passed.clone();
        let mut left: n0_future::FuturesUnordered<Board<'a>> = boards().into_iter().collect();
        while let Some(dht) = n0_future::StreamExt::next(&mut left).await {
            let list: Vec<Listing> = lan().into_iter().chain(dht).filter(|l| l.id != me).collect();
            while let Some(to) = Listing::merge_target(&list, &me, &room, &skipped) {
                if answers(to.id.clone()).await {
                    return Listing { code: String::new(), ..to };
                }
                skipped.push(to.id);
            }
        }
        n0_future::time::sleep(LOOK_PAUSE).await;
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn keep(look: &mut Option<(usize, Look<'_>)>, _: &Ctx, _: &Room, _: bool, _: &[String]) {
    *look = None;
}

/// The lobby the look found; never, with no look running.
pub(super) async fn found(look: &mut Option<(usize, Look<'_>)>) -> Listing {
    match look {
        Some((_, f)) => f.as_mut().await,
        None => std::future::pending().await,
    }
}

impl Hosted {
    /// The lobby closed for `to`, if it's still lone (a guest may have come in meanwhile): taken off the lists (shown
    /// as full, as a private one, so no one else tries it), with the lobby as it was (its players' picks join with
    /// them, and it opens again as it was if the join fails).
    pub(super) fn merge(&mut self, cx: &Ctx, to: Listing) -> Option<(Listing, Room)> {
        if !(self.room.lone()
            && self.joined.is_empty()
            && self.count.is_none()
            && self.starting.is_none())
        {
            return None;
        }
        bevy::log::info!("quickplay: merging into the lone lobby {}", short(&to.id));
        let was = self.room.clone();
        // out now, not after the listing gap (a merge comes within seconds of opening), and without the code first
        (self.room.private, self.dirty, self.republish, self.listed_at) = (true, true, false, None);
        self.list(cx);
        self.on_cmd(cx, Some(Cmd::Leave));
        Some((to, was))
    }
}

/// Quickplay's own lobby (none found to join): hosted until it ends, or until it finds another lone Quickplay
/// lobby to merge with; then that one's joined as a guest, and if the join fails the lobby opens again. A search
/// or join the menu asked for that the join didn't take (the mode pill switched during it) comes back.
pub(super) async fn quick_host(
    cx: &Ctx,
    mut room: Room,
    cmds: &mut amp::UnboundedReceiver<Cmd>,
) -> Option<Cmd> {
    room.quick = true;
    let mut passed: Vec<String> = Vec::new();
    while let Some((to, was)) = hosted(cx, room, cmds, &passed).await {
        cx.say(Event::Merging);
        let picks = was.seats.iter().flatten().map(|s| s.pick.clone()).collect();
        let (seated, left, next, picked) =
            join_watched(cx, to.dial(), picks, cmds, was.doubles).await;
        if seated || left || next.is_some() {
            return next;
        }
        // the lobby opens again as it was, with the picks made during the join; the one that failed isn't tried again
        passed.push(to.id);
        room = was;
        if let Some(p) = picked.filter(|p| p.len() == room.seats.iter().flatten().count()) {
            room.seats.iter_mut().flatten().zip(p).for_each(|(s, p)| s.pick = p);
        }
    }
    None
}

/// Quickplay's join of `code`: whether it was seated, whether the player left meanwhile (a Leave, or the menu gone),
/// a search or join asked for that it didn't take, and the last picks sent meanwhile. The commands go on to the join as they come, watched on the
/// way; none after a Leave (the next search waits in `cmds`).
async fn join_watched(
    cx: &Ctx,
    code: &str,
    picks: Vec<Pick>,
    cmds: &mut amp::UnboundedReceiver<Cmd>,
    doubles: bool,
) -> (bool, bool, Option<Cmd>, Option<Vec<Pick>>) {
    let (tx, mut rx) = amp::unbounded_channel();
    let mut tx = Some(tx);
    let mut left = false;
    let mut picked = None;
    let join = join_quick(cx, code, picks, &mut rx, doubles);
    let seated = 'join: {
        tokio::pin!(join);
        loop {
            tokio::select! {
                seated = &mut join => break 'join seated,
                c = cmds.recv(), if tx.is_some() => match c {
                    Some(c) => {
                        left |= matches!(c, Cmd::Leave);
                        if let Cmd::Picks(p) = &c {
                            picked = Some(p.clone());
                        }
                        if let Some(tx) = &tx {
                            let _ = tx.send(c);
                        }
                        if left {
                            tx = None;
                        }
                    }
                    None => {
                        left = true;
                        tx = None;
                    }
                },
            }
        }
    };
    rx.close();
    let mut next = None;
    while let Ok(c) = rx.try_recv() {
        if matches!(
            c,
            Cmd::Host(_) | Cmd::Join(..) | Cmd::Quick(_) | Cmd::Find | Cmd::Peek(_)
        ) {
            next = Some(c);
        }
    }
    (seated, left, next, picked)
}

#[cfg(test)]
mod tests;
