# B945 — spamming emotes restarts them (online lobby)

## Report

Spamming emotes in the online lobby restarts them. A new emote should wait until the current one has finished, as in a match.

## Investigation

- The lobby / "Ready to play?" emote code (`crates/hst/src/play/main_menu/plate_emote.rs`) already drops a second flick while a card's emote is waiting or playing (since B460; test `a_seats_flick_waits_for_its_last`).
- Live check with a temporary trace (removed afterwards) on `HST_MENU=confirm` (local "Ready to play?", same code as the lobby), 16 emote keys 0.2 s apart: the first played (`gu_set`, 100 frames), the next 8 presses were logged busy and dropped, and the next one played once the first had played out.
- On `HST_MENU=lobby` the first emote also played out unrestarted. The fixture lobby's "Download Golf?" question then covers the screen, so a full spam run there was not possible (the question takes the keys).
- Found a real restart path on the character select (online shares its emotes over the lobby channel):
  - The right stick's up/down there plays the card's win/loss (`previews.rs` `buttons`). It only waited for its own voice line, not for a plate emote playing.
  - A plate emote (stick left/right) did not wait for a win/loss playing.
  - Either one cut the other and restarted the card's motion. With Emote Voices off, or a mod clip with no line, even win/loss spam restarted.
- Before the fix: new test `a_card_mid_reaction_takes_no_other` failed on main's code ("the win waits for the emote to end": motion 0x2e replaced 0x2c).

## Fix

One shared rule, `plate_emote::reacting`: a card whose model is in one of its reactions (an emote, the win, or the loss) that has not played out takes no other reaction. "Played out" means the take's end, or for a mod clip, until it stops moving. Meanwhile the plate emote's flick and the select's win/loss press are dropped (ignored, not queued).

After the fix: the test passes. `tools/check.sh -p hst plate_emote`: 352 passed.

## Reproduced

No. On the online lobby screen itself the existing gate held in my runs. The restart that reproduced and was fixed is on the character select (also online). Someone should try spamming emotes in an online lobby with a controller.

## Not verified / not 1:1

- The online lobby proper with two real peers was not run (needs two machines or peers). The receiving peer's path uses the same gate.
- A lobby-screen spam run was blocked by the fixture lobby's download question.
- Menu emotes are ours (front-end), with no original to match. "As in a match" is taken as: ignore presses until the motion has played out.
