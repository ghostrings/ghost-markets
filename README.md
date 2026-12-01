# GHOST Markets — Profile V2 research source

**Status: development / public technical review. Not a complete AMM. Do not deploy or use real funds.**

GHOST is a proposed SOL-quoted private AMM and token launchpad for PrivacyCash.fun, intended to integrate with Solana Privacy Rings. This repository publishes the available market-bound genesis/transition relation source, read-only mint admission, inactive draft registration, and selected synthetic economic references. It does not activate markets, authorize reserve spending, implement production recovery, or provide a deployed private-settlement service.

## Local checks

Requirements: Python 3.11+ on Linux (including WSL); no wallet, network, validator, or prover required for these checks.

```sh
python3 -I -B tools/verify.py
python3 -I -B tools/check.py
```

Equivalent: `make check`. Expected: 48 original Python source/reference/runner checks. The workflow at `.github/workflows/source-checks.yml` runs the same checks in GitHub Actions. A green check is not an audit or proof verification.

For the standalone read-only admission tests, with Rust **1.98.1 already installed via rustup** and GNU timeout:

```sh
bash tools/test-admission.sh
```

Expected: eight tests. This optional command compiles only the unchanged dependency-free admission module; it does not compile the protocol or Anchor program. It has not been executed in the packaging environment.

## Repository map

| Path | Purpose |
|---|---|
| `protocol/profile-v2/market-identity/` | Current genesis/transition circuit crates, host admission module, synthetic relation harness, exact ABI and lockfiles. |
| `protocol/profile-v2/initializer/` | Source-only runtime mint-admission modules. |
| `protocol/profile-v2/registration/` | Inactive draft registration crate; compilation and runtime validation pending. |
| `reference/c6/` | Historical committed-state synthetic relation and mock checks. Older ABI, not a current verifier. |
| `reference/c14/` | Historical finite economic lifecycle reference and mock checks. No native settlement. |
| `tools/runner-guard/` | Original isolated relation-test watchdog and its tests. |
| `reproduction/` | Exact original market-identity source ZIP, required by the historical guard's fingerprint checks. |
| `dependencies/` | Exact SDK artifact identities and version pins; not a vendored dependency cache. |
| `evidence/` | Scoped source-check logs and operator-reported local relation-test results. |
| `provenance/` | Origin archive hashes and file-by-file preservation records. |
| `docs/` | Architecture, build prerequisites, evidence limits, public snapshot scope, and release requirements. |

## Project requirements

- 1 billion tokens; six decimals; nominal initial/graduation FDV 30/420 SOL.
- 2%, 3% or 4% fee tiers; distributable trading fees split 30% creator / 70% platform.
- Intended permanent genesis-liquidity lock; implementation and assurance remain outstanding.
- Intended private-only new listings; preserve the public PRV asset and legacy balances, exit rights and accrued fees.

These are candidate design requirements, not verified deployed economics or privacy guarantees. See [architecture](docs/architecture.md), [build and checks](docs/build.md), [validation evidence](docs/evidence.md), and [release status](docs/release-status.md).

## Security and source scope

The new 31-field genesis and 53-field transition profile is not compatible with the older 38-field transition verifier. No current integrated verifier or custody runtime is included. This snapshot does not contain production operational source, signing harnesses, private review records, real-funds transactions, wallet material, or proving ceremony material. The full specialist review exchange is separate; see [scope](docs/scope.md) and [security](SECURITY.md).

Source distribution terms for the original GHOST project have not been selected in this snapshot. Review [source and license notice](LICENSE-NOTICE.md) before publishing or redistributing it.
