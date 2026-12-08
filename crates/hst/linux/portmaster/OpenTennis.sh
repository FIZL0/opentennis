#!/bin/bash
# OpenTennis as a PortMaster port (M155a, https://portmaster.games/packaging.html): the standard launch script.
# tools/portmaster.sh packs it at the top of opentennis.zip; PortMaster puts it in the Ports menu's folder and the
# opentennis/ folder (the game, opentennis.aarch64) in ports/.

XDG_DATA_HOME=${XDG_DATA_HOME:-$HOME/.local/share}

if [ -d "/opt/system/Tools/PortMaster/" ]; then
  controlfolder="/opt/system/Tools/PortMaster"
elif [ -d "/opt/tools/PortMaster/" ]; then
  controlfolder="/opt/tools/PortMaster"
elif [ -d "$XDG_DATA_HOME/PortMaster/" ]; then
  controlfolder="$XDG_DATA_HOME/PortMaster"
else
  controlfolder="/roms/ports/PortMaster"
fi

# muOS's control.txt sets its own controlfolder (/mnt/mmc/MUOS/PortMaster) when the one above isn't there
source $controlfolder/control.txt
[ -f "${controlfolder}/mod_${CFW_NAME}.txt" ] && source "${controlfolder}/mod_${CFW_NAME}.txt"
get_controls

GAMEDIR=/$directory/ports/opentennis
CONFDIR="$GAMEDIR/conf"
mkdir -p "$CONFDIR"
cd "$GAMEDIR" || exit 1

> "$GAMEDIR/log.txt" && exec > >(tee "$GAMEDIR/log.txt") 2>&1

# the game keeps its imported disc (disc.pack), settings.txt, mods/ and saves beside itself, in this folder; anything it
# would put in the per-user data folder goes in conf/
export XDG_DATA_HOME="$CONFDIR"
export LD_LIBRARY_PATH="$GAMEDIR/libs.${DEVICE_ARCH}:$LD_LIBRARY_PATH"
# the game reads SDL controller mappings (its pads are SDL's, B788)
# the pad mapping for the built-in controls, less the volume keys muOS lists (no gamepad button; gilrs, before SDL,
# rejected the whole mapping over them)
export SDL_GAMECONTROLLERCONFIG="$(printf '%s' "$sdl_controllerconfig" | sed -E 's/(volumedown|volumeup):[^,]*,//g')"
if [ "$CFW_NAME" = "muOS" ]; then
  # muOS's "retro" layout (its default for apps) maps by position, A on the right reading as B; the game wants the
  # pad's labels, which muOS's "modern" mapping gives (A confirms, B goes back)
  modern=/opt/muos/share/info/gamecontrollerdb/modern.txt
  if [ -f "$modern" ] && [ -n "$SDL_CTRL_NAME" ]; then
    line=$(grep -F ",$SDL_CTRL_NAME," "$modern" | head -n 1)
    [ -n "$line" ] && export SDL_GAMECONTROLLERCONFIG="$(printf '%s' "$line" | sed -E 's/(volumedown|volumeup):[^,]*,//g')"
  fi
  # muOS numbers its pad's buttons in key-code order (the volume keys first), the game's SDL the volume keys last: the
  # mapping's buttons renumbered for the game's SDL (B790)
  [ -f "$GAMEDIR/sdl-buttons.awk" ] &&
    export SDL_GAMECONTROLLERCONFIG="$(printf '%s\n' "$SDL_GAMECONTROLLERCONFIG" | awk -f "$GAMEDIR/sdl-buttons.awk")"
fi
# Mali GPUs: wgpu's GL ES backend (WGPU_BACKEND=vulkan tries Vulkan where the device has it)
export WGPU_BACKEND="${WGPU_BACKEND:-gl}"

# First start: no file dialog on these systems, so the game imports the first ISO it finds here or in the PS2 roms
# folder (it checks the disc is Hot Shots Tennis, Everybody's Tennis or Minna no Tennis v1.00, and keeps its own copy, disc.pack: the ISO can go
# afterwards). disc.pack is the "installed" mark: once it is there, the game starts straight from it.
# (any arguments are passed on to the game: a Ports start has none)
iso=
if [ ! -f "$GAMEDIR/disc.pack" ] && [ ! -f "$CONFDIR/hst/disc.pack" ]; then
  shopt -s nullglob
  for iso in "$GAMEDIR"/*.iso "$GAMEDIR"/*.ISO \
      /$directory/{ps2,PS2,roms/ps2,roms/PS2,ROMS/ps2,ROMS/PS2}/*[Tt]ennis*.{iso,ISO}; do
    set -- --import "$iso" "$@"
    break
  done
  shopt -u nullglob
  if [ -z "$iso" ]; then
    pm_message "OpenTennis needs your own Hot Shots Tennis disc image (any region): put the .iso (not a .chd) in ports/opentennis/ and start OpenTennis again."
    sleep 10
    pm_finish
    exit 1
  fi
  pm_message "First start: importing $(basename "$iso"), once. This takes a minute or two."
fi

$ESUDO chmod +x "$GAMEDIR/opentennis.${DEVICE_ARCH}"

# no key mapping: the game reads the pad itself; gptokeyb only gives the device's quit combo (Start + Select)
$GPTOKEYB "opentennis.${DEVICE_ARCH}" &
pm_platform_helper "$GAMEDIR/opentennis.${DEVICE_ARCH}"
./opentennis.${DEVICE_ARCH} "$@"

if [ -n "$iso" ] && [ ! -f "$GAMEDIR/disc.pack" ] && [ ! -f "$CONFDIR/hst/disc.pack" ]; then
  pm_message "Couldn't import $(basename "$iso"): it must be Hot Shots Tennis (US), Everybody's Tennis (EU) or Minna no Tennis (JP), version 1.00, as an .iso. What went wrong is in ports/opentennis/log.txt."
  sleep 10
fi

pm_finish
