# Redox Process Runner QEMU Test

Status: **PASS** 2026-12-25, 2 of 2 QEMU runs (second run on a fresh clean build).
Evidence logs: `docs/operations/logs/redox-runner-qemu-20261225T190541Z-3c9b9cd.log`
(existing image) and `docs/operations/logs/redox-runner-qemu-20261225T194158Z-3c9b9cd.log`
(fresh clean build; build log `docs/operations/logs/redox-build-20261225T192802Z-3c9b9cd.log`).

## 1. Scope

Verifies the Redox adapter behind `service_supervisor::ServiceRunner`:

- `crates/platform-redox/process-runner`: `RedoxProcessRunner` starts each
  service as a separate OS process, checks status without blocking, and stops
  it with kill and wait.
- Guest self-test (`src/bin/redox-runner-guest.rs`) runs a `Supervisor` with
  `RestartPolicy::new(2, 100, 400)` and checks: normal exit, crash isolation
  between two processes, restart with a new pid after backoff, and planned
  stop.
- The QEMU script boots the existing built image, logs in as `user`, transfers
  the guest binary over the serial console as base64, runs the self-test and
  checks the markers.

Not covered: image rebuild for this change, per-service restart policies, OS
clock inside the supervisor, process groups/sessions, ARM64, Tizen.

## 2. Prerequisites

- Docker container from `docs/operations/redox-build-environment.md` section
  6a, with the built image at
  `<redox-dir>/build/x86_64/desktop/harddrive.img`.
- Redox cross toolchain from the Redox build tree:
  `/work/redox/prefix/x86_64-unknown-redox/sysroot` (`rustc 1.98.0-dev`) and
  linker `/work/redox/prefix/x86_64-unknown-redox/gcc-install/bin/x86_64-unknown-redox-gcc`.
- A built Redox image from commit `3c9b9cd` (for example
  `/work/redox-m1-clean`).

## 3. Build the guest self-test binary

From the project root on the host:

```bash
scripts/redox-runner-build.sh
```

This copies the workspace source into `/work/rusttvos` in the container and
builds `redox-runner-guest` for `x86_64-unknown-redox` with opt-level `s`,
stripped symbols and LTO. Output:
`/work/rusttvos/target/x86_64-unknown-redox/release/redox-runner-guest`
(395232 bytes, sha256 `e06820da7a495be69872166ea41c94315f86f6227362070fe30f9becb9a18fb9`).

## 4. Run the QEMU test

Copy the script and binary into the container, then run it inside the
container:

```bash
MSYS2_ARG_CONV_EXCL='*' docker cp scripts/redox-runner-qemu-test.py redox-m0-build2:/work/redox-runner-qemu-test.py
MSYS2_ARG_CONV_EXCL='*' docker cp /work/rusttvos/target/x86_64-unknown-redox/release/redox-runner-guest redox-m0-build2:/work/redox-runner-guest
MSYS2_ARG_CONV_EXCL='*' docker exec redox-m0-build2 python3 /work/redox-runner-qemu-test.py \
  --redox-dir /work/redox-m1-clean \
  --binary /work/redox-runner-guest \
  --log /work/runner-qemu.log
```

The script boots `make qemu gpu=no kvm=no` in a pty, logs in as `user` and
types one guest command line:

```text
base64 -d > /tmp/redox-runner-guest; echo DECODE_DONE; chmod 755 /tmp/redox-runner-guest; wc -c /tmp/redox-runner-guest; /tmp/redox-runner-guest
```

The base64 payload (527 KB of text) is typed into `base64 -d` and ended with
Ctrl-D. The rest of the command line runs only after decoding finishes. On
this host the serial transfer takes about 3 minutes. QEMU writes to the image
during boot, so the script records the image sha256 before the run.

Expected output lines (all must be present):

```text
RUNNER_SELFTEST_BEGIN
NORMAL_EXIT_PASS
CRASH_ISOLATION_PASS crasher_pid=<pid> sleeper_running=true
RESTART_PASS first_pid=<pid1> second_pid=<pid2>
STOP_PASS
RUNNER_SELFTEST_PASS
```

## 5. Recorded results (2026-12-25)

Run 1 — existing image `/work/redox-m1-clean`, guest binary sha256 `e06820da...`:

- Guest result: `CRASH_ISOLATION_PASS crasher_pid=49 sleeper_running=true`;
  `RESTART_PASS first_pid=49 second_pid=53`; `STOP_PASS`;
  `RUNNER_SELFTEST_PASS`.
- Log: `docs/operations/logs/redox-runner-qemu-20261225T190541Z-3c9b9cd.log`.

Run 2 — fresh clean build `/work/redox-m2-clean`, guest binary rebuilt from
current workspace HEAD (`005d8f9`), sha256 `5f167ee5...`:

- Fresh build: new clone of `https://github.com/redox-os/redox.git` at
  `3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b`, `make desktop` with
  `PODMAN_BUILD=0 SKIP_CHECK_TOOLS=1 REPO_BINARY=1 FSTOOLS_NO_MOUNT=1 COOKBOOK_VERBOSE=false`,
  19:28:02Z to 19:40:24Z (12 min 22 s), `MAKE_EXIT:0`, 70 recipes successful,
  1 cached (`relibc`), 0 failed. `harddrive.img` sha256 before boot:
  `6803cb97...`. Build log:
  `docs/operations/logs/redox-build-20261225T192802Z-3c9b9cd.log`.
- Guest result: `CRASH_ISOLATION_PASS crasher_pid=49 sleeper_running=true`;
  `RESTART_PASS first_pid=49 second_pid=53`; `STOP_PASS`;
  `RUNNER_SELFTEST_PASS`. Guest file size matched: 395232 bytes.
- Log: `docs/operations/logs/redox-runner-qemu-20261225T194158Z-3c9b9cd.log`.
- Image sha256 after boot: `fa263e88...` (QEMU writes to the image; the image
  is not bit-reproducible).

Common to both runs:

- Host tests for the runner crate: 4 unit tests in `cargo test --locked --workspace`
  (command arguments, duplicate command, start without command, exit code
  mapping).
- Environment: Docker Desktop on Windows, container `redox-m0-build2`
  (Debian 13, QEMU 10.0.13 TCG, no KVM), Redox commit `3c9b9cd`.
- Scope limit: the fresh build used prebuilt binary packages (`REPO_BINARY=1`)
  and cached `relibc`; per-service restart policy is verified on the host only;
  the guest self-test uses one policy.
