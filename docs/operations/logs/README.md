# Build Logs

This directory stores raw build logs that serve as evidence for
`docs/roadmap/acceptance-matrix.md`.

## Naming

`redox-build-<UTC timestamp in YYYYMMDDTHHMMSSZ>-<short commit>.log`

Example: `redox-build-20261225T140000Z-3c9b9cd.log`

## Required header

Every log starts with a header block written by the operator before the build
output. Copy this block and fill it in:

```text
# Redox build log
# Date (UTC):
# Operator:
# Host OS and version:
# Host arch:
# CPU / RAM / free disk:
# Container tool (podman --version):
# QEMU version:
# Redox repo and commit:
# .config contents:
# Command:
# Start time (UTC):
# End time (UTC):
# Exit code:
# Result: PASS | FAIL
# Notes:
```

## Rules

- Write the log with `tee` as shown in
  `docs/operations/redox-build-environment.md` section 6.
- Do not edit build output after the fact. If a build is retried, create a new
  log file.
- A log without the header, host facts and exit code is not evidence.
- A failed build log stays in the repository; mark the result `FAIL`.
- Never place secrets, tokens or private host paths in the log.
- Logs ending in `.log` are ignored by the root `.gitignore`, except files in
  this directory (`!docs/operations/logs/*.log`).
