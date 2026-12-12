#!/usr/bin/env bash
# Cross-build hst for iPhone on Linux: clang + rustup's ld64.lld against the SDK from tools/ios-sdk.py.
# Usage: tools/ios-build.sh [cargo args…]   (default: build --release -p hst)
# HST_IOS_SIM=1: for the iOS Simulator on an Apple-silicon Mac instead (target aarch64-apple-ios-sim, against the
# iPhoneSimulator.sdk that `tools/ios-sim.sh sdk` copies from the Mac); tools/ios-sim.sh sets it.
set -euo pipefail
min=15.0  # iPhone 13 Pro shipped with 15
if [ -n "${HST_IOS_SIM:-}" ]; then
	sdk=${HST_IOS_SIM_SDK:-$HOME/.local/share/hst-ios/iPhoneSimulator.sdk} target=aarch64-apple-ios-sim clang=arm64-apple-ios$min-simulator
	[ -d "$sdk" ] || { echo "no SDK at $sdk: run tools/ios-sim.sh sdk" >&2; exit 1; }
else
	sdk=${HST_IOS_SDK:-$HOME/.local/share/hst-ios/iPhoneOS.sdk} target=aarch64-apple-ios clang=arm64-apple-ios$min
	[ -d "$sdk" ] || { echo "no SDK at $sdk: run tools/ios-sdk.py Xcode.xip" >&2; exit 1; }
fi
lld=$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld/ld64.lld
t=${target//-/_} T=${t^^}
export SDKROOT=$sdk IPHONEOS_DEPLOYMENT_TARGET=$min
export "CC_$t=clang" "CXX_$t=clang++"
export "CFLAGS_$t=-target $clang -isysroot $sdk" "CXXFLAGS_$t=-target $clang -isysroot $sdk"
export "CARGO_TARGET_${T}_LINKER=clang"
export "CARGO_TARGET_${T}_RUSTFLAGS=-C link-arg=-target -C link-arg=$clang -C link-arg=-isysroot -C link-arg=$sdk -C link-arg=-fuse-ld=lld -C link-arg=--ld-path=$lld"
[ $# -gt 0 ] || set -- build --release -p hst
exec cargo "$1" --target $target "${@:2}"
