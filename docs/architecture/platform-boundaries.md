# Platform Boundaries

## Redox Native

Redox-specific code may use Redox system calls, Schemes, namespaces, `libredox`, Redox driver protocols and Redox filesystem facilities. Keep these details behind `platform-redox` crates.

## Tizen/Linux adapter

This adapter may use documented Tizen APIs and Linux interfaces available to the deployment environment. It must not be linked into Redox binaries unless its dependencies are portable and explicitly supported.

## Compatibility tiers

- **T1 — Web app/API compatibility:** selected Tizen Web APIs and lifecycle behavior.
- **T2 — Native service/API compatibility:** selected documented native APIs, only after feasibility and legal review.
- **T3 — Hardware/firmware port:** boot, drivers, GPU, media, audio, input, network and recovery on an exact TV model.

Passing T1 does not imply T2 or T3.

## No false abstraction

A contract must not hide fundamental platform differences. If a capability cannot be represented consistently, expose capability-specific extensions or return `Unsupported`; do not silently emulate incorrect behavior.

## Cross-platform tests

Each contract must have:
- pure logic tests;
- mock backend tests;
- Redox integration tests when available;
- Tizen/Linux adapter tests when available;
- hardware tests for device-specific behavior.
