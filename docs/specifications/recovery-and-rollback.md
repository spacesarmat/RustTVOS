# Recovery, Factory Firmware Preservation and Rollback

## Purpose

Define safe recovery behavior and prevent unsupported claims about returning a modified Samsung TV to factory Tizen.

## Definitions

- **Factory reset:** resets selected user settings/data. It does not necessarily reinstall or downgrade firmware.
- **Firmware rollback/downgrade:** installs an older firmware release. Samsung's public Smart TV developer FAQ states downgrade is unsupported for security reasons.
- **OS rollback:** selects a previously installed OS slot, if the boot chain supports it.
- **Factory recovery:** restores the vendor firmware using a vendor-authorized, model-specific process.
- **External recovery:** uses service tooling or recovery media where officially supported and authorized.

## Product requirement

Rust TV OS must expose a recovery status for each device:
- `FACTORY_RECOVERY_VERIFIED`
- `OS_SLOT_ROLLBACK_VERIFIED`
- `EXTERNAL_RECOVERY_VERIFIED`
- `RECOVERY_UNAVAILABLE`
- `RECOVERY_UNKNOWN`

No installation is permitted on a retail TV while recovery is `UNKNOWN`, `UNAVAILABLE`, or merely assumed.

## Pre-install gate

Before any device modification:
1. Identify exact model, region, hardware revision and firmware.
2. Obtain vendor documentation and verify the permitted recovery method.
3. Determine whether the bootloader is locked and whether third-party boot is permitted.
4. Confirm the original firmware package is authentic and applicable.
5. Determine whether backup/restore is officially supported; a raw flash dump is not automatically a valid restore image.
6. Verify recovery method on a sacrificial identical device or vendor-supported test setup.
7. Obtain explicit owner approval.
8. Document a stop condition and recovery operator.

## Design rules

- Do not overwrite factory partitions by default.
- Do not alter bootloader, trust anchors or Secure Boot configuration in early phases.
- Prefer removable media or external boot for prototypes if supported.
- Do not claim dual boot unless the exact device boot chain can select both systems.
- A/B update slots are not equivalent to a factory Tizen slot.
- Recovery must authenticate images and prevent accidental cross-model flashing.
- User data backup and factory firmware recovery are separate concerns.

## Acceptance criteria

- The exact model has a documented recovery method.
- Recovery artifacts are authentic and model-matched.
- The procedure has been tested and independently reviewed.
- A failed update/power interruption test recovers without data/firmware corruption.
- If no verified method exists, the device is explicitly marked `RECOVERY_UNAVAILABLE` or `RECOVERY_UNKNOWN` and cannot be a supported installation target.
