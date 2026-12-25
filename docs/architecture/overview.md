# Architecture Overview

## 1. Product definition

Rust TV OS is a Rust-first Smart TV platform targeting Redox OS. It reuses suitable open-source components and defines its own TV-oriented services, APIs, shell and application SDK.

The project has two related but distinct deliverables:

- **Redox Native Edition:** the target platform, built on Redox kernel, Redox userspace, drivers and IPC.
- **Tizen Migration/Compatibility Track:** tooling and adapters for selected Tizen/Linux environments, intended to preserve selected application/API behavior and investigate device migration. This track does not imply that Tizen's Linux userspace can run unchanged on Redox.

## 2. Architectural layers

```text
+------------------------------------------------------------+
| TV Shell / Home / Launcher / Settings / Accessibility     |
+------------------------------------------------------------+
| App Runtime: Native Rust | Web Runtime | Tizen Web Compat  |
+------------------------------------------------------------+
| TV Services: App, Media, Network, Input, Update, Account   |
+------------------------------------------------------------+
| Platform Contracts: Display, Audio, Input, Storage, Media  |
+-------------------------------+----------------------------+
| Redox Backend                 | Tizen/Linux Adapter        |
| Schemes, drivers, Redox APIs   | Tizen APIs, Linux services |
+-------------------------------+----------------------------+
| Redox OS                      | Existing Tizen/Linux stack  |
+-------------------------------+----------------------------+
| Hardware / SoC / Firmware / Boot chain                     |
+------------------------------------------------------------+
```

## 3. Design principles

1. Rust-first, not Rust-only: unavoidable firmware, vendor libraries and upstream components may use other languages.
2. Platform-independent domain logic.
3. Explicit capability discovery; never assume a TV feature exists.
4. Process isolation for independently failing services.
5. Versioned IPC and public APIs.
6. Secure defaults and least privilege.
7. Model-specific hardware certification.
8. Recoverability before installation.
9. Reuse upstream Redox mechanisms instead of recreating them.
10. No dependency on proprietary Samsung internals unless documented, licensed and approved.

## 4. Workspace boundaries

- `crates/contracts/*`: stable data types and service contracts.
- `crates/core/*`: platform-independent business logic.
- `crates/services/*`: service implementations and orchestration.
- `crates/platform-redox/*`: Redox-specific adapters.
- `crates/platform-tizen-linux/*`: Tizen/Linux compatibility adapters.
- `crates/runtime/*`: app lifecycle and runtime interfaces.
- `crates/ui/*`: shell and UI integration.
- `crates/tools/*`: developer and validation tools.
- `docs/*`: architecture, ADRs, specifications and test evidence.

## 5. Initial runtime strategy

The first milestone is headless Redox boot and service proof in QEMU. Do not begin with Chromium, DRM, 4K video, or a Samsung TV installer. These are downstream milestones with independent feasibility gates.

## 6. Proposed UI strategy

Rust owns system state, service APIs and security decisions. TypeScript/React is a candidate presentation layer. The UI framework is not locked until a graphics stack, compositor and browser/runtime feasibility assessment is complete on Redox. A web UI must not be a prerequisite for boot or recovery.

## 7. Media strategy

Define a stable `MediaBackend` contract first. Evaluate GStreamer and alternative pipelines separately. Hardware decode, protected playback, HDR and licensed codecs are per-device and per-license capabilities. Software decode is a reference fallback only where performance and licensing permit.

## 8. Security boundaries

- Apps do not access hardware devices directly by default.
- Services expose narrow IPC interfaces.
- Permissions are explicit and auditable.
- Package signatures and update signatures are mandatory before production.
- Secrets are not stored in plain configuration.
- Secure Boot integration depends on device capabilities and signing authority.
- Recovery images must be authenticated and version-checked.

## 9. Reliability model

A crash in a non-critical service must not crash the kernel or unrelated services. The supervisor restarts eligible services with bounded backoff. Repeated failure enters degraded mode and records diagnostics. Update activation is transactional where platform storage and boot mechanisms support it.
