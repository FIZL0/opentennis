# B1098: online lobby's top bar and strip arrows bigger on phones

## Reproduced: yes

- Before shots in `context/b1098/before/`: `lobby.png`, `lobby-guest.png`, `lobby-hosting.png`, taken with `HST_TOUCH=1 HST_MENU=lobby HST_SIZE='874 402' tools/shot.sh`. 874x402 is an iPhone 16 Pro's logical view, on its side.
- The Settings, Copy link, Public, code and Doubles pills were about 30 px tall in the 643 px shot (30 mockup px). The strip's < > arrows were the size of the value text.
- New test `the_top_bar_pills_are_as_tall_as_back_on_a_phone` in `crates/hst/src/play/main_menu/online/lobby_phone_tests.rs` failed on main: "pill ... 18.67 tall, Back 24.89" (menu units).

## What changed

- `settings_pill::phone_scale(m)`: the select's B1079 pill growth (40/30 on a phone-wide touch view, else 1).
- Lobby top bar (`lobby_bar`): on a phone every button is as tall as the select's Back pill (40 mockup px).
  - Their widths and words grow too, but only as far as the row has room (`lobby_bar_scale`). At the lobby's real Menu Size on a notched phone (135%), the row fits about 1.08x wider.
  - Height always grows. It fits the top bar (40 of 44.8 units).
- The code pill's narrowest place now follows the bar's height (`code_least`): two heights and a bit, so the code still draws.
  - The first after shot lost the code entirely. The place was exactly two heights, and the corner pill draws nothing narrower.
- The Settings pill's words shrink to fit across when its pill is not widened as much as it is tall.
- Strip < > arrows (`frame::strip`) are drawn phone_scale bigger, centred on the value's line. This also reaches the local select's strip, since it is the same code.
- Tablets (4:3) and non-touch: unchanged. Test `a_tablet_keeps_the_mockup_pills`.
- Tests: lobby top bar pills are at least 90% of Back's height, inside the view, clear of each other, the title tab and the cards, and the code place is at least two heights. Covered at 874x402 with and without notch insets, 852x393 notched, Menu Size 100% and 140% (after the lobby's own step-down), host, guest, and online select.

## After shots

- `context/b1098/after/lobby.png`, `lobby-guest.png`: all pills about 40 px, code K7QX shown, arrows bigger.
- `chars.png` (in `context/b1098/after/`): local select.

## Not verified / not 1:1

- Menu/front-end only, ours to design: there is no original to match. No gameplay, sim or timing touched.
- Not tried on a real phone. Checked with `HST_TOUCH=1` shots at the phone's logical size, and with unit tests only.
- On screen the lobby's pills look a little smaller than the local select's Back. The lobby steps its whole Menu Size down to fit (B975), so they are equal in mockup units, not in pixels.
- On a tight row (notched phone at big Menu Size) the pills are full height but less widened. The code pill drops its status dot and chip first. The Settings pill's words are a little smaller than the select's.
- The code-place check in the test is geometric (place at least two heights). Tests have no text width, so whether the code actually draws is only shown in the after shot.
