# F11: a watcher who leaves while a cup match loads

## What

In an online tournament (cup), a match's start waited for every watcher's "loaded" word (F9). The watchers were read from the room's names at the start. A watcher that closed its game or lost its network before loading stalled the cup match forever.

## Fix

`crates/hst-play/src/play/netplay.rs`: each machine times how long each still-awaited watcher has been silent. Any keep-alive, loaded or switched-away word resets that timer. A watcher silent for 60 s (the same allowance a seated player's loading screen gets before it counts as away) is dropped from the wait for good, so a late word from it cannot stop a match that already started. The "Waiting for … to load" line drops it too.

Each machine decides on its own. That is safe because the wait only exists so a watcher doesn't miss the first pads; it does not change the match itself.

## Why silence and not a leave event

In the match, the network layer (`hst-base` net.rs) does not tell the match when a guest's connection closes; it only removes the link. Only this task's file was in scope. A faster drop would need net.rs to report a leaving guest to the match. Possible follow-up.

A seated guest who leaves while loading was already covered by the existing away/bot-or-lobby handling (B196), and is not changed.

## Tests

- `netplay::tests::a_watcher_who_leaves_while_loading_doesnt_hold_the_cup_match`: passes.
- Note: `netplay::tests::matches::four_peers_on_a_bad_network` failed once (ggrs input queue assertion) under load in a full run, and passed on two reruns. It is a non-cup room, untouched by this change: a timing flake.

## Not verified / not 1:1

- The online tournament is our own feature. The original game has none, so there is nothing to verify against the original.
- The 60 s limit is our choice.
- Not tried with real machines over a network, only in the unit test.
