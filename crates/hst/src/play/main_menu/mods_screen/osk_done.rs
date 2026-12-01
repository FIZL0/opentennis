//! B802: the Mods page's search keys finish on Start, as on their Done key.
use super::super::{Dev, Menu, Press, Screen, osk, pointer};

/// Start closes the keys with the text kept, as the Done key does, never typing the key under the cursor.
#[test]
fn start_closes_the_mods_search() {
    let start = Press { ok: true, name: true, ..Press::default() };
    for (sel, k) in [(osk::START, start), (osk::DONE, pointer::OK)] {
        let mut m = Menu { screen: Screen::Mods, ..Menu::default() };
        m.add.b.search = "tennis".into();
        m.add.b.osk = Some(sel);
        m.step(Dev::Keys, k);
        assert_eq!((m.add.b.osk, m.add.b.search.as_str()), (None, "tennis"), "{sel}");
    }
}
