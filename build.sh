#!/bin/sh
# Builds the four plug-in modules into dist/:
#   xtool-studio.wasm      xTool Studio project (.xs), German messages
#   xtool-studio-en.wasm   the same, English messages
#   xtool-svg.wasm         clean SVG for xTool, German messages
#   xtool-svg-en.wasm      the same, English messages
# Needs the wasm32 target: `rustup target add wasm32-unknown-unknown`.
set -eu
cd "$(dirname "$0")"
mkdir -p dist
build() {
  # An empty RUSTFLAGS keeps SIMD off: the plug-in host does not accept SIMD instructions.
  RUSTFLAGS= cargo rustc --release --lib --crate-type cdylib --target wasm32-unknown-unknown ${XBUILD:-} --features "$2" --target-dir "target/$1"
  cp "target/$1/wasm32-unknown-unknown/release/vectorcraft_xtool_export.wasm" "dist/$1.wasm"
  echo "dist/$1.wasm ($(wc -c < "dist/$1.wasm") bytes)"
}
build xtool-studio ""
build xtool-studio-en "en"
build xtool-svg "svg"
build xtool-svg-en "svg,en"
