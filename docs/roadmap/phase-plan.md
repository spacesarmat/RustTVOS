# Phase Plan and Exit Gates

Estimates are intentionally omitted until hardware and staffing are known. Each phase ends with evidence-based exit criteria.

## M0 — Feasibility and architecture

Deliverables:
- Confirm Redox build/boot path and pinned upstream revision.
- Run Redox in QEMU.
- Select candidate ARM64 reference board.
- Create Samsung model research matrix for at least 3 representative models spanning target generations.
- Review licensing and recovery feasibility.
- Approve ADR baseline.

Exit gate: Redox QEMU boot evidence, ARM64 board choice, model-specific risk register and no unresolved contradiction in architecture.

## M1 — Minimal Redox platform

Deliverables:
- Reproducible build environment.
- Bootable Redox image in QEMU.
- Serial and persistent logs.
- Basic process and Scheme/IPC smoke tests.
- Automated boot test.

Exit gate: repeatable clean build and boot in CI or documented local runner; test evidence attached.

## M2 — Contracts and service supervisor

Deliverables:
- Initial contract crates.
- Service lifecycle state machine.
- Health reporting and bounded restart.
- Host-side mock backend.

Exit gate: contract tests and service crash/restart tests pass.

## M3 — Reference hardware and HAL

Deliverables:
- ARM64 reference board boot.
- Display/input/network/storage adapter prototypes.
- Capability discovery.
- Device profile.

Exit gate: basic I/O verified on reference board. This does not certify Samsung TV support.

## M4 — Graphics and media feasibility

Deliverables:
- Graphics stack evaluation.
- Compositor proof.
- Audio output proof.
- Media backend feasibility report.
- Hardware decode feasibility by target.

Exit gate: measured frame output and playback on selected hardware; unsupported features documented.

## M5 — Application runtime

Deliverables:
- Native app lifecycle prototype.
- Web runtime feasibility.
- Tizen Web API coverage plan and test corpus.

Exit gate: sample web app lifecycle works on reference target; no claim of complete Tizen compatibility.

## M6 — TV shell

Deliverables:
- Remote navigation.
- Home/launcher/settings shell.
- Display scaling and accessibility.
- Crash recovery of shell.

Exit gate: end-to-end remote-operated UI on reference hardware.

## M7 — Samsung model feasibility ports

Deliverables:
- Per-model boot and driver analysis.
- Vendor recovery dossier.
- Model-specific proof-of-concept only where legally and technically allowed.

Exit gate: one exact model reaches an approved support state with verified recovery. No generation-wide claims.

## M8 — Production hardening

Deliverables:
- Signed package/update pipeline.
- Recovery tests.
- Security review.
- Performance and endurance results.
- SBOM and license notices.
- Release process.

Exit gate: release candidate passes all mandatory test suites for each certified device profile.
