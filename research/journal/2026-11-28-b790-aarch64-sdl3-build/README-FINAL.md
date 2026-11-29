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

## Device check (2026-11-29)

- The handheld (RG34XX-SP, muOS 2606.0 ANDROMEDA) was back on Wi-Fi at a new address (DHCP). It was found by scanning the LAN for SSH (dropbear 2026.94).
- Its real modern.txt line for muOS-Keys (GUID 060000006d750000040700006f730000, bus 0006, 756d:0704) does list volumedown:b0, volumeup:b1, a:b3, b:b2. M155b's key-code-order finding holds. The pad's keys: 114, 115 and 13 buttons from 304 to 318.
- sdl-buttons.awk failed on the device. Its busybox awk (1.36.1) has no math support, so `2 ^ b` stopped it ("Math support is not compiled in"). Fixed: the key bitmap is now read bit by bit by halving. On the device it turns the line into a:b1, b:b0, x:b3, y:b2, shoulders b4/b5, triggers b6/b7, back b8, start b9, guide b10, sticks b11/b12.
- Rebuilt with `tools/build.sh linux-aarch64` (exit 0). `release.sh`'s SDL3 check passes on the tarball binary and on the zip's opentennis.aarch64 (SDL_JOYSTICK_HIDAPI_STEAM present). NEEDED is now only libm, libdl, libasound, libgcc_s, libpthread, libc.
- Installed the PortMaster zip and launched OpenTennis.sh over SSH. The disc imported. The game logged "pads: SDL 3.4.20 gamepads" and "connected "muOS-Keys" 756d:0704". The game's SDL_GAMECONTROLLERCONFIG was the renumbered line above.
- Injected A presses (BTN_EAST) into the muOS-Keys evdev node. The game went from the main menu on to character select (it baked a character preview), so A confirms.
- The person then tested the build on the handheld and said it works.
- Everything was then removed from the handheld at the person's request: the port folder (disc image, disc.pack, saves), the Ports launcher, muOS's content entry for it, perf's cached copy of an old build in /root/.debug, and the test files in /tmp.

## Not verified / not 1:1

- Reading /dev/fb0 over SSH gave only black (RGB 0) while the game ran, so there are no screenshots of the device. The person checked the screen.
- Each button one by one (B back, X, Y, shoulders, triggers, Start, Select) was not checked by injected presses. A was, and the person's own test covered the rest.
- Analog sticks under muOS-Keys (as in M155b).
- Non-muOS handhelds (ROCKNIX, Knulli): their mappings use stock SDL numbering, so nothing is renumbered. Not tried on a device.

## Next

none
