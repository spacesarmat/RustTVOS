# Rust TV OS — Architecture & Agent Starter Pack

**Version:** 0.1.0  
**Status:** Research / architecture proposal — not an installable operating system.

Rust TV OS is a proposed Rust-first Smart TV platform targeting Redox OS, with a separately scoped Tizen compatibility and migration track.

## Important reality checks

1. **Redox is the target OS base, not a drop-in replacement for the Linux-based Tizen userspace.** Redox has its own kernel, system-call model, driver architecture, filesystem interfaces and boot flow.
2. **Tizen compatibility is layered, not guaranteed binary compatibility.** The initial target is selected Tizen Web API/application compatibility. Native Tizen applications, Samsung proprietary APIs, DRM and vendor HAL interfaces require individual feasibility work.
3. **Samsung TV firmware rollback is not generally guaranteed.** Samsung's Smart TV developer FAQ states firmware downgrade is unsupported for security reasons. A factory reset resets settings/data; it is not a firmware downgrade. Rust TV OS must not promise a return to factory Tizen unless a model-specific, tested, authorized recovery path is proven.
4. **Do not flash a retail TV during early development.** Use QEMU and supported development/reference hardware. No bootloader, partition table, Secure Boot or factory recovery changes without an approved model-specific recovery plan.
5. The archive is a documentation and repository scaffold. It does not contain a working kernel, drivers, Chromium port, DRM implementation, firmware, or TV installer.

## Start here

1. Read [`AGENTS.md`](AGENTS.md).
2. Read [`docs/knowledge/README_FIRST.md`](docs/knowledge/README_FIRST.md).
3. Review [`docs/architecture/overview.md`](docs/architecture/overview.md).
4. Review ADRs in [`docs/adr/`](docs/adr/).
5. Review the first milestone and its exit gate in [`docs/roadmap/`](docs/roadmap/).
6. Do not implement device flashing or firmware rollback until the hardware recovery gate is passed.

## Current project decisions

- Primary language: Rust.
- Target kernel / OS: Redox OS.
- Tizen strategy: compatibility and migration track, not an assumption that Tizen's Linux userspace runs on Redox.
- First executable milestone: Redox in QEMU, then a supported ARM64 reference board.
- Tizen TV support: per-model feasibility matrix; no blanket claim for all Tizen 4+ TVs.
- UI: shell architecture must be backend-independent. React/TypeScript is a candidate frontend, conditional on a supported graphics/windowing/browser stack.
- Media: GStreamer is a candidate integration, not yet validated on Redox.
- Security and update design: threat-modelled; A/B updates only where the device boot chain and storage layout support them.

## Source references

- Redox project: https://github.com/redox-os/redox
- Redox book: https://doc.redox-os.org/book/
- Redox bootloader: https://github.com/redox-os/bootloader
- Redox drivers: https://github.com/redox-os/drivers
- RedoxFS: https://github.com/redox-os/redoxfs
- Samsung Smart TV firmware FAQ: https://developer.samsung.com/smarttv/develop/faq/device-information-and-firmware.html
- Samsung Smart TV developer documentation: https://developer.samsung.com/smarttv/develop/overview/technical-specifications.html
