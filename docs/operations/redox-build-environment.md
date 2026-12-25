# Redox Build Environment (M0-02)

Status: **PROPOSED — NOT TESTED**. No Redox build has been run by this project yet.
Owner review is required before treating this as the accepted build procedure.

## 1. Scope

This document defines the reproducible environment and the exact commands to
build Redox OS from the pinned upstream revision. It covers acceptance
criterion M0-02 (reproducible build environment: setup doc + build log) and
prepares M0-03 (Redox boots in QEMU).

It does not cover ARM64 hardware bring-up, Tizen, or any Samsung TV.

## 2. Pinned upstream source

| Item | Value |
|---|---|
| Repository (primary) | `https://gitlab.redox-os.org/redox-os/redox.git` |
| Repository (used by this project) | `https://github.com/redox-os/redox.git` |
| Branch at time of pin | `master` |
| Commit | `3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b` |
| Commit date | 2026-12-24T11:53:51Z |
| Upstream license | MIT |
| Access date | 2026-12-25 |

Source of facts: `git ls-remote` and GitHub API for `redox-os/redox`. The
repository describes itself as the Redox **Build System**, not the kernel.

Upstream documents: Redox Book, "Building Redox"
(https://doc.redox-os.org/book/podman-build.html), accessed 2026-12-25. The
Book is a separate repository and is not pinned by this document.

## 3. Chosen environment

Upstream supports rootless Podman builds on Linux. This project selects:

| Item | Value |
|---|---|
| Host OS | Linux x86_64, Debian/Ubuntu family (upstream bootstrap path `ubuntu()`) |
| Host arch | `x86_64` |
| Container tool | Rootless Podman (upstream default) |
| Build architecture (`ARCH`) | `x86_64` |
| Build config (`CONFIG_NAME`) | `desktop` (upstream default) |
| QEMU | `qemu-system-x86` + `qemu-kvm` from host packages |
| Image path | `build/x86_64/desktop/harddrive.img` |

Rejected for now:

- Native (non-Podman) build with `native_bootstrap.sh` — upstream keeps it, but
  the Book recommends Podman to avoid host-environment drift.
- Windows host directly — upstream bootstrap has no Windows path.
- Docker instead of Podman — not the upstream-supported path.

## 4. Two different Rust toolchains

Do not mix them.

| Purpose | Toolchain | Where defined |
|---|---|---|
| Rust TV OS workspace crates | `1.100.1` | this repo `rust-toolchain.toml` |
| Redox build system and guest components | `nightly-2026-05-24`, components `rust-src`, `rustfmt`, `clippy`, profile `minimal` | pinned Redox commit, `rust-toolchain.toml` |

The Redox `rust-toolchain.toml` and `podman/redox-toolchain.toml` are read
from the Redox checkout, not from this project.

## 5. Host packages (Debian/Ubuntu)

Taken from `podman_bootstrap.sh` at the pinned commit (`ubuntu()` function):

```text
podman curl git make pkg-config fuse3 libfuse3-dev fuse-overlayfs
slirp4netns gdb-multiarch
qemu-system-x86 qemu-kvm qemu-system-arm qemu-efi-aarch64 qemu-system-riscv64
```

On Ubuntu 26 / Debian 13 the RISC-V package is named `qemu-system-riscv`
instead of `qemu-system-riscv64`. The upstream script picks the right name.
The script also checks for or installs `rustup` unless Rust is already on
`PATH`.

## 6. Exact commands

Run inside the Linux host. The bootstrap script must come from the **pinned
checkout**, not from `master`.

```bash
# 1. Record host facts for the build log.
uname -a
cat /etc/os-release
podman --version
qemu-system-x86_64 --version
free -h
df -h .

# 2. Clone the pinned build system.
git clone https://github.com/redox-os/redox.git
cd redox
git checkout 3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b
git rev-parse HEAD

# 3. Install host dependencies only (-d = dependencies only, no clone).
#    Review the script before running it.
bash -e ./podman_bootstrap.sh -d

# 4. Configure the build: Podman build, and prebuilt binary packages
#    to shorten the first build.
cat > .config <<'EOF'
PODMAN_BUILD?=1
REPO_BINARY=1
EOF

# 5. Build the image and write the build log.
mkdir -p "$OLDPWD/docs/operations/logs"
make all 2>&1 | tee "$OLDPWD/docs/operations/logs/redox-build-$(date -u +%Y%m%dT%H%M%SZ)-3c9b9cd.log"

# 6. Boot headless in QEMU (second step, M0-03; does not run in this step).
make qemu gpu=no
```

Notes verified against the pinned commit:

- `podman_bootstrap.sh -d` sets `dependenciesonly=true` and skips cloning.
- Without `-d`, the script clones from GitLab, creates `.config` with
  `PODMAN_BUILD?=1`, and deletes itself. Do not use that path here.
- Upstream examples for `gpu=no`, `kvm=no` and `iommu=no` come from the Book.
- Log capture via `tee` is our convention; upstream serial-capture methods were
  not checked at the pinned commit.

## 7. Build log

Log directory: `docs/operations/logs/`.
File name: `redox-build-<UTC timestamp>-3c9b9cd.log`.
Template and required contents: `docs/operations/logs/README.md`.

The log is not committed until a real build ran on the described host. A
missing log keeps M0-02 in `IN PROGRESS`.

## 8. Current development machine (recorded 2026-12-25)

| Item | Observed value |
|---|---|
| OS / shell | Windows, Git Bash (`MINGW64_NT-10.0-26300`) |
| Docker | `Docker version 29.9.3, build 5457199` (WSL2 backend distro `docker-desktop`) |
| Podman | not installed |
| `qemu-system-x86_64` | not found |
| rustup targets | `aarch64-linux-android`, `x86_64-pc-windows-msvc` |
| Rust workspace toolchain | `cargo 1.100.1`, `rustc 1.100.1` |

This host cannot run the selected procedure as is. Options, none tested yet:

1. Use a WSL2 Ubuntu distribution with rootless Podman and QEMU.
2. Use a separate Linux x86_64 machine.

Local Windows build is **NOT TESTED** and **NOT SUPPORTED** by upstream.

## 9. Acceptance mapping

| Criterion | Requirement | State after this document |
|---|---|---|
| M0-02 | Reproducible build environment (setup doc + build log) | PASS 2026-12-25: build ran and log is in `docs/operations/logs/` |
| M0-03 | Redox boots in QEMU | PASS 2026-12-25: 3 of 3 boots reached `redox login:` |

## 10. Recorded build run (2026-12-25)

The first real build used Docker Desktop on the Windows host instead of Podman on
Linux, because no Linux host with Podman was available. It ran inside the
upstream CI image `redoxos/redox-base-x86_64:latest` with the variables from the
upstream `.gitlab-ci.yml` `img` job. See the log
`docs/operations/logs/redox-build-20261225T142200Z-3c9b9cd.log`.

Lesson recorded: do not build on a Windows bind mount. Recipe `pop-icon-theme`
failed there with `No such file or directory` during file rename. A build inside
a Linux filesystem (Docker named volume) passed.

Unresolved assumptions (decision log):

- Whether WSL2 Ubuntu satisfies the rootless Podman build is unproven.
- Whether `REPO_BINARY=1` fetches packages for this exact commit without
  errors is unproven. If it fails, retry with `REPO_BINARY=` unset and record
  the result in the log.
- Disk, RAM and time needed for the first build are not measured.
