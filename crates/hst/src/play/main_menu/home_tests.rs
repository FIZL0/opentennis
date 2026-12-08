use super::*;
use crate::play::main_menu::Screen;

/// The list and panel keep their size from 16:9 to 21:9 and the store column only comes in when it fits; a 4:3
/// view still has them all on screen, the hand included.
#[test]
fn columns_fit_each_aspect() {
    let extra = |a: f32| (640.0 / super::super::super::widescreen::share(a) - 640.0) / 2.0;
    let (x, px, pw, store) = columns(extra(4.0 / 3.0));
    assert!(x - 60.0 >= 0.0 && px + pw <= 640.0 && store.is_none(), "{x} {px} {pw}");
    let (_, _, pw169, store) = columns(extra(16.0 / 9.0));
    assert!(store.is_none());
    let (x, _, pw219, store) = columns(extra(21.0 / 9.0));
    assert_eq!(pw169, pw219);
    let s = store.expect("21:9 has the store column");
    assert!(x - 60.0 >= -extra(21.0 / 9.0) && s + STORE_W <= 640.0 + extra(21.0 / 9.0));
}

/// B632: the Settings picture's pills stay inside the picture and above the row's name, on the 4:3-and-narrower
/// panel and the 16:9 one, with and without the touch pages.
#[test]
fn settings_pills_clear_the_name() {
    let extra = |a: f32| (640.0 / super::super::super::widescreen::share(a) - 640.0) / 2.0;
    for a in [9.0 / 19.5, 3.0 / 4.0, 4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0] {
        let (_, _, pw, _) = columns(extra(a));
        let (w, h) = (pw - 6.0, PIC_H);
        for n in [super::options::TABS.len() - 1, super::options::TABS.len()] {
            let (cols, tw) = settings_pills(n, w, h);
            let rows = n.div_ceil(cols);
            // F109: a phone's 7 pages (Touch Controls) get 3 across at a little under 100
            assert!(cols as f32 * (tw + 10.0) - 10.0 <= w - 20.0 && tw >= 90.0, "{a} {n}: {cols} x {tw}");
            assert!(14.0 + 40.0 * (rows - 1) as f32 + 32.0 <= h - 37.0, "{a} {n}: {rows} rows");
        }
    }
}

/// B440: a match comes back to the main screen with Local highlighted; B821: no Rematch row, the Continue card
/// above it (the last match is Continue's first card).
#[test]
fn a_match_comes_back_on_local() {
    let mut m = Menu { screen: Screen::Playing, sel: 3, rematch: true, ..Default::default() };
    m.after_match();
    assert_eq!((m.screen, m.main_rows()[m.sel]), (Screen::Main, Row::Local));
    assert!(m.main_rows().contains(&Row::Continue));
}

/// M196: the result screen's Rematch launches the same setup at once; New Match opens the select with the picks
/// kept, the humans' to be readied again (the computer's stay); nothing chosen leaves the main screen as it was.
#[test]
fn result_screen_choice() {
    use crate::play::match_stats::next::{Next, choose};
    let played = || {
        let mut m = Menu { seats: [Some(Dev::Keys), None, None, None], bots: [false, true, false, false], court: 3, rematch: true, ..Default::default() };
        m.players.iter_mut().for_each(|p| p.ready = true);
        (m.players[0].cursor, m.players[1].cursor) = (4, 9);
        m.after_match();
        m
    };
    let mut m = played();
    let mut fx = Vec::new();
    m.after_result(&mut fx);
    assert_eq!((m.screen, fx.len()), (Screen::Main, 0));
    let before = m.args(&[]);
    choose(Next::Rematch);
    m.after_result(&mut fx);
    assert_eq!((m.screen, fx.as_slice(), m.args(&[])), (Screen::Playing, [Effect::Launch].as_slice(), before));
    let mut m = played();
    fx.clear();
    choose(Next::NewMatch);
    m.after_result(&mut fx);
    assert_eq!((m.screen, m.players[0].ready, m.players[1].ready), (Screen::Chars, false, true));
    assert_eq!((m.players[0].cursor, m.players[1].cursor, m.court), (4, 9, 3));
    // taken once
    m.screen = Screen::Main;
    m.after_result(&mut fx);
    assert_eq!(m.screen, Screen::Main);
}

/// M195: the Continue card at the head (and every other card too) still clears Quit, the pills at their full
/// height while it's the only card.
#[test]
fn continue_card_clears_quit() {
    use Row::*;
    for (rows, full) in [(vec![Continue, Local, Online, Mods, Settings, Extras, Quit], true), (vec![Continue, Local, Online, Mods, Settings, Extras, ModUpdates, Update, Quit], false)] {
        let (pitch, ph) = pitch(&rows, FOOT - 32.0 - TOP);
        let cards: f32 = rows.iter().map(|r| card_h(*r) + if matches!(r, Update | ModUpdates) { UPDATE_H + 8.0 } else { 0.0 }).sum();
        let end = TOP + 5.0 * pitch + cards;
        if full {
            assert!(end <= FOOT - 32.0 && ph == PILL_H, "{rows:?}: {end} {ph}");
        } else {
            // every card: the pills at the least pitch, the list scrolls
            assert!(pitch < LEAST_PITCH, "{rows:?}: {pitch}");
        }
    }
    let m = super::super::continue_screen::tests::with_saves(2);
    // B816c: the Clubhouse puts Match first and Continue last among its tiles
    assert_eq!(m.main_rows()[0], Local);
    assert!(m.main_rows().contains(&Continue));
}

/// M135: with every card up (Continue, Update, Mod updates) the pills close up and shrink so the last card still
/// clears Quit; with fewer, the pitch is as before (46).
#[test]
fn cards_clear_quit() {
    use Row::*;
    let base = [Local, Online, Mods, Settings, Extras];
    for (cards, want) in [(vec![], 46.0), (vec![Update], 46.0), (vec![ModUpdates], 46.0), (vec![Continue, ModUpdates, Update], 0.0)] {
        let mut rows: Vec<Row> = cards.iter().filter(|r| **r == Continue).copied().chain(base).chain(cards.iter().filter(|r| **r != Continue).copied()).collect();
        rows.push(Quit);
        let (pitch, ph) = pitch(&rows, FOOT - 32.0 - TOP);
        if want > 0.0 {
            assert_eq!(pitch, want, "{cards:?}");
        }
        let end = TOP + 5.0 * pitch + cards.iter().map(|r| if *r == Continue { CONTINUE_H + 10.0 } else { UPDATE_H + 8.0 }).sum::<f32>();
        assert!(end <= FOOT - 32.0 && (24.0..=PILL_H).contains(&ph), "{cards:?}: {end} {ph}");
    }
}

/// B808: the list menu's Continue card line and panel words say what Continue does, never the saved match's
/// players or score.
#[test]
fn continue_is_generic() {
    let m = super::super::continue_screen::tests::with_saves(2);
    let n = m.saved.list.len();
    for s in [super::super::clubhouse::continue_tagline(n), continue_words(n), continue_words(1)] {
        assert!(!s.contains("Carol") && !s.contains("Will") && !s.contains("30-15") && !s.contains("6-4"), "{s}");
    }
    assert!(continue_words(2).contains("2 games are saved"));
}

/// B840: moving down a long list keeps the cursor's row centred, rows showing above and below; at the first and
/// last rows the list holds at its ends with no blank past them; a mouse resting in it keeps it where it stood.
#[test]
fn scrolled_keeps_the_cursor_centred() {
    let hs = [30.0; 20];
    let room = 150.0; // five rows
    let shown = |shift: f32| (0..20).filter(|&i| i as f32 * 30.0 >= shift - 0.5 && i as f32 * 30.0 + 30.0 - shift <= room + 0.5).collect::<Vec<_>>();
    assert_eq!(list_shift(&hs, 0, room, None), 0.0);
    assert_eq!(list_shift(&hs, 2, room, None), 0.0, "held at the top");
    for sel in 2..=17 {
        let rows = shown(list_shift(&hs, sel, room, None));
        assert_eq!(rows, (sel - 2..=sel + 2).collect::<Vec<_>>(), "row {sel} centred");
    }
    assert_eq!(list_shift(&hs, 18, room, None), 450.0, "held at the foot");
    assert_eq!(list_shift(&hs, 19, room, None), 450.0);
    assert_eq!(shown(450.0).last(), Some(&19));
    // uneven rows: still whole rows, the chosen one on view
    let hs = [30.0, 50.0, 30.0, 30.0, 50.0, 30.0, 30.0, 50.0, 30.0];
    for sel in 0..hs.len() {
        let sh = list_shift(&hs, sel, 140.0, None);
        let top: f32 = hs[..sel].iter().sum();
        assert!(hs.iter().scan(0.0, |y, h| { *y += h; Some(*y - h) }).any(|s| s == sh), "{sel}: {sh}");
        assert!(top >= sh && top + hs[sel] - sh <= 140.5, "{sel}: {sh}");
        assert!(sh <= 330.0 - 140.0 + 50.0, "{sel}: no blank past the foot");
    }
    // pointing: stays put while the hovered row shows
    let hs = [30.0; 20];
    assert_eq!(list_shift(&hs, 8, room, Some(150.0)), 150.0);
    assert_eq!(list_shift(&hs, 4, room, Some(150.0)), 120.0);
    assert_eq!(list_shift(&hs, 19, room, Some(900.0)), 450.0);
}
