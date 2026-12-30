#!/bin/sh
# Rakit: Rust -> WebAssembly -> satu file dist/index.html
set -e
cd "$(dirname "$0")"
mkdir -p dist
RUSTC=${RUSTC:-rustc}
rm -f dist/*.o; $RUSTC --edition 2021 -C opt-level=3 -C lto=fat -C panic=abort -C strip=symbols --crate-name ayo_mondok --crate-type cdylib --target wasm32-unknown-unknown src/lib.rs -o dist/game.wasm
python3 - <<'P'
import base64
h=open('web/index.html',encoding='utf-8').read()
w=base64.b64encode(open('dist/game.wasm','rb').read()).decode()
assert '/*WASM*/' in h
open('dist/index.html','w',encoding='utf-8').write(h.replace('/*WASM*/',w))
P
mkdir -p docs && cp dist/index.html docs/index.html
ls -la dist
