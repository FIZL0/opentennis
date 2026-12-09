# B1048: a missed ping passed a Quickplay lobby over for good

Task B1048. A lone Quickplay lobby's look (crates/hst-base/src/net/thread/merge.rs) passed another lone lobby
over for good after one unanswered ping. On a slow network, two players who pressed Match together could stay
in separate lobbies. Found in T153.

## Reproduced

- First, a behaviour-preserving refactor: the look loop moved into `looks(me, room, passed, boards, lan, answers)`,
  with the list sources and the ping injectable.
- New test `a_missed_ping_is_tried_again_next_look` (crates/hst-base/src/net/thread/merge/tests.rs): lobby "c"
  misses the first ping and answers the second.
- On the old behaviour it failed: `"c" passed over for good after 1 ping(s)` (left: None, right: Some("c")),
  timing out after 5 s.

## Fix

- Each look starts a `skipped` list from `passed` (lobbies whose join failed; still passed over for good in
  quick_host).
- An unanswered lobby is only added to `skipped`, so it is asked again on the next look (LOOK_PAUSE, 10 s).
- After the fix: `tools/check.sh -p hst-base merge` gives TESTS PASSED: 3 tests, including the existing
  two_lone_quickplay_lobbies_merge and the_rule_picks_one_side.

## Choices and cost

- An unparseable lobby ID now also counts as "didn't answer": it is retried each look at no network cost, rather
  than passed over for good.
- A lobby whose host really left gets one ping per look (every 10 s) until its listing goes stale. The pings are cheap.

## Not verified / not 1:1

- Not tried on two real devices over a slow network. Verified only by the unit test with a fake ping.
- Online lobbies are our own addition, not part of the original game, so no 1:1 check applies.
