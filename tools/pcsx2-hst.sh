#!/usr/bin/env bash
# Launch Hot Shots Tennis in PCSX2 with PINE (memory IPC) on, so tools/pine.py can read live game state.
#   tools/pcsx2-hst.sh [pcsx2 args]   start (a no-op if this instance is up); a copy runs at 1x (tools/pine.py),
#                                     HST_REALTIME=1 slowed to 0.25 for real-time tools
#   tools/pcsx2-hst.sh stop           close this instance only
#   tools/pcsx2-hst.sh status         is this instance up (pid); the game's own state: tools/pine.py
# HST_PCSX2=N (parallel runs, set by agent-runner, runner.toml slot_env): copy N of the user's PCSX2 config,
# $(agent-runner home slots)/pcsx2/sN (own PINE slot 28011+N, save states, memory cards), seeing only virtual pad N.
# Unset: the user's own PCSX2 config, which never sees the parallel pads.
# HST_ISO=path: boot another disc (e.g. fixtures/discs/SCPS-15113.iso, the Japanese release); default the US ISO.
set -e
T=$(dirname "$(realpath "$0")")
ISO=$(realpath "${HST_ISO:-$T/../Hot Shots Tennis (USA).iso}")
N=${HST_PCSX2:-}
PID=${XDG_RUNTIME_DIR:-/tmp}/hst-pcsx2$N.pid  # pcsx2-qt hides its environment (file caps), so track it by pid
PAD=${XDG_RUNTIME_DIR:-/tmp}/hst-vpad$N.fifo.lock  # held by copy N's vpad.py serve (started below)
nopad() { [ -n "$N" ] && fuser -k -TERM "$PAD" >/dev/null 2>&1 || true; }  # set -e: a failed &&-list tail exits
mine() { p=$(cat "$PID" 2>/dev/null) && [ "$(ps -o comm= -p "$p")" = pcsx2-qt ] && echo "$p"; true; }
if [ "$1" = stop ]; then p=$(mine); [ -n "$p" ] && kill $p; nopad; exit 0; fi
if [ "$1" = status ]; then p=$(mine); echo "PCSX2 ${N:+copy $N }$([ -n "$p" ] && echo "running (pid $p)" || echo "not running")"; exit 0; fi
# anything else that isn't a pcsx2-qt flag would be opened as a file (an error dialog that blocks the copy)
case $1 in ''|-*) ;; *) echo "usage: pcsx2-hst.sh [stop | status | -pcsx2-qt-flags]" >&2; exit 2;; esac
[ -n "$(mine)" ] && { echo "PCSX2 ${N:+copy $N }already running"; exit 0; }
if [ -n "$N" ]; then
    export XDG_CONFIG_HOME="$(cd "$T" && agent-runner home slots)/pcsx2/s$N"
    [ -d "$XDG_CONFIG_HOME/PCSX2" ] || { echo "no PCSX2 copy at $XDG_CONFIG_HOME"; exit 1; }
    # pad N's id is on SDL's ignore list so desktop Steam never wraps it (B1170, tools/vpad.py); let only it in here
    export SDL_GAMECONTROLLER_IGNORE_DEVICES_EXCEPT=$("$T/vpad.py" id "$N")
    export SDL_JOYSTICK_BLACKLIST_DEVICES_EXCLUDED=$SDL_GAMECONTROLLER_IGNORE_DEVICES_EXCEPT
    # the pad has no Guide (B1171): TogglePause is its extra pause key, which this mapping names Misc1
    export SDL_GAMECONTROLLERCONFIG=$("$T/vpad.py" mapping "$N")
    setsid "$T/vpad.py" serve >>"$XDG_CONFIG_HOME/PCSX2/logs/vpad.log" 2>&1 &  # exits by itself if pad N is up
    sleep 0.5
else
    # the copies' pads stay on SDL's ignore list; the unnumbered pad (tools/vpad.py with no HST_PCSX2) is let in
    export SDL_JOYSTICK_BLACKLIST_DEVICES_EXCLUDED=$("$T/vpad.py" id 0)
fi
INI=${XDG_CONFIG_HOME:-$HOME/.config}/PCSX2/inis/PCSX2.ini
sed -i 's/^EnablePINE = false/EnablePINE = true/' "$INI"  # PCSX2 rewrites the ini on exit; keep PINE on
# copies: muted (HST_AUDIO=1 unmutes), no keyboard (a new window takes focus, so the user's Space would pause it); pad N's pause key toggles pause (tools/vpad.py togglepause; no Guide: B1171);
# 1x speed (B24: recorders poll it with next to no loss), or HST_REALTIME=1 for the wall-clock tools (0.25).
if [ -n "$N" ]; then
    speed=${HST_SPEED:-$([ "${HST_REALTIME:-}" = 1 ] && echo 0.25 || echo 1)}  # HST_SPEED: slow motion for screenshots
    sed -i -e 's/^Keyboard = true/Keyboard = false/' -e 's|^TogglePause = .*|TogglePause = SDL-0/Misc1|' \
        -e '/^FrameAdvance = /d' -e "s/^NominalScalar = .*/NominalScalar = $speed/" -e 's/^OutputMuted = false/OutputMuted = true/' "$INI"
    # HST_AUDIO=1: sound on, for audio captures (send it to a null sink with PULSE_SINK, not the user's speakers)
    [ "${HST_AUDIO:-}" = 1 ] && sed -i 's/^OutputMuted = true/OutputMuted = false/' "$INI"
    echo "$speed" >"${PID%.pid}.speed"
fi
[ -z "$N" ] && { echo $$ >"$PID"; exec pcsx2-qt "$@" -- "$ISO"; }  # exec keeps the pid
# a copy's pad goes with it, however PCSX2 ends (stop, kill, crash). Detached, so the launch returns at once
# (an agent ran it under tools/pcsx2.sh, which held the copy's lock until PCSX2 closed: B92, 2026-10-11)
# copies run PCSX2 v2.9.52 when it is installed (the user's states 3/4/5 were made with it; newer builds refuse
# them, user 2026-11-22); HST_PCSX2_BIN overrides
OLD=$HOME/.local/opt/pcsx2-v2.9.52/squashfs-root/usr/bin/pcsx2-qt
BIN=${HST_PCSX2_BIN:-$([ -x "$OLD" ] && echo "$OLD" || echo pcsx2-qt)}
# T164b: under Hyprland a copy starts through its exec with the tag hsttest, which the desktop's rules send to the hidden
# special workspace hsttest, floating and unfocused (docs/DEVELOPING.md, *Desktop setup for unattended runs*); exec
# drops the environment, so the copy's own variables go on the command line. No Hyprland: started here, on screen.
: >"$PID"
envs=$(for v in XDG_CONFIG_HOME SDL_GAMECONTROLLER_IGNORE_DEVICES_EXCEPT SDL_JOYSTICK_BLACKLIST_DEVICES_EXCLUDED SDL_GAMECONTROLLERCONFIG PULSE_SINK; do [ -n "${!v:-}" ] && printf '%q ' "$v=${!v}"; done; true)
cmd="echo \$\$ >$(printf %q "$PID") && exec env $envs$(printf '%q ' "$BIN" "$@" -- "$ISO")>/dev/null 2>&1 </dev/null"
if [[ $cmd != *']]'* ]] && hyprctl dispatch "hl.dsp.exec_cmd([[$cmd]], { tag = '+hsttest', size = '1280 1024' })" 2>/dev/null | grep -qx ok; then
    for _ in $(seq 50); do [ -s "$PID" ] && break; sleep 0.1; done
else
    setsid "$BIN" "$@" -- "$ISO" >/dev/null 2>&1 </dev/null & echo $! >"$PID"
fi
setsid bash -c 'while kill -0 '"$(cat "$PID")"' 2>/dev/null; do sleep 2; done; fuser -k -TERM "$1" >/dev/null 2>&1' _ "$PAD" \
    >/dev/null 2>&1 </dev/null &
