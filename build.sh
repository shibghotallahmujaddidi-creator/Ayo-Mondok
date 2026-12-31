#!/bin/sh
# Rakit: Rust -> WebAssembly -> satu file dist/index.html
set -e
cd "$(dirname "$0")"
mkdir -p dist
RUSTC=${RUSTC:-rustc}
rm -f dist/*.o; $RUSTC --edition 2021 -C opt-level=3 -C lto=fat -C panic=abort -C strip=symbols --crate-name ayo_mondok --crate-type cdylib --target wasm32-unknown-unknown src/lib.rs -o dist/game.wasm
python3 - <<'P'
import base64,json,os
h=open('web/index.html',encoding='utf-8').read()
w=base64.b64encode(open('dist/game.wasm','rb').read()).decode()
assert '/*WASM*/' in h
d=json.load(open('web/suara/daftar.json',encoding='utf-8')) if os.path.exists('web/suara/daftar.json') else {}
naskah=open('src/story.rs',encoding='utf-8').read()
for t in d.values(): assert t in naskah, 'Teks suara tidak ada di story.rs: '+t
v={t:base64.b64encode(open('web/suara/'+f,'rb').read()).decode() for f,t in d.items()}
m={f[:-4]:base64.b64encode(open('web/musik/'+f,'rb').read()).decode() for f in sorted(os.listdir('web/musik')) if f.endswith('.mp3')}
open('dist/index.html','w',encoding='utf-8').write(h.replace('/*WASM*/',w).replace('/*MUSIK*/',json.dumps(m)).replace('/*SUARA*/',json.dumps(v,ensure_ascii=False)))
P
mkdir -p docs && cp dist/index.html docs/index.html
ls -la dist
