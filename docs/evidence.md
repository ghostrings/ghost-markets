# Validation evidence

## Operator-reported (not independently reproduced in this snapshot)

The owner reported a successful isolated market-genesis run on 2026-12-01. The sanitized terminal excerpt and exact reported result fields are under `evidence/`. Scope: synthetic compiled relations and read-only admission only.

| Observation | Result |
|---|---:|
| Genesis relations | 3 |
| Accepted transition relations | 21 |
| Expected invalid relation refusals | 19 |
| Admission unit tests | 8 |
| Total reported test cases | 51 |
| Economic history transitions | 108 |
| Consecutive state links / unsigned SDK statements | 105 |
| Fee tiers represented | 200, 300, 400 bps |

Earlier combined execution had SIGSEGV and isolated execution stalled; after WSL restart the full guarded run was reported complete. The fault cause remains unestablished. The result explicitly reports no proof generation, no funded on-chain initialization, custody review required, no established permanent on-chain lock and release blocked.

## Source-check reproduction in this repository

`evidence/public-source-checks.txt` records the fresh execution of the 48 Python checks for this snapshot. `evidence/public-verification.json` describes the packaging verification scope. Source/reference checks are not independent security review, native settlement or a compiler/prover run.

## Historical references

C6 uses an older 38-public-field synthetic relation. C14 is a finite ten-transition synthetic funding/accounting model with nine unsigned movements and one graduation. The original source reports are retained where included; no historical signing runtime is reproduced in this repository. Historical source and authoring reports predate the final operator-reported result and must not be substituted for it. No independent audit or production approval is asserted.
