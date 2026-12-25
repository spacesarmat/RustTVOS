# Acceptance Matrix

Legend: `NOT STARTED`, `IN PROGRESS`, `PASS`, `FAIL`, `BLOCKED`, `NOT APPLICABLE`.

| ID | Requirement | Evidence required | Initial status |
|---|---|---|---|
| M0-01 | Redox source revision pinned | commit hash + license | NOT STARTED |
| M0-02 | Reproducible build environment | setup doc + build log | NOT STARTED |
| M0-03 | Redox boots in QEMU | boot log + test result | NOT STARTED |
| M0-04 | ARM64 reference board selected | board datasheet + support analysis | NOT STARTED |
| M0-05 | Three Samsung models profiled | completed hardware profiles | NOT STARTED |
| M0-06 | Recovery status determined per model | vendor evidence + reviewed procedure | NOT STARTED |
| M1-01 | CI build succeeds | CI run URL/log | IN PROGRESS (local `cargo test` passed 2026-12-25; workflow `.github/workflows/ci.yml` added, no CI run yet) |
| M1-02 | IPC smoke test succeeds | automated test output | NOT STARTED |
| M2-01 | Service crash isolation | integration test | NOT STARTED |
| M2-02 | Bounded restart/backoff | deterministic test | NOT STARTED |
| M3-01 | ARM64 reference boot | serial log + board details | NOT STARTED |
| M3-02 | Display/input/network basic I/O | hardware test report | NOT STARTED |
| M4-01 | Compositor proof | video/measurement evidence | NOT STARTED |
| M4-02 | Hardware decode proof | decoder capability + playback evidence | NOT STARTED |
| M5-01 | Web runtime proof | sample app + test report | NOT STARTED |
| M5-02 | Tizen Web API conformance subset | API matrix + tests | NOT STARTED |
| M6-01 | Remote-operated shell | end-to-end test | NOT STARTED |
| M7-01 | Exact-model boot feasibility | model-specific report | NOT STARTED |
| M7-02 | Factory recovery verified | witnessed recovery test | NOT STARTED |
| M8-01 | Signed update verification | tamper/replay tests | NOT STARTED |
| M8-02 | Power-loss update recovery | fault-injection test | NOT STARTED |
| M8-03 | Security and license review | signed review reports | NOT STARTED |

A criterion requiring runtime or hardware evidence cannot pass by code inspection alone.

## Test evidence log

### 2026-12-25 — Local workspace `cargo test` (host, not CI, not Redox)

- Command: `cargo test` (run from the workspace root, exit code 0)
- Target triple: `x86_64-pc-windows-msvc` (host Windows)
- Toolchain: `cargo 1.100.1 (3acc79c0c 2026-11-05)`, `rustc 1.100.1 (20ddd0171 2026-11-25)`
- Hardware/VM: desktop host, not QEMU, not Redox, not ARM64
- Dependencies locked: 7 crates (proc-macro2, unicode-ident, quote, serde_core, serde, syn, serde_derive); `Cargo.lock` was generated
- Result: PASS on host — `capability-model`: 0 tests; `platform-contract`: 1 passed (`tests::unknown_capability_is_not_treated_as_supported`); doc-tests: 0 tests each
- Scope: this proves only that the two scaffold crates compile and their unit test passes on the Windows host. It is not a Redox build, not a QEMU boot, and not CI evidence.
- Related criteria: M1-01 stays IN PROGRESS because no CI run exists. M0-03 (Redox boots in QEMU) stays NOT STARTED.

### 2026-12-25 — CI workflow and toolchain pin

- Toolchain pinned in `rust-toolchain.toml` to `1.100.1` (was the `stable` channel).
- `Cargo.lock` is kept in the repository for reproducible dependency resolution.
- CI workflow added at `.github/workflows/ci.yml` (GitHub Actions, `ubuntu-latest`): `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
- No CI run has happened: the folder is not a Git repository and has no remote. M1-01 cannot pass until a run URL exists.
