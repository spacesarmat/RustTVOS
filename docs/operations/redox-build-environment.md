# Redox Build Environment (M0-02)

Status: **ACCEPTED** by ADR-013 (`docs/adr/ADR-013-redox-build-container.md`).
Verified path: Docker Desktop container with the pinned image digest (run 2026-12-25).
Podman path: upstream-recommended, NOT TESTED by this project so far.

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

Accepted by ADR-013. Redox is built inside an OCI container from a pinned image
digest:

```text
docker.io/redoxos/redox-base-x86_64@sha256:2c5df10bb52f2163e5647e7f0f514aa191a2662cb4c43b7c199e6b1fda041469
```

Do not use `:latest` or any tag as the recorded build input. Record a new
digest in the build log and in this file before using it as evidence.

| Item | Value |
|---|---|
| Host arch | `x86_64` |
| Container runtime A (recommended) | Rootless Podman on Linux x86_64 (Debian/Ubuntu family). NOT TESTED |
| Container runtime B (verified) | Docker Desktop on Windows with WSL2 backend. Used for M0-02/M0-03 evidence |
| Build tree location | Linux filesystem only (container volume or Linux disk). Never a Windows bind mount |
| Build architecture (`ARCH`) | `x86_64` |
| Build config (`CONFIG_NAME`) | `desktop` (upstream default) |
| QEMU | inside the same container image (`qemu-system-x86_64` 10.0.13) |
| Image path | `build/x86_64/desktop/harddrive.img` |

Rejected:

- Native (non-Podman) build with `native_bootstrap.sh` — more host drift.
- Windows host directly without a container — upstream bootstrap has no Windows path.
- Windows bind mount for the build tree — failed in recipe `pop-icon-theme`.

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

## 6a. Container path (verified, ADR-013)

Run from a host with Docker or Podman. Commands shown for Docker; replace
`docker` with `podman` for the Podman path.

```bash
# 1. Pull the pinned image by digest.
docker pull docker.io/redoxos/redox-base-x86_64@sha256:2c5df10bb52f2163e5647e7f0f514aa191a2662cb4c43b7c199e6b1fda041469

# 2. Create a Linux volume for the build tree (not a Windows bind mount).
docker volume create redox-m0-work
MSYS2_ARG_CONV_EXCL='*' docker run -d --name redox-build \
  -v redox-m0-work:/work -w /work \
  docker.io/redoxos/redox-base-x86_64@sha256:2c5df10bb52f2163e5647e7f0f514aa191a2662cb4c43b7c199e6b1fda041469 \
  sleep infinity

# 3. Inside the container: Rust, pinned Redox checkout, build.
docker exec redox-build bash -lc '
  export PATH="$HOME/.cargo/bin:$PATH"
  git config --global --add safe.directory "*"
  curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --profile minimal
  source "$HOME/.cargo/env"
  git clone https://github.com/redox-os/redox.git /work/redox
  cd /work/redox
  git checkout 3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b
  PODMAN_BUILD=0 SKIP_CHECK_TOOLS=1 REPO_BINARY=1 FSTOOLS_NO_MOUNT=1 COOKBOOK_VERBOSE=false make desktop
'

# 4. Boot headless in QEMU inside the same container.
docker exec -e PODMAN_BUILD=0 -e SKIP_CHECK_TOOLS=1 -e FSTOOLS_NO_MOUNT=1 redox-build \
  bash -lc 'cd /work/redox && timeout -k 10 150 make qemu gpu=no kvm=no'
```

Recorded result: 70 recipes cooked, 0 failed, `MAKE_EXIT:0`; 3 of 3 QEMU
boots reached `redox login:`. See section 10.

## 6b. Native Podman path (upstream, NOT TESTED here)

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

This host cannot run the Podman procedure natively. Per ADR-013 the verified
path on this host is Docker Desktop with the pinned image (section 6a).

Still NOT TESTED: rootless Podman on a WSL2 Ubuntu distribution or a Linux
x86_64 machine. A native Windows build is NOT SUPPORTED by upstream.

## 9. Acceptance mapping

| Criterion | Requirement | State after this document |
|---|---|---|
| M0-02 | Reproducible build environment (setup doc + build log) | PASS 2026-12-25: build ran and log is in `docs/operations/logs/` |
| M0-03 | Redox boots in QEMU | PASS 2026-12-25: 3 of 3 boots reached `redox login:` |
| M0 exit gate | No unresolved contradiction in architecture | CLOSED 2026-12-25: build procedure mismatch resolved by ADR-013 |

## 10. Recorded build run (2026-12-25)

The first real build used Docker Desktop on the Windows host. It ran inside the
upstream CI image `redoxos/redox-base-x86_64`, digest
`sha256:2c5df10bb52f2163e5647e7f0f514aa191a2662cb4c43b7c199e6b1fda041469`, with
the variables from the upstream `.gitlab-ci.yml` `img` job. The digest was
recorded at pull time and adopted by ADR-013. See the log
`docs/operations/logs/redox-build-20261225T142200Z-3c9b9cd.log`.

Lesson recorded: do not build on a Windows bind mount. Recipe `pop-icon-theme`
failed there with `No such file or directory` during file rename. A build inside
a Linux filesystem (Docker named volume) passed.

Unresolved assumptions (decision log):

- Whether WSL2 Ubuntu or a Linux host satisfies the rootless Podman build is
  unproven.
- `REPO_BINARY=1` fetched packages for this commit without errors in the
  recorded run; other commits are not checked.
- Disk, RAM and time for the first build are not measured precisely.
- The image is maintained by the Redox project. A newer digest needs a
  reviewed update to ADR-013 and a new build log.
