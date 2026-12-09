# T70: `flags_carry_the_umpire_mod_id` doesn't grow; it was blamed, not guilty

The run's memory watch (2026-12-06, same event family as T48-T59, T65-T68, see T58's journal) ended the hst-play
test binary in slot s3 at about 8 GB and listed `play::netplay::tests::flags_carry_the_umpire_mod_id`
(crates/hst-play/src/play/netplay.rs) as running. It was filed as T70.

## Findings

- Code read: the test builds a 2-seat singles Room with umpire 2 and an umpire mod (an id and a name). It calls
  `flags` once and checks --umpire is 2 and --umpire-mod-id is the mod's id. Then it sets vanilla and calls `flags`
  again, checking the mod id is gone. `flags` is a pure function. It iterates the room's seats (2) and a fixed
  match-slot order (2 or 4 entries), pushes about 20 strings, and the umpire mod adds one fixed pair of strings.
  There is no loop that can run unbounded, and no World, disc, mods folder, network or clock. Nothing to bound, so no
  code was changed.
- Measured (debug test binary at main 79b95711, peak RSS via getrusage of the child):
  - this test alone: 41-42 MB over 3 runs, each finished in 0.00 s;
  - the 6 `netplay::tests::flags_*` tests together: 42 MB, 0.00 s.
- Conclusion: the 8 GB was the whole hst-play binary with its heavy tests overlapping while other slots built (the
  per-test peaks T58 measured). This test was only the one running when the watch fired. The fix is T123 (still
  open: a shared lock so at most one or two heavy hst-play tests run at once). No new task filed.

## Not verified / not 1:1

I did not reproduce the 8 GB of the s3 run, which ran the full binary alongside other slots' builds. I measured only
this test alone, repeated, and its `flags_*` siblings. No gameplay or test behaviour changed, so there is nothing to
check against the original.
