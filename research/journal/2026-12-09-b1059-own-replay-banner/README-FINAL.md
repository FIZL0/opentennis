# B1059 — the finish banner around the game's own instant replay

## Task

The finish banner ("Service Ace", "Return Ace", "Smash Ace", "Counter") and its sound show only in the game's own
replay, not also in the live post-point before it. Spec: `research/journal/2026-12-09-b1051-own-replay-reactions/SPEC.md`,
rule R1.

## Finding

B1051's port phase already landed this hold on main. `instant_replay::hold_banner` is called from the replay's
end-of-tick button check. `popups::Finish::hold_banner` drops the banner that the point's tick raised while
`instant_replay::own_coming` holds.

The game decides the replay on the point's own tick, so the dropped banner is never drawn. In the replay, the own
replay is no longer "coming", so the banner rises there as usual.

## Reproduction

Could not show the bug on main's code, because it was already fixed there. Reproduced: no.

## Proof added

- Test: `play::instant_replay::own_banner_tests::the_finish_banner_shows_only_in_the_own_replay`, in the new file
  `crates/hst-play/src/play/instant_replay/own_banner_tests.rs`.
- Two test-only helpers in `popups.rs`: `Finish::banner_up` and `Finish::mark_counter`.
- Setup: a singles bot match (2 games), run plain and with the game's own replay forced on the point's tick at every
  point that allows one.
- Bot rallies never end in an ace. All 8 points were ground-stroke rallies of 3–23 shots. So the test marks each
  rally's last shot from the 3rd on as a counter, which gives the "Counter" banner on every point. That includes the
  replay, which plays the same rally.

Results:

- Plain match: banner up 399 ticks live.
- Forced: 0 ticks live, banner raised 5 times in own replays.
- With the hold call commented out (a stand-in for the code before B1051): the forced run had the banner up 186 ticks
  live, and the test failed ("the finish banner showed live with the game's own replay coming"). Restored, it passes.

Run: `tools/check.sh -p hst-play the_finish_banner_shows_only`

## Not verified / not 1:1

- Not seen in the original. There is no PCSX2 capture of an outright-won point with the own replay forced. The rule is
  read from the original's logic (B1051's spec). Getting a bot ace or counter while forcing the replay over PINE was
  not attempted in this run.
- The banner's sound: the port plays no finish-banner sound yet. The start sound in the system bank (slot 9) is not
  loaded, as noted in `popups.rs`. So there is nothing to hold yet. When that sound is added, it must follow the
  banner: it is raised by the same `point_over`, so the same hold drops it.
- The test reaches the banner through the counter flag only. Service, Return and Smash Ace go through the same raise
  and the same hold, but are not run separately.
