# ADR — Redox build container image

## Status
ACCEPTED

- Decision date: 2026-12-25
- Owner: @spacesarmat
- Evidence: build log `docs/operations/logs/redox-build-20261225T142200Z-3c9b9cd.log`,
  QEMU boot logs `docs/operations/logs/redox-qemu-boot-*.log`,
  workspace CI run https://github.com/spacesarmat/RustTVOS/actions/runs/51806474475

## Context

M0-02 and M0-03 require a reproducible Redox build and a QEMU boot.
Upstream Redox uses rootless Podman on Linux with the image built from
`podman/redox-base-containerfile`. The first real build for this project ran
on a Windows host with Docker Desktop, inside the upstream CI image
`docker.io/redoxos/redox-base-x86_64:latest`, with the settings from upstream
`.gitlab-ci.yml`. That build passed (70 recipes, QEMU boot to `redox login:`).
The first attempt on a Windows bind mount failed in recipe `pop-icon-theme`.

`docs/operations/redox-build-environment.md` described only the Podman path.
This left a mismatch between the documented procedure and the verified run.

## Decision

1. Redox is built inside an OCI container from a **pinned image digest**:
   `docker.io/redoxos/redox-base-x86_64@sha256:2c5df10bb52f2163e5647e7f0f514aa191a2662cb4c43b7c199e6b1fda041469`.
   Tags such as `:latest` must not be used as the recorded build input.
2. Two container runtimes are accepted for the same image:
   - **Podman on Linux** — upstream Book path; recommended for Linux hosts.
     Marked NOT TESTED by this project so far.
   - **Docker (Desktop)** — verified path on Windows hosts with WSL2 backend.
     Used for the recorded M0-02/M0-03 evidence.
3. Build environment variables follow the upstream CI `img` job:
   `PODMAN_BUILD=0 SKIP_CHECK_TOOLS=1 REPO_BINARY=1 FSTOOLS_NO_MOUNT=1 COOKBOOK_VERBOSE=false`.
4. The Redox checkout and build tree must live on a **Linux filesystem**
   (container volume or Linux host disk). Building on a Windows bind mount is
   forbidden for recorded evidence.
5. Every new image digest must be recorded in the build log and in
   `docs/operations/redox-build-environment.md` before it is used as evidence.

## Consequences

- A Linux host with Podman and a Windows host with Docker can both reproduce
  M0-02 evidence from the same pinned image.
- The image is maintained by the Redox project, not by us. Its digest must be
  updated by a reviewed change.
- The workspace CI (GitHub Actions `ubuntu-latest`) tests only the Rust TV OS
  crates. It does not build Redox.

## Rejected alternatives

- Document only Podman: leaves the verified Docker run undocumented.
- Document only Docker: drops the upstream-recommended path.
- Build natively on the host with `native_bootstrap.sh`: more host drift, not
  needed for M0.
