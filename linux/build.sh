#!/bin/bash
# Builds dist/qallap@ahmadramaddann.github.io.zip, the GNOME extension.
set -euo pipefail
cd "$(dirname "$0")/.."
uuid=qallap@ahmadramaddann.github.io

linux/check-modules.sh
cargo build --locked --release -p qallap-wasm --target wasm32-unknown-unknown

stage=$(mktemp -d)
trap 'rm -r "$stage"' EXIT
cp linux/extension/* "$stage"
cp target/wasm32-unknown-unknown/release/qallap_wasm.wasm "$stage/qallap.wasm"
cp LICENSE "$stage"
# The version, from Cargo.toml, so the window knows when it has been updated.
python3 -I - "$stage/metadata.json" Cargo.toml <<'PY'
import json, pathlib, sys, tomllib
metadata = pathlib.Path(sys.argv[1])
said = json.loads(metadata.read_text())
said['version-name'] = tomllib.loads(pathlib.Path(sys.argv[2]).read_text())['workspace']['package']['version']
metadata.write_text(json.dumps(said, indent=2, ensure_ascii=False) + '\n')
PY
mkdir -p dist
rm -f "dist/$uuid.zip"
(cd "$stage" && zip -qX - ./*) >"dist/$uuid.zip"
echo "dist/$uuid.zip"
