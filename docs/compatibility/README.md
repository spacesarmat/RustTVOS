# Samsung TV Compatibility Matrix — Notes

Data file: `samsung-tv-matrix.csv`.

Status: **RESEARCH_ONLY** for all models. No device was touched, scanned or
flashed. All models are `UNASSESSED` for Rust TV OS installation.

## Why these three models

M0-05 asks for at least three representative models across target generations.
The chosen models span three Tizen generations and three price tiers:

| Model | Year | Tizen | Tier |
|---|---|---|---|
| UE55JU6400 | 2015 | 2.3 | Entry/mid UHD LCD, first Tizen TV year |
| UE55NU8000 | 2018 | 4.0 | Mid/high UHD LCD with 120 Hz panel |
| QE55Q80T | 2020 | 5.5 | QLED 4K |

Tizen version per model year is from Samsung Developer:
"General Specifications" and "Web Engine Specifications"
(https://developer.samsung.com/smarttv/develop/specifications/general-specifications.html,
https://developer.samsung.com/smarttv/develop/specifications/web-engine-specifications.html),
accessed 2026-12-25.

## Field rules

- `UNKNOWN` means no public, checkable source was found. Do not guess.
- A value with a source in brackets is taken from public material and is not
  confirmed on hardware.
- `factory_recovery` stays `UNKNOWN` until an authorized, model-specific
  procedure is documented and tested.
- Samsung Developer FAQ (https://developer.samsung.com/smarttv/develop/faq/device-information-and-firmware.html,
  accessed 2026-12-25) says: firmware downgrade is not supported; forced update
  is not supported; a reset does not change firmware. A factory reset is not a
  firmware rollback.

## Recovery status (M0-06, 2026-12-25)

All three models: `RECOVERY_UNKNOWN`. No third-party or vendor-authorized method
to restore factory Tizen after replacing the OS is documented.

Sources checked per model:

| Model | Samsung support page | What it offers |
|---|---|---|
| UE55JU6400 | `samsung.com/ie/support/model/UE55JU6400KXXN` | USB upgrade file, `2015_TV_Firmware_Upgrade_Instruction_T-HKMDEUC.pdf` |
| UE55NU8000 | `samsung.com/uk/support/model/UE55NU8000TXXU`, `samsung.com/ie/support/model/UE55NU8009TXZG` | USB upgrade file 1341.2 (2024-02-15), `2018_TV_Firmware_Upgrade_Instruction_T-KTM2DEUC.pdf` |
| QE55Q80T | `samsung.com/uk/support/model/QE55Q80TATXXU` | User manual, reset and cold-boot articles |

Common source: Samsung Developer Smart TV FAQ
(https://developer.samsung.com/smarttv/develop/faq/device-information-and-firmware.html),
accessed 2026-12-25:

- Q8: forcing firmware updates is not supported.
- Q9: firmware downgrade is not supported for security reasons.
- Q10: factory reset restores settings and changes the DUID; it does not change firmware.

Why `RECOVERY_UNKNOWN` and not `RECOVERY_UNAVAILABLE`: Samsung support offers
only forward upgrade files. Samsung service centers likely have internal tools,
but no public, model-specific procedure has been reviewed or tested. Per
`recovery-and-rollback.md`, neither value permits installation on a retail TV.
A model can change to a verified recovery state only after a documented,
model-matched, witnessed test on a sacrificial device.

## Known gaps

Low-level fields (SoC, RAM, storage, boot chain, Secure Boot, DRM) are not
disclosed by Samsung for these consumer models. Filling them needs per-model
research (service manuals, teardown databases, firmware analysis) that has not
been done.

Owner decision (2026-12-25): M0-05 is accepted as PASS with this caveat.
Fields marked `UNKNOWN` mean "not public data", not "absent on the device".
The profiles remain `RESEARCH_ONLY` and make no compatibility claim.
