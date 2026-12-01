# GHOST — Market identity and genesis (profile v2)

**Unreviewed source candidate. Production/release BLOCKED.** The three supplied archives have been verified against the recorded signed BUILD 1, C6 and C14 identities. This package does not change those successful candidates or BUILD 2's recovered journal.

## What has been implemented

- A dedicated `market_genesis` Xark relation that commits the canonical version-zero curve state to an explicit market descriptor. It requires a full-supply base reserve note and its historical Merkle membership. Initial real SOL principal, outstanding fees, cumulative payouts, rounding carry and the quote-reserve anchor must be zero.
- A revised `reserve_joint_transition` relation that binds the full 32-byte base mint instead of the previous fixed `[66;32]` fixture. It binds deployment domain, application program, market account, native program/tree and both verification-key identities, plus persistent reserve/creator/platform roles. The current trader is bound to the transition, not the persistent market commitment. Genesis and transition use exactly the same profile-v2 state commitment.
- The existing C6 integer economic relation is preserved byte for byte except its required profile discriminator (1 to 2) and a comment. All three fee tiers and the cumulative 30/70 fee allocation remain. The five-operation set excludes LP redemption; claims and graduation explicitly preserve reserve principal. Legitimate holder trades remain supported.
- `host/src/market_config.rs`: reusable, read-only canonical configuration and public-statement admission functions. The module checks an observed classic SPL mint account's key, owner, initialized state, exact supply, six decimals and revoked mint/freeze authorities; rejects invalid fee tiers, duplicate roles and the owner-supplied public PRV mint; and binds proposed genesis/transition public statements to the descriptor. Transition admission also requires the expected prior version/head and a one-step successor. The return types are explicitly `UnverifiedGenesis` and `UnverifiedTransition`. These are **not** spending permits or proof verification.

## Single local source validation

Use the existing pinned Rust 1.98.1, Xark 0.3.1 and offline Cargo cache. The runner compiles both new relations, executes eight new read-only admission unit tests, and checks the compiled relations across three synthetic market/mint identities and fee tiers. The original C6 arithmetic histories are reused as test data; the old signed native lifecycle is not rerun.

```bash
bash run-local.sh "$W" "$C6"
```

`W` is the established `ghost-amm-atomic-cpi.*` workspace; `C6` is the successful C6 candidate directory. The script checks the exact C6 source manifest and the recorded Xark executable pin. It must run from a freshly extracted package. No prover, `xark setup`, `xark prove`, validator, public RPC, wallet, signing or native settlement is needed. It does not change previous candidates. Do not remove any test-only guards from the previous builds.

Expected result (not yet observed):
`PASSED_LOCAL_MARKET_BOUND_GENESIS_AND_TRANSITION_RELATIONS`.

The runner requires three genesis evaluations, 21 transition evaluations, 105 host commitment links, 19 invalid relation refusals and eight admission unit tests. The new relation ABI has 31 genesis and 53 transition public fields by source declaration. Actual proof exports, verification keys, proof-generation and on-chain verifier integration remain untested.

## Product economics retained

One billion tokens with six decimals (1,000,000,000,000,000 raw units); 30 SOL initial nominal FDV; 420 SOL graduation nominal FDV; candidate net graduation principal 88.576623264 SOL, remaining base 210,896,722,074,316 raw units; quote trading fee tiers 200/300/400 bps; 30% creator / 70% platform distributable fees with cumulative rounding carry; zero migration fee/burn in this candidate profile. External obligations are not assumed and must be reviewed before production. All genesis liquidity is intended to be permanently locked. This is a SOL-quoted, classic SPL candidate; Token-2022 is not accepted by the admission module. That is a deliberate scope decision, not a confirmed final deployment choice.

## What this does NOT implement

A circuit proves consistency with its supplied public values, not the truth of those values on a real ledger. The two relation sources do not read accounts, authenticate the actual root, prove current unspent reserve status, create a mint, revoke authority, create or update a market account, allocate proof buffers, establish unique markets, derive/authorize reserve signing, execute native CPI or move funds. The genesis note membership does not prove that the entire real mint supply was deposited and remains unspent. The admission code receives observations from its caller; it does not authenticate their provenance or verify Groth16. The verification-key fingerprints are public identity fields, not verification-key authentication.

The absence of a liquidity-redemption relation is a **proof-layer restriction**, not proof of an irreversible on-chain lock. A permanent-lock guarantee needs the complete reviewed program, all privileged/upgrade paths and actual reserve custody policy. No actual on-chain lock has been established. A final implementation must also ensure legitimate holder sales/exits remain available. No production mint, market or website is changed.

The new profile-v2 proof ABI is incompatible with C6's existing 38-field verification key and the signed fixed-market adapter. They are intentionally unchanged and must not be used to authorize the new profile. No new proving key or ceremony is included. `MARKET-ABI.md` specifies the handoff contract and remaining integration obligations. Independent architecture/custody review, live reserve recovery, protected production keys, final audit/remediation, confidentiality verification, production ceremony and PrivacyCash.fun integration remain outstanding.

## Authoring verification

The three actual uploaded ZIP CRCs and every root manifest entry (29 + 21 + 15) matched. Ten Python source/exact-arithmetic checks passed, and Bash syntax was checked. The original integer sizing specification and C14 finite-accounting reference are included with provenance. The generated Rust code and Xark relations have **not** been compiled or executed by the author; the toolchain is unavailable in this environment. No claim is made that the proposed unit tests or compiled constraints pass until the local execution confirms them.
