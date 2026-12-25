# ADR — Rust-first system core

## Status
PROPOSED

## Decision
Write new system services and platform-independent logic in Rust. Existing upstream components, firmware, codecs and vendor libraries may use other languages where reuse or compatibility requires it.

## Rules
- Safe Rust by default.
- `unsafe` requires documented safety invariants and review.
- No blanket ban on C/C++ dependencies; evaluate each dependency.
- Keep FFI narrow and isolated.
