#!/usr/bin/env bash
# M162: OpenTennis.app for Apple Silicon Macs, in a .dmg that opens on the app beside an Applications link to drag it
# onto: release build (tools/macos-build.sh), stripped, Info.plist +
# icon, ad-hoc signed with rcodesign (Apple Silicon runs nothing unsigned; no Apple account, so no notarization: the
# player opens it once with right-click → Open, or System Settings → Privacy & Security → Open Anyway).
# Like Linux, the first start asks for the ISO (disc.rs) and keeps the game's files in ~/Library/Application Support/hst.
# Usage: tools/macos-app.sh [OUT.dmg]   (default target/opentennis-macos-arm64.dmg)
# Needs (once): the SDK (tools/macos-build.sh), cargo install apple-codesign (rcodesign), ImageMagick (the icon), and
# the .dmg makers in ~/.local/bin, built from source as Bitcoin Core's Linux-made .dmg does it: xorrisofs (GNU
# xorriso: ./configure && make, xorriso/xorriso → xorrisofs) and dmg (github.com/fanquake/libdmg-hfsplus: cmake).
set -euo pipefail
cd "$(dirname "$0")/.."
out=$(realpath -m "${1:-target/opentennis-macos-arm64.dmg}")
PATH=$PATH:$HOME/.cargo/bin:$HOME/.local/bin  # where cargo install puts rcodesign; the .dmg makers
command -v rcodesign >/dev/null || { echo "needs (once): cargo install apple-codesign   (rcodesign, the ad-hoc signer)" >&2; exit 1; }
for t in xorrisofs dmg; do command -v $t >/dev/null || { echo "needs (once): $t in ~/.local/bin (see the top of this script)" >&2; exit 1; }; done
tools/macos-build.sh build --release -p hst --features ship
stage=target/aarch64-apple-darwin/app
app=$stage/OpenTennis.app
rm -rf "$stage"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
llvm-strip -o "$app/Contents/MacOS/opentennis" target/aarch64-apple-darwin/release/hst
# the icon: an .icns of PNG entries (ic07 128, ic08 256, ic09 512, ic10 1024 px)
icons=$stage/icons && mkdir -p "$icons"
# crates/hst/icon/icon.png as a macOS squircle-ish tile: 824 of 1024 with rounded corners, the rest clear (Apple's icon grid)
magick -size 1024x1024 xc:none \( -size 824x824 xc:none -fill white -draw "roundrectangle 0,0 823,823 185,185" \( crates/hst/icon/icon.png -resize 824x824 \) -compose src-in -composite \) -gravity center -compose over -composite "$icons/tile.png"
for px in 128 256 512 1024; do magick "$icons/tile.png" -resize ${px}x$px "$icons/$px.png"; done
python3 -I - "$icons" "$app/Contents/Resources/AppIcon.icns" <<'PY'
import struct, sys
d, out = sys.argv[1:]
body = b"".join(t + struct.pack(">I", 8 + len(png)) + png for t, png in
                ((t.encode(), open(f"{d}/{px}.png", "rb").read()) for t, px in (("ic07", 128), ("ic08", 256), ("ic09", 512), ("ic10", 1024))))
open(out, "wb").write(b"icns" + struct.pack(">I", 8 + len(body)) + body)
PY
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)  # [workspace.package]
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleExecutable</key><string>opentennis</string>
	<key>CFBundleIdentifier</key><string>io.github.fizl0.hst</string>
	<key>CFBundleName</key><string>OpenTennis</string>
	<key>CFBundleDisplayName</key><string>OpenTennis</string>
	<key>CFBundlePackageType</key><string>APPL</string>
	<key>CFBundleIconFile</key><string>AppIcon</string>
	<key>CFBundleShortVersionString</key><string>$version</string>
	<key>CFBundleVersion</key><string>$(git rev-list --count HEAD)</string>
	<key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
	<key>CFBundleSupportedPlatforms</key><array><string>MacOSX</string></array>
	<key>LSMinimumSystemVersion</key><string>11.0</string>
	<key>LSArchitecturePriority</key><array><string>arm64</string></array>
	<key>LSApplicationCategoryType</key><string>public.app-category.sports-games</string>
	<key>NSHighResolutionCapable</key><true/>
	<key>NSSupportsAutomaticGraphicsSwitching</key><true/>
	<key>NSLocalNetworkUsageDescription</key><string>Finds and joins matches on your local network.</string>
</dict>
</plist>
PLIST
rcodesign sign "$app" >/dev/null  # no certificate given: an ad-hoc signature (binds Info.plist and the binary)
# the .dmg: an ISO 9660 + Rock Ridge image (keeps the symlink and modes) of the app and an Applications link, compressed
vol=$stage/dmg && mkdir -p "$vol" && mv "$app" "$vol/" && ln -s /Applications "$vol/Applications"
xorrisofs -quiet -D -l -V OpenTennis -no-pad -r -dir-mode 0755 -o "$stage/raw.iso" "$vol"
rm -f "$out"
dmg "$stage/raw.iso" "$out" >/dev/null
echo "$out ($(du -h "$out" | cut -f1))"
