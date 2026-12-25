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

## Known gaps

Low-level fields (SoC, RAM, storage, boot chain, Secure Boot, DRM, recovery)
are not disclosed by Samsung for these consumer models. Filling them needs
per-model research (service manuals, teardown databases, firmware analysis)
that has not been done. Treat M0-05 as partially complete until the owner
accepts these gaps or orders deeper research.
