# ADR — Package format and signing

## Status
PROPOSED

## Decision
Do not finalize a package format before runtime and filesystem constraints are proven. Define a signed manifest schema first, with package identity, version, architecture, required capabilities, dependencies, hashes and publisher identity.

## Acceptance
Reject unsigned, tampered, incompatible and downgrade packages according to policy. Key rotation and revocation must be specified.
