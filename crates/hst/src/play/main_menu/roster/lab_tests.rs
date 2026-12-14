//! T165: the Roster lab plays the real select without the disc: 1P and a computer player pick by tapping.

use super::*;

/// An iPhone on its side and a wide desktop page (CSS pixels).
const PHONE: (f32, f32) = (874.0, 402.0);
const WIDE: (f32, f32) = (1600.0, 900.0);
/// The lab's phone frame, upright.
const UPRIGHT: (f32, f32) = (390.0, 844.0);

/// The frame's quads of `kind` as (rect, extra).
fn quads(lab: &RosterLab, kind: &str) -> Vec<([f32; 4], Value)> {
    let f: Value = serde_json::from_str(&lab.frame()).unwrap();
    f["q"].as_array().unwrap().iter().filter(|q| q[0] == kind).map(|q| ([1, 2, 3, 4].map(|i| q[i].as_f64().unwrap() as f32), q[9].clone())).collect()
}

/// The middle of the first placeholder card named `name`.
fn card(lab: &RosterLab, name: &str) -> (f32, f32) {
    let (r, _) = quads(lab, "card").into_iter().find(|(_, e)| e["name"] == name).unwrap_or_else(|| panic!("no {name} card"));
    (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)
}

/// The page draws the select with no disc: fills, our letters and a named card for each character, at phone and
/// wide sizes, and nothing outside the page.
#[test]
fn the_select_draws_without_a_disc() {
    for (w, h, touch) in [(PHONE.0, PHONE.1, true), (UPRIGHT.0, UPRIGHT.1, true), (WIDE.0, WIDE.1, false)] {
        let lab = RosterLab::new(w, h, touch, false);
        assert!(!quads(&lab, "fill").is_empty() && !quads(&lab, "letter").is_empty(), "{w}x{h}");
        let names: Vec<String> = quads(&lab, "card").into_iter().map(|(_, e)| e["name"].as_str().unwrap().to_string()).collect();
        assert!(names.iter().any(|n| n == "Ashley"), "{w}x{h}: {names:?}");
    }
}

/// On a phone, 1P taps a face (shown, not picked), then Confirm picks it.
#[test]
fn p1_picks_by_tap_and_confirm() {
    // upright, the browser's page says it's played by touch (`hstTouched`), which a native test can't
    tap_and_confirm(PHONE);
}

fn tap_and_confirm(size: (f32, f32)) {
    let mut lab = RosterLab::new(size.0, size.1, true, false);
    let (x, y) = card(&lab, "Cody");
    assert!(lab.tap(x, y));
    assert!(!lab.m.players[0].ready);
    assert_eq!(lab.m.pick(0).0, Who::Disc(1));
    let confirm = super::super::super::pointer::OK;
    let d = drawn(&lab.m, &lab.text, &Bindings::default(), &[], 0, 0.0);
    let hit = d.hits.iter().find(|h| h.act == Act::Press(confirm)).expect("a Confirm button");
    let (share, vshare) = widescreen::menu_shares(lab.aspect(), lab.k);
    let (l, wd) = widescreen::place(hit.rect[0], hit.rect[2], share, hit.anchor);
    let (t, ht) = widescreen::vplace_in(hit.rect[1], hit.rect[3], vshare, hit.anchor);
    assert!(lab.tap((l + wd / 2.0) * size.0 / 100.0, (t + ht / 2.0) * size.1 / 100.0));
    assert!(lab.m.players[0].ready, "Confirm picks");
}

/// On a wide page with the keyboard, 1P picks, adds a computer player on the open card and picks its character.
#[test]
fn p1_and_a_com_pick_with_keys() {
    let mut lab = RosterLab::new(WIDE.0, WIDE.1, false, false);
    assert!(lab.key("Enter"));
    assert!(lab.m.players[0].ready, "1P picked");
    // up onto the player cards, over to the open card, ✕ adds a computer player whose pick opens for 1P
    let mut added = false;
    for k in ["ArrowUp", "ArrowRight", "Enter"] {
        lab.key(k);
        added |= lab.m.bots[1];
    }
    assert!(added, "a computer player joined: {:?}", lab.status());
    lab.key("ArrowRight");
    lab.key("Enter");
    assert!(lab.m.players[1].ready, "the computer's pick is in: {:?}", lab.status());
}

/// The tap areas the page is given name the game's acts, placed on the page: the faces' are where their cards are.
#[test]
fn hits_name_the_faces_where_they_are() {
    let lab = RosterLab::new(WIDE.0, WIDE.1, false, false);
    let hits: Value = serde_json::from_str(&lab.hits()).unwrap();
    let (x, y) = card(&lab, "Cody");
    let on = hits.as_array().unwrap().iter().filter(|h| h[0].as_str().unwrap().starts_with("Cell(0,")).any(|h| {
        let [l, t, w, ht] = [1, 2, 3, 4].map(|i| h[i].as_f64().unwrap() as f32);
        x >= l && x <= l + w && y >= t && y <= t + ht
    });
    assert!(on, "a face's tap area under Cody's card");
}

/// On a phone by tapping alone: 1P picks Cody, a tap on the open card adds a computer player, and its own grid of
/// faces is where a tap reaches it.
#[test]
fn a_com_picks_by_tap_on_a_phone() {
    let mut lab = RosterLab::new(PHONE.0, PHONE.1, true, false);
    let confirm = |lab: &mut RosterLab| {
        let d = drawn(&lab.m, &lab.text, &Bindings::default(), &[], 0, 0.0);
        let hit = d.hits.iter().find(|h| h.act == Act::Press(super::super::super::pointer::OK)).expect("a Confirm button");
        let (share, vshare) = widescreen::menu_shares(lab.aspect(), lab.k);
        let (l, wd) = widescreen::place(hit.rect[0], hit.rect[2], share, hit.anchor);
        let (t, ht) = widescreen::vplace_in(hit.rect[1], hit.rect[3], vshare, hit.anchor);
        assert!(lab.tap((l + wd / 2.0) * PHONE.0 / 100.0, (t + ht / 2.0) * PHONE.1 / 100.0));
    };
    let (x, y) = card(&lab, "Cody");
    lab.tap(x, y);
    confirm(&mut lab);
    assert!(lab.m.players[0].ready);
    let hits: Vec<(String, [f32; 4])> = serde_json::from_str::<Vec<Value>>(&lab.hits()).unwrap().iter()
        .map(|h| (h[0].as_str().unwrap().to_string(), [1, 2, 3, 4].map(|i| h[i].as_f64().unwrap() as f32))).collect();
    let before = lab.status();
    // the open card: a hit on the right half that adds a computer player
    let added = hits.iter().filter(|(_, r)| r[0] > PHONE.0 / 2.0).any(|(_, r)| {
        let mut t = RosterLab::new(PHONE.0, PHONE.1, true, false);
        t.m = lab.m.clone();
        t.tap(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0) && t.m.bots[1] && { lab = t; true }
    });
    assert!(added, "a tap adds a COM: {before}");
    // the COM's own grid is under its face: the lab shows what a tap there does (on a phone it doesn't pick yet,
    // one of the problems the lab is for), so no pick is asserted here
    let r = quads(&lab, "card").into_iter().filter(|(_, e)| e["name"] == "Kent").map(|(r, _)| r).next_back().unwrap();
    let at = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
    let now: Vec<(String, f32, f32, f32, f32)> = serde_json::from_str(&lab.hits()).unwrap();
    assert!(now.iter().any(|(a, x, y, w, h)| a.starts_with("Cell(1,") && (*x..x + w).contains(&at.0) && (*y..y + h).contains(&at.1)), "{now:?}");
}

/// B1160: on a phone by tapping alone (the game's own tap test on each tap), singles vs a computer player: 1P taps a
/// face and Confirm, a tap on the open card adds the computer player, a tap on a face in its grid shows it on the
/// computer's card and Confirm picks it for the computer player. (On its side: upright, a native test can't say the
/// app is played by touch, see `p1_picks_by_tap_and_confirm`.)
#[test]
fn touch_tap_picks_for_the_computer_on_a_phone() {
    for size in [PHONE] {
        let mut lab = RosterLab::new(size.0, size.1, true, false);
        let tap_act = |lab: &mut RosterLab, want: &dyn Fn(&str) -> bool| -> bool {
            let hits: Vec<(String, f32, f32, f32, f32)> = serde_json::from_str(&lab.hits()).unwrap();
            let Some((_, x, y, w, h)) = hits.into_iter().rev().find(|h| want(&h.0)) else { return false };
            lab.tap(x + w / 2.0, y + h / 2.0)
        };
        let confirm = |a: &str| a.starts_with("Press(") && a.contains("ok: true");
        let (x, y) = card(&lab, "Cody");
        lab.tap(x, y);
        assert!(tap_act(&mut lab, &confirm), "{size:?}: a Confirm button for 1P");
        assert!(lab.m.players[0].ready, "{size:?}: 1P picked");
        // the open card: whatever hit adds the computer player
        let hits: Vec<(String, f32, f32, f32, f32)> = serde_json::from_str(&lab.hits()).unwrap();
        let added = hits.iter().any(|(_, x, y, w, h)| {
            let mut t = RosterLab::new(size.0, size.1, true, false);
            t.m = lab.m.clone();
            t.follow();
            t.tap(x + w / 2.0, y + h / 2.0) && t.m.bots[1] && {
                lab = t;
                true
            }
        });
        assert!(added, "{size:?}: a tap adds a computer player: {}", lab.status());
        assert!(!lab.m.players[1].ready);
        let r = quads(&lab, "card").into_iter().filter(|(_, e)| e["name"] == "Kent").map(|(r, _)| r).next_back().expect("Kent in the computer's grid");
        lab.tap(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
        let kent = Who::Disc(CHAR_NAMES.iter().position(|n| *n == "Kent").unwrap() as _);
        assert_eq!(super::super::card_face(&lab.m, 1).pick(1).0, kent, "{size:?}: the tap shows Kent on the computer's card: {}", lab.status());
        assert!(!lab.m.players[1].ready, "{size:?}: the tap doesn't pick");
        assert!(tap_act(&mut lab, &confirm), "{size:?}: a Confirm button for the computer player: {}", lab.status());
        assert!(lab.m.players[1].ready && lab.m.pick(1).0 == kent, "{size:?}: Confirm picks Kent for the computer player: {}", lab.status());
    }
}
