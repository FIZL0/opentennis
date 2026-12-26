# F154c: touch screens get the card controls under the name, so the card stays usable while scrolled

## Report

On a touch screen, the character select's card had < and > over the portrait, and Favorite in the footer. F154c moves the controls onto the card itself, where a finger can reach them.

- The < and > over the portrait are gone. A row under the character's name has a costume stepper [< shirt 1 >], the hand [Left/Right] and a favorite star (gold when on). The footer no longer has Favorite.
- Scrolled, the card's top folds into a slim strip 34 mockup px high (was 26): face, name, a BEG / INT / EXP pill (none for added characters or Random), then the same controls. The play style is gone from it, per the person's K35 note that it never sits beside the name. On a narrow card the pill goes under the name.
- Footer: count left, Confirm right. On a phone with four cards the count had no room and was left out; it now shortens to "9 of 15".
- Wide two-player cards on touch give the middle zone more room, taken from the portrait and stats.
- A seat on a real controller, and every card off touch, keeps the pills with button art.

## Choice

Each tap area is MIN_TAP (44 pt) high, and 44 pt wide with two cards. With four cards the row is too short for four 44 pt wide taps, so they share it: about 37 pt wide on an 874x402 phone, about 33 pt on a 1024x768 tablet. The previous Favorite button's test required 44 pt there. That test now allows 0.7 of MIN_TAP for four cards under 1200 px wide.

In the slim strip the taps are 44 pt high too: they reach up over the header's empty edge, short of Rename and Leave.

On a narrow phone card the stepper has no room for the shirt picture and reads "< 1 >". A seat on a real controller on a touch screen has no Favorite tap in its footer any more; its own button still does it.

## Code

- `crates/hst/src/play/main_menu/roster/touch_controls.rs` (new), with its tests.
- `crates/hst/src/play/main_menu/roster/touch_band.rs`
- `crates/hst/src/play/main_menu/roster/fav_button.rs`
- `crates/hst/src/play/main_menu/roster/pills.rs`
- `crates/hst/src/play/main_menu/roster/tier.rs`
- `crates/hst/src/play/main_menu/roster.rs`
- `crates/hst/src/play/main_menu/menu_impl.rs`
- `GLOSSARY.md`: the slim strip and touch controls are added.

## Reproduction (tests)

- `tools/check.sh -p hst roster`: 73 passed.
- `tools/check.sh -p hst main_menu`: 965 passed.

## Review

An independent read of the diff against the brief found the slim strip's taps under 44 pt high and tests that sent presses without touching the drawn controls. Both are fixed. The screenshots are from before that fix, which moves tap areas only and draws nothing new. The four-card width stays short, as said above.

## Looked at by eye

Screenshots are in `context/f154c/run1` and `context/f154c/run2` (scratch, not committed), checked against K97:

- Touch at 874x402 with safe insets, and at 1024x768. Two and four cards, whole and scrolled.
- Off touch at 1280x720 and 1024x768. Two and four cards.

The scrolled shots came from a temporary local build that forced the slim strip, since scripted keys keep the card whole. That hook was removed and is not in the commit. The tests cover the fold by scrolling.

## Not verified / not 1:1

- No real finger or device. No iOS Simulator or Android run. Taps were tested by the menu tests' hit areas only.
- The online lobby was not shot.
- Touch at 1024x768 shows a plain purple block above the title and empty bands above and below the screen. This task does not touch the title bar's code. Whether it was there before was not checked.
