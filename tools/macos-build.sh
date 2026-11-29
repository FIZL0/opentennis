#!/usr/bin/env bash
# M162: cross-build hst for Apple Silicon Macs on Linux: clang + rustup's ld64.lld against MacOSX.sdk from
# tools/ios-sdk.py (the same Xcode .xip as iOS; tools/ios-build.sh is the iPhone twin of this).
# Usage: tools/macos-build.sh [cargo args…]   (default: build --release -p hst)
set -euo pipefail
sdk=${HST_MACOS_SDK:-$HOME/.local/share/hst-ios/MacOSX.sdk}
[ -d "$sdk" ] || { echo "no SDK at $sdk: run tools/ios-sdk.py Xcode.xip (plan/HUMAN.md: download Xcode.xip into ~/Downloads)" >&2; exit 1; }
t=aarch64-apple-darwin
rustc --print target-libdir --target $t 2>/dev/null | xargs test -d || { echo "needs (once): rustup target add $t" >&2; exit 1; }
lld=$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld/ld64.lld
min=11.0  # Big Sur: the first macOS on Apple Silicon, and Rust's floor for this target
export SDKROOT=$sdk MACOSX_DEPLOYMENT_TARGET=$min
export CC_aarch64_apple_darwin=clang CXX_aarch64_apple_darwin=clang++
export CFLAGS_aarch64_apple_darwin="-target arm64-apple-macos$min -isysroot $sdk"
export CXXFLAGS_aarch64_apple_darwin=$CFLAGS_aarch64_apple_darwin
export CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER=clang
# B788: SDL3's cmake build (sdl3-sys): a static library, so cmake's checks compile without linking (there is no Apple
# ld here), LLVM's archiver indexes the Mach-O objects, and libraries come from the SDK, never the host
tc=${CARGO_TARGET_DIR:-target}/macos-cmake.cmake
mkdir -p "$(dirname "$tc")"
cc=$(command -v clang) ar=$(command -v llvm-ar) ranlib=$(command -v llvm-ranlib)
cat > "$tc" <<EOF
set(CMAKE_SYSTEM_NAME Darwin)
set(CMAKE_SYSTEM_PROCESSOR arm64)
set(CMAKE_OSX_ARCHITECTURES arm64)
set(CMAKE_OSX_SYSROOT $sdk)
set(CMAKE_OSX_DEPLOYMENT_TARGET $min)
set(CMAKE_C_COMPILER $cc)
set(CMAKE_CXX_COMPILER $cc++)
set(CMAKE_OBJC_COMPILER $cc)
set(CMAKE_C_COMPILER_TARGET arm64-apple-macos$min)
set(CMAKE_OBJC_COMPILER_TARGET arm64-apple-macos$min)
set(CMAKE_AR $ar)
set(CMAKE_RANLIB $ranlib)
set(CMAKE_TRY_COMPILE_TARGET_TYPE STATIC_LIBRARY)
set(CMAKE_FIND_ROOT_PATH $sdk)
set(CMAKE_FIND_ROOT_PATH_MODE_PROGRAM NEVER)
set(CMAKE_FIND_ROOT_PATH_MODE_LIBRARY ONLY)
set(CMAKE_FIND_ROOT_PATH_MODE_INCLUDE ONLY)
set(CMAKE_FIND_ROOT_PATH_MODE_PACKAGE ONLY)
set(SDL_SHARED OFF CACHE BOOL "" FORCE)
set(SDL_TESTS OFF CACHE BOOL "" FORCE)
EOF
export CMAKE_TOOLCHAIN_FILE_aarch64_apple_darwin=$(realpath "$tc")
export CARGO_TARGET_AARCH64_APPLE_DARWIN_RUSTFLAGS="-C link-arg=-target -C link-arg=arm64-apple-macos$min -C link-arg=-isysroot -C link-arg=$sdk -C link-arg=-fuse-ld=lld -C link-arg=--ld-path=$lld"
[ $# -gt 0 ] || set -- build --release -p hst
exec cargo "$1" --target $t "${@:2}"
