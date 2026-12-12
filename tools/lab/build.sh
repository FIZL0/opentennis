#!/bin/sh
# T165: the browser build the Roster lab page loads (web/pkg, as tools/web.sh's WebGL2 one, without wasm-opt): the
# same game, whose `RosterLab` export runs the character select with no disc. tools/web.sh's build serves it too.
set -e
cd "$(dirname "$0")/../.."
CARGO_TARGET_DIR=$PWD/target-wasm cargo build -p hst --target wasm32-unknown-unknown --release --features ship
wasm-bindgen --target web --no-typescript --out-dir web/pkg target-wasm/wasm32-unknown-unknown/release/hst.wasm
