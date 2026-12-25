# Agent Operating Rules — Rust TV OS

## Mission

Build Rust TV OS as a Rust-first Smart TV platform whose target OS base is Redox. Maintain a separately scoped Tizen compatibility/migration track. Never represent the project as a ready-to-install replacement for Samsung Tizen.

## Mandatory reading order

Before changing code or architecture, read:

1. `AGENTS.md`
2. `docs/knowledge/README_FIRST.md`
3. `docs/knowledge/AGENTS.md`
4. `docs/architecture/overview.md`
5. Relevant ADRs in `docs/adr/`
6. Relevant specifications in `docs/specifications/`
7. The milestone plan and acceptance criteria for the task.

Do not search randomly for implementation details before reading project documentation. Do not invent missing decisions. If documentation conflicts, stop and report the conflict.

## Change discipline

- Work in one small, reviewable step at a time.
- State the exact files to be changed and why before broad changes.
- Do not modify unrelated repositories or directories.
- Do not silently expand scope.
- Do not add dependencies without documenting purpose, license, platform support, maintenance status and alternatives.
- Keep platform-independent logic separate from Redox and Tizen/Linux adapters.
- Public contracts must be versioned and tested.
- Avoid speculative abstractions. Introduce interfaces only where a real platform boundary exists.
- Do not claim a feature works without a reproducible test on its stated target.

## Safety and hardware rules

- No flashing, partitioning, bootloader replacement, Secure Boot changes, firmware downgrade, or factory recovery manipulation on a retail TV without explicit owner approval and a model-specific, independently verified recovery procedure.
- QEMU is the default early development target.
- Never assume that a Samsung TV exposes UEFI, an unlockable bootloader, writable system partitions, or a supported third-party recovery path.
- Never describe Smart Hub factory reset as a Tizen firmware rollback.
- Samsung's public Smart TV developer FAQ says firmware downgrade is unsupported. Treat return to stock firmware as **unproven per-model** until tested using an authorized method.
- Preserve original firmware and partition metadata where legally and technically possible, but do not assume that a readable backup is bootable or restorable.
- Do not bypass DRM, Secure Boot, signature checks, access controls, or vendor security mechanisms.

## Rust rules

- Prefer safe Rust.
- Every `unsafe` block requires a local `// SAFETY:` justification and review.
- No `unsafe` in platform-independent crates unless explicitly approved by an ADR.
- Use `Result` for recoverable failures; do not panic in long-running services for expected errors.
- Define error types at module boundaries.
- Avoid blocking work in async/event loops.
- Do not use `unwrap()`/`expect()` in production service paths.
- Add unit tests for logic and integration tests for IPC/platform boundaries.
- Pin toolchain and dependencies once the workspace is bootstrapped.

## Architecture rules

- `crates/core/*` must not depend on concrete Redox or Tizen/Linux backends.
- `crates/platform-redox/*` contains Redox-specific integration. OS-level integration assets live under `platforms/redox/`.
- `crates/platform-tizen-linux/*` is a compatibility/migration adapter for a Linux/Tizen environment; it is not a claim that the Tizen OS can run on Redox. OS-level integration assets live under `platforms/tizen-linux/`.
- HAL traits describe capabilities, not assumed hardware.
- Capability discovery must report unsupported features explicitly.
- Tizen APIs are implemented only from documented and legally usable specifications.
- Native Tizen binary compatibility is out of scope until a dedicated feasibility ADR approves it.
- DRM and licensed codecs are separate legal and engineering gates.

## Tests and acceptance

- Run the narrowest relevant tests first.
- Record exact commands, target triple, toolchain, hardware/VM and results.
- Never mark an acceptance criterion passed from code inspection alone if it requires runtime/hardware evidence.
- Keep `docs/roadmap/acceptance-matrix.md` current.
- A failed or unavailable hardware test must be marked BLOCKED/NOT TESTED, not PASS.

## Documentation and decisions

- Architectural decisions go into ADRs.
- Every feature specification includes scope, non-goals, API/contract, failure modes, security implications, tests and acceptance criteria.
- Update `README_FIRST.md` when the required reading order or project state changes.
- Keep a decision log for assumptions that remain unresolved.

## Required task report

At the end of each task, report:
1. What changed.
2. What did not change.
3. Tests run and results.
4. Risks or unresolved questions.
5. Exact next step.
