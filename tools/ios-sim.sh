#!/usr/bin/env bash
# The iOS build on the iOS Simulator of this desktop: Apple's own iOS 27.2 simulator runtime on Linux, through simbox
# over x86sim (no Mac). Agents check iOS work here, not on the user's iPhone (AGENT.md *Never*; how-to:
# `agent-runner plan "iOS Simulator"`). The build is cross-compiled here too (tools/ios-ipa.sh with HST_IOS_SIM=1).
#
# Usage: tools/ios-sim.sh <cmd> [args]
#   build          cross-build target/opentennis-ios-sim.ipa
#   install        boot the simulator (creating its device the first time) and install the app
#   iso [ISO]      put the disc image in the app's Documents (a reflink copy; default the repo's USA ISO)
#   run [ARGS…]    (re)start the app (its log is Documents/hst-log.txt, as on the phone; `log` reads it). The app gets this
#                  shell's HST_* variables (not HST_SIM_*/HST_ISO), and HST_BG=1 (no sound, as unattended runs should
#                  be) unless HST_AUDIO=1
#   shot OUT.png   screenshot of the simulator's screen (PNG, 2622x1206 in landscape on the iPhone 18 Pro)
#   log [N]        last N (default 40) lines of the app's log
#   stop           quit the app, shut the simulator down (frees about 4 GB) and release the lock
#   all [OUT.png]  build, install, iso, run, wait HST_SIM_WAIT seconds (default 30), shot (default context/ios-sim.png), log;
#                  exits 1 if the game died after the launch
#   sdk            copy iPhoneSimulator.sdk from a Mac's Xcode over ssh (HST_MAC, default mba): once per machine, and
#                  after an Xcode update; nothing else needs the Mac
# HST_SIM_DEVICE: the simulator device (default hst, an iPhone 18 Pro). One agent at a time, across projects: every
# command but build/sdk takes the desktop's simulator lock (the one iFizBox's tools/ui-sim.sh uses) as HST_SIM_ME
# (default opentennis-<branch>, e.g. opentennis-T167 on task/T167); `stop` releases it, and one untouched for 30 minutes is stale.
set -euo pipefail
self=$(realpath "$0")
# paths the caller gave, taken from where they ran it
case ${1:-} in
shot | all) [ -z "${2:-}" ] || set -- "$1" "$(realpath -m "$2")" ;;
iso) [ -z "${2:-}" ] || set -- "$1" "$(realpath "$2")" ;;
esac
cd "$(dirname "$self")/.."
device=${HST_SIM_DEVICE:-hst} id=io.github.fizl0.hst
ipa=$PWD/target/opentennis-ios-sim.ipa
export SIMBOX_HOME=${SIMBOX_HOME:-$HOME/.local/share/simbox/home}
# x86sim refuses a boot while the load is over twice the CPU count; runner slots keep it far above that
export X86SIM_MAX_LOAD=${X86SIM_MAX_LOAD:-8x}
simbox=$(command -v simbox || echo "$HOME/.local/share/simbox/venv/bin/simbox")
x86sim=$SIMBOX_HOME/engine/x86sim/current/x86sim.AppImage
lock=${XDG_RUNTIME_DIR:-/tmp}/ifizbox-sim-ui.lock
b=$(git branch --show-current 2>/dev/null || true)
me=${HST_SIM_ME:-opentennis${b:+-${b#task/}}}

sb() { "$simbox" -q "$@"; }
xs() { "$x86sim" --phone "$device" "$@"; }
holder() { cat "$lock/owner" 2>/dev/null || echo '?'; }
take_lock() {
	[ -x "$simbox" ] && [ -x "$x86sim" ] || { echo "simbox/x86sim aren't installed: plan/GUIDE.md *iOS Simulator*, Setup" >&2; exit 69; }
	if ! mkdir "$lock" 2>/dev/null && [ "$(holder)" != "$me" ]; then
		# stale: owner untouched for 30 minutes (or, with no owner file, the lock folder itself)
		if [ -n "$(find "$lock/owner" -mmin -30 2>/dev/null)" ] || { [ ! -e "$lock/owner" ] && [ -n "$(find "$lock" -maxdepth 0 -mmin -30)" ]; }; then
			echo "the iOS Simulator is in use by $(holder); try again later (agent-runner wait-for, or another task)" >&2
			exit 75
		fi
		echo "taking the stale simulator lock over from $(holder)" >&2
	fi
	echo "$me" > "$lock/owner"
}
state() {
	sb native devices --json 2>/dev/null | python3 -c '
import json, sys
d = [d for d in json.load(sys.stdin) if d["name"] == sys.argv[1]]
print(d[0]["state"] if d else "missing")' "$device"
}
boot() {
	case $(state) in
	missing) sb native create "$device" --preset iphone-18-pro --gpu auto >/dev/null ;;
	off) ;;
	*) return 0 ;;
	esac
	sb native boot "$device" --wait-slot 300 --timeout 300 >/dev/null
	echo "booted $device"
}
# a device whose Metal host died answers nothing more: restart it
reboot() {
	sb native stop "$device" >/dev/null 2>&1 || true
	boot
}
# the app's data container, found on disk (a device whose Metal host crashed answers no get_app_container)
container() {
	local m
	m=$(grep -l -a -F "$id" "$("$x86sim" device path "$device")"/data/Containers/Data/Application/*/.com.apple.mobile_container_manager.metadata.plist 2>/dev/null |
		xargs -r ls -t | head -1)
	[ -n "$m" ] || { echo "the app isn't installed on $device: tools/ios-sim.sh install" >&2; exit 1; }
	dirname "$m"
}
# the app's exits since $1 (UTC, 2026-12-30T05:12:37Z), as x86sim 0.18.0-48 and later log them on the device. By each line's
# own time, not the file's: a process id comes round again after a reboot, and its file then keeps the older exits
exits_since() {
	cat "$("$x86sim" device path "$device")"/data/var/log/x86sim-exit/opentennis.*.log 2>/dev/null |
		awk -v since="$1" '/^[0-9]+-[0-9]+-[0-9]+T/ && $1 >= since' || true
}

cmd=${1:-}; shift || true
case $cmd in
build | sdk | '' | -h | --help) ;;
*) take_lock ;;
esac
case $cmd in
sdk)
	mac=${HST_MAC:-mba} xcode=/Applications/Xcode.app/Contents/Developer
	mkdir -p ~/.local/share/hst-ios
	rm -rf ~/.local/share/hst-ios/iPhoneSimulator.sdk.part
	mkdir ~/.local/share/hst-ios/iPhoneSimulator.sdk.part
	ssh -o ConnectTimeout=10 "$mac" "COPYFILE_DISABLE=1 tar -C $xcode/Platforms/iPhoneSimulator.platform/Developer/SDKs --no-mac-metadata --no-xattrs --no-fflags -czf - iPhoneSimulator.sdk" |
		tar -C ~/.local/share/hst-ios/iPhoneSimulator.sdk.part -xzf -
	rm -rf ~/.local/share/hst-ios/iPhoneSimulator.sdk
	mv ~/.local/share/hst-ios/iPhoneSimulator.sdk.part/iPhoneSimulator.sdk ~/.local/share/hst-ios/
	rmdir ~/.local/share/hst-ios/iPhoneSimulator.sdk.part
	rustup target add aarch64-apple-ios-sim >/dev/null
	echo "~/.local/share/hst-ios/iPhoneSimulator.sdk ($(du -sh ~/.local/share/hst-ios/iPhoneSimulator.sdk | cut -f1))"
	;;
build) HST_IOS_SIM=1 tools/ios-ipa.sh "$ipa" ;;
install)
	[ -f "$ipa" ] || { echo "no $ipa: tools/ios-sim.sh build" >&2; exit 1; }
	boot
	sb native install "$device" "$ipa" >/dev/null
	echo "installed on $device"
	;;
iso)
	iso=${1:-${HST_ISO:-$(git rev-parse --path-format=absolute --git-common-dir)/../Hot Shots Tennis (USA).iso}}
	iso=$(realpath "$iso")
	[ -f "$iso" ] || { echo "no ISO at $iso" >&2; exit 1; }
	boot
	docs=$(container)/Documents
	mkdir -p "$docs"
	dest=$docs/$(basename "$iso")
	# a reflink on btrfs: instant and no extra space
	[ "$(stat -c %s "$dest" 2>/dev/null || echo 0)" = "$(stat -c %s "$iso")" ] || cp --reflink=auto "$iso" "$dest"
	echo "ISO in the app's Documents"
	;;
run)
	boot
	envs=(); [ "${HST_AUDIO:-}" = 1 ] || envs+=(--env HST_BG=1)
	while IFS='=' read -r k v; do
		case $k in HST_SIM_* | HST_ISO | HST_MAC) ;; HST_*) envs+=(--env "$k=$v") ;; esac
	done < <(env)
	xs launch --terminate-running-process "${envs[@]}" "$id" "$@" || { reboot && xs launch --terminate-running-process "${envs[@]}" "$id" "$@"; }
	;;
shot)
	out=${1:?usage: tools/ios-sim.sh shot OUT.png}
	mkdir -p "$(dirname "$out")"
	xs screenshot "$out" >/dev/null
	echo "$out"
	;;
log)
	tail -n "${1:-40}" "$(container)/Documents/hst-log.txt"
	;;
stop)
	if [ "$(state)" != off ] && [ "$(state)" != missing ]; then
		xs terminate "$id" >/dev/null 2>&1 || true
		sb native stop "$device" >/dev/null 2>&1 || true
	fi
	rm -rf "$lock"
	echo "stopped $device"
	;;
all)
	out=${1:-context/ios-sim.png}
	"$self" build
	"$self" install
	"$self" iso
	launched=$(date -u +%FT%TZ)
	"$self" run
	sleep "${HST_SIM_WAIT:-30}"
	"$self" shot "$out"
	log=$(container)/Documents/hst-log.txt
	tail -n 15 "$log"
	exits=$(exits_since "$launched")
	[ -z "$exits" ] || printf '%s\n' "$exits" >&2
	if grep -q 'SimMetalHost.*was lost' "$log" - <<<"$exits"; then
		echo "the simulator's Metal host crashed under the game: the shot shows no game (plan/GUIDE.md *iOS Simulator*)" >&2
		exit 1
	elif [ -n "$exits" ]; then
		echo "the game quit by itself after the launch (its exit log is above)" >&2
		exit 1
	fi
	;;
*) sed -n '2,/^set -e/p' "$self" | sed '$d; s/^# \{0,1\}//' >&2; [ -z "$cmd" ] || [ "$cmd" = -h ] || [ "$cmd" = --help ] || exit 2 ;;
esac
