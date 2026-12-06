# UniFFI exposes the core

**Status:** accepted

## Context

Swift needs to call Rust and receive state changes. Hand-written C bindings are error-prone and grow with every type.

## Decision

`crates/bridge` is a UniFFI facade built with procedural macros, without a separate interface file. It exposes one object with three operations: start the core, subscribe to state, send an intent. It defines its own FFI records and maps application types to them. The bindings generator is a binary inside the same crate.

The crate is shipped to Xcode as a static library inside an xcframework, built for the architecture of the Mac that builds it: arm64 on Apple silicon, which is all the release ships, and x86_64 on an Intel Mac that builds from source. Until December 2026 it was built for both and joined with `lipo`, which doubled the slowest step of the pipeline for a slice no build linked.

## Consequences

- The FFI surface is small and deliberate. Domain types can change without breaking Swift.
- The bridge holds mapping code that looks repetitive. It is the cost of an explicit boundary.
- Generated Swift is never edited. It is excluded from periphery.
- The release build of the core is the slowest step of the pipeline. The bindings are generated from that same build, so the core is compiled once.
