#!/usr/bin/env bash
# Native Android build: tools/apk.sh [--install] → dist/opentennis.apk (NativeActivity, no gradle; the activity's few lines of
# Java, crates/hst/android/, go through javac + d8).
# HST_ABIS="arm64-v8a x86_64" adds the emulator's ABI (default: phones only, arm64-v8a).
# Needs ~/Android/Sdk (build-tools, platforms/android-36, ndk) and `rustup target add aarch64-linux-android x86_64-linux-android`.
# The disc: picked on the phone on first launch (M99), or adb push "<ISO>" /sdcard/Android/data/io.github.fizl0.hst/files/
set -euo pipefail
cd "$(dirname "$0")/.."
SDK=${ANDROID_HOME:-$HOME/Android/Sdk}
NDK=${ANDROID_NDK_HOME:-$(ls -d "$SDK"/ndk/* | sort -V | tail -1)}
BT=$(ls -d "$SDK"/build-tools/* | sort -V | tail -1)
JAR=$(ls -d "$SDK"/platforms/android-* | sort -V | tail -1)/android.jar
T=$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin
out=target/apk; rm -rf "$out/lib"; mkdir -p dist
for abi in ${HST_ABIS:-arm64-v8a}; do
    case $abi in arm64-v8a) t=aarch64-linux-android ;; x86_64) t=x86_64-linux-android ;; *) echo "unknown ABI $abi"; exit 2 ;; esac
    T_=${t//-/_}; cc=$T/${t}26-clang
    env "CARGO_TARGET_${T_^^}_LINKER=$cc" "CC_$T_=$cc" "CXX_$T_=$cc++" "AR_$T_=$T/llvm-ar" \
        cargo build --release -p hst --example hst --features android,ship --target $t
    mkdir -p "$out/lib/$abi"
    "$T/llvm-strip" -o "$out/lib/$abi/libhst.so" target/$t/release/examples/libhst.so
done
# Launcher icon: crates/hst/icon/icon.png (full-bleed) fills the whole 108dp adaptive layer; the mask crops its edges, the ball
# stays in the 66dp safe zone. Legacy icons: the same picture at 48dp, rounded or round.
bg='#0d3b26'; res=$out/res; rm -rf "$res"; mkdir -p "$res/mipmap-anydpi-v26" "$res/values"
# Themed (Android 13+) monochrome layer: crates/hst/icon/icon-mono.png, white on clear; the launcher tints its alpha.
dp() { awk "BEGIN{print int($1*$s+.5)}"; }
for d in mdpi:1 hdpi:1.5 xhdpi:2 xxhdpi:3 xxxhdpi:4; do
    s=${d#*:}; dir=$res/mipmap-${d%:*}; mkdir -p "$dir"; a=$(dp 108); l=$(dp 48); r=$(awk "BEGIN{print 24*$s}")
    magick crates/hst/icon/icon.png -resize ${a}x$a "$dir/ic_launcher_foreground.png"
    magick crates/hst/icon/icon-mono.png -resize ${a}x$a "$dir/ic_launcher_monochrome.png"
    magick -size ${l}x$l xc:none -fill white -draw "roundrectangle 0,0 $((l-1)),$((l-1)) $(dp 8),$(dp 8)" \
        \( crates/hst/icon/icon.png -resize ${l}x$l \) -compose src-in -composite "$dir/ic_launcher.png"
    magick -size ${l}x$l xc:none -fill white -draw "circle $r,$r $r,0" \
        \( crates/hst/icon/icon.png -resize ${l}x$l \) -compose src-in -composite "$dir/ic_launcher_round.png"
done
echo "<resources><color name=\"ic_launcher_background\">$bg</color></resources>" >"$res/values/ic_launcher.xml"
for n in ic_launcher ic_launcher_round; do
    echo '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
  <background android:drawable="@color/ic_launcher_background"/><foreground android:drawable="@mipmap/ic_launcher_foreground"/>
  <monochrome android:drawable="@mipmap/ic_launcher_monochrome"/>
</adaptive-icon>' >"$res/mipmap-anydpi-v26/$n.xml"
done
# B418: rustls-platform-verifier's Java side (the app's HTTPS checks certificates through Android's own verifier,
# `android.rs` init_tls): its AAR, the version Cargo.lock's rustls-platform-verifier-android names, and the Kotlin
# stdlib its classes call. Downloaded once into ~/.cache/opentennis-apk, checked against pinned hashes.
rpv=$(awk '/^name = "rustls-platform-verifier-android"$/{getline; gsub(/[^0-9.]/,""); print}' Cargo.lock)
[ "$rpv" = 0.2.0 ] || { echo "Cargo.lock has rustls-platform-verifier-android $rpv: update its AAR's version and hash here"; exit 2; }
cache=${XDG_CACHE_HOME:-$HOME/.cache}/opentennis-apk; mkdir -p "$cache"
fetch() { # url sha256 → its path in the cache
    local f=$cache/${1##*/}
    if ! echo "$2  $f" | sha256sum -c --status 2>/dev/null; then
        curl -sfL -o "$f.part" "$1" || { echo "can't download $1" >&2; exit 2; }
        echo "$2  $f.part" | sha256sum -c --status || { echo "$1: wrong sha256" >&2; exit 2; }
        mv "$f.part" "$f"
    fi
    echo "$f"
}
aar=$(fetch https://github.com/rustls/rustls-platform-verifier/raw/maven-archive/android-release-support/maven/org/rustls/rustls-platform-verifier/$rpv/rustls-platform-verifier-$rpv.aar \
    aa021794230fbc2f0be355999e2cf67398dd563de066a2e17001ffbd0b69101b)
kotlin=$(fetch https://repo1.maven.org/maven2/org/jetbrains/kotlin/kotlin-stdlib/2.2.10/kotlin-stdlib-2.2.10.jar \
    9c67cc79efd6b9215b49d2a4308f5f3433537376c7c88e89bdd6729bd096e61a)
rm -rf "$out/rpv"; mkdir -p "$out/rpv" "$res/xml"
unzip -qo "$aar" classes.jar res/xml/network_security_config.xml -d "$out/rpv"
# its network security config: cleartext only to the CAs' revocation-list hosts, which the verifier's checks fetch
cp "$out/rpv/res/xml/network_security_config.xml" "$res/xml/"
rm -f "$out/res.zip"; "$BT/aapt2" compile --dir "$res" -o "$out/res.zip"
cat >"$out/AndroidManifest.xml" <<'EOF'
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="io.github.fizl0.hst"
    android:versionCode="1" android:versionName="0.1">
  <uses-sdk android:minSdkVersion="26" android:targetSdkVersion="36"/>
  <uses-feature android:glEsVersion="0x00030000"/>
  <uses-permission android:name="android.permission.INTERNET"/>
  <!-- B455: mDNS (LAN lobbies) needs Wi-Fi multicast (HstActivity's MulticastLock) -->
  <uses-permission android:name="android.permission.CHANGE_WIFI_MULTICAST_STATE"/>
  <!-- M140: the in-app update hands the new .apk to the system's installer (HstActivity.install) -->
  <uses-permission android:name="android.permission.REQUEST_INSTALL_PACKAGES"/>
  <!-- F145: filed under Games by launchers and frontends (appCategory, API 26+; isGame, the older flag some still read) -->
  <application android:label="OpenTennis" android:icon="@mipmap/ic_launcher"
      android:roundIcon="@mipmap/ic_launcher_round" android:networkSecurityConfig="@xml/network_security_config" android:hasCode="true" android:extractNativeLibs="false"
      android:theme="@android:style/Theme.NoTitleBar.Fullscreen" android:appCategory="game" android:isGame="true">
    <!-- B1152: configChanges lists every change a window resize, a second display or desktop mode brings (size,
         smallest width, density...), so Android hands them to the running game (winit gets a Resized) instead of
         destroying and recreating the activity, which the native game can't survive -->
    <activity android:name="io.github.fizl0.hst.HstActivity" android:exported="true" android:screenOrientation="sensorLandscape" android:launchMode="singleTop"
        android:configChanges="orientation|screenSize|smallestScreenSize|screenLayout|density|keyboardHidden|keyboard|navigation|uiMode|fontScale|colorMode|touchscreen|layoutDirection"
        android:resizeableActivity="true">
      <meta-data android:name="android.app.lib_name" android:value="hst"/>
      <intent-filter><action android:name="android.intent.action.MAIN"/><category android:name="android.intent.category.LAUNCHER"/></intent-filter>
    </activity>
    <activity android:name="io.github.fizl0.hst.Restart" android:process=":restart" android:exported="false"
        android:theme="@android:style/Theme.NoDisplay"/>
    <!-- B874: Save Bug Report's share sheet hands the zip to the picked app (Files.java), only the shared file -->
    <provider android:name="io.github.fizl0.hst.Files" android:authorities="io.github.fizl0.hst.files"
        android:exported="false" android:grantUriPermissions="true"/>
  </application>
</manifest>
EOF
rm -rf "$out/classes" "$out/dex" && mkdir -p "$out/classes" "$out/dex"
# B618: every lint on and fatal, so a deprecated call shows here and not first in a release log
javac -Xlint:all -Werror --release 17 -classpath "$JAR" -d "$out/classes" $(find crates/hst/android -name '*.java')
# R8 rather than d8: the activity's classes and the verifier's whole, of the Kotlin stdlib only what they use
(cd "$out/classes" && jar cf ../app.jar .)
printf '%s\n' '-dontobfuscate' '-dontwarn org.jetbrains.annotations.**' '-keep class io.github.fizl0.hst.** { *; }' \
    '-keep, includedescriptorclasses class org.rustls.platformverifier.** { *; }' >"$out/r8.pro"
java -cp "$BT/lib/d8.jar" com.android.tools.r8.R8 --release --min-api 26 --lib "$JAR" --pg-conf "$out/r8.pro" \
    --output "$out/dex" "$out/app.jar" "$out/rpv/classes.jar" "$kotlin"
# a release (tools/release.sh, HST_VERSION=v1.2.3) names its version; versionCode 10203 keeps each release an upgrade
ver=${HST_VERSION:-}; ver=${ver#v}; ver=${ver%%-*}
vargs=()
[[ $ver =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)$ ]] && vargs=(--replace-version --version-name "${HST_VERSION#v}" \
    --version-code $((BASH_REMATCH[1] * 10000 + BASH_REMATCH[2] * 100 + BASH_REMATCH[3])))
"$BT/aapt2" link -o "$out/base.apk" --manifest "$out/AndroidManifest.xml" -I "$JAR" -A crates/hst/assets "${vargs[@]}" "$out/res.zip"
(cd "$out" && zip -q -0 -r base.apk lib && zip -q -j base.apk dex/classes.dex)
"$BT/zipalign" -f -p 4 "$out/base.apk" "$out/aligned.apk"
key=$HOME/.android/debug.keystore
[ -f "$key" ] || keytool -genkeypair -keystore "$key" -storepass android -alias androiddebugkey -keypass android \
    -keyalg RSA -validity 10000 -dname "CN=Android Debug,O=Android,C=US" >/dev/null
"$BT/apksigner" sign --ks "$key" --ks-pass pass:android --out dist/opentennis.apk "$out/aligned.apk"
echo "dist/opentennis.apk ($(du -h dist/opentennis.apk | cut -f1))"
[ "${1:-}" = --install ] && "$SDK/platform-tools/adb" install -r dist/opentennis.apk
exit 0
