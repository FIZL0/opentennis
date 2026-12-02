# B823 — hosting an online lobby: one network per frame

## Task

Hosting an online lobby (the user hit it hosting a Tournament from the Tournament tile) stuck on
"Connecting to the relay: friends can't join yet" with CODE ----. The log showed the lobby code and the
home relay were found.

## Cause

In `crates/hst/src/play/main_menu/online.rs`, `apply`: each `Fx::Net` effect that found no `Net` resource
called `Net::start` and `commands.insert_resource`. Those inserts are deferred, so several network effects in
one frame (hosting sends Host plus the venue, court and mod commands) each started their own network. The
resource kept was the last one inserted, which never got Host, so the lobby never heard its code or relay.

This matches the three "online in" log lines and iroh's "Endpoint dropped without calling Endpoint::close",
which were the extra networks being dropped.

## Fix

The no-network branch now queues a World command (`start_or_send`). The first command of the frame starts the
network and inserts it straight away; the rest of that frame's commands find it and are sent to it (courts and
seat only for Host/Join/Quick, as a running network does). This applies to every lobby kind, Tournament
included, since all of them go through the same path.

## Test

`one_frames_network_effects_start_one_network` (online.rs tests) queues Host then a court change in one frame
with the relay off, and checks the kept network answers with the lobby. With the old behaviour the kept network
was the second one and never heard Host.

Run: `tools/check.sh -p hst one_frames_network`

## Not verified / not 1:1

- Not checked live: no hosting of a lobby in the running game (Singles/Doubles or Tournament), reading the log
  for one "online in" and no iroh drop error, or seeing "Relay: connected" on screen. The game has no
  command-line way to host, and driving the online menus unattended with a real relay was not done in this run.
  The unit test covers the mechanism.
- Nothing here is gameplay, so no 1:1 check against the original applies.
