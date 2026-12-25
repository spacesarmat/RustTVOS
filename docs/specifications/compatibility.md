# Tizen Compatibility Specification

## Scope

Initial goal: selected Tizen Web Application behavior and documented Web APIs. This is not a promise of complete Tizen application compatibility.

## Required inventory

For each API:
- Tizen API name and version.
- Documentation URL and license/usage constraints.
- API behavior and lifecycle semantics.
- Rust TV OS implementation status.
- Unsupported cases.
- Automated conformance test.
- Device/runtime evidence.

## Compatibility test corpus

Create representative applications covering:
- App launch/exit/suspend/resume.
- Remote key events and focus navigation.
- Network access.
- Local storage and application data.
- Display information.
- Audio/video playback.
- Subtitles and track selection.
- Device capabilities.
- Error handling and permission prompts.

## Native applications

Native Tizen application support is blocked until ABI, native API, runtime, signing and proprietary dependency feasibility is assessed. Do not claim binary compatibility based only on package parsing.

## DRM and protected content

Protected playback is a separate legal and hardware integration project. Do not bypass DRM or vendor security. Unsupported protected playback must fail clearly and safely.
