# ADR — Capability-oriented HAL

## Status
PROPOSED

## Decision
Define typed capability-oriented contracts for display, audio, input, storage, network, media and device discovery. Backends advertise supported capabilities and return explicit `Unsupported` for unavailable features.

## Consequences
Do not model all TVs as having the same tuner, HDR, codec, refresh-rate, HDMI-CEC or Bluetooth feature set.
