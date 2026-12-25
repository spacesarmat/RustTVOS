# ADR — Transactional updates and recovery

## Status
PROPOSED

## Decision
Implement transactional update semantics. Use A/B system slots only when the target's boot chain and partition layout safely support them. Otherwise use a platform-specific update/recovery strategy.

## Critical limitation
A/B is not a universal TV feature. Samsung firmware downgrade is documented as unsupported. Factory reset is not firmware rollback. Never promise return to factory Tizen without a proven model-specific authorized recovery path.

## Required safeguards
- Signed update metadata and payloads.
- Compatibility checks before install.
- Power-loss-safe writes.
- Boot health confirmation.
- Rollback only when technically and legally supported.
- External recovery instructions and verified recovery media where available.
