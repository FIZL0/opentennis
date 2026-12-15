# B1089: logs and bug reports leave out private details

## Problem

- iOS and web builds set LogPlugin filters `iroh::net_report=debug`, `iroh::socket=debug`, `iroh::transports::relay=debug` and `iroh_relay=debug`. B951 and B515 added them for relay debugging. Net report logs the player's public IP (its global addresses), and the endpoint ids are logged too.
- Desktop logs, and the log tail in a bug report, wrote the home folder verbatim. Seen in existing player and shot logs in `~/.local/share/hst/logs/`, e.g. "81 custom characters in /home/<user>/.local/share/hst/mods" and "WARN hst_base::mods: /home/<user>/... .glb".

## Reproduced

Yes. New test `bug_record::tests::report_log_hides_the_home_folder` fails on main's code (`left: INFO 81 custom characters in /home/ryha/...`, `right: ... ~/...`). Capture: `context/b1089/before.log`. It passes after the fix.

## Fix

- `crates/hst/src/main.rs`: the iOS filter keeps only the winit quieting. The wasm LogPlugin override is removed, so web uses the default filter.
- `crates/hst-base/src/bug_record/report.rs`: `home_as_tilde()` replaces the home folder (`HOME`, or `USERPROFILE`) with `~` where it is a whole folder name; `/home/al` inside `/home/alice` is left alone. It lives there, not in `logfile.rs`, because the web build has no `logfile`. `crates/hst-base/src/logfile.rs`: the desktop fmt layer writes through a `HomeAsTilde` writer that uses it. Unit test `bug_record::tests::home_folder_shows_as_tilde`.
- `crates/hst-base/src/bug_record/report.rs`: each log tail in a report goes through `home_as_tilde`.

## After

A release-build `--shot` run's launch log (90 lines) has 0 lines with `/home/`; its screenshot line reads `Screenshot saved to ~/repos/opentennis/context/b1089/after.png`. The shot run just before it, on the old build, had 2 `/home/` lines. `report_log_hides_the_home_folder` and `home_folder_shows_as_tilde` pass.

## Not verified / not 1:1

- (a) No real online session's `hst-log.txt` has been checked for a public IP. That needs a second peer or a phone. The removed filters were the only source of debug-level iroh output. iroh's info and warn lines remain and were not audited for IPs.
- (b) Plain `eprintln!`/`println!` lines on desktop, which go straight to the log file's fd, are not scrubbed. Only the engine log (`info!`/`warn!`) and the bug-report tail are. The bug-report tail is scrubbed in full, so what is sent in is clean.
- (c) The iOS and Android log layers (`ios.rs`, `android.rs`, not in this task's files) do not scrub. Their paths are app containers with no user name.
- (d) Relay trouble on iOS and web is now harder to diagnose from a report. That was the reason for B951 and B515's filters.
