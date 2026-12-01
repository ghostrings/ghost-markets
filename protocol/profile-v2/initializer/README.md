# GHOST profile-v2 — initializer source component and review handoff

**REVIEW ONLY. NOT A DEPLOYABLE PROGRAM. NO MARKET ACTIVATION.**

The operator reported a successful 43-process compiled relation run and eight admission tests in `market-genesis-isolated-guard.tkfosnwo`. This report is not an independent reproduction of that run. It does not rerun the previous suites.

## Source delivered

`src/market_config.rs` is the exact read-only admission module from the Market Genesis archive. `src/runtime_mint.rs` adapts its mint validation to actual Anchor runtime account views and binds the executing program and intended market account keys to the descriptor. It retains the existing checks on classic SPL ownership, fixed supply, decimals, revoked authorities, immutable fee tier and exclusion of the supplied PRV mint. It does not accept a boolean asserting that an account was verified.

This component is intended to be called by the future reviewed initializer. It is not an instruction handler, does not create a market or mint, does not authenticate a proof or reserve, and cannot authorize asset movement. The intended market key check is equality, not canonical PDA derivation or uniqueness. An approved initializer must establish those independently. Mint checks must take place at the actual initialization boundary; they do not prove that the entire supply is held in reserve. Account views must come from the runtime instruction context.

No new program ID, account layout, verifier keys, spending authority, or upgrade to the historical public market program was selected. No website files or legacy balances were changed. The previous ABI must not be used to approve the new profile. No public RPC, real wallet, or deployment is involved.

## Validation and limitations

The three input archives passed ZIP CRC verification; the 27 Market Genesis and 29 signed lifecycle manifest entries matched. The reused admission module is byte-identical to the input. Rust/Cargo and the Solana toolchain are absent from this authoring environment, so the new runtime bridge was not compiled or run. Do not treat source inspection or the previous local tests as an audit of this module. No standalone test gate or deployment commands are included.

`RELEASE-REVIEW.md` records unresolved integration obligations and the website cutover boundary. `MARKET-ABI.md` is copied from the original profile-v2 package unchanged. `PROVENANCE.json` records actual source fingerprints. The entire package is source review only, release BLOCKED.
