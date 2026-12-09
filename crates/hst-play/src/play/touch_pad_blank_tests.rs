//! B952: no blank buttons on a menu's touch pad.

use super::{FACE, SQUARE, hidden_with};

/// On a menu, a shoulder row button with no word (it does nothing on that page) is off the pad; the face buttons
/// stay (their symbols show); in a match only □ goes, a blank shoulder button stays where the player's thumb expects it.
#[test]
fn blank_shoulder_buttons_hide_on_menus() {
    // the online lobby's words: ✕ Change Character, ○ Back, L1 / R1 Costume, Select Hand, Start nothing
    let words: [String; 8] = ["Change Character", "Back", "", "", "Costume", "Costume", "Hand", ""].map(String::from);
    let menu: Vec<usize> = (0..8).filter(|&k| hidden_with(false, &words, k)).collect();
    assert_eq!(menu, vec![7], "only Start, blank, is off a menu's pad");
    assert!((0..FACE).all(|k| !hidden_with(false, &[const { String::new() }; 8], k)), "face buttons stay on a menu");
    let play: Vec<usize> = (0..8).filter(|&k| hidden_with(true, &words, k)).collect();
    assert_eq!(play, vec![SQUARE], "in a match only □ is off the pad");
}

/// Every pad button is wholly on the window on phones on their side (B952: "every button fully on screen").
#[test]
fn pad_buttons_on_screen() {
    use bevy::math::Vec2;
    for (w, h, safe) in [(852.0, 393.0, [59.0, 0.0, 59.0, 21.0]), (852.0, 393.0, [0.0, 59.0, 0.0, 34.0]), (874.0, 402.0, [0.0; 4]), (1280.0, 720.0, [48.0, 0.0, 48.0, 20.0])] {
        for z in super::pad_zones(Vec2::new(w, h), safe) {
            assert!(z.min.x >= -0.01 && z.min.y >= -0.01 && z.max.x <= w + 0.01 && z.max.y <= h + 0.01, "{w}x{h} {safe:?}: {z:?}");
        }
    }
}

/// B1031: the main menus (no match on) take a tap on every option, so the whole shoulder row is off the pad there,
/// words or not; the pause over a match keeps the ones with words, and a match keeps its row.
#[test]
fn main_menus_have_no_shoulder_row() {
    let words: [String; 8] = ["Choose", "Back", "", "", "Online on/off", "Online on/off", "", "Settings"].map(String::from);
    let shown = |play: bool, in_match: bool| {
        let mut w = words.clone();
        super::menu_row_off(&mut w, play, in_match);
        (FACE..8).filter(|&k| !hidden_with(play, &w, k)).collect::<Vec<_>>()
    };
    assert_eq!(shown(false, false), Vec::<usize>::new(), "main menu: no shoulder row");
    assert_eq!(shown(false, true), vec![4, 5, 7], "pause: the row's buttons with words stay");
    assert_eq!(shown(true, true), vec![4, 5, 6, 7], "match: the whole row");
}
