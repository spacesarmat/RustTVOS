# ADR — Redox as target OS base

## Status
PROPOSED

## Context
The project explicitly selects Redox as its OS base. Redox is a Rust microkernel operating system with its own userspace, driver model, Schemes IPC and filesystem ecosystem.

## Decision
Use upstream Redox as the target OS base. Prefer upstream components and maintain a small, reviewable downstream patch set. Do not fork the kernel until a concrete upstream limitation requires it.

## Consequences
- Linux/Tizen kernel interfaces are not available by default.
- Driver porting is a major workstream.
- Redox QEMU proof precedes TV hardware work.
- Upstream compatibility and contribution strategy must be documented.

## Rejected alternatives
- Replacing the kernel with a new custom Rust kernel.
- Assuming Tizen userspace runs unchanged on Redox.
