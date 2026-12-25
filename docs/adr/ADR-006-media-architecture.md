# ADR — Media backend abstraction

## Status
PROPOSED

## Decision
Define a platform-independent playback/session API and pluggable media backends. Evaluate GStreamer and native Redox components as candidates; do not assume GStreamer currently builds or runs on Redox.

## Constraints
Protected playback, DRM, Dolby/DTS, HDR and codec availability require hardware and licensing verification per target.
