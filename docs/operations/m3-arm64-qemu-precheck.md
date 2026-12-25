# M3 ARM64 Build and QEMU Pre-check

Status: **supporting evidence only; FAIL to boot in QEMU**. Recorded 2026-12-25.
This does **not** close M3-01. M3-01 needs a real Raspberry Pi 3 Model B+
serial log and remains `NOT STARTED`, blocked by hardware.

## 1. Scope

Try the ARM64 path before the physical board arrives:

1. Build the pinned Redox revision for `ARCH=aarch64`, `BOARD=raspi3bp`,
   `CONFIG_NAME=minimal`.
2. Try the `raspi3bp` QEMU target from `mk/qemu.mk`.
3. Try generic `aarch64` QEMU `virt` (UEFI/AAVMF) with the built image.

All steps ran in container `redox-m0-build2` on the fresh clone
`/work/redox-m2-clean` (commit `3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b`),
QEMU 10.0.13 TCG, no KVM.

## 2. Build result: PASS

Command (inside the container):

```bash
cd /work/redox-m2-clean
env PODMAN_BUILD=0 SKIP_CHECK_TOOLS=1 REPO_BINARY=1 FSTOOLS_NO_MOUNT=1 \
    COOKBOOK_VERBOSE=false make ARCH=aarch64 BOARD=raspi3bp CONFIG_NAME=minimal
```

- Time: 2026-12-25T20:20:32Z to 20:20:56Z (24 s after the aarch64 toolchain and
  binary packages were downloaded; the first download attempt took about
  1 minute and then failed on the TUI, see notes).
- Result: `MAKE_EXIT:0`.
- Image: `build/aarch64/minimal/harddrive.img`, 268435456 bytes (256 MiB),
  sha256 `3f577ddf1efa0970b1fb49eafb991f75ea41a26466af5ded915f305a1f9f2419`.
- Build log: `docs/operations/logs/redox-arm64-build-20261225T202032Z-3c9b9cd.log`.
- Notes: the aarch64 binary prefix came from
  `https://static.redox-os.org/toolchain/x86_64-unknown-linux-gnu/aarch64-unknown-redox/`.
  `cookbook` needed a pty with a non-zero size (`script -q -e -c`, then
  `stty rows 50 cols 200`) because redirecting output without a pty made
  `repo` panic in its TUI (`Inappropriate ioctl for device`; with a 0x0 pty,
  `src/cook/tui.rs` slice panic).

## 3. `raspi3bp` QEMU result: BLOCKED (firmware HTTP 403)

Command:

```bash
env PODMAN_BUILD=0 SKIP_CHECK_TOOLS=1 FSTOOLS_NO_MOUNT=1 \
    make qemu ARCH=aarch64 BOARD=raspi3bp CONFIG_NAME=minimal \
    live=no gpu=no kvm=no serial=yes
```

- QEMU target recipe tried to download
  `https://gitlab.redox-os.org/Ivan/redox_firmware/-/raw/main/platform/raspberry_pi/rpi3/u-boot-rpi-3-b-plus.bin`.
- Result: `HTTP request sent, awaiting response... 403 Forbidden`;
  `QEMU_MAKE_EXIT:2` before QEMU started.
- Log: `docs/operations/logs/redox-arm64-qemu-raspi3bp-20261225T202125Z-3c9b9cd-firmware403.log`.
- No firmware was used or reviewed. License and maintenance of that
  repository remain unverified (ADR-012).

## 4. Generic QEMU `virt` results: FAIL

Both runs used the same built image, UEFI/AAVMF (`/usr/share/AAVMF/AAVMF_CODE.fd`),
`-machine virt`, `-cpu max`, serial console, 120 s timeout. Commands:

```bash
env PODMAN_BUILD=0 SKIP_CHECK_TOOLS=1 FSTOOLS_NO_MOUNT=1 \
    make qemu ARCH=aarch64 CONFIG_NAME=minimal live=no gpu=no kvm=no serial=yes
env PODMAN_BUILD=0 SKIP_CHECK_TOOLS=1 FSTOOLS_NO_MOUNT=1 \
    make qemu ARCH=aarch64 CONFIG_NAME=minimal live=no gpu=no kvm=no serial=yes disk=virtio
```

- Both runs: UEFI loaded the NVMe/disk boot entry, `Redox OS Bootloader
  1.0.0 on aarch64/UEFI` found `RedoxFS a85073a8-8756-456f-b3d3-6b9457aff83e`,
  printed `kernel_entry(...)`, the kernel started, `init` started and switched
  root to `/scheme/initfs`.
- Default `disk=nvme`: driver inits, then `nvmed` panics at
  `drivers/storage/nvmed/src/main.rs:144:50`; `daemon` reports it exited
  without notifying readiness; `redoxfs` cannot mount; no login prompt before
  timeout (`QEMU_MAKE_EXIT:124`). Log:
  `docs/operations/logs/redox-arm64-qemu-virt-nvme-20261225T202219Z-3c9b9cd.log`.
- `disk=virtio`: `virtio-blkd` panics at
  `drivers/pcid/src/driver_interface/irq_helpers.rs:313:9`, same mount failure
  and no login prompt (`QEMU_MAKE_EXIT:124`). Log:
  `docs/operations/logs/redox-arm64-qemu-virt-virtio-20261225T202502Z-3c9b9cd.log`.
- These are upstream storage-driver failures in emulation; not debugged further
  here. They are not M3-01 evidence.

## 5. Result and next step

- PASS: ARM64 `raspi3bp` minimal image builds from the pinned revision.
- BLOCKED: `raspi3bp` QEMU target (external firmware 403).
- FAIL: generic ARM64 QEMU `virt` boot (storage drivers panic before login).
- M3-01 remains `NOT STARTED`, blocked by hardware. Next direct step is the
  owner buying the Raspberry Pi 3 B+ kit (list in
  `docs/operations/m0-04-reference-board.md` section 6), then booting the
  built image on the real board and capturing the serial log. QEMU logs can
  support that work but cannot close M3-01.
