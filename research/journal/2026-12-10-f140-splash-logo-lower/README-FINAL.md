# F140: start screen logo lower

## Problem

On the start screen (splash) the logo sat too high. On the 448-unit-high screen its top was at 34 and it spanned 34-237, with the Press prompt at 334. That left a big gap below the logo.

## Change

`crates/hst/src/play/main_menu/splash.rs`, `fit()`: while the whole screen fits, the logo's top is now `(prompt line - logo height) / 2`, so the logo is centred between the top of the screen and the prompt. With the logo 203 high and the prompt at 334, the top is about 65.5.

The B695 short-view rules are kept:

- the top is at least 34 and at least 8 under the view's top;
- the logo shrinks (to 120 high at least) before it comes closer than 24 above the prompt;
- the centring is applied after the shrink.

## Test

New unit test `logo_centred_over_the_prompt` in the tests of `splash.rs`. It checks that the logo is centred at 4:3 with Menu Size 1. For aspects 0.5 to 4 and Menu Sizes 0.5 to 3 it checks that the logo stays at least 24 above the prompt and inside the view.

`tools/check.sh -p hst splash` passes 12 tests, including `slide::tests_splash`.

## Visual check

`tools/shot.sh` with `HST_MENU=press`, at:

- 1280x720 (16:9)
- 960x720 (4:3)
- 1400x500 (short)
- 600x900 (tall)
- Menu Size 150% at 1280x720 and 1400x500

The logo looks balanced at each size and never touches the prompt. On the short window with a big Menu Size it shrinks. Screenshots are in `context/f140/run1/` (not committed).

## Not verified / not 1:1

Nothing was checked against the original. The splash is our own front-end, and PLAN says the front-end does not have to match the original.

On a tall window the logo is centred on the 448-unit screen, not on the whole, taller view. So the space above the logo is larger than the gap to the prompt there. This follows the task's wording: "between the top of the screen and the prompt".
