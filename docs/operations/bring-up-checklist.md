# Bring-up Checklist

## Before building
- [ ] Read AGENTS and README_FIRST.
- [ ] Record host OS, CPU, RAM, disk and toolchain.
- [ ] Pin upstream Redox commit.
- [ ] Read upstream build instructions for that exact commit.
- [ ] Record licenses and third-party dependencies.

## QEMU
- [ ] Build image using upstream-supported procedure.
- [ ] Boot with serial console enabled.
- [ ] Capture full boot log.
- [ ] Verify process startup.
- [ ] Verify IPC/Scheme smoke test.
- [ ] Repeat boot at least three times.
- [ ] Record failures and exact commands.

## Before ARM64 hardware
- [ ] Confirm board is supported or identify required porting.
- [ ] Confirm boot firmware path.
- [ ] Confirm serial/debug access.
- [ ] Confirm recovery/reflash method.
- [ ] Confirm no destructive operation is required for initial test.

## Before any Samsung TV
- [ ] Exact model and revision documented.
- [ ] Vendor recovery path documented and verified.
- [ ] Secure Boot and bootloader constraints understood.
- [ ] No unsupported firmware downgrade assumed.
- [ ] Explicit owner approval recorded.
- [ ] Independent reviewer approves the test plan.
