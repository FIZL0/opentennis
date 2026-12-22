//! F71f: the Human-like CPU's dials and levels (`hst_sim::bot::dials`).

use hst_sim::bot::dials::Level;
use hst_sim::bot::head::TacticsDepth;

#[test]
fn each_level_is_sharper_than_the_last() {
    for w in Level::ALL.windows(2) {
        let (a, b) = (w[0].dials(), w[1].dials());
        assert!(b.read_delay <= a.read_delay && b.read_noise <= a.read_noise, "{w:?}");
        assert!(b.timing_jitter <= a.timing_jitter && b.stick_jitter <= a.stick_jitter, "{w:?}");
    }
    let top = Level::ALL[Level::ALL.len() - 1].dials();
    assert!(top.memory && top.depth == TacticsDepth::NextBall);
    assert_eq!(Level::default(), Level::Club);
}

#[test]
fn level_words_round_trip() {
    for l in Level::ALL {
        assert_eq!(Level::from_word(l.word()), Some(l));
        assert_eq!(Level::from_word(&l.name().to_uppercase()), Some(l));
    }
    assert_eq!(Level::from_word("nope"), None);
}
