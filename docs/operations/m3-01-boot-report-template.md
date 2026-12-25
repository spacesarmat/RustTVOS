# M3-01 Boot Report — Raspberry Pi 3 Model B+ (`raspi3bp`)

Status: **TEMPLATE — not filled**. Replace every `TODO` and keep this file
as a new file `docs/operations/m3-01-boot-report-<YYYYMMDD>.md`.
Do not mark M3-01 PASS without every required field below.

## 1. Result

- Result: `PASS | FAIL | BLOCKED | NOT TESTED` (TODO)
- One-line summary: TODO
- Date (UTC): TODO
- Operator: TODO

## 2. Board details

- Manufacturer / model: Raspberry Pi 3 Model B+ (TODO: confirm on the board)
- Board hardware revision and code printed on the PCB: TODO
- SoC (from board or firmware log): TODO
- RAM: TODO
- Serial number read from firmware log, if printed: TODO
- Power supply used: TODO
- microSD card(s) used and role (test / recovery): TODO

## 3. Serial / UART wiring

- Adapter model and logic level (must be 3.3 V): TODO
- Pins connected (header pin, signal): TODO (expected: 6 GND, 8 GPIO14, 10 GPIO15)
- Serial settings observed to work (baud, parity, data bits, stop bits): TODO
- Host tool and exact capture command: TODO
- Raw log path in repository: `docs/operations/logs/redox-arm64-board-serial-<UTC>-3c9b9cd.log` (TODO: confirm file exists and header is filled)

## 4. Image and build metadata

- Redox commit: `3c9b9cd92e35d5f8ff71b3ae5ab0c4b97cd6687b`
- Board config: `config/aarch64/raspi3bp/minimal.toml`, `CONFIG_NAME=minimal`
- Build command: TODO
- Build log path: `docs/operations/logs/...` (TODO)
- Build exit code: TODO
- Image path before writing to card: TODO
- Image size (bytes): TODO
- Image sha256 **before** writing to card: TODO

## 5. Boot medium and firmware

- Boot method: microSD card raw image (`harddrive.img`), hybrid MBR step: TODO (done / skipped / failed)
- Firmware sources and versions:
  - Redox firmware repository URL and commit/date: TODO
  - Redox firmware license review result (ADR-012): TODO
  - Files copied from Redox firmware (name, sha256): TODO
  - Official Raspberry Pi boot firmware source/date and file names: TODO
  - Files copied from Raspberry Pi firmware (name, sha256): TODO
  - Device tree file(s) used and source: TODO
  - `config.txt` content copied into the report (or attached verbatim): TODO
- Secure Boot / signing notes: not applicable on this board; no gate bypassed. TODO: confirm.

## 6. Boot timeline (UTC)

| Time (UTC) | Event observed on serial log |
|---|---|
| TODO | Capture start |
| TODO | Power on |
| TODO | First line from board |
| TODO | Last stage reached (firmware / U-Boot / bootloader / kernel / init / login) |
| TODO | Capture stop |

## 7. Serial log excerpts

Copy only exact lines; the full raw log stays in `docs/operations/logs/`.
Never edit the raw log.

```text
TODO: key lines from the raw log, e.g. bootloader version, kernel start, init, login prompt
```

## 8. Acceptance check

- Raw serial log from the physical board exists and shows boot to login prompt or init stage: TODO (yes/no)
- Board details, image hash, build log, firmware source/version, operator and UTC timestamps recorded: TODO (yes/no)
- No retail TV or vendor firmware was touched: TODO (confirm)
- QEMU logs used only as supporting evidence, not as M3-01 proof: TODO (confirm)

## 9. Files to update after this report

- `docs/roadmap/acceptance-matrix.md` M3-01 row
- `docs/knowledge/README_FIRST.md` project state row
- `docs/operations/m0-04-reference-board.md` board status
- Device profile draft per `docs/specifications/hardware-profile.md` (needed for M3 exit gate)
