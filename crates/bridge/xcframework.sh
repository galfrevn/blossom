#!/bin/sh
set -eu

cd "$(dirname "$0")"

export MACOSX_DEPLOYMENT_TARGET=14.0
target=$(rustc --print host-tuple)

cargo build --package blossom-bridge --release --target "$target"

rm -rf generated/universal generated/core.xcframework

xcodebuild -create-xcframework \
  -library "../../target/$target/release/libblossom_bridge.a" \
  -headers generated/headers \
  -output generated/core.xcframework
