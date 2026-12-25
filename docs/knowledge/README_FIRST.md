# README_FIRST — Project Entry Point

**Project:** Rust TV OS  
**Document baseline:** v0.1.0  
**Status:** Architecture proposal; implementation has not started.

## Read in this order

1. Repository `AGENTS.md`
2. This file
3. `docs/knowledge/AGENTS.md`
4. `docs/architecture/overview.md`
5. `docs/architecture/platform-boundaries.md`
6. ADR-001 through ADR-013 as relevant
7. `docs/specifications/` relevant specification
8. `docs/roadmap/phase-plan.md`
9. `docs/roadmap/acceptance-matrix.md`

## Current objective

Create a verifiable Redox-based Smart TV reference platform, then evaluate whether specific Samsung Tizen TV models can be supported through a compatibility/migration path.

## Non-negotiable assumptions

- Redox is not Linux and does not provide drop-in compatibility with Tizen's Linux kernel interfaces.
- Tizen 4+ is not one uniform hardware target. Support must be certified per model / SoC / boot chain.
- A Tizen Web application compatibility layer is a narrower and more realistic initial goal than full native Tizen application compatibility.
- Samsung's published FAQ says firmware downgrade is unsupported. A factory reset is not a firmware downgrade.
- No retail-device installation until the model-specific boot/recovery gate is approved.

## Project state

| Area | State |
|---|---|
| Architecture concept | Drafted |
| ADR baseline | ADR-000 to ADR-012 PROPOSED; ADR-013 ACCEPTED 2026-12-25 |
| Rust workspace | Contracts, capability model, service supervisor and Redox process runner; `cargo test` passes on host (41 tests, 2026-12-25) |
| Service supervisor | `service-supervisor` crate: lifecycle contract with `Degraded` health, attempts and failure reason, `ServiceRunner` boundary, reusable host mock runner (`service_supervisor::mock`), bounded restart/backoff, per-service restart policy (own policy or none; supervisor default applies to `register`), caller-driven `tick(now_ms)` loop, stability-window reset; `redox-process-runner` crate implements `ServiceRunner` with real Redox child processes (M2-01, M2-02 PASS on host and in Redox QEMU, 3 of 3 runs, second on a fresh clean build, third with guest self-test for per-service policy and no-policy; caller owns the clock) |
| CI | GitHub Actions workflow active; first run passed 2026-12-25 (M1-01) |
| Redox build | Built 2026-12-25 from commit `3c9b9cd` in upstream CI container (M0-02 PASS) |
| QEMU boot | 3 of 3 boots reached `redox login:` on 2026-12-25 (M0-03 PASS) |
| IPC smoke test | Pipe (`echo | cat`) and Scheme read (`/scheme/file/etc/hostname`) pass in Redox guest, 2026-12-25 (M1-02 PASS) |
| Automated boot test | Clean rebuild from fresh clone PASS (12 min 49 s); 3 of 3 automated boot+IPC runs PASS on that build, 2026-12-25 |
| ARM64 board | Raspberry Pi 3 Model B+ (`raspi3bp`) selected 2026-12-25 (M0-04 PASS); not booted; ARM64 QEMU pre-check: image builds, `raspi3bp` QEMU blocked by firmware HTTP 403, generic QEMU `virt` fails in storage/IRQ handling before login (`nvmed` timeout on init; virtio needs unimplemented aarch64 MSI-X; AHCI/USB attempts failed; local `nvmed` intx patch did not resolve it); no working QEMU ARM64 boot yet (`docs/operations/m3-arm64-qemu-precheck.md`); M3-01 blocked by hardware |
| Tizen model matrix | 3 models profiled (RESEARCH_ONLY, 2026-12-25; M0-05 PASS with caveat: UNKNOWN fields = limit of public Samsung data) |
| Tizen API conformance | Not implemented |
| TV hardware port | Not started |
| Rollback path | Unproven; 3 profiled models `RECOVERY_UNKNOWN` (M0-06); install blocked |

## First milestone

M0: architecture and feasibility. **Exit gate closed 2026-12-25**: Redox QEMU build/boot proof (M0-02, M0-03), candidate ARM64 board (M0-04), per-model Samsung TV feasibility dossier (M0-05, M0-06) and no open architecture contradiction (ADR-013).

M1: minimal Redox platform. **Exit gate closed 2026-12-25**: repeatable clean build from a fresh clone, automated boot test (3 of 3 runs), serial logs and IPC smoke tests (M1-01, M1-02).

M2: contracts and service supervisor. **Exit gate closed 2026-12-25**: `platform-contract` accepted as the initial contract crate; other contract crates deferred to M3; lifecycle, health, bounded restart, per-service restart policy, tick loop and host mock backend pass 41 host tests; real Redox process crash isolation, restart, stop, per-service policy (`Degraded` after one restart) and no-policy behavior (stays `Failed`, 0 attempts) pass in the QEMU guest via `redox-process-runner` (3 of 3 runs, second on a fresh clean build: build log `docs/operations/logs/redox-build-20261225T192802Z-3c9b9cd.log`, QEMU log `docs/operations/logs/redox-runner-qemu-20261225T194158Z-3c9b9cd.log`; third with per-service policy self-test log `docs/operations/logs/redox-runner-qemu-20261225T201213Z-3c9b9cd.log`). Next phase: M3. M3 plan and evidence criteria recorded in `docs/roadmap/acceptance-matrix.md`; M3-01 is blocked by hardware (board not available), ARM64 QEMU pre-check is supporting evidence only.
