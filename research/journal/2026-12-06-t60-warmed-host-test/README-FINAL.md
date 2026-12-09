# T60 — make `net::thread::warm::tests::a_warmed_host_is_joinable_at_once` robust

## Failure seen

In F95's merge gate (`context/notes/merge-gate.log`) the test panicked with "the code never went out ahead" (the 15 s
poll for the put-ahead). Run alone, it passed.

## What it raced

All of this is process-wide state shared by the tests that run in parallel in one test binary, plus wall-clock time.

1. **`warm::PUT` was a single slot** holding the last code put out ahead. Every other test that starts a network
   (`Net::start` → `precheck`) puts its own endpoint's code out ahead and overwrote that slot. So
   `put_out(code, our_ep)` turned false for good, and the test reported "never went out ahead".
   **Fix:** PUT keeps one entry per endpoint (stale ones are dropped when one is written). `refresh` and `put_out`
   look up the endpoint's own entry. The game has one endpoint at a time, so its behaviour is the same.
2. **The session short code (`SESSION_CODE`) is swapped for a while** by `net::tests::one_short_code_per_session`,
   which takes it, sets K7QX, and restores it. If that ran between the put-ahead and the host reading
   `session_code()`, the two codes differed.
   **Fix:** a test-only `warm::SESSION_CODE_HELD` mutex that both tests hold (poison-tolerant).
3. **Wall-clock.** The test polled 15 s for the put, and asserted the host was joinable in under 250 ms.
   **Fix:** the test waits for the look-ahead to end by itself (new test-only `warm::warming(ep)`; the look-ahead has
   its own caps), then asserts the put is out. "Joinable at once, no put on the way" is now proved structurally:
   before hosting, the host's DHT is swapped for one bootstrapped at a dead local port, and its endpoint is put in
   `CODE_SERVER_DOWN` (so relay_put fails). The host can then only become joinable through the code already out.
   The joinable and guest-join waits are 20 s liveness caps (they fail instead of hanging). They are not what is
   measured.

## Verification

- The test passes.
- Mutation check: with the host's put-ahead branch disabled, the test fails with "never got joinable" after 20 s.
  Without `CODE_SERVER_DOWN` the mutated host still became joinable through the real pkarr relay fallback after
  4.6 s. That is why the hook is set.
- `tools/check.sh -p hst-base net::` passed 3 times in a row with every core busy with a CPU burner.

## Not verified / not 1:1

- Not compared against the original game. This is a test-only networking change, and the original has no online play.
- The exact interleaving that failed in F95's gate was not reproduced. The fixes cover every shared state the test's
  path reads (PUT and the session code) and its clocks. Other tests' hosts re-rolling a taken code would still change
  the session code. On their own testnets that does not happen.
- The test still needs a local DHT testnet lookup to finish within the look-ahead's own 15 s cap.
