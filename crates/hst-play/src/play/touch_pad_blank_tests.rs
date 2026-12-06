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
