//! C51: the `HST_MENU=online-daily` sample pages.

use super::*;

/// `HST_MENU=online-daily`: the page with today's run two tiers in and a sample board (nothing read or written);
/// F58 `online-daily-doubles` the Doubles daily's (a computer partner), `-board` after either the Leaderboard row
/// chosen; F70 with `HST_DAILY_MODDED=1` the Modded daily's (the Stock daily's without); F84 `-champion` after either
/// every tier won, the celebration up.
pub(in super::super) fn sample(m: &mut Menu) {
    let menu = std::env::var("HST_MENU").unwrap_or_default();
    let doubles = menu.contains("-doubles");
    let d = &mut m.net.daily;
    let _ = d.today(&super::page::daily_day());
    // F70: `HST_DAILY_MODDED` (or `HST_DAILY_STORE`) the Modded daily's page
    d.modded = ["HST_DAILY_MODDED", "HST_DAILY_STORE"].iter().any(|v| std::env::var_os(v).is_some());
    let champion = menu.ends_with("-champion");
    let run = match champion {
        true => Run { you: 6, cleared: TIERS as u8, games: [19, 6], ratings: vec![84, 71, 90, 77, 88], over: true, ..Run::default() },
        false => Run { you: 6, cleared: 2, games: [6, 3], ratings: vec![84, 71], ..Run::default() },
    };
    d.duo = doubles;
    let kind = d.kind();
    *d.run_mut(kind) = Some(if doubles { Run { team: Some(team_name("You", "Computer")), partner: Some(2), ..run } } else { run });
    (d.duo, d.you) = (doubles, Some((Who::Disc(6), 0)));
    let names = ["ACE-42", "Sunny Day", "MAYA", "netrusher", "Lobster", "K.O.", "deuce_bigalow", "Pip"];
    let mut list: Vec<Entry> = names
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let partner = doubles.then_some(((i * 3 + 1) % CHARS) as u8);
            Entry { name: n.to_string(), id: format!("sample{i}"), character: (i * 5 % CHARS) as u8, partner, names: None, mod_id: None, partner_mod: None, tiers: (5 - i.min(9) / 2) as u8, games: [20 - i as u16, 4 + i as u16], rating: Some(95 - 3 * i as u16) }
        })
        .collect();
    list.push(d.shown().map(|r| d.entry_of(r, kind, "You")).unwrap());
    *d.board_of(kind).lock().unwrap() = Board { day: d.saved.day.clone(), list: Some(board::ranked(list)), ..Board::default() };
    (d.open, d.celebrate) = (true, champion);
    m.sel = if menu.ends_with("-board") { BOARD_ROW } else if champion { celebrate::LEADERBOARD } else { d.first_row() };
    if std::env::var_os("HST_DAILY_STORE").is_some() {
        store_sample(m);
    }
    // F85: `HST_DAILY_NAME=1` the name keys up over the page, as a finished run under the default name opens them
    if std::env::var_os("HST_DAILY_NAME").is_some() {
        m.daily_name_open(true);
    }
}

/// F59: `HST_DAILY_STORE=1` beside any `HST_MENU=online-daily…`: the day's draw with this machine's first mod character
/// as the next tier's computer player, and a store character not downloaded yet on the tier after it.
fn store_sample(m: &mut Menu) {
    let mut l = m.daily_lineup();
    let t = m.net.daily.next_tier().unwrap_or(0);
    if let Some(i) = (0..m.own_mods()).find(|&i| m.mods[i].costume_of.is_none() && !m.mods[i].joke()) {
        l.foes[t] = (Char::Mod(m.mods[i].id.clone()), 0);
    }
    let far = store_foes::StoreFoe { id: "f59_sample".into(), key: "sample/f59_sample".into(), name: "Store Player".into(), costumes: 1, style: 0 };
    l.foes[(t + 1) % TIERS] = (Char::Mod(far.id.clone()), 0);
    l.store.push(far);
    let d = &mut m.net.daily;
    (d.saved.lineup, d.drawn) = (Some(l), true);
}
