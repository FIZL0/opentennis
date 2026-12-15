use super::super::super::name_tags::{Kind, Names};
use super::*;

/// Every board a doubles match of CPUs can show is rehearsed: the point boards' "COM" tags and the game/set
/// boards' ribbons (empty: their character's name).
#[test]
fn rehearses_every_board() {
    let got = boards(4, &[4, 4, 4, 4], None, &hst_sim::score::Score::default(), 2, [6, 10]);
    let looks: Vec<(String, bool)> = got.iter().flatten().map(|p| p.look()).map(|(t, k)| (t.to_string(), matches!(k, Kind::Ribbon(_)))).collect();
    assert!(looks.contains(&("COM".to_string(), false)), "{looks:?}");
    assert!(looks.contains(&(String::new(), true)), "{looks:?}");
}

/// A named player's name reaches the rehearsed plates (as a tag, pill name or ribbon).
#[test]
fn rehearses_names() {
    let names = Names::parse("ANNA,BO");
    let got = boards(2, &[0, 1], Some(&names), &hst_sim::score::Score::default(), 2, [6, 10]);
    for name in ["ANNA", "BO"] {
        assert!(got.iter().flatten().any(|p| p.look().0 == name), "{name}");
    }
}
