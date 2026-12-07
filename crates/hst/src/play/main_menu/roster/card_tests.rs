use super::*;

/// B975 (the user's screenshot: short open cards under the Match header): the seat's number and two lines of words
/// stay inside the card however short it is; a tall card keeps the number over its middle and the words under it.
#[test]
fn an_open_card_keeps_its_number_and_words_inside() {
    let size = 17.0 * PY;
    for lines in [1.0, 2.0] {
        let text_h = size * (1.3 * (lines - 1.0) + 1.0);
        for h in [20.0, 47.0, 60.0, 90.0, 120.0, 300.0] {
            let card = [10.0, 100.0, 150.0, h];
            let p = open_seat_place(card, size, text_h, 64.0 * PY);
            let k = p.size / size;
            assert!(p.big_y >= card[1] - 1e-3, "{lines} lines, {h} high: the number {p:?} over the card's top");
            assert!(p.words_y + text_h * k <= card[1] + h + 1e-3, "{lines} lines, {h} high: the words {p:?} past the card's bottom");
            assert!(p.big >= 0.0 && p.size > 0.0, "{p:?}");
        }
    }
    // a tall card: as before, the number just over the middle, the words just under it, full size
    let p = open_seat_place([0.0, 0.0, 150.0, 300.0], size, size, 64.0 * PY);
    assert_eq!(p, OpenPlace { big_y: 150.0 - 8.0 * PY - 64.0 * PY, big: 64.0 * PY, words_y: 150.0 + 8.0 * PY, size });
}
