use super::*;

/// B1093: every word the pad shows in a match is one the loading screen bakes ([`MATCH_WORDS`]), with or without the
/// camera and replay words, so none is made mid-match.
#[test]
fn match_words_are_baked_under_the_loading_screen() {
    let bind = crate::play::controls::Bindings::default();
    for (camera, replay) in [(false, false), (true, false), (false, true), (true, true)] {
        for w in labels(&[], true, camera, replay, &bind) {
            assert!(w.is_empty() || MATCH_WORDS.contains(&w.as_str()), "{w:?} not baked");
        }
    }
    let all = labels(&[], true, true, true, &bind);
    assert!(all.iter().any(|w| w == "Replay") && all.iter().any(|w| w == "Emote"), "{all:?}");
}
