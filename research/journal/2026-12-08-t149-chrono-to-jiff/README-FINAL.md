# T149: replace chrono with jiff

chrono is unmaintained (RUSTSEC-2026-0543). The `hst` crate now uses jiff 1.1 instead, and the
RUSTSEC ignore in `deny.toml` is gone.

## Why jiff and not `time`

`time`'s local UTC offset returns `IndeterminateOffset` on Unix once the process has more than one
thread. Bevy always runs several threads, so `time` would fail at runtime. jiff reads the system
zone safely (TZ, /etc/localtime, Windows, Android tzdb).

## What changed

- Bug recording's UTC offset at start (`main.rs`): `ZonedDateTime::now().offset().seconds()`.
- Clubhouse sky's local hour (`clubhouse/backdrop.rs`) now uses jiff.
- Daily challenge's zone offset at the next reset (`daily_challenge/draw.rs`):
  `TimeZone::system().to_offset(Timestamp)`.
- Wasm paths are unchanged and still use `js_sys::Date`.

## Checks

- `cargo check -p hst` passes.
- A scratch program under `TZ=America/New_York` gave offset -18000 and the same hour and minute as
  `date`. The offset for a January 2027 timestamp was also -18000.
- `deny.toml`: the ignore is dropped. chrono now stays in the lock only through `wmi` (Windows,
  iroh's netwatch, default feature). `unmaintained = "workspace"` only fails on direct
  dependencies, so the ignore is no longer needed.

## Not verified / not 1:1

- `cargo deny check` was not run locally because cargo-deny is not installed here. CI runs it.
- Zone lookups were only tested on Linux. Windows, macOS, Android and iOS were not run.
- No gameplay was touched, so there is nothing to match against the original.
