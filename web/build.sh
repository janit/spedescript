#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/spedescript.wasm web/spedescript.wasm
ls -l web/spedescript.wasm
