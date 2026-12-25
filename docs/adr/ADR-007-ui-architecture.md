# ADR — Backend-independent TV shell

## Status
PROPOSED

## Decision
Separate system state and service APIs from presentation. Rust owns privileged logic. React/TypeScript is a candidate UI technology, conditional on a viable browser/graphics stack on each target.

## Consequences
The system must boot and recover without the graphical shell. UI technology is not a blocker for headless milestones.
