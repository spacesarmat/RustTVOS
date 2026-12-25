# Module Contracts — Initial Specification

## Contract design rules

- Contracts are versioned independently from implementations.
- Types must be serializable only when crossing a process boundary; do not serialize every internal call.
- Every request has defined success, failure, timeout and cancellation behavior.
- Unknown optional fields must be safely ignored where forward compatibility is intended.
- Breaking changes require a major contract version and migration plan.
- No contract assumes hardware capability without discovery.

## Initial contracts

| Contract | Core responsibilities | Initial status |
|---|---|---|
| PlatformInfo | OS, arch, platform build and feature set | Proposed |
| CapabilitySet | Supported features and constraints | Proposed |
| DeviceRegistry | Enumerate, add/remove and identify devices | Proposed |
| DisplayControl | Modes, buffers, display properties | Proposed |
| AudioControl | Outputs, routes, volume and formats | Proposed |
| InputEvents | Remote, keyboard, mouse, gamepad events | Proposed |
| StorageAccess | Volumes, mount lifecycle and capacity | Proposed |
| NetworkControl | Interfaces, connection state and diagnostics | Proposed |
| MediaSession | Playback lifecycle, seek, track selection | Proposed |
| AppLifecycle | Install metadata, launch, suspend, terminate | Proposed |
| UpdateControl | Update check, verify, stage, activate, health | Proposed |

## Error model

Every contract must distinguish:
- `Unsupported`: capability absent on this platform/device.
- `PermissionDenied`: caller lacks permission.
- `NotFound`: target resource absent.
- `Busy`: resource temporarily unavailable.
- `Timeout`: operation exceeded deadline.
- `InvalidInput`: request violates schema or range.
- `Unavailable`: service/device not ready.
- `Internal`: unexpected failure with diagnostic correlation ID.

## Capability discovery

Capabilities are structured data, not booleans alone. Example: video decode capability includes codec, profile, level, bit depth, resolution, frame rate, HDR metadata support, secure/protected path requirement and whether hardware acceleration is confirmed.

## Initial Rust shape (illustrative, not final ABI)

```rust
pub enum CapabilityStatus {
    Supported,
    Unsupported,
    Restricted,
    Unknown,
}

pub struct Capability<T> {
    pub status: CapabilityStatus,
    pub limits: Option<T>,
    pub evidence: CapabilityEvidence,
}

pub enum PlatformError {
    Unsupported,
    PermissionDenied,
    NotFound,
    Busy,
    Timeout,
    InvalidInput,
    Unavailable,
    Internal,
}
```

The actual public API and wire encoding must be reviewed before stabilization.
