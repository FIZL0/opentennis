# B887 — cut-away films from inside court objects on Alpine Heights (FINAL)

## Report
- User screenshot `context/notes/uploads/20261203-155055-image.png`, paused at the post-point cut-away on Alpine
  Heights: a dark mass over the top of the frame. B303's in-front hide only covered models from the tree and prop
  folders, so court objects were never tested.
- Bug report `context/notes/bug-reports/bug-report-20261203-205432.zip`: its replay diverges (B888), so the view was
  reproduced with HST_EYE instead of the recorded moment.

## Search
- Alpine Heights (disc court 6) has no billboards. Every knock-over object B303 had in mind is in the *structure*
  folder, so B303's NearBox never applied to them: the brown lattice panels (`k-pblu-table`), `k-miniguard`, the
  carved horses (`k-horse`/`k-horse2`), the umpire chair `w-shpn` beside the right net post, the `kdram` drums and the
  `resthouse` building. Found with a temporary dump of placed boxes (removed).
- B654's logged cut-away from beside the right net post (eye 6.285, -1.187, 0.219) sits inside the umpire chair's box.
- Brightening the user's screenshot shows a skin/tan slab across the top and an ∧-shaped limb at the bottom left: a
  body right at the lens. The walking spectators stand behind the far baseline among the lattice panels, where a
  player who ends a point off court goes. An HST_EYE view 0.9 m behind one (eye 1.95, -1.0, 21.3) fills the left of
  the frame with the spectator's body, like the report. Most likely the model in the user's frame: a walking
  spectator (not proven, see below).

## Fix
- Structures and billboards get NearBox plus a new `CutawayOnly` marker (`main.rs` `load_court`).
- The court's people (umpire and walking spectators) get a NearBox from their rig's joint positions
  (`Npcs::people` in `play/npcs.rs`), refreshed each frame only while a cut-away is on screen
  (`net_hide::figure_boxes`).
- `hide_around_eye` tests CutawayOnly boxes only while `Director::on_screen()`. Its M157 skip also reruns when a
  NearBox changes and when the cut-away state flips.
- Cut-away-only because Grand Palais' match camera stands inside an end house (B185): hiding a whole building there
  would pop in the match camera.
- Trigger creatures are left out: their idle rigs carry joints hundreds of metres away (boxes up to ~1190 m), which
  would hide them in every cut-away.
- Test: `net_hide` `props_in_front` gained the umpire chair box against the net-post cut-away (hidden) and against
  the match camera (not hidden), plus the CutawayOnly gating.
- Presentation only: no sim state, RNG or timing touched.

## Shots (court 6, `--play`, HST_EYE; before | after)
- Built with a temporary change that counts HST_EYE as a cut-away; reverted.
- `context/b887/walker_before_after.jpg`: spectator body filling the left of the frame → gone.
- `context/b887/table_before_after.jpg` and `table2_before_after.jpg`: a spectator at the frame edge and lattice
  panels 2+ m ahead stay drawn (outside the r/2 reach, as B303's rule).
- `context/b887/post_before_after.jpg`: net-post view. The chair is out of frame there; the net post is the net's own
  hide, which needs a real cut-away.

## Not verified / not 1:1
- The user's exact moment is not reproduced: the bug report's replay diverges until B888 lands. The model in their
  frame is inferred (a spectator's body) from the brightened screenshot and the reproduced views, not proven.
- Not compared with the original (PCSX2). The original's cut-aways have no obstacle check (B303), so it likely shows
  these models in front of the lens too; the hide is our addition, judged by eye.
- The after shots used HST_EYE with a temporary build that treats it as a cut-away, not a live post-point cut-away.
- A person's box is the box of their joints. Flesh beyond the joints is covered only by the test's r/2 reach (≥0.5 m),
  so a limb poking further out could be missed.
- Trigger creatures (animals) are not hidden (see above).
