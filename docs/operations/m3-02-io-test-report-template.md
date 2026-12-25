# M3-02 Basic I/O Hardware Test Report — Raspberry Pi 3 Model B+ (`raspi3bp`)

Status: **TEMPLATE — not filled**. Use one copy per test run:
`docs/operations/m3-02-io-report-<item>-<YYYYMMDD>.md`.
M3-02 needs a report for each basic I/O item: display, input, network, storage.
Code inspection or host tests alone cannot pass an item.

Rules:

- One adapter at a time. Add only the contract or capability type that the
  real adapter consumes; create no speculative contract crates.
- Record capability discovery with explicit `Unsupported` or `Unknown` values.
- Any failed or unavailable test is `BLOCKED` or `NOT TESTED`, never `PASS`.
- Do not touch any Samsung TV. This is the reference board only.

## 1. Test identity

- Item under test: `display | input | network | storage` (TODO)
- Result: `PASS | FAIL | BLOCKED | NOT TESTED` (TODO)
- Date (UTC) and operator: TODO
- M3-01 boot report that this test builds on: `docs/operations/m3-01-boot-report-<YYYYMMDD>.md` (TODO)
- Image sha256 and Redox commit used: TODO
- Adapter crate or prototype path, and the contract/capability type it consumes: TODO

## 2. Preconditions

- [ ] M3-01 PASS on this board.
- [ ] Board boots to login on the test image.
- [ ] Required hardware attached (cable, device, peripheral): TODO
- [ ] No retail TV or vendor firmware involved.

## 3. Commands and observed output

Record exact commands run on the board or host and the exact output. Do not
summarize away failures.

| Step | Command | Exit code | Observed output (exact) |
|---|---|---|---|
| 1 | TODO | TODO | TODO |

## 4. Evidence attached

- Serial log path in `docs/operations/logs/`: TODO
- Photo or screenshot description and file reference (if any): TODO
- Evidence that output is from the physical board, not QEMU: TODO

## 5. Capability discovery report

List each capability with an explicit status: `Supported | Unsupported | Unknown`.
Use the capability model from `platform-contract`; do not mark an unknown item
as supported.

| Capability (e.g. HDMI output, USB keyboard, Ethernet link, microSD read) | Status | Evidence or reason |
|---|---|---|
| TODO | TODO | TODO |

## 6. Device profile record

Link the board device profile record per `docs/specifications/hardware-profile.md`
and list which fields this test filled or changed. Keep Samsung TV rows
unchanged (`RESEARCH_ONLY`).

- Device profile path: TODO
- Fields added or verified: TODO
- Support state reached: TODO (e.g. `BOOT_VERIFIED`, `BASIC_IO_VERIFIED` only when M3 exit gate is met)
- Remaining `UNKNOWN` / `Unsupported` fields: TODO

## 7. Result and updates

- Result and reason: TODO
- Files updated: `docs/roadmap/acceptance-matrix.md`, device profile, capability report: TODO
- Follow-up issue or next adapter: TODO
