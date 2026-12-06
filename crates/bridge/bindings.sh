#!/bin/sh
set -eu

cd "$(dirname "$0")"

export MACOSX_DEPLOYMENT_TARGET=14.0
target=$(rustc --print host-tuple)
built=../../target/$target/release

cargo build --package blossom-bridge --release --target "$target"

rm -rf generated/swift generated/headers
mkdir -p generated/swift generated/headers

"$built/bindgen" generate \
  --library "$built/libblossom_bridge.a" \
  --language swift \
  --out-dir generated/swift

mv generated/swift/*.h generated/headers/
mv generated/swift/*.modulemap generated/headers/module.modulemap
