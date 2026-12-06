//! F59: the day's computer players drawn from the store's catalog too.

use super::store_foes::{StoreFoe, catalog, fallback, lineup};
use super::super::gauntlet::Char;
use super::*;

fn foe(author: &str, id: &str, costumes: usize) -> StoreFoe {
    StoreFoe { id: id.into(), key: format!("{author}/{id}"), name: id.to_uppercase(), costumes, style: 0 }
}

fn fixed() -> Vec<StoreFoe> {
    (0..40).map(|i| foe("someone", &format!("char_{i:02}"), 1 + i % 4)).collect()
}

/// One date gives the same players from a fixed catalog (in any order), another date others; each tier's player and
/// its doubles partner all different, costumes in range; F79: all of them store characters, and an empty catalog the
/// Modded daily's own stock draw.
#[test]
fn daily_store_same_date_same_picks() {
    let cat = fixed();
    let a = lineup("20261201", &cat);
    let mut rev = cat.clone();
    rev.reverse();
    assert_eq!(a, lineup("20261201", &rev), "the catalog's order doesn't matter");
    assert_ne!(a.foes, lineup("20261202", &cat).foes);
    assert_eq!((a.foes.len(), a.pairs.len()), (TIERS, TIERS));
    let mut all: Vec<&Char> = a.foes.iter().chain(&a.pairs).map(|f| &f.0).collect();
    all.sort_by_key(|c| format!("{c:?}"));
    all.dedup();
    assert_eq!(all.len(), 2 * TIERS, "{a:?}");
    for (c, k) in a.foes.iter().chain(&a.pairs) {
        let Char::Mod(id) = c else { panic!("F79: a disc character in the Modded lineup: {a:?}") };
        assert!(*k < cat.iter().find(|f| f.id == *id).unwrap().costumes);
    }
    assert_eq!(a.store.len(), 2 * TIERS, "{a:?}");
    // the Modded daily's own stock draw with no catalog (the store not reached), not the Stock daily's
    let stock = lineup("20261201", &[]);
    assert_eq!(stock, fallback("20261201"));
    assert_eq!(stock.foes, tiers_for("20261201", true).iter().map(|t| (Char::Disc(t.foe.0), t.foe.1)).collect::<Vec<_>>());
    assert_eq!(stock.pairs, team_pairs_for("20261201", true).into_iter().map(|(c, k)| (Char::Disc(c), k)).collect::<Vec<_>>());
    assert_ne!(stock.foes, tiers("20261201").iter().map(|t| (Char::Disc(t.foe.0), t.foe.1)).collect::<Vec<_>>());
}

/// F79: a catalog smaller than the day's ten places: still only store characters, a tier's two players never the same
/// character while there are two, and one character alone on another costume beside itself.
#[test]
fn daily_store_small_catalog_only_store_characters() {
    for n in [1, 2, 3, 5, 9] {
        let cat: Vec<StoreFoe> = (0..n).map(|i| foe("someone", &format!("char_{i:02}"), 2)).collect();
        let l = lineup("20261204", &cat);
        assert_eq!((l.foes.len(), l.pairs.len(), l.store.len()), (TIERS, TIERS, n), "n {n}: {l:?}");
        assert!(l.foes.iter().chain(&l.pairs).all(|(c, k)| matches!(c, Char::Mod(_)) && *k < 2), "n {n}: {l:?}");
        for t in 0..TIERS {
            if n > 1 {
                assert_ne!(l.foes[t].0, l.pairs[t].0, "n {n} tier {t}");
            } else {
                assert_ne!(l.foes[t], l.pairs[t], "tier {t}");
            }
        }
    }
}

/// A store character that can't be fetched becomes a stock character of the day, never one already playing.
#[test]
fn daily_store_failed_fetch_falls_back_to_stock() {
    let mut l = lineup("20261201", &fixed());
    let gone: Vec<String> = l.store.iter().map(|f| f.id.clone()).collect();
    for id in &gone {
        l.stock_for(id);
    }
    assert!(l.foes.iter().chain(&l.pairs).all(|f| matches!(f.0, Char::Disc(_))) && l.store.is_empty(), "{l:?}");
    let mut all: Vec<&Char> = l.foes.iter().chain(&l.pairs).map(|f| &f.0).collect();
    all.sort_by_key(|c| format!("{c:?}"));
    all.dedup();
    assert_eq!(all.len(), 2 * TIERS);
    let mut again = lineup("20261201", &fixed());
    for id in &gone {
        again.stock_for(id);
    }
    assert_eq!(l, again, "the fallback is seeded by the date too");
}

/// The catalog: characters on the store's main and (F79) its open uploads alike, no court or joke character, one per
/// id.
#[test]
fn daily_store_catalog_of_the_listing() {
    use crate::modstore::{Entry as StoreEntry, Kind as ModKind, Meta};
    let e = |author: &str, id: &str, verified: bool, kind: ModKind, source: &str| StoreEntry {
        meta: Meta { id: id.into(), name: id.into(), author: author.into(), source: source.into(), kind, costumes: Some(3), ..Meta::default() },
        rev: if verified { "main".into() } else { "refs/pr/9".into() },
        verified,
    };
    let list = vec![
        e("b", "ace", true, ModKind::Character, "Golf"),
        e("a", "ace", true, ModKind::Character, "Golf"),
        e("a", "new", false, ModKind::Character, "Golf"),
        // F79: an open upload of a character on main: main's copy kept, whatever its key's order
        e("0", "ace", false, ModKind::Character, "Golf"),
        e("a", "court", true, ModKind::Court, ""),
        e("a", "joke", true, ModKind::Character, crate::mods::JOKE),
    ];
    let c = catalog(&list);
    assert_eq!(c.iter().map(|f| (f.key.as_str(), f.costumes)).collect::<Vec<_>>(), [("a/ace", 3), ("a/new", 3)]);
}

/// The Daily page with the store listed: the day's draw has store characters, the cards name them, and Play on a
/// tier with one not installed queues its download instead of opening the roster (the tier waits, the page says so).
#[test]
fn daily_store_page_downloads_before_the_tier() {
    let mut m = Menu::default();
    let mut out = vec![];
    m.daily_open(&mut out);
    m.net.daily.modded = true;
    let cat = fixed();
    let day = m.net.daily.saved.day.clone();
    let mut l = lineup(&day, &cat);
    // a store character on tier 1
    l.foes[0] = (Char::Mod(cat[0].id.clone()), 0);
    l.store.insert(0, cat[0].clone());
    m.net.daily.saved.lineup = Some(l);
    m.net.daily.drawn = true;
    assert_eq!(m.daily_shown(0)[0].name, "CHAR_00");
    assert_eq!(m.daily_shown(0)[0].who, None, "not installed here");
    // the store doesn't list it (this test's listing is empty): replaced by a stock character at once, the roster up
    m.sel = PLAY_ROW;
    m.daily_step(Press { ok: true, ..Press::default() }, &mut out);
    assert!(m.net.daily.fetch.is_none());
    assert!(matches!(m.daily_lineup().foes[0].0, Char::Disc(_)));
    assert_eq!(m.screen, Screen::Chars);
}

/// Play on a tier whose store character isn't here: its download queued through the Mods page, the page saying so and
/// taking no Play meanwhile; a failed download becomes a stock character and the roster opens for the tier; one that
/// installs is brought in by a Reload first.
#[test]
fn daily_store_download_then_roster() {
    use crate::modstore::{Entry as StoreEntry, Meta};
    let listed = |id: &str| StoreEntry { meta: Meta { id: id.into(), name: id.to_uppercase(), author: "someone".into(), costumes: Some(2), ..Meta::default() }, rev: "main".into(), verified: true };
    for ok in [false, true] {
        let mut m = Menu::default();
        let mut out = vec![];
        m.daily_open(&mut out);
        m.net.daily.modded = true;
        m.store_listed(vec![listed("char_00")]);
        let day = m.net.daily.saved.day.clone();
        let mut l = lineup(&day, &[]);
        l.foes[0] = (Char::Mod("char_00".into()), 1);
        l.store.push(foe("someone", "char_00", 2));
        (m.net.daily.saved.lineup, m.net.daily.drawn) = (Some(l), true);
        (m.screen, m.sel) = (Screen::Online, 0);
        m.daily_step(Press { ok: true, ..Press::default() }, &mut out);
        assert_eq!(m.screen, Screen::Online, "the tier waits on the download");
        assert!(m.daily_fetch_note().unwrap().contains("CHAR_00"), "{:?}", m.daily_fetch_note());
        m.daily_step(Press { ok: true, ..Press::default() }, &mut out);
        assert_eq!(m.screen, Screen::Online, "no Play while it downloads");
        m.store_finished("someone/char_00", if ok { Ok("CHAR_00".into()) } else { Err("can't reach the store".into()) });
        m.daily_store_frame(&mut out);
        assert!(m.net.daily.fetch.as_ref().is_some_and(|f| f.reloading));
        m.store_reloaded();
        m.daily_store_frame(&mut out);
        // (this test's roster never gets it: it's a stock character either way, the roster up)
        assert!(m.net.daily.fetch.is_none());
        assert!(matches!(m.daily_lineup().foes[0].0, Char::Disc(_)), "ok {ok}");
        assert_eq!(m.screen, Screen::Chars, "ok {ok}");
    }
}
