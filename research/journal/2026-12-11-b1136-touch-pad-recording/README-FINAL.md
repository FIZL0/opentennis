# B1136 — phone bug reports didn't record the touch controls

## Bug (reproduced)

- Bug report 20261211-151055 (iOS, build b081c50, singles on the gag_c02_indoor court mod, `--pads k,-`).
  Replayed with `HST_REPLAY=<zip>#0 --match 1` on f8cb2b2: 2739 frames, the match never reaches a serve, and no point is logged (log: `context/b1136/before/log.txt`).
- The iOS log shows the player playing by touch: `touch_pad: touch … start at 716,258: presses button 0`, then `takes the stick`, then `point: team 2` at 15:10:30.
- The recording (decoded to `context/b1136/rec0.jsonl`) has 0 controller events in all 5863 frames. The touch controls (`touch_pad.rs`) set their Gamepad's state directly and send only a GamepadConnectionEvent, never a RawGamepadEvent, and the recorder's `capture` reads only raw events. So on replay, P1 (driven by the touch pad through the keyboard seat) never pressed anything.
- This report can't be followed even after the fix: its touches were never saved, and nothing on the replay side can recover them.

## Fix

- `hst-base` `bug_record.rs`: new `note_pad(gamepad, PadEvent)`. A pad with no backend tells the recording its connection, its disconnection, and each button and stick value. `capture` puts them in the frame's `p` with the usual pad numbers. `set_pad` puts a value straight into a Gamepad.
- `file.rs`: `PadEvent::On` gains `exact` (serde default false, omitted when false), so old recordings read the same and real pads' lines are unchanged.
- `replay.rs`: buttons and sticks of an `exact` pad are set straight into its state in the Keys set (after the input systems), as the touch pad sets them, not sent as raw events. Bevy 0.19 drops raw axis changes under 0.01 (its threshold), so a slowly sliding thumb would lag in playback. A skipped frame's press or release goes in as held-or-not only, like the existing hush of skipped raw presses.
- `touch_pad.rs` `drive`: calls `note_pad` on connect, on removal, on each button change, and on each stick axis change. It is ordered before `bug_record::Keys`, so the notes land in the same frame's line.

## Check

- New test `bug_record::tests::on_screen_pad_replays_exactly` (hst-base): a pad set the way the touch pad sets it is recorded through the real `capture` + `note_pad`, then replayed with a shorter loading screen. Presses, holds and stick values land on the same frames (stick slide 0.3 → 0.305; 0.04 inside the dead zone). With the exact path disabled it fails (stick stays at 0.3 instead of 0.305); with it enabled it passes.
- `tools/check.sh -p hst-base bug_record`: 17 passed. `tools/check.sh -p hst-play touch_pad`: 27 passed.

## Not verified / not 1:1

- Report 20261211-151055 itself still can't be replayed (it has no touch data). The fix only covers reports made on builds that include it.
- No end-to-end replay of a real phone recording made with the fix: no phone recording is available here, and the desktop has no way to inject touches. The unit test is the only proof.
- Menu taps that go straight to the menus (not through the touch controls) are still not recorded. `bug_record.rs` already lists mouse and touches as unrecorded. A replay of a whole session may still drift in menus tapped directly. `--match N` starts the match directly, so it is unaffected.
- Whether the match then follows the recording all the way (other drift sources) is unverified, for the same reason.
