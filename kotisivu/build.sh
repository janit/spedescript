#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --release -p kotisivu --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/kotisivu.wasm kotisivu/julkinen/kotisivu.wasm
ls -l kotisivu/julkinen/kotisivu.wasm
