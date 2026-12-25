# M0-04 Reference Board Selection — Raspberry Pi 3 Model B+

Status: **PROPOSED candidate selected** (2026-12-25). Owner review pending.
This is a selection decision, not a boot result. The board has **NOT** been
ordered, flashed, or booted by this project. M3-01 remains NOT STARTED.

## 1. Decision

Select the **Raspberry Pi 3 Model B+** (Redox board id `raspi3bp`) as the
first ARM64 reference board for Rust TV OS.

## 2. Why this board

The main factor is upstream support at the pinned Redox revision
(`redox-os/redox` commit `3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b`):

| Factor | Evidence |
|---|---|
| Upstream board config exists | `config/aarch64/raspi3bp/minimal.toml` in the pinned Redox tree |
| Upstream QEMU model exists | `mk/qemu.mk` has a `BOARD=raspi3bp` path (`-machine raspi3b`, `raspi3bp_uboot.rom`) |
| Upstream guide exists | Redox Book "Raspberry Pi" page: build with `BOARD?=raspi3bp`, `CONFIG_NAME?=minimal`, run with `make qemu_raspi live=no` |
| Easy recovery | The board boots from a microSD card. Recovery is "swap the card". No bootloader unlock, no Secure Boot change, no firmware downgrade |
| Open boot path | Boot firmware reads files from a FAT32 partition. No vendor signing gate is needed for a development image |
| Serial console | UART on GPIO 14/15 (pins 8 and 10), used by the Redox Book for boot logs |
| Wide availability | Produced since 2018, sold by many distributors; low cost |
| ARMv8-A 64-bit | Matches the Redox `aarch64` target |
| Enough I/O for HAL work | HDMI, 4x USB 2.0, Ethernet, Wi-Fi, Bluetooth, 40-pin GPIO |

Source used: Redox Book pages "Working with ARM64" and "Raspberry Pi"
(https://doc.redox-os.org/book/aarch64.html, https://doc.redox-os.org/book/raspi.html),
accessed 2026-12-25. The Book is a separate repository and is not pinned.

## 3. Board profile (manufacturer data)

Source: Raspberry Pi 3 Model B+ product brief
(https://pip.raspberrypi.com/documents/RP-008338-DS-raspberry-pi-3-b-plus-product-brief.pdf)
and product page (https://www.raspberrypi.com/products/raspberry-pi-3-model-b-plus),
accessed 2026-12-25.

| Field | Value |
|---|---|
| SoC | Broadcom BCM2837B0 |
| CPU | 4x ARM Cortex-A53, ARMv8-A, 64-bit, 1.4 GHz |
| GPU | Broadcom VideoCore IV |
| RAM | 1 GB LPDDR2 |
| Storage | microSD slot |
| Network | Ethernet 300 Mbps over USB 2.0 (Gigabit PHY); 2.4/5 GHz 802.11ac Wi-Fi (CYW43455); Bluetooth 4.2 / BLE |
| USB | 4x USB 2.0 |
| Display | full-size HDMI, MIPI DSI |
| Audio | 3.5 mm A/V jack, HDMI audio |
| Video decode (vendor data) | H.264 and MPEG-4 decode up to 1080p30 |
| Power | 5 V / 2.5 A micro-USB; optional PoE HAT |
| Debug | UART on GPIO 14/15 (pins 8 and 10) |

## 4. Alternatives considered

| Candidate | Decision | Reason |
|---|---|---|
| Raspberry Pi 4 Model B (BCM2711) | Rejected for M0 | No upstream `BOARD` config or Book guide at the pinned commit; new UEFI/boot work needed |
| Raspberry Pi 3 Model B (non-Plus) | Backup | Closer to `raspi3bp`; only pick if a 3B+ cannot be bought. Board id and DTB need checking |
| QEMU `aarch64` virt machine | Not a board | Useful for emulation tests, but M0-04 asks for physical reference hardware |
| Pinebook Pro / ROCKPro64 / other RK3399 or Amlogic boards | Rejected | No upstream Redox board config found at the pinned commit |
| x86_64 mini PC | Out of scope here | Architecture target for the TV reference is ARM64; x86_64 is already covered by QEMU M0-03 |

## 5. Known limitations and risks

- Redox ARM64 support is described by upstream as "limited". This choice does
  not claim working GPU, Wi-Fi, Bluetooth, audio or hardware video decode.
- The Redox Book Raspberry Pi procedure uses an external firmware repository
  (`gitlab.redox-os.org/Ivan/redox_firmware`) and Raspberry Pi boot firmware.
  Their content, license and maintenance status are **not verified** yet.
  Review before use (ADR-012).
- No Secure Boot or TPM exists on this board. Security features that depend on
  them cannot be prototyped here.
- 1 GB RAM and USB 2.0 shared between Ethernet and USB limit media testing.
  This board is a bring-up and HAL target, not a TV performance target.
- A TV is not this board. Passing M3 on this board does not certify any
  Samsung TV (ADR-011).

## 6. Required items for M3-01 (not yet bought)

- Raspberry Pi 3 Model B+ board
- microSD card (8 GB or larger)
- 5 V / 2.5 A power supply
- USB-to-TTL serial adapter (3.3 V) for the serial console
- USB keyboard, HDMI display (for later tests)
- A second card for recovery tests: recovery is card swap

## 7. Acceptance mapping

| Criterion | Requirement | State |
|---|---|---|
| M0-04 | ARM64 reference board selected (datasheet + support analysis) | PASS: this document |
| M3-01 | ARM64 reference boot (serial log + board details) | NOT STARTED |

Unresolved assumptions (decision log):

- Availability and price of Raspberry Pi 3 Model B+ in the target region are
  not checked.
- Whether the `raspi3bp` QEMU target and `make qemu_raspi` work at the pinned
  commit on our build container is NOT TESTED. (2026-12-25 pre-check: the
  target is now `make qemu BOARD=raspi3bp`, not `make qemu_raspi`; it is
  blocked by HTTP 403 on the external U-Boot firmware URL. Generic ARM64 QEMU
  `virt` fails in the storage drivers before login. See
  `docs/operations/m3-arm64-qemu-precheck.md`.)
- Whether the external firmware repository is current and compatible with the
  pinned commit is NOT TESTED. (2026-12-25: `gitlab.redox-os.org/Ivan/redox_firmware`
  returned HTTP 403 Forbidden for the `raspi3bp` U-Boot file and for
  `config.txt`; license and maintenance remain unverified and ADR-012 review
  is still required.)
- The board boot procedure and report templates are PROPOSED and NOT TESTED
  on hardware: `docs/operations/m3-01-board-boot-procedure.md`,
  `docs/operations/m3-01-boot-report-template.md`,
  `docs/operations/m3-02-io-test-report-template.md`. UART speed 115200 8N1
  is an ASSUMPTION to confirm from the firmware `config.txt` before the test.
