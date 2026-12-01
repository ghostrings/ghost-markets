# GHOST V46 C14 — Finite funded application lifecycle

**Synthetic local test only. Never deploy. Production and release BLOCKED.**

C13 established two signed linked fixed-PDA settlements. C14 builds a complete, economically funded ten-transition fixture for the existing C6 committed-state application circuit. This addresses a specific gap in the previous 36-row stress histories: the maximum-u64 terminal input and independently funded sell notes were convenient arithmetic tests, not a finite market funding plan. The new fixture uses only one initial synthetic base allocation and two finite SOL funding records. All other trader inputs come from specific earlier SDK outputs. It uses ordinary synthetic test identities, not a reserve PDA or a new signer/authorization adapter. No native proofs, native runtime deposits, mint operations, signatures, or transactions are executed by this package.

## Run once

```sh
bash run-local.sh "$W" "$C6" "$C13" "$E5ZIP"
```

The arguments are the existing workspace, the passed C6 candidate, the passed C13 candidate, and the original E5 FIX1 ZIP. The runner requires the existing pinned offline Rust 1.98.1/Xark 0.3.1 environment and the local insecure C6 proving setup. It makes no new proving setup, installs nothing, starts no validator, contacts no native prover, and reads no wallets. Copies of local test circuit artifacts and synthetic proof inputs are restricted to a private disposable scratch directory and removed on exit. Never share keys, inputs, witnesses or raw proof exports. Only local evidence summaries and checksums remain. Previous candidates are not modified.

## New functionality

- A finite, fixed ten-step Rust SDK fixture builder using the exact E5 FIX1 economic kernel and unchanged C6 circuit helpers.
- An independent Python integer oracle and checked vectors for all ten operations at 200 bps. The Rust kernel must match every old/new state and receipt.
- One synthetic initial base funding record of 1,000,000,000 tokens (six decimals), and two synthetic SOL funding records of 16.964710308 SOL and 90.384309454 SOL. Total quote funding 107.349019762 SOL. No actual token mint or deposit is performed.
- The first curve sell consumes the first buy's base output; the pool sell consumes the graduation buy's base output; the pool buy consumes the preceding pool sell's SOL output. The SDK builds the actual synthetic note commitments and finalizes unsigned statements. The host tracks consumed and outstanding notes, rejects duplicate inputs, and reconciles every created leaf and both asset totals at every operation.
- Two pre-graduation claims, curve sell, finite graduation buy, graduation, post-graduation sell and buy, and both post-graduation claims. No genesis-liquidity redemption; the E5 host kernel's refusal is checked. One economic transition has no movement (graduation); nine have SDK movement statements.
- Ten compiled C6 checks and ten application Groth16 proof round trips using the existing C6 test setup. Every public statement is checked against its exact 38-field export, with all nine state commitment links checked. No application circuit or native adapter modification.
- C6/C13 recorded local result and source checks, E5 archive verification, automatic Python tests, exact existing test VK and artifact pin checks.

The schedule is fixed to 2% for this first finite path. It is not a user-selected trade planner. The candidate accounting policy assumes no external protocol deductions. The exact final figures are reference expectations, not observed native balances:

| Field | Expected |
|---|---:|
| Market version | 10 |
| Native SDK movement statements | 9 |
| Graduation transitions | 1 |
| Earlier actor outputs reused | 3 |
| Base reserve (raw six-decimal units) | 217699502772014 |
| Quote principal (lamports) | 85808737554 |
| Creator fee payouts accounted (lamports) | 1574212329 |
| Platform fee payouts accounted (lamports) | 3673162101 |
| Outstanding fee liabilities | 0 |

Expected final status: `PASSED_LOCAL_FINITE_FUNDED_APPLICATION_LIFECYCLE`. This is a target, not an authoring result.

## Authoring and limitations

The 13 Python authoring tests passed, including exact vector generation, finite funding, prior-output selection, graduation, fee reconciliation, malformed paths and mocked public statement consistency. The archived C6 helper transformation and the exact E5 FIX1 sources were checked. Shell and Python syntax checked. Actual Rust compilation, SDK assembly, Xark constraint evaluation and proof generation require the local operator's run. A compiler, runtime or proof error must stop the gate. The mocked public statement tests contain no valid SDK commitments or cryptographic proofs.

C14 establishes neither actual native ledger settlement of the ten-step sequence nor native authorization. It creates no signing relay, changes no on-chain adapter and authorizes no reserve spend. Dynamic custody architecture, full native lifecycle, durable production key/witness recovery, actual confidentiality, independent audit, production setup and PrivacyCash.fun integration remain open. The C6 state opening salts and test identities remain predictable and insecure. The archive contains only public synthetic source and reference arithmetic.
