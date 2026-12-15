#!/usr/bin/env bash
# Unsigned IPA of the game for the user to sign (M91): release build (tools/ios-build.sh), stripped, in a
# Payload/OpenTennis.app with Info.plist + icon, zipped. Usage: tools/ios-ipa.sh [OUT.ipa]  (default target/opentennis-ios.ipa)
# HST_SYMBOLS=1: keep function names (not stripped) so Xcode Instruments' Time Profiler can name them; bigger file.
# HST_BETA=1: a beta beside the normal app (its own bundle id and name "OpenTennis Beta", so its own folder too).
# HST_IOS_SIM=1: for the iOS Simulator (tools/ios-sim.sh): built for aarch64-apple-ios-sim, platform iPhoneSimulator,
# without the `ship` feature so the app keeps the HST_* variables the simulator launch passes it (debug logs too).
# On the phone: the app's folder in the Files app ("On My iPhone → OpenTennis") takes the ISO, settings.txt and mods/.
set -euo pipefail
cd "$(dirname "$0")/.."
out=$(realpath -m "${1:-target/opentennis-ios.ipa}")
target=aarch64-apple-ios platform=iPhoneOS features=(--features ship)
[ -z "${HST_IOS_SIM:-}" ] || { target=aarch64-apple-ios-sim platform=iPhoneSimulator features=(); }
HST_BUILD=$(git rev-list --count HEAD) tools/ios-build.sh build --release -p hst "${features[@]}"
stage=target/$target/ipa
app=$stage/Payload/OpenTennis.app
rm -rf "target/$target/ipa"
mkdir -p "$app"
if [ -n "${HST_SYMBOLS:-}" ]; then cp target/$target/release/hst "$app/opentennis"; else llvm-strip -o "$app/opentennis" target/$target/release/hst; fi
cp web/icon-180.png "$app/AppIcon60x60@3x.png"
id=io.github.fizl0.hst name=OpenTennis
[ -z "${HST_BETA:-}" ] || { id=$id.beta name="OpenTennis Beta"; }
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)  # [workspace.package]
cat > "$app/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleExecutable</key><string>opentennis</string>
	<key>CFBundleIdentifier</key><string>$id</string>
	<key>CFBundleName</key><string>$name</string>
	<key>CFBundleDisplayName</key><string>$name</string>
	<key>CFBundlePackageType</key><string>APPL</string>
	<key>CFBundleShortVersionString</key><string>$version</string>
	<key>CFBundleVersion</key><string>$(git rev-list --count HEAD)</string>
	<key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
	<key>CFBundleSupportedPlatforms</key><array><string>$platform</string></array>
	<key>DTPlatformName</key><string>${platform,,}</string>
	<key>MinimumOSVersion</key><string>15.0</string>
	<key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
	<key>UIRequiredDeviceCapabilities</key><array><string>arm64</string><string>metal</string></array>
	<key>CFBundleIcons</key><dict><key>CFBundlePrimaryIcon</key><dict>
		<key>CFBundleIconFiles</key><array><string>AppIcon60x60</string></array>
	</dict></dict>
	<key>UIApplicationSceneManifest</key><dict>
		<key>UIApplicationSupportsMultipleScenes</key><false/>
		<key>UISceneConfigurations</key><dict>
			<key>UIWindowSceneSessionRoleApplication</key><array><dict>
				<key>UISceneConfigurationName</key><string>Default</string>
			</dict></array>
		</dict>
	</dict>
	<key>UILaunchScreen</key><dict/>
	<key>UIRequiresFullScreen</key><true/>
	<key>UIStatusBarHidden</key><true/>
	<!-- B1005: landscape only (the touch pad is laid out on its side); with rotation lock on the game holds landscape,
	     island on the left (B694, ios.rs orientation) -->
	<key>UISupportedInterfaceOrientations</key><array>
		<string>UIInterfaceOrientationLandscapeLeft</string><string>UIInterfaceOrientationLandscapeRight</string>
	</array>
	<key>UISupportedInterfaceOrientations~ipad</key><array>
		<string>UIInterfaceOrientationLandscapeLeft</string><string>UIInterfaceOrientationLandscapeRight</string>
	</array>
	<key>CADisableMinimumFrameDurationOnPhone</key><true/>
	<key>UIFileSharingEnabled</key><true/>
	<key>LSSupportsOpeningDocumentsInPlace</key><true/>
	<key>NSLocalNetworkUsageDescription</key><string>Finds and joins matches on your local network.</string>
</dict>
</plist>
EOF
rm -f "$out"
(cd "$stage" && zip -qr -X "$out" Payload)
echo "$out ($(du -h "$out" | cut -f1))"
