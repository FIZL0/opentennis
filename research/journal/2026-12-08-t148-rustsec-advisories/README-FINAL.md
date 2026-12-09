# T148: RustSec advisories (cargo deny)

Goal: clear the RustSec advisories that `cargo deny check advisories` reported (GitHub issues #6, #7, #8).

## Done

`cargo update -p curve25519-dalek -p serde_json -p url -p async-executor -p clipboard-win -p pin-project-lite`
fixed all but one:

- curve25519-dalek 5.0.0 -> 5.1.0 (RUSTSEC-2026-0620)
- serde_json 1.0.151 -> 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650)
- url 2.5.8 -> 2.5.9 and form_urlencoded 1.2.2 -> 1.2.3 (RUSTSEC-2026-0592)
- async-executor 1.14.0 -> 1.14.1 (yanked release replaced)
- clipboard-win 5.4.1 -> 5.5.0 (yanked release replaced)
- pin-project-lite 0.2.17 -> 0.2.19

No Cargo.toml changes were needed.

## Ignored: chrono (RUSTSEC-2026-0543)

Unmaintained, no patched version; the advisory recommends jiff or time. hst uses chrono directly (local clock and
UTC offset in main.rs, clubhouse backdrop, daily challenge), and iroh pulls it in via tokio-rustls-acme and wmi.
Added to `deny.toml` ignore with a reason. Follow-up: T149 replaces it with jiff or time.

## Removed: RUSTSEC-2026-0344 (ruzstd)

Stale ignore. Cargo.lock already has ruzstd 0.9.1, and cargo-deny warned the advisory was not encountered.

## Result

- `cargo deny check advisories`: advisories ok
- `cargo check --workspace --all-targets`: clean
- Commit 2e8cc0a6; issues #6, #7, #8 closed with a comment naming it.

## Not verified / not 1:1

None. Dependency-only change, no gameplay. Online play was not exercised by hand; the merge gate's tests cover it.
