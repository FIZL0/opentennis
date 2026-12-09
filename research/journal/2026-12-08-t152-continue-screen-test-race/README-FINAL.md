# T152: Continue-screen test race

`play::main_menu::continue_screen::tests::continue_screen_steps` failed under load in B994's merge gate and passed
when run alone.

## Cause

The process-wide static `netplay::SAVED` holds the online match the host keeps for its lobby to offer. Three tests in
the hst test binary write to it through Continue, online save and `host_again`, then clear it:

- `continue_screen_steps`
- `continue_list_tests::continue_opens_the_list_first`
- `slide::tests_continue::back_from_continue_zooms_into_its_tile`

Tests run on parallel threads. Another test could set `SAVED = None` between this test hosting its save and reading
`saved_offer()`, which panics with `offered` at continue_screen.rs:706. No other hst test writes `SAVED` in a way that
matters: the only other writer is a match start as host (`online::launch` → `resume_from_save`), and the one test that
starts a match (online/kept_tests.rs) plays as a guest. Temp dirs are per test (named after the test and the process
id), so they are not shared.

## Reproduction

- Loaded: the 4 Continue tests (`continue_screen_steps continue_opens_the_list_first back_from_continue_zooms a_lobby_reads`)
  with `--test-threads=8`, run as 8 loops in parallel to load the CPU: 5 failures in 400 runs, all `offered` at line 706.
- Idle machine: 0 failures in 40 runs.

## Fix

Test code only. `tests::hosted_save_lock()` in continue_screen.rs is a test-only mutex that also empties `SAVED` when
taken. Each of the three tests holds it for its whole body. This is not a wider timeout: nothing in the test is timed.

## Verification

The same loaded loop after the fix: 0 failures in 480 runs.

## Not verified / not 1:1

none (test-only change; nothing to compare against the original game).
