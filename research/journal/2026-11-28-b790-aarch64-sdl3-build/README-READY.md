# B790: aarch64 Linux build with SDL3, muOS pad mapping

## What was done

- First build failed. The Debian 11 container had cmake (B788 added it) but no `make`. SDL3's cmake configure stopped with "CMake was unable to find a build program corresponding to Unix Makefiles". apt's `--no-install-recommends` does not pull make in.
- Fix: `tools/linux-aarch64.sh setup` now installs `make` too. `tools/build.sh` sets the image up again when it lacks cmake or make.
- Found a pad bug before it reached a device. muOS's SDL numbers a pad's buttons in plain key-code order. Its mappings therefore count the virtual muOS-Keys pad's volume keys (codes 114/115) as b0/b1. Stock SDL3 (the one built into the game, 3.4.20) numbers keys from BTN_JOYSTICK (0x120) upward first and the lower keys after. With B788, every muOS face button would have landed two mappings off, as gilrs did before M155b.
- The old fix, `GILRS_SDL_ASCENDING=1`, only worked in the vendored gilrs, which the game no longer uses.
- New: `crates/hst/linux/sdl-buttons.awk`. It reads the mapping lines (`SDL_GAMECONTROLLERCONFIG`). For each pad in `/proc/bus/input/devices` with the same bus, vendor, product and version as the line's GUID, it renumbers each `bN` from key-code order to SDL3's order. Pads with the same ids but different keys are left alone. It runs in busybox awk.
- Both launchers run it on muOS only, in place of the `GILRS_SDL_ASCENDING` line: `crates/hst/linux/OpenTennis.sh` and `crates/hst/linux/portmaster/OpenTennis.sh`.
- `tools/linux-aarch64.sh` and `tools/portmaster.sh` ship the awk file beside the game in both packages.

## How it was checked

- `tools/build.sh linux-aarch64` from scratch, with the image set up again: exit 0.
- The binary needs GLIBC_2.30 (built against 2.31). lavapipe is added. `opentennis.zip` is packed (min_glibc 2.30) with `opentennis/sdl-buttons.awk`. The tarball folder has `sdl-buttons.awk` too.
- `release.sh`'s check on `dist/linux-aarch64/OpenTennis/opentennis`: SDL3 is built in. `SDL_JOYSTICK_HIDAPI_STEAM` is found and SDL 3.4.20 strings are present. No libSDL in NEEDED (only libm, libdl, libudev, libasound, libgcc_s, libpthread, libc), so it is static.
- The awk was tested with gawk, `gawk --posix` and busybox awk (docker busybox image), on a fake `/proc/bus/input/devices`. A muOS-style `a:b2` became `a:b0`. Volume keys b0/b1 became b13/b14 on a 15-key pad. A pad with no low keys was unchanged.
- Live on this PC (x86_64, same SDL3 source), with a uinput stand-in for muOS-Keys (bus 0x19, 0001:0001, volume keys, 13 gamepad buttons, two axes, a hat). Run through the hst-base `sdl_pad` live test:
  - With the muOS-order mapping as is, only one of four presses was read, and the wrong one: BTN_NORTH read as South.
  - After `sdl-buttons.awk`, the presses South, East, North and Start were read as South, East, North and Start.
- The aarch64 binary runs under qemu (debian:bullseye arm64 container). It stops at "No disc image picked" before SDL starts, so pads were not read by the ARM binary itself.

## Not verified / not 1:1

- Pads on a real muOS or PortMaster handheld. The RG34XX SP (muOS, used in M155b) was offline ("no route to host"). It needs the handheld on the network. Then install the zip and write evdev events to its muOS-Keys node as M155b did, or press the buttons.
- That muOS's real mapping lines (modern.txt for muOS-Keys) count the volume keys in key-code order. This comes from M155b's finding (journal 2026-10-28-m155b-mali-g31, pads item). It was not re-read on the device.
- The ARM binary reading pads at all (see the qemu note above).
- Analog sticks under muOS-Keys (as in M155b).
- Non-muOS handhelds (ROCKNIX, Knulli). Their mappings come from stock SDL numbering, so no renumbering is done. Not tried on a device.

## Next

- Block for a person to put the handheld on the network.
- Then the device check.
