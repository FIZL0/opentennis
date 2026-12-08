# B1012 — Edit Touch Layout: clusters may move into the safe-area margin

**Report.** User on iPhone 15 Pro (2026-12-08): Edit Touch Layout (pause > Settings) would not let the stick or the
face-button cluster go past the safe area.

**Cause.** `Layout::of` in `crates/hst-play/src/play/touch_pad.rs` pushed moved clusters back inside a room bounded by
the safe-area insets (right/bottom insets for the face buttons, left/bottom for the stick).

**Reproduced.** New test `a_cluster_moves_into_the_inset_up_to_the_edge` (852×393 phone, insets 59/0/59/21) failed on
main's code: buttons dragged far right/down stopped at x 793 / y 372 (the inset edge) instead of 852 / 393.

**Fix.** The push-back room is now the screen (right half for buttons, left half for the stick, under the shoulder
row). The insets still place the default spot. `moved_too_far_the_pad_stays_on_the_screen` now checks that clusters
stay on the screen rather than inside the safe area. All 16 touch_pad tests pass.

**Not verified / not 1:1.** Not tried on a real iPhone (no device in an unattended run). The shoulder row
(L1/R1/Select/Start) is not movable and still keeps to the safe area, and the clusters still stay below that row.
Touch layout is our own front-end, not a gameplay port, so no PCSX2 comparison applies.
