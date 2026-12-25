# Security Specification — Initial

## Threat model scope

Assets: boot integrity, system updates, user data, account credentials, app permissions, network identity, media sessions and recovery images.

Threats: malicious apps, compromised update server, tampered packages, IPC spoofing, privilege escalation, rollback attacks, data disclosure, service crash and malicious peripheral.

## Minimum controls

- Least privilege and service isolation.
- Authenticated IPC peer identity where supported.
- Strict input validation and bounded message sizes.
- Signed manifests and update metadata.
- Cryptographic hash verification of payloads.
- Key rotation/revocation design.
- Secure secret storage when hardware support exists.
- No hardcoded production keys.
- Security logging without leaking secrets.
- Fuzzing of parsers and IPC boundaries.
- Dependency and SBOM review.
- Defined vulnerability response process.

## Platform caveat

Security controls must be mapped to the actual Redox version and device boot chain. Do not assume TPM, secure element, hardware-backed keys, Secure Boot or a capability mechanism exists on every TV.
