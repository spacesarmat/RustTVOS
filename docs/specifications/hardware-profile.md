# Hardware Profile Specification

Each candidate device receives one immutable profile record.

## Required fields

- Manufacturer, exact model, model code and hardware revision.
- Region and firmware version.
- Tizen version, if applicable.
- SoC vendor/model and CPU architecture.
- GPU vendor/model and graphics API.
- RAM and storage type/capacity.
- Boot ROM / bootloader stages and update mechanism.
- Secure Boot state and signing requirements.
- Partition map and recovery partition details, if legally and safely observable.
- Display outputs and supported modes.
- Audio outputs and formats.
- Hardware decoder capabilities.
- Network, Wi-Fi, Bluetooth, USB, remote control and HDMI-CEC.
- Available vendor documentation and driver sources.
- DRM/licensing constraints.
- Factory recovery method and evidence.
- Test status and test operator/date.

## Support states

- `UNASSESSED`
- `RESEARCH_ONLY`
- `QEMU_ONLY`
- `DRIVER_PROTOTYPE`
- `BOOT_VERIFIED`
- `BASIC_IO_VERIFIED`
- `MEDIA_VERIFIED`
- `RECOVERY_VERIFIED`
- `CERTIFIED`
- `UNSUPPORTED`

A device must not be labelled supported until the relevant test evidence is attached.
