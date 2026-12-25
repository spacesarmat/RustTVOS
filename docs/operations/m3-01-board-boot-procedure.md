# M3-01 Board Boot Procedure — Raspberry Pi 3 Model B+ (`raspi3bp`)

Status: **PROPOSED procedure, NOT TESTED on hardware**. Recorded 2026-12-25.
The board is not bought or present. M3-01 stays `NOT STARTED`.
Follow this document when the board arrives. Fill the report template
`docs/operations/m3-01-boot-report-template.md` while you run it.

## 1. Prerequisites

- Raspberry Pi 3 Model B+ board (Redox board id `raspi3bp`).
- microSD card, 8 GB or larger, for the Redox image.
- A second microSD card for recovery tests: recovery is card swap.
- 5 V / 2.5 A micro-USB power supply.
- USB-to-TTL serial adapter, 3.3 V logic. Do **not** use a 5 V adapter on
  the UART pins.
- Jumper wires for GPIO 14/15 and GND, and pins 8, 10 and 6 of the 40-pin
  header (source: Redox Book "Raspberry Pi",
  https://doc.redox-os.org/book/raspi.html, accessed 2026-12-25).
- A Linux host or the Docker container `redox-m0-build2` with `gdisk`,
  `mount`, `loop`, `dtc` (device-tree compiler) and `dd`.
- Optional: USB keyboard and HDMI display for later M3-02 tests.

## 2. Build the ARM64 image (already done once, repeat before the test)

Command in the build container (see `docs/operations/m3-arm64-qemu-precheck.md`
section 2 for the full container setup and known pty workaround):

```bash
cd /work/redox-m2-clean
env PODMAN_BUILD=0 SKIP_CHECK_TOOLS=1 REPO_BINARY=1 FSTOOLS_NO_MOUNT=1 \
    COOKBOOK_VERBOSE=false make ARCH=aarch64 BOARD=raspi3bp CONFIG_NAME=minimal
```

Record before boot:

- Redox commit: `3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b`.
- Build log file in `docs/operations/logs/` and `MAKE_EXIT`.
- `sha256sum build/aarch64/minimal/harddrive.img` and file size.
  (`harddrive.img` changes after every QEMU boot, so hash the image used for
  the SD card, not a QEMU-booted copy.)
- Upstream config: `config/aarch64/raspi3bp/minimal.toml` (256 MiB RedoxFS,
  128 MiB EFI partition).

Last known good build (2026-12-25): image sha256
`3f577ddf1efa0970b1fb49eafb991f75ea41a26466af5ded915f305a1f9f2419`,
268435456 bytes, `MAKE_EXIT:0`.

## 3. Prepare the SD card

The Redox Book "Raspberry Pi" page has the upstream steps. Summary:

1. Write the image to the card as a raw device:

   ```bash
   # Check the card device path three times before running dd.
   lsblk
   sudo dd if=build/aarch64/minimal/harddrive.img of=/dev/sdX bs=4M status=progress conv=fsync
   ```

   `/dev/sdX` is the microSD card, **not** a partition and **not** the host
   disk. This overwrites the card. Use the spare card for this, never a card
   with data you need.

2. Convert the EFI system partition to a hybrid MBR, as the Redox Book
   describes (partition 2, MBR code `0c`, no bootable flag, keep `0xEE`
   first). Source: Redox Book "Raspberry Pi", SD card section, accessed
   2026-12-25. This step is NOT TESTED by this project.

3. Mount the EFI system partition. The image uses a 2048-sector offset:

   ```bash
   sudo mount -o loop,offset=$((2048*512)) /dev/sdX /mnt/efi_boot
   ```

   Check the mount content has the Redox UEFI bootloader before you copy
   firmware files. If the partition table differs, use the offset from
   `gdisk`/`lsblk` instead and record it in the report.

4. Add the Raspberry Pi 3 B+ device tree and boot firmware to the EFI
   partition. The upstream steps use files from
   `https://gitlab.redox-os.org/Ivan/redox_firmware` (`config.txt`,
   `u-boot-rpi-3-b-plus.bin`, `bcm2837-rpi-3-b-plus.dts`) and the official
   Raspberry Pi boot firmware (`https://github.com/raspberrypi/firmware/tree/master/boot`):
   `bootcode.bin`, `start.elf`, `fixup.dat` (or the `start4`/`fixup4` pair if
   the Raspberry Pi firmware package provides it; check the file names before
   copying), plus `u-boot.bin` and `config.txt` in the EFI root, and `dtb/broadcom/bcm2837-rpi-3-b.dtb` and `bcm2837-rpi-3-b-plus.dtb`.

5. `sync` and unmount. Keep the card label or a sticker so the test card and
   the recovery card cannot be mixed up.

### Firmware gate (open, ADR-012)

- On 2026-12-25, from the project build container, `gitlab.redox-os.org/Ivan/redox_firmware`
  returned HTTP 403 for the `u-boot-rpi-3-b-plus.bin` file. The `config.txt`
  and `.dts` files could not be read either. The repository license and
  maintenance status are **unverified**.
- Before using it: review the license and record the source URL, commit/date
  and sha256 of each firmware file in the boot report. If the license cannot
  be confirmed, stop and record the step as `BLOCKED` (ADR-012).
- The official Raspberry Pi boot firmware terms must also be checked before
  redistribution. For a local boot test they are copied to the card, not
  added to the repository.
- Do not commit firmware binaries to this repository.

## 4. Connect UART for the serial log

- Adapter GND to pin 6 (GND).
- Adapter RXD to pin 8 (GPIO 14, TXD from the board).
- Adapter TXD to pin 10 (GPIO 15, RXD to the board).
- Adapter must be 3.3 V logic. Leave the power pin unconnected; power the
  board from its own 5 V supply.
- Serial settings: 8N1. The usual Raspberry Pi console speed is 115200 baud,
  but this is an **ASSUMPTION** here: confirm it from the `config.txt` in
  the firmware directory and record it in the report. If output is garbage,
  try 115200 then 9600 and record what worked.
- Confirm that the firmware `config.txt` enables the UART console
  (`enable_uart=1` and the console setting). If it does not, the serial log
  cannot be captured; record the exact `config.txt` used.

### Capture the raw log from the host

Record the host tool and exact command in the report. Examples:

```bash
# Linux host: capture to file, 115200 8N1, no flow control
stty -F /dev/ttyUSB0 115200 cs8 -cstopb -parenb -crtscts raw
cat /dev/ttyUSB0 | tee docs/operations/logs/redox-arm64-board-serial-<UTC>-3c9b9cd.log
```

Windows host: use PuTTY (serial, 115200, 8N1, no flow control) with session
logging enabled, or `plink` if PuTTY is installed, and save the log to the
path above. Put the required header from `docs/operations/logs/README.md`
above the raw output before the first boot; do not edit the raw output
afterwards.

## 5. Run the first boot test

1. Insert the test card into the board (power off).
2. Start the serial capture first, then connect power. Record UTC start time.
3. Wait up to 120 seconds. Watch for: Raspberry Pi firmware output, U-Boot,
   `Redox OS Bootloader ... on aarch64/UEFI`, kernel start, `init`, root
   mount, and a login prompt or init stage.
4. Record UTC end time, then stop the capture.
5. Do not edit the raw log. If the boot fails, keep the failed log and make
   a new log for the next attempt.
6. Power off the board. Put the test card away and keep the recovery card
   separate.

Result rules (from `docs/roadmap/acceptance-matrix.md`):

- `PASS` only with a raw serial log from the physical board that shows boot
  stages to a login prompt or init stage, plus board details, image hash,
  build log, firmware source/version, operator and UTC timestamps.
- `FAIL` if the board powers on but does not reach init or login. Keep the log.
- `BLOCKED` if a required item or firmware is missing (for example firmware
  license not confirmed).
- `NOT TESTED` if the board is not available.
- A QEMU `aarch64` log is supporting evidence only and never closes M3-01.

## 6. After a PASS: close M3-01

1. Fill `docs/operations/m3-01-boot-report-template.md` and save the report as
   `docs/operations/m3-01-boot-report-<YYYYMMDD>.md`.
2. Add the boot log to `docs/operations/logs/` (raw output plus header).
3. Update `docs/roadmap/acceptance-matrix.md` M3-01 row with the report and
   log paths and the status.
4. Start M3-02 with `docs/operations/m3-02-io-test-report-template.md`, one
   adapter at a time: display, input, network, storage.

## 7. What this procedure does not cover

- No flashing of any retail TV, no bootloader unlock, no firmware downgrade.
  This procedure uses only the Raspberry Pi microSD card.
- Wi-Fi, Bluetooth, audio, GPU and hardware video decode are not part of
  M3-01 and are not claimed.
- The hybrid MBR step and the firmware steps are taken from the upstream
  Redox Book and are NOT TESTED by this project yet.
