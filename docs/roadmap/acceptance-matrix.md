# Acceptance Matrix

Legend: `NOT STARTED`, `IN PROGRESS`, `PASS`, `FAIL`, `BLOCKED`, `NOT APPLICABLE`.

| ID | Requirement | Evidence required | Initial status |
|---|---|---|---|
| M0-01 | Redox source revision pinned | commit hash + license | PASS (redox-os/redox `3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b`, MIT, accessed 2026-12-25) |
| M0-02 | Reproducible build environment | setup doc + build log | PASS (doc `docs/operations/redox-build-environment.md`; build log `docs/operations/logs/redox-build-20261225T142200Z-3c9b9cd.log`, 70 recipes, exit 0, 2026-12-25) |
| M0-03 | Redox boots in QEMU | boot log + test result | PASS (3 of 3 boots reached `redox login:`, 2026-12-25; logs `docs/operations/logs/redox-qemu-boot-*.log`; TCG in Docker container, not KVM) |
| M0-04 | ARM64 reference board selected | board datasheet + support analysis | PASS (Raspberry Pi 3 Model B+, Redox board id `raspi3bp`; `docs/operations/m0-04-reference-board.md`, 2026-12-25; not booted yet) |
| M0-05 | Three Samsung models profiled | completed hardware profiles | PASS (owner accepted 2026-12-25; 3 models in `docs/compatibility/samsung-tv-matrix.csv`, RESEARCH_ONLY; empty fields marked UNKNOWN are the limit of public Samsung data, not a claim of full coverage) |
| M0-06 | Recovery status determined per model | vendor evidence + reviewed procedure | PASS (all 3 models `RECOVERY_UNKNOWN`; Samsung FAQ Q8/Q9/Q10 + per-model support pages checked 2026-12-25; install not allowed on any model) |
| M1-01 | CI build succeeds | CI run URL/log | PASS (run 51794204093, 2026-12-25, https://github.com/spacesarmat/RustTVOS/actions/runs/51794204093) |
| M1-02 | IPC smoke test succeeds | automated test output | PASS (2026-12-25): host wire test `ipc_smoke.rs` (7 tests) and real Redox IPC smoke test `scripts/redox-ipc-smoke.py` (pipe + `/scheme/file/etc/hostname` read in QEMU, log `docs/operations/logs/redox-ipc-smoke-20261225T155310Z-3c9b9cd.log`) |
| M2-01 | Service crash isolation | integration test | PASS on host mock runner and Redox QEMU (2026-12-25): host crash-isolation tests (2) plus real child process crash isolation in the Redox guest via `redox-process-runner` (`crates/platform-redox/process-runner`), three QEMU runs: existing image log `docs/operations/logs/redox-runner-qemu-20261225T190541Z-3c9b9cd.log`, fresh clean build log `docs/operations/logs/redox-runner-qemu-20261225T194158Z-3c9b9cd.log`, and per-service policy self-test log `docs/operations/logs/redox-runner-qemu-20261225T201213Z-3c9b9cd.log` |
| M2-02 | Bounded restart/backoff | deterministic test | PASS on host logic and Redox QEMU (2026-12-25): restart tracker with logical time, supervisor health (`Degraded`, restart attempts, failure reason), controlled `tick` loop, stability-window reset, per-service restart policy (own policy or none), reusable host mock runner in `service_supervisor::mock`, 26 supervisor tests; real process restart and stop in QEMU (new pid 49 -> 53) and guest self-test with per-service policy (own policy limit 1, 50 ms delay: one restart then `Degraded`) and no-policy service (stays `Failed`, 0 attempts, never restarted); three QEMU runs: existing image log `docs/operations/logs/redox-runner-qemu-20261225T190541Z-3c9b9cd.log`, fresh clean build log `docs/operations/logs/redox-runner-qemu-20261225T194158Z-3c9b9cd.log`, per-service policy self-test log `docs/operations/logs/redox-runner-qemu-20261225T201213Z-3c9b9cd.log`; supervisor has no OS clock |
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

## M1 exit gate

M1 deliverables: reproducible build environment (M0-02), bootable Redox image in QEMU (M0-03), serial and persistent logs (`docs/operations/logs/`), basic process and Scheme/IPC smoke tests (M1-02), automated boot test (`scripts/redox-ipc-smoke.py`, which boots, logs in and runs the IPC checks with no manual steps).

Exit gate condition: repeatable clean build and boot in CI or documented local runner, with test evidence attached.

- Clean build from a fresh clone: PASS 2026-12-25, log `docs/operations/logs/redox-build-20261225T161543Z-3c9b9cd.log`.
- Automated boot test on that clean build: 3 of 3 runs PASS, logs `docs/operations/logs/redox-boot-test-1-20261225T162930Z-3c9b9cd.log`, `...-2-20261225T162949Z-...log`, `...-3-20261225T163006Z-...log`.
- **M1 exit gate: CLOSED 2026-12-25.** Runner is the documented local Docker runner from ADR-013 (no CI job runs QEMU).

## M2 exit gate

M2 deliverables: initial contract crates, service lifecycle state machine, health reporting and bounded restart, host-side mock backend.

Exit gate condition: contract tests and service crash/restart tests pass.

Owner decision (2026-12-25) on «initial contract crates»:

- `platform-contract` is enough as the initial contract crate for M2. It holds the versioned primitives (`Capability`, `CapabilityStatus`, `CapabilityEvidence`, `PlatformError`, `PLATFORM_CONTRACT_VERSION`) and the service lifecycle types (`ServiceId`, `ServiceState`, `ServiceHealth`), with contract tests on the host.
- The other contracts from `docs/specifications/module-contracts.md` (`DeviceRegistry`, `DisplayControl`, `AudioControl`, `InputEvents`, `StorageAccess`, `NetworkControl`, `MediaSession`, `AppLifecycle`, `UpdateControl`) are NOT created in M2. They are deferred until an M3 adapter or service is the first real consumer. Reason: the specification marks them as Proposed, and project rules forbid speculative abstractions.
- Status of deliverables: initial contract crates — done within the scope above; lifecycle state machine — `Supervisor` states and transitions; health reporting and bounded restart — `ServiceHealth`, `RestartTracker`, `tick` loop, stability window; host-side mock backend — `service_supervisor::mock`.
- Evidence for the exit gate: 41 host tests pass (`cargo test --locked --workspace`), including contract tests (`platform-contract`: 4 unit + 7 `ipc_smoke`), runner unit tests (`redox-process-runner`: 4) and crash/restart tests (`crash_isolation`: 2, `per_service_policy`: 2, `restart_backoff`: 3, `supervisor_loop`: 5, `service-supervisor` unit: 14). CI run 51822797255 for the earlier host checkpoint: success.
- **M2 exit gate: CLOSED 2026-12-25.** Host logic tests and the real Redox QEMU test pass: 3 of 3 QEMU runs PASS: first on the existing image (log `docs/operations/logs/redox-runner-qemu-20261225T190541Z-3c9b9cd.log`), second on a fresh clean build from a new clone (build log `docs/operations/logs/redox-build-20261225T192802Z-3c9b9cd.log`, QEMU log `docs/operations/logs/redox-runner-qemu-20261225T194158Z-3c9b9cd.log`), and third with the extended guest self-test on the fresh-build image (guest binary sha256 `2d0b5781...`, log `docs/operations/logs/redox-runner-qemu-20261225T201213Z-3c9b9cd.log`). A first attempt of the extended self-test failed in the guest because the test expected `Failed` after the limit-1 restart; the service correctly went to `Degraded`; the test was corrected and rerun (failed log `docs/operations/logs/redox-runner-qemu-20261225T200502Z-3c9b9cd-fail1.log`). The Redox process runner appends the real process start, crash isolation, restart, stop, per-service policy and no-policy evidence. Limits: the fresh image build used cached binary packages (`REPO_BINARY=1`, 70 cooked + `relibc` cached); the guest self-test used the already-built image (no new image build for the guest test change); the supervisor has no OS clock (the caller supplies time).

Follow-up completed after the host gate closure (2026-12-25):

- Redox process runner adapter implementing `ServiceRunner` in `crates/platform-redox/process-runner` (real process start, non-blocking status, stop) and a QEMU test for real process crash isolation and restart. This removes the `NOT TESTED` caveat on M2-01 and M2-02. See the journal entry and `docs/operations/redox-runner-qemu-test.md`.
- Per-service restart policies in `service-supervisor`: each service can have its own `RestartPolicy` or none; the supervisor-wide policy is only the default for `register`. See the journal entry below.
- Fresh clean Redox build and second QEMU runner run on that image: PASS (`docs/operations/logs/redox-runner-qemu-20261225T194158Z-3c9b9cd.log`), see the journal entry below.

What remains for M3:

- Other supervisor extensions, only when a real service needs them.
- Additional contract crates from `module-contracts.md`, created together with the first real adapter or service.
- M3-01 (ARM64 reference boot) and M3-02 (display/input/network basic I/O), still NOT STARTED.

## M3 plan and evidence criteria

M3 deliverables (`docs/roadmap/phase-plan.md`): ARM64 reference board boot; display/input/network/storage adapter prototypes; capability discovery; device profile.

Exit gate: basic I/O verified on the reference board. This does not certify Samsung TV support.

Plan recorded 2026-12-25 (ordered):

1. M3-01 hardware boot: Raspberry Pi 3 Model B+ (`raspi3bp`), Redox `config/aarch64/raspi3bp/minimal.toml`. Owner action required before any hardware work: buy the board, microSD card (8 GB or larger), 5 V / 2.5 A power supply, 3.3 V USB-to-TTL serial adapter, USB keyboard and HDMI display, and a second card for recovery (list in `docs/operations/m0-04-reference-board.md` section 6). Until the board exists, M3-01 is blocked by hardware. Prepared while waiting (2026-12-25, NOT TESTED on hardware): boot procedure `docs/operations/m3-01-board-boot-procedure.md`, M3-01 report template `docs/operations/m3-01-boot-report-template.md`, M3-02 report template `docs/operations/m3-02-io-test-report-template.md`. Firmware gate from `Ivan/redox_firmware` is still HTTP 403 from this container and unverified for license (ADR-012).
2. Supporting pre-work for M3-01 while the board is unavailable: build the `aarch64` `raspi3bp` minimal image and boot it in `qemu-system-aarch64` (or QEMU ARM64 if upstream uses another firmware path). This checks the ARM64 build and boot path only. It is NOT M3-01 evidence.
3. M3-02 basic I/O on the board, one adapter at a time: display, input, network, storage. For each adapter add only the contract or capability type that the real adapter consumes; create no speculative contract crates. Record capability discovery with explicit `Unsupported`/`Unknown` values.
4. Device profile for the board per `docs/specifications/hardware-profile.md`; keep Samsung TV rows unchanged (`RESEARCH_ONLY`).

Evidence criteria:

- M3-01 requires: board details (model, hardware revision, serial/UART wiring), image and build metadata (Redox commit `3c9b9cd...`, build log, image sha256 before boot, `raspi3bp` config), boot medium method and firmware source/version (microSD; firmware license must be reviewed before use per ADR-012), raw serial log from the physical board showing boot stages to a login prompt or init stage, operator and UTC timestamps, and PASS/FAIL result. A QEMU `aarch64` boot log is supporting evidence only and cannot move M3-01 to PASS.
- M3-02 requires a hardware test report on the reference board for each basic I/O item: exact commands, observed output, serial or photo evidence, capability discovery report with explicit unsupported items, and the device profile record. Code inspection or host tests alone cannot pass it.
- Any failed or unavailable hardware test is marked `BLOCKED` or `NOT TESTED`, never `PASS`.

Current M3 status (2026-12-25): M3-01 is `NOT STARTED` and blocked by hardware (board not ordered or received); M3-02 is `NOT STARTED` and depends on M3-01. Board workflow documents (procedure and report templates) are prepared and NOT TESTED on hardware.

ARM64 QEMU pre-check (supporting evidence only, 2026-12-25):

- ARM64 build for `BOARD=raspi3bp CONFIG_NAME=minimal`: PASS (`MAKE_EXIT:0`, image sha256 `3f577ddf...`, build log `docs/operations/logs/redox-arm64-build-20261225T202032Z-3c9b9cd.log`).
- `raspi3bp` QEMU target: BLOCKED. `make qemu ARCH=aarch64 BOARD=raspi3bp CONFIG_NAME=minimal live=no` stops when downloading the required U-Boot firmware from `gitlab.redox-os.org/Ivan/redox_firmware`: HTTP 403 Forbidden (log `docs/operations/logs/redox-arm64-qemu-raspi3bp-20261225T202125Z-3c9b9cd-firmware403.log`). Firmware source/license/maintenance are still unverified.
- Generic `aarch64` QEMU `virt` with UEFI/AAVMF (`CONFIG_NAME=minimal live=no`): FAIL. UEFI loads `Redox OS Bootloader 1.0.0 on aarch64/UEFI`, the kernel starts and `init` starts, but the storage driver panics before the root filesystem mounts (`nvmed` panic at `drivers/storage/nvmed/src/main.rs:144` with QEMU NVMe; `virtio-blkd` panic at `drivers/pcid/src/driver_interface/irq_helpers.rs:313` with `disk=virtio`), then `redoxfs` cannot mount and boot does not reach login (logs `docs/operations/logs/redox-arm64-qemu-virt-nvme-20261225T202219Z-3c9b9cd.log`, `docs/operations/logs/redox-arm64-qemu-virt-virtio-20261225T202502Z-3c9b9cd.log`).
- Follow-up attempts (same day, supporting only): virtio legacy → `virtio common capability missing`; `disk=ata` still uses virtio → same MSI-X panic; manual AHCI not seen by UEFI; USB boot loads kernel/initfs but root does not mount; local-only `nvmed` patch (`intx=false -> true`) followed by `base` and image rebuild still hits `nvmed` `timeout on init`. No working ARM64 QEMU boot found; M3-01 remains `NOT STARTED` and blocked by hardware. Logs and analysis: `docs/operations/m3-arm64-qemu-precheck.md` section 6.
- Conclusion: ARM64 image builds, but no working QEMU boot at the pinned revision on this container. No M3-01 evidence; board order remains the blocking owner action. Details: `docs/operations/m3-arm64-qemu-precheck.md`.

Third QEMU run evidence (2026-12-25):

- Work: extended guest self-test for per-service restart policy (own policy limit 1, base 50 ms, max 50 ms -> crash, one restart, second crash -> `Degraded`) and no-policy service (crash -> `Failed`, 0 attempts, no decision, never restarted), plus script expected markers.
- Guest result: `PER_SERVICE_POLICY_PASS once_pids=54->57 once_attempts=1 once_degraded=true`; `NO_POLICY_PASS plain_pid=55 plain_attempts=0 plain_restarts=0`; `RUNNER_SELFTEST_PASS`; previous markers also PASS.
- Log: `docs/operations/logs/redox-runner-qemu-20261225T201213Z-3c9b9cd.log`; image `/work/redox-m2-clean` (sha256 before run `be2384b3...`), QEMU TCG.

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

### 2026-12-25 — Redox build and QEMU boot (M0-02, M0-03)

Environment used: Windows 11 host with Docker Desktop 29.9.3 (WSL2). No Podman and no QEMU on the Windows host, so the build ran inside the upstream CI container image `docker.io/redoxos/redox-base-x86_64:latest` (Debian 13, digest `sha256:2c5df10bb52f2163e5647e7f0f514aa191a2662cb4c43b7c199e6b1fda041469`) in a Docker named volume (`redox-m0-work`), with the settings of the upstream `.gitlab-ci.yml` `img` job.

Build:

- Source: `git clone https://github.com/redox-os/redox.git`, checkout `3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b`.
- Command: `PODMAN_BUILD=0 SKIP_CHECK_TOOLS=1 REPO_BINARY=1 FSTOOLS_NO_MOUNT=1 COOKBOOK_VERBOSE=false make desktop`.
- Attempt 1 failed: source tree was on a Windows bind mount; recipe `pop-icon-theme` failed with `Package archive error: Failed to commit transaction ... No such file or directory (os error 2) ... Renaming file`.
- Attempt 2 passed: fresh clone and build inside the Linux volume. 70 recipes cooked, 0 failed, `MAKE_EXIT:0`.
- Artifacts: `build/x86_64/desktop/harddrive.img` (681574400 bytes, sha256 `cea83a39320409f9feaf603ee93e9e8d469e10b5fdb633d024d75fd63d37033a` before boot), `build/x86_64/desktop/redox-live.iso` (681574400 bytes, sha256 `75b301001fe7f33d01c1b0a0182a3aefda76610331b52fcd718d79fa1fe632f1`).
- Log: `docs/operations/logs/redox-build-20261225T142200Z-3c9b9cd.log`. Artifacts are not committed (size); they stay in the Docker volume.

QEMU boot:

- Command: `PODMAN_BUILD=0 SKIP_CHECK_TOOLS=1 FSTOOLS_NO_MOUNT=1 make qemu gpu=no kvm=no` inside the same container; QEMU 10.0.13, machine q35, 4 vCPU, 2048 MB RAM, `-nographic -vga none`, TCG (no `/dev/kvm` in the container).
- Result: 3 of 3 boots reached the `redox login:` prompt (run 1: 150 s timeout; runs 2 and 3: 60 s timeout). QEMU exit code 124 means `timeout` stopped it after the prompt appeared.
- Logs: `docs/operations/logs/redox-qemu-boot-20261225T143846Z-3c9b9cd.log`, `...-2-...`, `...-3-...`.
- Observed non-fatal messages: `orbital` cannot open a display (expected with `gpu=no`), ALSA finds no sound card (expected), AHCI logs `I/O error` lines during early boot.
- Not tested: KVM acceleration, graphical output, login, any guest application.

Result: M0-02 PASS, M0-03 PASS. Environment deviation from `redox-build-environment.md`: Docker instead of Podman on the Windows host.

### 2026-12-25 — ARM64 reference board selection (M0-04)

- Added `docs/operations/m0-04-reference-board.md`.
- Selected candidate: Raspberry Pi 3 Model B+ (SoC Broadcom BCM2837B0, 4x Cortex-A53 1.4 GHz, 1 GB RAM, VideoCore IV, microSD boot, 4x USB 2.0, HDMI, Ethernet 300 Mbps, Wi-Fi 802.11ac, Bluetooth 4.2).
- Upstream support at pinned commit `3c9b9cd`: `config/aarch64/raspi3bp/minimal.toml`, `BOARD=raspi3bp` path in `mk/qemu.mk`, Redox Book page "Raspberry Pi".
- Datasheet source: Raspberry Pi 3 Model B+ product brief, accessed 2026-12-25.
- Rejected: Raspberry Pi 4 (no upstream board config), RK3399/Amlogic boards (no upstream board config), QEMU virt (not physical hardware).
- Scope: selection only. No board was ordered, flashed or booted. M3-01 stays NOT STARTED.
- Risks recorded: Redox ARM64 support is limited; external firmware repo `Ivan/redox_firmware` is unverified for license and maintenance; no Secure Boot/TPM on this board.
- Result: M0-04 moves to PASS.

### 2026-12-25 — Three Samsung TV models profiled (M0-05, partial)

- Filled `docs/compatibility/samsung-tv-matrix.csv` with three models:
  - UE55JU6400 — 2015, Tizen 2.3, 55 in 4K 60 Hz LCD; SoC reported as Samsung Hawk-M by displayspecifications.com (not confirmed by Samsung).
  - UE55NU8000 — 2018, Tizen 4.0, 55 in 4K 120 Hz VA LCD, HDR10/HDR10+/HLG.
  - QE55Q80T — 2020, Tizen 5.5, 55 in QLED 4K.
- Added `docs/compatibility/README.md` with model choice, sources and field rules.
- Tizen version per model year cross-checked with Samsung Developer "General Specifications" and "Web Engine Specifications" (accessed 2026-12-25).
- Samsung Developer FAQ checked (accessed 2026-12-25): firmware downgrade unsupported, forced update unsupported, reset does not change firmware. All three rows record `factory_recovery=UNKNOWN`.
- Gaps: SoC (except UE55JU6400 third-party claim), CPU arch, GPU, RAM, storage, boot chain, Secure Boot, hardware decode, DRM, remote (models 1 and 3) and recovery stay UNKNOWN. No device was touched.
- Result: M0-05 stays IN PROGRESS. It moves to PASS only when the owner accepts the gaps as documented research limits or orders deeper per-model research.

### 2026-12-25 — Recovery status per Samsung model (M0-06)

- Checked Samsung support pages for UE55JU6400K (IE), UE55NU8000T (UK) and UE55NU8009T (IE), and QE55Q80TAT (UK), plus the Samsung Developer Smart TV FAQ (Q8, Q9, Q10).
- UE55JU6400 and UE55NU8000 support pages offer only USB firmware upgrade files and "Firmware Update User Manual" PDFs for newer firmware. QE55Q80T page offers user manuals and reset articles.
- Samsung FAQ: forced firmware update unsupported (Q8), firmware downgrade unsupported (Q9), factory reset changes settings and DUID but does not change firmware (Q10).
- Result per model: `factory_recovery=RECOVERY_UNKNOWN` for UE55JU6400, UE55NU8000 and QE55Q80T. No vendor-authorized restore-to-factory procedure is public or verified; service-center tools are not documented for third parties.
- `docs/compatibility/samsung-tv-matrix.csv` updated: `factory_recovery` column, `recovery_evidence` with sources, notes.
- `docs/compatibility/README.md`: added recovery section with sources and the reason for `RECOVERY_UNKNOWN` over `RECOVERY_UNAVAILABLE`.
- No device was modified. Installation stays blocked on all three models.
- Result: M0-06 moves to PASS (status determined). This is not a recovery capability.

### 2026-12-25 — M0-05 accepted as complete with caveat

- Owner decision: accept the three Samsung TV profiles as they are.
- Fields left `UNKNOWN` (SoC, CPU arch, GPU, RAM, storage, boot chain, Secure Boot, hardware decode, DRM, recovery, some remote/network data) are recorded as the limit of publicly available Samsung data for these consumer models. They are not guessed.
- Profiles stay `RESEARCH_ONLY`. No device was touched; no compatibility claim is made.
- Result: M0-05 moves from IN PROGRESS to PASS with this caveat. All M0 criteria (M0-01 to M0-06) are now PASS or closed with recorded caveats.

### 2026-12-25 — M0 exit gate: architecture path contradiction resolved

- `AGENTS.md` architecture rules now use the workspace layout from `docs/architecture/overview.md` and `repository-layout.md`: `crates/core/*`, `crates/platform-redox/*`, `crates/platform-tizen-linux/*`. OS integration assets stay under `platforms/redox/` and `platforms/tizen-linux/`.
- No other file in the repository used the old `core/` or `platforms/redox/` code paths; `docs/architecture/repository-layout.md` already showed the `crates/` layout.
- Open deviation recorded for M0: the Redox build procedure in `docs/operations/redox-build-environment.md` names Podman on Linux, while the recorded build ran with Docker in the upstream CI container. No ADR records this yet.
- M0 exit gate state: Redox QEMU boot evidence (M0-03), ARM64 board choice (M0-04), model-specific risk register (M0-05, M0-06) and no unresolved architecture contradiction are done; the Podman/Docker procedure ADR is still open.

### 2026-12-25 — Contract wire-boundary IPC smoke test (M1-02)

- Added `crates/contracts/platform-contract/tests/ipc_smoke.rs` with 7 integration tests: JSON round trip of `Capability<T>` with limits, without limits (`null`), all `CapabilityStatus` variants, all `PlatformError` variants, unknown extra field ignored, missing optional `limits` field decodes to `None`, and `PLATFORM_CONTRACT_VERSION == "0.1.0"`.
- Added `PLATFORM_CONTRACT_VERSION` constant (`env!("CARGO_PKG_VERSION")`) to `platform-contract`.
- Added dev-dependency `serde_json = "1"` (resolved 1.0.157; transitive: itoa 1.0.19, memchr 2.8.4, zmij 1.0.23). Purpose: JSON encoder for contract wire tests only. License: MIT OR Apache-2.0. No OS calls; portable. Alternatives: bincode, hand-written encoder. Documented in `Cargo.toml`.
- Commands on host: `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
- Environment: Windows host (`x86_64-pc-windows-msvc`), `cargo 1.100.1`, `rustc 1.100.1`, workspace toolchain `1.100.1`.
- Result: 8 tests passed (1 unit in `platform-contract`, 7 in `ipc_smoke`), 0 failed; clippy exit 0; fmt exit 0.
- CI run: https://github.com/spacesarmat/RustTVOS/actions/runs/51806474475 — success (`ubuntu-latest`: `cargo test --locked --workspace`, clippy, fmt).
- Scope limit: this test exercises the serialized contract boundary on the host. It does not open a Redox Scheme, socket or process channel. A real Redox IPC smoke test stays NOT TESTED and must be added before M1 can be called complete.
- Result: M1-02 moves to PASS for the contract wire-boundary test only, with the caveat above.

### 2026-12-25 — ADR-013 accepted; M0 exit gate closed

- Added `docs/adr/ADR-013-redox-build-container.md` (Status ACCEPTED, decision date 2026-12-25, owner @spacesarmat).
- Pinned build image by digest: `docker.io/redoxos/redox-base-x86_64@sha256:2c5df10bb52f2163e5647e7f0f514aa191a2662cb4c43b7c199e6b1fda041469`.
- Two paths recorded for the same image: rootless Podman on Linux (upstream-recommended, NOT TESTED by this project) and Docker Desktop on Windows/WSL2 (verified, used for M0-02/M0-03 evidence). Build tree must live on a Linux filesystem; Windows bind mount forbidden for recorded evidence.
- Updated `docs/operations/redox-build-environment.md`: status ACCEPTED, pinned digest, section 6a container commands (Docker/Podman), section 6b native Podman path, section 8 host state, section 10 recorded run. `docs/knowledge/README_FIRST.md` updated (M0 exit gate closed, ADR-013 in reading list).
- M0 exit gate check: Redox QEMU boot evidence (M0-03), ARM64 board choice (M0-04), model-specific risk register (M0-05, M0-06), no unresolved architecture contradiction (paths fixed in `AGENTS.md`; build procedure mismatch resolved by ADR-013). **M0 exit gate: CLOSED 2026-12-25.**
- Next phase: M1.

### 2026-12-25 — Real Redox IPC smoke test (M1-02 final)

- Added `scripts/redox-ipc-smoke.py` (Python standard library only). It boots the built image in QEMU inside the build container, logs in over the serial console as `user`, runs one guest command with `ion -c` and checks exact output lines.
- Guest command: `ion -c 'echo IPC_PIPE_OK_4121 | cat; cat /scheme/file/etc/hostname; echo; echo IPC_SMOKE_DONE'`.
- Check 1 (pipe between two processes): line `IPC_PIPE_OK_4121` from `echo | cat`.
- Check 2 (Scheme read): line `redox` from `/scheme/file/etc/hostname`.
- Commands on the Docker host (`redox-m0-build2` container, image `redoxos/redox-base-x86_64@sha256:2c5df10b…`):
  - `docker cp scripts/redox-ipc-smoke.py redox-m0-build2:/work/redox-ipc-smoke.py`
  - `docker exec redox-m0-build2 bash -lc 'cd /work/redox && python3 /work/redox-ipc-smoke.py --redox-dir /work/redox --log /work/ipc-smoke.log'`
  - `docker cp redox-m0-build2:/work/ipc-smoke.log docs/operations/logs/redox-ipc-smoke-20261225T155310Z-3c9b9cd.log`
- Environment: Windows 11 host, Docker Desktop (WSL2), container Linux `x86_64` (WSL2 kernel 6.18), QEMU 10.0.13 with `make qemu gpu=no kvm=no` (TCG, no KVM), guest user `user` (uid 65535), Redox commit `3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b`.
- Result: `PASS: ok`, script exit code 0, run 2026-12-25T15:53:10Z to 15:53:29Z. Log committed at `docs/operations/logs/redox-ipc-smoke-20261225T155310Z-3c9b9cd.log`.
- Note: the image hash changes after every boot because QEMU writes to `harddrive.img`. The log records the hash before each run. `harddrive.img` is not deterministic after boot.
- Scope: this checks OS-level IPC (pipe Scheme via `|`, `file` Scheme read) in the Redox guest. It does not test Rust TV OS contract types inside Redox. M1-02 moves to PASS for both host wire test and real Redox IPC test. CI for this commit: https://github.com/spacesarmat/RustTVOS/actions/runs/51810528379 (success).

### 2026-12-25 — M1 exit gate: clean build and automated boot test

- Fresh clone of `https://github.com/redox-os/redox.git` at commit `3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b` into `/work/redox-m1-clean` in container `redox-m0-build2` (same pinned image as ADR-013).
- Clean build: `env PODMAN_BUILD=0 SKIP_CHECK_TOOLS=1 REPO_BINARY=1 FSTOOLS_NO_MOUNT=1 COOKBOOK_VERBOSE=false make desktop`. Start 2026-12-25T16:15:43Z, end 16:28:32Z (12 min 49 s), exit code 0, 70 recipes successful, 1 cached (`relibc`), 0 failed.
- Artifacts: `harddrive.img` 681574400 bytes (sha256 `bf122495e16b5f04681bbe342e29898658d29677283c9bcc0238e5d5fa2b40dc` before first boot), `redox-live.iso` 681574400 bytes (sha256 `86609314cb332f216abad7ce48d6f01f6fc8b6442d8eed0854652716c87d307c`). Image hashes differ from the first build because ISO and ext filesystem timestamps are not reproducible; sizes match. A fully bit-reproducible image is NOT verified.
- Build log: `docs/operations/logs/redox-build-20261225T161543Z-3c9b9cd.log` (header added before the raw output, output itself not edited).
- Automated boot test: `scripts/redox-ipc-smoke.py` run 3 times against the clean tree. Command inside container: `cd /work/redox-m1-clean && python3 /work/redox-m1-clean-ipc-smoke.py --redox-dir /work/redox-m1-clean --log /work/m1-boot-N.log`. Each run boots QEMU (`make qemu gpu=no kvm=no`, TCG), logs in as `user` and checks the pipe and file Scheme lines. Results: run 1 PASS (16:29:30Z–16:29:48Z, exit 0), run 2 PASS (16:29:49Z–16:30:06Z, exit 0), run 3 PASS (16:30:06Z–16:30:24Z, exit 0).
- Boot logs: `docs/operations/logs/redox-boot-test-1-20261225T162930Z-3c9b9cd.log`, `...-2-20261225T162949Z-3c9b9cd.log`, `...-3-20261225T163006Z-3c9b9cd.log`.
- Scope: the local Docker runner is the documented runner (ADR-013). GitHub Actions CI still runs only host build/tests/clippy/fmt; it does not build or boot Redox. No `/dev/kvm` was available, so all runs used TCG.
- Result: M1 exit gate CLOSED 2026-12-25. Next phase: M2.

### 2026-12-25 — Service crash isolation on host mock runner (M2-01, partial)

- Added service lifecycle types to `platform-contract` (`crates/contracts/platform-contract/src/service.rs`): `ServiceId`, `ServiceState` (`Stopped`, `Starting`, `Running`, `Failed`), `ServiceHealth` (state + optional last failure reason). Types are plain data with serde derives; serialize them only across a process boundary. 2 unit tests added.
- Added core crate `crates/core/service-supervisor` (workspace member). It has no OS-specific calls and no new external dependencies (depends only on `platform-contract`).
- `ServiceRunner` trait is the backend boundary: `start`, non-blocking `status`, `stop`. `Supervisor` stores per-service health, starts and stops services, and records crashes as `Failed` with a reason. `SupervisorError` and `RunnerError` are module boundary errors. No `unsafe`, no `unwrap()`/`expect()` in production code. `Cargo.lock` updated with the new local crate only.
- Integration test `crates/core/service-supervisor/tests/crash_isolation.rs` uses a host mock runner built on `std::thread`: service A panics (simulated crash), service B stays `Running` with no failure reason, the supervisor still starts a new service C, and B can then be stopped. Also checks that stopping an unknown service returns an error.
- Commands on host: `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
- Environment: Windows host (`x86_64-pc-windows-msvc`), `cargo 1.100.1`, `rustc 1.100.1`. Hardware/VM: desktop host, not QEMU, not Redox.
- Result: 14 tests passed (3 `platform-contract` unit, 7 `ipc_smoke`, 2 `service-supervisor` unit, 2 `crash_isolation` integration), 0 failed; clippy exit 0; fmt exit 0.
- Scope limit: this is a model test of supervisor logic with host threads. It does not prove OS-level process isolation in Redox. A Redox process runner adapter and a QEMU test are NOT TESTED and remain required for full M2-01 evidence. Restart policy and backoff are not implemented (M2-02).
- Result: M2-01 moves to PASS on the host mock runner only, with the caveat above. CI run for commit `4b93e6b`: https://github.com/spacesarmat/RustTVOS/actions/runs/51817236067 (success).

### 2026-12-25 — Bounded restart/backoff policy (M2-02, host)

- Added `crates/core/service-supervisor/src/restart.rs` (module `restart`) with pure logic and no external dependencies:
  - `RestartPolicy::new(max_restart_attempts, base_delay_ms, max_delay_ms)`: rejects zero attempts and max delay below base delay. `delay_ms(attempt)` doubles the base delay per 1-based attempt and caps at `max_delay_ms`; large attempt numbers saturate without overflow.
  - `RestartTracker`: `record_failure(now_ms)` returns `RestartAfter { attempt, delay_ms, restart_at_ms }` up to the limit, then `Degraded { failures }`. `record_success()` resets the counter. `RestartDecision::is_due(now_ms)` checks the planned time; `Degraded` is never due.
  - Time is supplied by the caller in milliseconds; there is no clock, thread or sleep inside the logic.
- Mock runner moved to `crates/core/service-supervisor/tests/common/mod.rs` and now queues one task per start, so tests can model crash then successful restart. `crash_isolation.rs` uses the shared mock.
- Integration test `crates/core/service-supervisor/tests/restart_backoff.rs`: service crashes at logical time 1000, decision is attempt 1 with 100 ms delay at 1100 ms (not due at 1099 ms, due at 1100 ms), restart starts and stays `Running`, `record_success()` resets the counter, service stops normally. Second test: with limit 2, decisions are 100 ms, 200 ms, then `Degraded` and no further retry.
- Unit tests in `restart.rs` cover invalid policies, doubling and cap, overflow safety, bounded failures to degraded, reset on success, and due-time check.
- Commands on host: `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
- Environment: Windows host (`x86_64-pc-windows-msvc`), `cargo 1.100.1`, `rustc 1.100.1`. Hardware/VM: desktop host, not QEMU, not Redox.
- Result: 22 tests passed (3 `platform-contract` unit, 7 `ipc_smoke`, 8 `service-supervisor` unit, 2 `crash_isolation`, 2 `restart_backoff`), 0 failed; clippy exit 0; fmt exit 0.
- Scope limit: the supervisor has no background timer loop yet. The caller (later a service or Redox adapter) must supply time and trigger the restart at `restart_at_ms`. Real process restart in Redox is NOT TESTED. Health reporting beyond `ServiceHealth` is not implemented.
- Result: M2-02 moves to PASS for the deterministic host logic, with the caveat above.

### 2026-12-25 — Health reporting linked to supervisor

- `ServiceState` in `platform-contract` now has `Degraded`. `ServiceHealth` now has `restart_attempts: u32` next to `state` and `last_failure`; constructors `failed(reason, restart_attempts)` and `degraded(reason, restart_attempts)` added. Contract unit tests updated for failure reason, attempts and degraded state.
- Supervisor integration (`crates/core/service-supervisor/src/lib.rs`):
  - `Supervisor::with_restart_policy(runner, policy)` gives every registered service a `RestartTracker`; `Supervisor::new(runner)` stays without a policy.
  - `refresh(id, now_ms)` now takes caller-supplied time. On a crash it records the failure in the tracker and sets `restart_decision`: health becomes `Failed` with the failure reason and attempts used, or `Degraded` with reason and attempts when the limit is reached. Normal exit clears the decision and resets the failure sequence.
  - `start` clears the pending restart decision and keeps the failure sequence; the sequence resets on normal exit, manual `stop`, or `Supervisor::reset_failures(id)` (caller observed the service healthy).
  - `restart_decision(id)` returns the planned `RestartAfter` or `Degraded` decision for the caller to act on.
- Tests: `restart_backoff.rs` rewritten for integrated supervisor health and decision checks: one crash shows `Failed` with reason and 1 attempt, restart at due time shows `Running`, stop shows `Stopped`; repeated crashes with limit 2 give attempts 1, 2, then `Degraded` with reason, 2 attempts and `Degraded { failures: 3 }`; a reset test proves the next crash starts again from attempt 1. `crash_isolation.rs` updated for the new `refresh` signature and asserts 0 restart attempts without a policy. Total 25 tests.
- Commands on host: `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
- Environment: Windows host (`x86_64-pc-windows-msvc`), `cargo 1.100.1`, `rustc 1.100.1`. Hardware/VM: desktop host, not QEMU, not Redox.
- Result: 25 tests passed (4 `platform-contract` unit, 7 `ipc_smoke`, 9 `service-supervisor` unit, 2 `crash_isolation`, 3 `restart_backoff`), 0 failed; clippy passed; fmt passed.
- Scope limit: still no timer loop and no Redox process runner. The failure sequence resets only on normal exit, manual stop, or explicit `reset_failures`; automatic reset after a stability window is NOT implemented.

### 2026-12-25 — Controlled supervisor loop with caller clock

- Added `Supervisor::tick(&mut self, now_ms: u64) -> TickReport` in `crates/core/service-supervisor/src/lib.rs`. The caller owns the loop and the clock; each call refreshes every registered service, then starts services whose `restart_decision` is `RestartAfter` and `is_due(now_ms)`. `Degraded` services are reported but never retried. One failing service does not stop the iteration for other services.
- `TickReport { restarted, degraded, restart_failed }` lists service IDs. If a due start fails, the failure is recorded at `now_ms` in the restart tracker, so backoff advances and the service can reach `Degraded` without a tight retry loop. Shared `ServiceRecord::note_failure` now handles crash and failed-start recording.
- Added deterministic test `crates/core/service-supervisor/tests/supervisor_loop.rs` on logical time with the host thread mock:
  - crash observed at 1000 ms (Failed, 1 attempt, restart at 1100 ms); tick at 1099 ms does not restart; tick at 1100 ms restarts the service; a second healthy service stays `Running`.
  - limit 2: restarts at 1100 ms and 1400 ms (100 ms then 200 ms delay), failure 3 at 1500 ms moves to `Degraded` with 2 attempts and reason; later ticks do not restart and report it as degraded.
  - due start failure with no mock task left: `restart_failed` and `degraded` contain the service; it reaches `Degraded` and later ticks skip it.
  - without a restart policy, ticks never restart and `restart_decision` stays `None`.
- Commands on host: `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
- Environment: Windows host (`x86_64-pc-windows-msvc`), `cargo 1.100.1`, `rustc 1.100.1`. Hardware/VM: desktop host, not QEMU, not Redox.
- Result: 29 tests passed (4 `platform-contract` unit, 7 `ipc_smoke`, 9 `service-supervisor` unit, 2 `crash_isolation`, 3 `restart_backoff`, 4 `supervisor_loop`), 0 failed; clippy passed; fmt passed.
- Scope limit: the loop is caller-driven (`tick(now_ms)`), with no thread, sleep or OS clock inside the supervisor. A Redox runner and real process restart in QEMU are NOT TESTED.

### 2026-12-25 — Stability-window reset of failure sequence

- `RestartPolicy` in `crates/core/service-supervisor/src/restart.rs` has a new `stability_window_ms` field. `RestartPolicy::new(...)` sets it to 0 (automatic reset disabled). Builder `with_stability_window(ms)` enables it; `stability_window_ms()` reads it.
- `RestartTracker::observe_running(now_ms) -> bool`: with a non-zero window and an active failure sequence, the first observation starts the window; an observation at or after `stability_window_ms` resets the sequence and returns true. A failure clears the running start time, so the window starts again after the next restart. `record_success()` also clears it. Time is supplied by the caller, no clock inside.
- `Supervisor::refresh(id, now_ms)` calls `observe_running(now_ms)` when the runner reports `Running`. The controlled `tick` loop therefore resets a recovered service automatically, so a later rare crash starts again from attempt 1.
- Tests: 3 new unit tests in `restart.rs` (reset only at the exact boundary, zero window never resets, a new failure restarts the window). New integration test `stable_service_resets_failure_sequence_after_window` in `supervisor_loop.rs`: crash 1 at 1000 ms, restart at 1100 ms, Running observed at 1200 ms, tick at 1399 ms does not reset, tick at 1500 ms resets, crash at 1600 ms is attempt 1 with restart at 1700 ms.
- Commands on host: `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
- Environment: Windows host (`x86_64-pc-windows-msvc`), `cargo 1.100.1`, `rustc 1.100.1`. Hardware/VM: desktop host, not QEMU, not Redox.
- Result: 33 tests passed (4 `platform-contract` unit, 7 `ipc_smoke`, 12 `service-supervisor` unit, 2 `crash_isolation`, 3 `restart_backoff`, 5 `supervisor_loop`), 0 failed; clippy passed; fmt passed.
- Scope limit: host logic only. Real process restart in Redox is NOT TESTED.

### 2026-12-25 — Host-side mock runner moved into the crate

- Added `crates/core/service-supervisor/src/mock.rs` (module `service_supervisor::mock`) with `MockRunner` and `MockHandle`. It is the same thread-based mock that lived in `tests/common/mod.rs`: queued tasks per service, one thread per running task, panic caught and reported as `RunnerStatus::Crashed`, stop flag sets and joins the thread. Uses only `std`.
- `MockRunner` is public and implements `Default`; unit tests in the module check start without a task. `tests/common/mod.rs` is deleted and `crash_isolation.rs`, `restart_backoff.rs`, `supervisor_loop.rs` import `service_supervisor::mock::MockRunner`, so there is one copy of the mock.
- Commands on host: `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
- Environment: Windows host (`x86_64-pc-windows-msvc`), `cargo 1.100.1`, `rustc 1.100.1`. Hardware/VM: desktop host, not QEMU, not Redox.
- Result: 35 tests passed (4 `platform-contract` unit, 7 `ipc_smoke`, 14 `service-supervisor` unit, 2 `crash_isolation`, 3 `restart_backoff`, 5 `supervisor_loop`), 0 failed; clippy passed; fmt passed.
- Scope limit: mock runner is a host model backend, not a Redox process runner. Real process isolation and restart in Redox are NOT TESTED.

### 2026-12-25 — Redox process runner and QEMU test (M2-01 and M2-02 real target evidence)

- Added `crates/platform-redox/process-runner` (package `redox-process-runner`): `ProcessCommand` (program and arguments), `ProcessHandle` (pid and child process), `RedoxProcessRunner` with `register_command` and a `ServiceRunner` implementation. `start` spawns a separate OS process with `std::process::Command`; `status` uses non-blocking `try_wait` and maps exit code 0 to `Exited`, other exit codes to `Crashed("process exited with code N")`, and signal/unknown exits to `Crashed`; `stop` kills and waits for the child. Only `std` is used; no new external dependencies. Crate is added to the workspace members and `Cargo.lock`.
- Added `crates/platform-redox/process-runner/src/bin/redox-runner-guest.rs`: guest self-test binary. It uses `Supervisor` with `RestartPolicy::new(2, 100, 400)` and `RedoxProcessRunner` to start separate child processes of itself (`--child crash|sleep|exit0|stop`). Checks: normal exit (code 0) is `Stopped` with no restart decision; crash 1 (code 3) gives `Failed`, reason with code 3, attempts 1, while the sleeper service is still `Running`; supervisor `tick` restarts the crasher as a new pid; second crash gives attempt 2; planned `stop` of a live process marks it `Stopped`.
- Added `scripts/redox-runner-build.sh`: copies the workspace source into the Redox build container and builds `redox-runner-guest` for `x86_64-unknown-redox` with the Redox cross toolchain from the Redox build tree (`/work/redox/prefix/x86_64-unknown-redox/sysroot`, `rustc 1.98.0-dev`, linker `x86_64-unknown-redox-gcc`). Build profile: opt-level `s`, strip symbols, LTO. Output binary 395232 bytes, sha256 `e06820da7a495be69872166ea41c94315f86f6227362070fe30f9becb9a18fb9`.
- Added `scripts/redox-runner-qemu-test.py`: boots the existing built image (`/work/redox-m1-clean`, commit `3c9b9cd`) with `make qemu gpu=no kvm=no` in the Docker container, logs in as `user`, transfers the guest binary over the serial console as base64 (`180.5 s`), then runs the guest self-test and checks the markers. The transfer uses one guest shell command line: `base64 -d > /tmp/redox-runner-guest; echo DECODE_DONE; chmod 755 ...; wc -c ...; /tmp/redox-runner-guest`; the payload is typed into `base64 -d` and ended with Ctrl-D, so no input race exists after decoding.
- Guest result: `NORMAL_EXIT_PASS`; `CRASH_ISOLATION_PASS crasher_pid=49 sleeper_running=true`; `RESTART_PASS first_pid=49 second_pid=53`; `STOP_PASS`; `RUNNER_SELFTEST_PASS`. Guest file size matched host: 395232 bytes.
- Log: `docs/operations/logs/redox-runner-qemu-20261225T190541Z-3c9b9cd.log` (PASS). Image sha256 before run: `6f26f6fedeeb8bd126b448eaddd77bf3dabcf65f3cf384841e1dfc3b777d4d9b` (the image is modified by boots, so this is not a reproducible image hash).
- Commands on host: `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check` (host toolchain). Guest cross-build and QEMU run: commands in `docs/operations/redox-runner-qemu-test.md` and `scripts/redox-runner-build.sh`.
- Environment: host Windows (`x86_64-pc-windows-msvc`) for workspace tests, `cargo 1.100.1`, `rustc 1.100.1`; guest Docker container `redox-base-x86_64` digest `sha256:2c5df10bb52f2163e5647e7f0f514aa191a2662cb4c43b7c199e6b1fda041469` with QEMU `make qemu gpu=no kvm=no` (TCG, no KVM) and Redox guest from commit `3c9b9cd`.
- Host result: 39 tests passed (4 `platform-contract` unit, 7 `ipc_smoke`, 4 `redox-process-runner` unit, 14 `service-supervisor` unit, 2 `crash_isolation`, 3 `restart_backoff`, 5 `supervisor_loop`), 0 failed; clippy passed; fmt passed.
- Scope limit: one QEMU run passed on the existing built image; the image was not rebuilt for this change. Guest binary transfer over serial takes about 3 minutes per run. The runner does not set a process group/session, and the supervisor has no OS clock (the guest self-test supplies time from `Instant`).

### 2026-12-25 — Per-service restart policy in service-supervisor

- `ServiceRecord` now stores `restart_policy: Option<RestartPolicy>` per service. `Supervisor` keeps `default_restart_policy: Option<RestartPolicy>`; `new` sets it to `None`, `with_restart_policy` sets it to the given policy.
- `Supervisor::register(id)` uses the supervisor default policy. New `Supervisor::register_with_policy(id, Option<RestartPolicy>)` gives a service its own policy or explicit `None` (no restart policy) and overrides the default. New `Supervisor::restart_policy(id) -> Result<Option<RestartPolicy>, SupervisorError>` reads the policy of a registered service. Duplicate registration still returns `AlreadyRegistered`; unknown service returns `UnknownService`.
- Behaviour unchanged for one policy: `refresh`, `tick`, health, backoff, stability window and restart decisions now use the per-service tracker built from that service's policy. A service with `None` records `Failed` with zero restart attempts and never gets a restart decision.
- New integration test `crates/core/service-supervisor/tests/per_service_policy.rs` (2 tests, no threads, no sleeping, caller-supplied logical time, scripted runner with fixed status per service):
  - `each_service_uses_its_own_policy_or_none`: three services with fixed crash status: fast (max 3, base 100, max 400), slow (max 1, base 50, max 50), plain (no policy). Checks decisions at t=0, restart of slow only at t=50, slow `Degraded` at t=99, fast restart at t=100, attempt 2 at t=101 with 200 ms delay, restart at t=301, attempt 3 at t=302 with capped 400 ms delay, restart at t=702, fast `Degraded` at t=703, and no restart for plain up to t=10000.
  - `default_policy_applies_only_to_plain_register`: `with_restart_policy` default applies to `register`; `register_with_policy` with another policy uses the override delay (10 ms); explicit `None` overrides the default and never restarts.
- Commands on host: `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
- Environment: Windows host (`x86_64-pc-windows-msvc`), `cargo 1.100.1`, `rustc 1.100.1`. Hardware/VM: desktop host, not QEMU, not Redox.
- Result: 41 tests passed (4 `platform-contract` unit, 7 `ipc_smoke`, 4 `redox-process-runner` unit, 14 `service-supervisor` unit, 2 `crash_isolation`, 2 `per_service_policy`, 3 `restart_backoff`, 5 `supervisor_loop`), 0 failed; clippy passed; fmt passed.
- Scope limit: host logic only; the Redox QEMU test was not rerun after this change (it exercises a single policy and the existing public API is unchanged). No new dependencies, no `unsafe`, no `unwrap()`/`expect()` in production code.

### 2026-12-25 — Fresh Redox build and second process-runner QEMU run

- Fresh clean build: new clone `https://github.com/redox-os/redox.git` into `/work/redox-m2-clean` inside container `redox-m0-build2` (Docker Desktop on Windows, image digest `sha256:2c5df10bb52f2163e5647e7f0f514aa191a2662cb4c43b7c199e6b1fda041469`), checkout `3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b`, command `env PODMAN_BUILD=0 SKIP_CHECK_TOOLS=1 REPO_BINARY=1 FSTOOLS_NO_MOUNT=1 COOKBOOK_VERBOSE=false make desktop`. Build ran 19:28:02Z to 19:40:24Z (12 min 22 s), `MAKE_EXIT:0`, 70 recipes successful, 1 cached (`relibc`), 0 failed. Build log: `docs/operations/logs/redox-build-20261225T192802Z-3c9b9cd.log`.
- Fresh image hashes before boot: `harddrive.img` 681574400 bytes sha256 `6803cb9787abc5a95fcdf94a2239aff5d4ed4f71f297a984360ba93a02620d89`; `redox-live.iso` sha256 `feb70b023045c5d2ddca1e4921d6866045bd92b4d6c0da68f597b43de6550378`.
- Guest binary rebuilt from current workspace HEAD (`005d8f9`) with `scripts/redox-runner-build.sh` (Redox cross toolchain `rustc 1.98.0-dev` from the build tree, opt-level `s`, strip, LTO): 395232 bytes, sha256 `5f167ee583e787f58ca391b57f50c7e3c3f926876c50964184eaec13a45d979b` (previous run used `e06820da...`).
- Second QEMU run on the fresh image: `scripts/redox-runner-qemu-test.py --redox-dir /work/redox-m2-clean --binary /work/redox-runner-guest`, 19:41:58Z to 19:45:18Z, PASS. Guest file size matched: 395232 bytes. Markers: `NORMAL_EXIT_PASS`; `CRASH_ISOLATION_PASS crasher_pid=49 sleeper_running=true`; `RESTART_PASS first_pid=49 second_pid=53`; `STOP_PASS`; `RUNNER_SELFTEST_PASS`. Serial transfer took 182.8 s.
- Log: `docs/operations/logs/redox-runner-qemu-20261225T194158Z-3c9b9cd.log` (PASS). QEMU modified the image during boot: `harddrive.img` sha256 after the run was `fa263e88e76c9b70e235ac6b55470b1e55553041726596645970fbafd5ffc88c` (the image is not bit-reproducible).
- Environment: Windows host (`x86_64-pc-windows-msvc`), Docker Desktop 29.9.3 (WSL2), container `redox-m0-build2` (Debian 13, QEMU 10.0.13, TCG, no `/dev/kvm`).
- Result: QEMU runner test is now 2 of 2 PASS; the second run is on a freshly built image from a new clone. Host workspace tests were not rerun in this step (no Rust source was changed in this step; docs and logs only).
- Scope limit: fresh build used prebuilt binary packages (`REPO_BINARY=1`) and cached `relibc`; it is a fresh clone and fresh image build, not a from-source rebuild of every package. Per-service restart policy is still verified on the host only; the guest self-test uses one policy. The image hash is not bit-reproducible.
