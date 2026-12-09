# B929 Online lobbies: the same lobby while the Online toggle is on

## Bug (as reported)

- ○ out of an online lobby left it, unless the leave prompt's "Keep open" was picked (B908). Each new online tile then made a fresh lobby and showed "Connecting to the relay: friends can't join yet" again.
- On the online select, 1P could not press ○ while a computer player sat in a seat and 1P's own seat was empty ("Press to join").

Reproduced: yes.

## Reproduction and proof

- New tests: `crates/hst/src/play/main_menu/online/kept/always_tests.rs`.
- On the base code, before the fix, `tools/check.sh -p hst always_tests` failed all 6:
  - ○ raised the leave prompt ("no leave prompt: [Sound(2)]");
  - the toggle did not leave the lobby;
  - ○ with a CPU seated and 1P empty did nothing (screen stayed on Chars, no effects at all);
  - the lobby legend read "Leave".
- After the fix: 7 tests pass (one added: the toggle's ask is drawn and tapped). All 671 `main_menu` tests pass.

## Cause

- ○ went through `ask_leave`, which offered Leave / Keep open / Cancel for a keepable lobby.
- For the CPU case, the select's press handler looked up the seat the pressing device drives. With 1P's seat open (no device on it), the keyboard/pad drives no seat, so the press was dropped before any back handling.

## Fix

- `back_out` (new, in `kept.rs`): ○ on a lobby that can be kept goes home with it kept (B908's `keep_lobby`: lobby and network stay open, stepped away). No prompt. Other lobbies (cups, team-ups) still ask as before, with others in. Used by the lobby's ○ and by the select's first-time ○.
- Leave prompt: the "Keep open" row (`KEEP_OPEN_ROWS`) and its help text are removed. The prompt now shows only for non-keepable lobbies (Leave / Cancel).
- Online toggle off (`switch.rs`): leaves the kept lobby. With another person in it, a "Leave the lobby?" ask (Leave / Cancel, Cancel by default; ○ or a tap off the box cancels) is drawn over the Clubhouse with the shared rows popup. It is tappable and has its own legend (Move / Choose / Cancel).
- Select: 1P's ○ with its own seat empty and not seated anywhere backs out (to the lobby, or the first time out of it, kept).
- Legend: the lobby's ○ says Back for a keepable lobby, Leave otherwise.
- Any online tile already reopened a kept lobby (`reopen_kept`). Tests check that the Tournament, Find a lobby and Match tiles reopen it with no new relay connect (only `SteppedAway(false)` is sent).
- Old B908 tests updated to the no-prompt flow.

## Decisions

- The explicit "Leave lobby" button (shown only while there is no lobby yet, or it has closed) still leaves.
- The toggle's ask defaults to Cancel, like the lobby's leave prompt (B831).

## Not verified / not 1:1

- Not compared to the original game: the online lobby is our own front-end addition, with no original behaviour to match.
- The toggle-off ask over the Clubhouse was not looked at on screen (no live two-player lobby in an unattended run). It is checked by a draw test only (its rows drawn and tappable). It uses the same centred popup as the lobby's prompts, so it lays out at any aspect ratio the same way.
- A real relay round-trip was not run. "No new relay connect" is checked by the commands the menu sends.
- Tournament and team-up lobbies (Challenge, Gauntlet, Daily) still leave on ○ (asking with others in): they have their own page flows back and aren't kept by B908's path. Filed as B935.

Review fix: switching Online off now tells the lobby it's left (a Leave before the network goes), so guests see the lobby gone at once rather than the host stepped away.
