# ADR — Least-privilege security model

## Status
PROPOSED

## Decision
Use least privilege, service isolation, authenticated package/update metadata, explicit permissions, narrow IPC and auditable access. Map these to Redox's current mechanisms without claiming unfinished capability features are already available.

## Open questions
- Exact application sandbox model.
- Key storage and hardware root of trust per device.
- Secure Boot signing authority.
- Tizen/Linux security mapping.
