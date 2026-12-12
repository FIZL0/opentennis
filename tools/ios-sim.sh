#!/usr/bin/env bash
# The iOS build on the iOS Simulator of the Mac (Xcode there), driven from this box: agents check iOS work here, not on
# the user's iPhone (AGENT.md *Never*; how-to: `agent-runner plan "iOS Simulator"`). The build is cross-compiled here
# (tools/ios-ipa.sh with HST_IOS_SIM=1); the Mac only signs it ad hoc, installs, runs and screenshots it.
#
# Usage: tools/ios-sim.sh <cmd> [args]
#   sdk            copy iPhoneSimulator.sdk from the Mac's Xcode (once, and after an Xcode update)
#   build          cross-build target/opentennis-ios-sim.ipa
#   install        send it to the Mac, sign it ad hoc, boot the simulator, install the app
#   iso [ISO]      put the disc image in the app's Documents (sent to the Mac once; default the repo's USA ISO)
#   run [ARGS…]    (re)start the app (its log is Documents/hst-log.txt, as on the phone; `log` reads it). The app gets this
#                  shell's HST_* variables (not HST_MAC/HST_SIM_*/HST_ISO), and HST_BG=1 (no audio output: the Mac
#                  with its lid shut has no sound device and the app aborts starting one) unless HST_AUDIO=1
#   shot OUT.png   screenshot of the simulator's screen (PNG, as the device shows it)
#   log [N]        last N (default 40) lines of the app's log
#   stop           quit the app and shut the simulator down
#   all [OUT.png]  build, install, iso, run, wait HST_SIM_WAIT seconds (default 25), shot (default context/ios-sim.png)
# HST_MAC: ssh host (default mba). HST_SIM_DEVICE: simulator name (default "iPhone 17 Pro").
set -euo pipefail
self=$(realpath "$0")
# paths the caller gave, taken from where they ran it
case ${1:-} in
shot | all) [ -z "${2:-}" ] || set -- "$1" "$(realpath -m "$2")" ;;
iso) [ -z "${2:-}" ] || set -- "$1" "$(realpath "$2")" ;;
esac
cd "$(dirname "$self")/.."
mac=${HST_MAC:-mba} device=${HST_SIM_DEVICE:-iPhone 17 Pro} id=io.github.fizl0.hst dir=hst-sim
xcode=/Applications/Xcode.app/Contents/Developer
ipa=target/opentennis-ios-sim.ipa

# a command on the Mac with Xcode's tools (its active developer dir may be the command-line tools only); each one keeps
# the Mac awake for 15 minutes (one caffeinate, restarted), which holds it on power; lid shut on battery nothing does
on_mac() {
	ssh -o ConnectTimeout=10 -o ServerAliveInterval=15 "$mac" \
		"pkill -f 'caffeinate -dimsu -t 900' 2>/dev/null; (nohup caffeinate -dimsu -t 900 >/dev/null 2>&1 &);export DEVELOPER_DIR=$xcode; mkdir -p $dir; cd $dir; $1"
}
udid() {
	local u
	u=$(on_mac "xcrun simctl list devices available" | grep -F "    $device (" | head -1 | grep -oE '[0-9A-F-]{36}') || true
	[ -n "$u" ] || { echo "no simulator named '$device' on $mac (HST_SIM_DEVICE)" >&2; exit 1; }
	echo "$u"
}
boot() { on_mac "xcrun simctl bootstatus $1 -b >/dev/null"; }

cmd=${1:-}; shift || true
case $cmd in
sdk)
	mkdir -p ~/.local/share/hst-ios
	rm -rf ~/.local/share/hst-ios/iPhoneSimulator.sdk.part
	mkdir ~/.local/share/hst-ios/iPhoneSimulator.sdk.part
	on_mac "COPYFILE_DISABLE=1 tar -C $xcode/Platforms/iPhoneSimulator.platform/Developer/SDKs --no-mac-metadata --no-xattrs --no-fflags -czf - iPhoneSimulator.sdk" |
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
	u=$(udid)
	ssh -o ConnectTimeout=10 "$mac" "mkdir -p $dir && cat > $dir/app.ipa" < "$ipa"
	on_mac "rm -rf Payload && unzip -q app.ipa && codesign -s - -f Payload/OpenTennis.app 2>/dev/null || codesign -s - -f Payload/OpenTennis.app"
	boot "$u"
	on_mac "xcrun simctl install $u Payload/OpenTennis.app"
	echo "installed on $device ($u)"
	;;
iso)
	iso=${1:-${HST_ISO:-$(git rev-parse --path-format=absolute --git-common-dir)/../Hot Shots Tennis (USA).iso}}
	[ -f "$iso" ] || { echo "no ISO at $iso" >&2; exit 1; }
	size=$(stat -c %s "$iso")
	if [ "$(on_mac "stat -f %z disc.iso 2>/dev/null || echo 0")" != "$size" ]; then
		echo "sending the ISO to $mac…"
		# rsync --partial: a dropped connection resumes where it stopped on the next run
		on_mac true
		rsync --partial --inplace -e "ssh -o ConnectTimeout=10 -o ServerAliveInterval=15" "$iso" "$mac:$dir/disc.iso"
	fi
	u=$(udid); boot "$u"
	# cp -c: an APFS clone, instant and no extra space
	on_mac "docs=\$(xcrun simctl get_app_container $u $id data)/Documents && mkdir -p \"\$docs\" && rm -f \"\$docs/$(basename "$iso")\" && cp -c disc.iso \"\$docs/$(basename "$iso")\""
	echo "ISO in the app's Documents"
	;;
run)
	u=$(udid); boot "$u"
	args=""; for a in "$@"; do args+=" $(printf %q "$a")"; done
	envs=""; [ "${HST_AUDIO:-}" = 1 ] || envs="SIMCTL_CHILD_HST_BG=1"
	while IFS='=' read -r k v; do
		case $k in HST_MAC | HST_SIM_* | HST_ISO) ;; HST_*) envs+=" SIMCTL_CHILD_$k=$(printf %q "$v")" ;; esac
	done < <(env)
	on_mac "$envs xcrun simctl launch --terminate-running-process $u $id$args"
	;;
shot)
	out=${1:?usage: tools/ios-sim.sh shot OUT.png}
	u=$(udid)
	on_mac "xcrun simctl io $u screenshot --type=png shot.png >/dev/null 2>&1"
	scp -q -o ConnectTimeout=10 "$mac:$dir/shot.png" "$out"
	echo "$out"
	;;
log)
	u=$(udid)
	on_mac "tail -n ${1:-40} \"\$(xcrun simctl get_app_container $u $id data)/Documents/hst-log.txt\""
	;;
stop)
	u=$(udid)
	on_mac "xcrun simctl terminate $u $id 2>/dev/null; xcrun simctl shutdown $u 2>/dev/null; true"
	;;
all)
	out=${1:-context/ios-sim.png}
	mkdir -p "$(dirname "$out")"
	"$self" build && "$self" install && "$self" iso && "$self" run
	sleep "${HST_SIM_WAIT:-25}"
	"$self" shot "$out"
	"$self" log 15
	;;
*) sed -n '2,/^set -e/p' "$self" | sed '$d; s/^# \{0,1\}//' >&2; exit 2 ;;
esac
