#!/bin/sh
# Baut den Wasm-Client des Live-Webservers und legt ihn in webclient/dist/ (wird ins Programm eingebettet
# und ist eingecheckt, damit am Mac kein Wasm-Werkzeug nötig ist).
# Einmalig: rustup target add wasm32-unknown-unknown && cargo install wasm-bindgen-cli --version 0.2.130 --locked
set -e
cd "$(dirname "$0")/../webclient"
cargo build --release --target wasm32-unknown-unknown
OUT=${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/notizbuch_web.wasm
wasm-bindgen --target web --no-typescript --out-dir dist --out-name notizbuch_web "$OUT"
ls -l dist
