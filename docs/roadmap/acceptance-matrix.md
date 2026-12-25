# Acceptance Matrix

Legend: `NOT STARTED`, `IN PROGRESS`, `PASS`, `FAIL`, `BLOCKED`, `NOT APPLICABLE`.

| ID | Requirement | Evidence required | Initial status |
|---|---|---|---|
| M0-01 | Redox source revision pinned | commit hash + license | PASS (redox-os/redox `3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b`, MIT, accessed 2026-12-25) |
| M0-02 | Reproducible build environment | setup doc + build log | IN PROGRESS (setup doc `docs/operations/redox-build-environment.md` added 2026-12-25; build log missing) |
| M0-03 | Redox boots in QEMU | boot log + test result | NOT STARTED |
| M0-04 | ARM64 reference board selected | board datasheet + support analysis | NOT STARTED |
| M0-05 | Three Samsung models profiled | completed hardware profiles | NOT STARTED |
| M0-06 | Recovery status determined per model | vendor evidence + reviewed procedure | NOT STARTED |
| M1-01 | CI build succeeds | CI run URL/log | PASS (run 51794204093, 2026-12-25, https://github.com/spacesarmat/RustTVOS/actions/runs/51794204093) |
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

### 2026-12-25 — First CI run (GitHub Actions, ubuntu-latest)

- Push: branch `main` pushed to `https://github.com/spacesarmat/RustTVOS` (commits `5653312`, `5795c57`).
- Run: https://github.com/spacesarmat/RustTVOS/actions/runs/51794204093 — status PASS, job `test` finished in 20s.
- Steps that passed: `actions/checkout@v4`, `dtolnay/rust-toolchain` (Rust 1.100.1), `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
- Target triple of the runner: Linux x86_64 (`ubuntu-latest`). This is not Redox and not QEMU.
- Result: M1-01 moves to PASS. M0-03 (Redox boots in QEMU) stays NOT STARTED.
- Note: runner shows one warning — `actions/checkout@v4` targets Node.js 20, which is deprecated; the run still passes.

### 2026-12-25 — Project licenses and Redox source pin (M0-01)

- Added `LICENSE` (MIT) and `LICENSE-APACHE` (Apache License 2.0 text from https://www.apache.org/licenses/LICENSE-2.0.txt), matching `license = "MIT OR Apache-2.0"` in `Cargo.toml`.
- Redox source pinned: repository `https://github.com/redox-os/redox`, branch `master`, commit `3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b` (commit date 2026-12-24T11:53:51Z, subject `Merge branch 'nodejs' into 'master'`), accessed 2026-12-25 via `git ls-remote` and GitHub API.
- Upstream license reported by GitHub API: `MIT`.
- Scope: this pins only the top-level `redox-os/redox` repository. Downstream Redox repositories and dependencies are not pinned yet. No Redox source was cloned or built.
- Result: M0-01 moves to PASS.

### 2026-12-25 — Redox build environment document (M0-02, partial)

- Added `docs/operations/redox-build-environment.md`: host requirements (Linux x86_64 Debian/Ubuntu, rootless Podman, QEMU), pinned Redox commit `3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b`, Redox toolchain `nightly-2026-05-24` (separate from workspace `1.100.1`), exact commands, build log convention and acceptance mapping.
- Added `docs/operations/logs/README.md` (log naming, required header, rules) and unignored `docs/operations/logs/*.log` in `.gitignore`.
- Current machine facts recorded: Windows host with Docker 29.9.3 (WSL2 `docker-desktop`), no Podman, no `qemu-system-x86_64` in `PATH`. This host cannot run the selected procedure as is.
- No Redox source was cloned or built; no log exists. M0-02 stays IN PROGRESS, M0-03 stays NOT STARTED.
