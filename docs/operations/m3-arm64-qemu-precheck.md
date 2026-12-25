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

## 6. Follow-up experiments (2026-12-25, supporting only)

Goal: find a working ARM64 storage path in QEMU at the pinned Redox revision.
All runs used the same built image, QEMU TCG, container `redox-m0-build2`.

| Attempt | Result | Evidence |
|---|---|---|
| `virtio` with legacy INTx (`virtio-blk-pci,disable-modern=on`) | FAIL: `virtio common capability missing` at `drivers/virtio-core/src/probe.rs:108`; modern virtio needs MSI-X, legacy device exposes no common config capability | `docs/operations/logs/redox-arm64-qemu-virtio-legacy-20261225T203814Z-3c9b9cd.log` |
| `make qemu disk=ata` | FAIL: QEMU still attaches the image as `1AF4:1001` virtio, same MSI-X panic; no AHCI controller on `virt` | `docs/operations/logs/redox-arm64-qemu-ata-20261225T204447Z-3c9b9cd.log` |
| Manual `ich9-ahci` + `ide-hd` | FAIL: UEFI does not detect the disk (`EFI Internal Shell`, `map: No mapping found`), no Redox boot | `docs/operations/logs/redox-arm64-qemu-ahci-20261225T204731Z-3c9b9cd.log` |
| USB disk (`make qemu disk=usb`) | FAIL: UEFI boots bootloader from USB, kernel and initfs start, root filesystem does not mount; no block driver takes over | `docs/operations/logs/redox-arm64-qemu-usb-20261225T205021Z-3c9b9cd.log` |
| Source-level `nvmed` experiment (`intx=false -> true`) | FAIL: image builds and boots, but `nvmed` still panics `timeout on init` after controller identify | see below |

Root-cause notes from driver source (`redox-os/drivers` / `redox-os/base`,
inspected in `/work/redox-base-src` at base commit
`3e5feac56ae8e3bf5a3b25e369f667028efc9349`):

- `virtio-blkd` panics because the virtual device uses modern virtio, which
  requires MSI-X, while the non-x86 path in `pcid` only allocates legacy INTx
  and the pinned build panics with `virtio: MSI-X is not implemented on this
  architecture`.
- `nvmed` allocates a legacy INTx vector on aarch64 but calls
  `nvme::executor::init(..., false /* FIXME */, irq_handle)`; the executor only
  acknowledges/reads the legacy IRQ handle when `intx` is true.
- Experiment: local-only patch of `drivers/storage/nvmed/src/main.rs` line 126
  (`false` to `true`), local `base` recipe built from the pinned base source
  commit, new `base` package and image built (`MAKE_EXIT:0`, image sha256
  `8055cdd83fac558407344c37579f19cc66f30081fc79f99d2db2c326a625f001`). Build
  needed `REDOXER_TOOLCHAIN=/work/redox-m2-clean/prefix/aarch64-unknown-redox/sysroot`
  and `RUSTFLAGS="-C link-arg=-lgcc"` (link failed on missing outline atomics
  from `libgcc_eh.a`). The original recipe file was restored afterwards.
- With the patched image, default NVMe QEMU still stops at the same `nvmed`
  `timeout on init` panic (5 s guest timeout after identify). A GICv3/ITS run
  also stayed blocked after identify within a 45 s wall-clock timeout. Logs:
  `docs/operations/logs/redox-arm64-qemu-nvmed-patched-20261225T211041Z-3c9b9cd.log`,
  `docs/operations/logs/redox-arm64-qemu-nvmed-patched-gicv3-20261225T211322Z-3c9b9cd.log`;
  build logs `docs/operations/logs/redox-arm64-nvmed-patched-build-20261225T210849Z-3c9b9cd.log`,
  `docs/operations/logs/redox-arm64-nvmed-patched-image-20261225T211027Z-3c9b9cd.log`.
- Conclusion of follow-up: the `intx` flag alone does not make NVMe work; the
  remaining failure is likely aarch64 PCI interrupt delivery or NVMe queue
  readiness in the pinned kernel/driver pair. Not fixed here; would need an
  upstream Redox fix or deeper kernel/UART work. No M3-01 evidence was gained.
