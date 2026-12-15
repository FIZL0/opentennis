# F121 Loading screens can show every hint in Fun Time and Challenge

Loading-screen hints (`HintMode::lists` in `crates/hst/src/loading.rs`) now reach every disc hint in more modes.
Order is unchanged: welcome hint first, then the first list in order, then a random unseen hint from the second
list, then a random one from both. The picker still takes one random number, as before, so the sim RNG is untouched.
Lists stay sorted ascending, so the same random number can now land on a different hint in the second-list draw.

- Fun Time: the second list was `[4,5,6,11,12,13,15,28,29,30,31,35,37]`. It is now every hint 1–37 not in its first
  list `[1,2,3,7]`, except 32 (announcers), 33 (don't give up) and 34 (Training). That adds 8, 9, 10, 14, 16–27, 36.
  The doubles pair 28/29 stays, since Fun Time's original list already had them (overrides stay where they are).
- Challenge: the second list gains 36 (tie breaks). Its overrides 28/29/32/33 stay as overrides only, and 34 stays
  Training-only.
- Training: unchanged.

9 and 10 are in the Fun Time list even though the brief's example list left them out. Its rule ("every hint not in
the first list, minus the overrides") includes them, and the check requires every hint 1–37 except overrides to be
reachable.

Test: new `every_hint_reachable` unit test in `loading.rs`. It checks that Fun Time reaches every 1–37 except the
overrides, that Challenge reaches exactly all but the overrides, and that Fun Time's second list equals the rule.
`tools/check.sh -p hst loading`: 7 tests passed.

## Not verified / not 1:1

- This is a deliberate departure from the original's hint lists (user decision, 2026-12-09), so there is no PINE check.
- I did not see the new hints on screen in a running build; only the unit test covers them. The pick logic is pure,
  and the images are the same disc hints already shown elsewhere.
