#!/bin/sh
# Builds the npm package into bindings/wasm/pkg. Run in the dev image.
set -eu
cd "$(dirname "$0")/../.."
cargo build -p eight-bells-wasm --profile wasm --target wasm32-unknown-unknown
rm -rf bindings/wasm/pkg
wasm-bindgen --target web --out-dir bindings/wasm/pkg --out-name eight_bells \
    "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/wasm/eight_bells_wasm.wasm"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' bindings/wasm/Cargo.toml | head -1)
cat > bindings/wasm/pkg/package.json <<JSON
{
  "name": "eight-bells-wasm",
  "version": "$version",
  "description": "Judges playtime against limits the player set: the Eight Bells engine as WebAssembly.",
  "license": "MIT",
  "repository": { "type": "git", "url": "git+https://github.com/MightyOwl4/eight-bells.git" },
  "type": "module",
  "main": "eight_bells.js",
  "module": "eight_bells.js",
  "types": "eight_bells.d.ts",
  "files": ["eight_bells.js", "eight_bells.d.ts", "eight_bells_bg.wasm", "eight_bells_bg.wasm.d.ts", "README.md", "LICENSE"],
  "sideEffects": false
}
JSON
cp LICENSE bindings/wasm/pkg/
cp bindings/wasm/README.md bindings/wasm/pkg/
