use super::*;

/// A copy without one of the saves empties it here (that install never made it), so the two installs end up alike.
#[test]
fn missing_saves_are_emptied() {
    let f: Files = [("career".to_string(), "{\"Ann\":{}}".to_string())].into();
    let got: Vec<_> = texts(&f).collect();
    assert_eq!(got, [("challenge", String::new()), ("gauntlet", String::new()), ("career", "{\"Ann\":{}}".to_string())]);
}
