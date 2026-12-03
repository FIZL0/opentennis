# F66: the between-point dissolve parked (F63 off for now)

What changed:
- The between-point dissolve from F63 is off. Between points the court view now cuts hard to the close-up of the player who decided the point, and cuts hard back to the court at the next serve.
- `crates/hst-play/src/play.rs`: the `cutaway_dissolve::plugin` line is commented out (`// app.add_plugins(cutaway_dissolve::plugin);`, marked F66). The `mod cutaway_dissolve;` line keeps `#[allow(dead_code)]` and a "parked" comment.
- `crates/hst-play/src/play/cutaway_dissolve.rs`: the module doc now says it is parked. The logic and render rig are kept as they were.
- New test `parked_overlays_full` in the same file: with no dissolve state (`None`), `court_share` and `shot_share` both return 1.0.
- Left alone: `hst_base::dissolve` and its material plugin are still registered in `crates/hst/src/main.rs` and `android_so.rs`. They do nothing without the dissolve, and leaving them means turning it back on is one line. `panel.rs`, `popups.rs` and `main.rs` needed no change.

Why the panel and pop-ups stay whole: with no `Dissolve` resource, `court_share` and `shot_share` fall back to 1.0 (`map_or(1.0)`), so the score panel and the score pop-up draw at full alpha.

To turn it back on: uncomment the `app.add_plugins(cutaway_dissolve::plugin);` line in `play.rs` and remove the `#[allow(dead_code)]` above `mod cutaway_dissolve;`.

Tests: `tools/check.sh -p hst-play` passes with no warnings (as reported for this change).

## Not verified / not 1:1
- Not checked in a live match. There is no screenshot or visual run of the point-to-close-up cut or the serve cut back.
- The hard cut is reasoned from the code, not seen on screen: without the plugin no composite quad or outgoing image is drawn, so the cut should be plain.
- The original game dissolves between these shots. The hard cut is a deliberate departure from the original, a user decision, and not a match of it.
