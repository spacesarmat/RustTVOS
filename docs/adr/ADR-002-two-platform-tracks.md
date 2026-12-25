# ADR — Separate Redox and Tizen/Linux tracks

## Status
PROPOSED

## Context
Tizen is Linux-based; Redox has a different kernel and userspace architecture.

## Decision
Maintain a Redox Native track and a separate Tizen/Linux compatibility/migration track. Share domain logic and versioned contracts only where semantics genuinely match. Do not force one binary or one backend across both OSes.

## Consequences
- Two backend implementations may be necessary.
- Tizen/Linux adapter is not the Redox kernel.
- Product claims must specify which track and compatibility tier.
