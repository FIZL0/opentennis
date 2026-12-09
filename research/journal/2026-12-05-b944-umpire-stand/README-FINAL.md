# B944 — the umpire stand hides only with the umpire

Report (user, when filed): "floating umpire, dont cull umpire stand in replays". The umpire floated because the umpire
stand was hidden on its own.

## Finding

- In-app instant replays are off (`instant_replay.rs`: REPLAYS is `cfg!(test)`, user 2026-10-12). During a replay the
  cut-away director has no shot, and nothing in the replay path hides the stand. `cull.rs` (frustum culling of
  character and effect meshes) does not touch court structures.
- What the user saw was the post-point cut-aways (close-ups) since B887. `net_hide` hides court structures and
  billboards (CutawayOnly NearBox) whose box comes in front of a cut-away's lens. The court's people (umpire, walkers)
  are tested separately, against their own joint boxes.
- On every disc court the umpire chair is a category-19 "structure" (shinpandai, shinpan, w-shpn, c08-touboku, and
  court 3's barrel01). A lens low beside the chair, under her seat, hides the chair while her box is out of reach, so
  she floats. The chair list was probed from the disc layouts (court N, category-19 structure under npc15, the
  umpire creature).

## Reproduced

Yes, at unit level: `a_low_lens_by_the_chair_misses_the_umpire` (net_hide.rs). Alpine Heights' chair box and a seated
umpire's box, with a lens 0.5 m up beside the chair: `in_front` hits the chair, not her.

## Fix

- New systems `stand_with_umpire` and `hide_together` in net_hide.rs, run after `hide_around_eye`. The umpire's stand is
  the cut-away-only box (none of the court's people, so never a walker) that holds her seat's ground spot (middle of
  her box), nearest one if several.
- The stand takes the umpire's in-front hide: it is never hidden on its own, only while she is (a lens low beside the
  chair now shows both).
- B887's net-post close-up (lens inside the chair) also has the umpire in front of the lens, so both still hide there.
- Added `Npcs::umpire()` and `EyeHidden::has(pass)`.
- The new test `the_umpires_stand_hides_only_with_her` also asserts the bug state before the link runs (chair hidden
  alone).

## Decision

"Never cull the stand" was read as "the stand goes with the umpire" (the brief's own words). The stand copies the
umpire's hide. A first version hid both when either was in front (OR); the spec review pointed out that this still
culled the stand and hid the umpire more often, so it was changed to follow her alone.

## Checks

- `tools/check.sh -p hst-play net_hide`: 8 passed.
- `tools/check.sh -p hst-base shadow`: 12 passed.

## Not verified / not 1:1

- The task asked for a test through a replay camera. In-app replays are off, so the test drives the hide flags
  directly (the cut-away test hits the chair alone, then the link), not a replay or cut-away camera from a match.
- Only the in-front (cut-away) hide is linked. The chairs are never "buried" candidates (their placement code's third
  character is '0'), and a court mod's gimmick hide (NearPiece) is the mod's own.

- No `--shot` of a replay. In-app replays are off, and a `--shot` cannot be timed to a post-point cut-away: HST_EYE
  moves the camera but does not count as a cut-away, so the cut-away-only hide never runs. The proof is the unit test
  only. Someone should look at the close-ups in a match.
- The umpire's box in the tests is an estimate of her seated joints (from her placement at 1.77 m on court 6), not read
  from a running match.
- A court mod's own chair (B433) is not a layout structure. If no cut-away-only box holds her seat, nothing is linked.
- Rendering and presentation only (PLAN: cut-aways only have to feel right). No oracle needed.
