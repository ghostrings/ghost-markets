# Product requirements and current architecture

## 1. Intended user experience and economics

These are owner requirements and candidate economic parameters, not deployed behavior or independently certified token economics.

| Item | Requirement / current design |
|---|---|
| Existing site | PrivacyCash.fun, retain existing name/symbol, links and logo launch form and normal market UX. |
| New listings | Private-only once an independently reviewed private settlement path exists; do not silently fall back to a public execution path. |
| Public platform token | PRV remains public, excluded from new Profile V2 private mint admission. Owner-provided mint: `GKg5RfhuCVprXSyESwpNznuzrWD5mCmjeg1eb1LejyZP`. Identity/classification not verified live. |
| Legacy assets | Separate from main new-listing directory; preserve existing balances, exits and accrued fee rights. No automatic migration or forced conversion. |
| Quote asset | SOL (candidate scope); classic SPL base mint, no Token-2022 support in current admission. |
| Initial supply | 1,000,000,000 tokens, six decimals (1,000,000,000,000,000 raw units). |
| Starting nominal FDV | 30 SOL. |
| Graduation nominal FDV | 420 SOL. Not the real funding threshold or a market-cap oracle. |
| Candidate graduation principal | 88.576623264 SOL net quote principal, 210,896,722,074,316 raw base units. Integer rounding is handled by the existing reference model. |
| Trading fee tier | 200, 300 or 400 basis points, fixed per candidate market. |
| Distributable trading fees | 30% creator, 70% platform during both curve and pool phases; cumulative rounding carry in the reference. |
| Migration fee/burn | Zero in the current candidate; external protocol obligations and fee compatibility require review. |
| Genesis liquidity | Intended 10,000 bps permanent lock; no privileged principal redemption. Legitimate user swaps, exits and accrued fee claims must not be disabled merely to enforce a lock. |

The economics and precise integer vectors are in `protocol/profile-v2/market-identity/reference/` and `reference/`. Earlier public V33/V41 launchpad economics differ and must not be reused for new Profile V2 markets. The 420 SOL figure is a nominal FDV calibration, not 420 SOL of actual collateral.

## 2. Logical system boundaries

```text
 Existing PrivacyCash.fun UI / legacy market routes (unchanged)
                 |
                 | planned private-market adapter, NOT implemented
                 v
 Profile V2 market runtime (inactive draft registration only today)
        |                                    |
        | planned proof verification         | reviewed custody + native settlement
        v                                    v
 Genesis + transition relations         Solana Privacy Rings / SPP
 (synthetic relation validation)        (pinned local research and upstream review)
        |                                    |
        +----------- planned atomic update --+
                 |
           planned authenticated state and protected recovery
```

- **Current proof source:** `protocol/profile-v2/market-identity/`. Two dedicated relations bind market identity, genesis reserve state and subsequent economic transition commitments. Candidate fixed classic SPL/SOL scope, default-ring representation, tree 0, depth 32. No claim of generic ring or multi-tree support.
- **Current admission:** `protocol/profile-v2/initializer/` reads runtime mint metadata; `protocol/profile-v2/registration/` introduces inactive draft registration in a separate namespace. The latest draft is not an active market and has no proof-verified funding or trading instructions.
- **Native custody:** historical fixed synthetic paths are evidence of research only. The supported production custody pattern, authority model, and independent user exits still require upstream review. No administrative fallback or unconstrained signing relay is authorized by this packet.
- **Recovery:** historical local test reports demonstrate limited checkpoint/opening rehearsal, not complete production note/witness availability, independent backup/key rotation, disaster recovery or a guarantee of exits under operator failure.
- **Website:** the prior public execution implementation is outside this public snapshot; no Profile V2 client, public/private routing cutover or live migration has been carried out. The current release identity and live PRV identity are not checked in this packet.

## 3. Proof profile and binding

| Profile | Public fields | Status |
|---|---:|---|
| C1 historical | 68 | Superseded synthetic reference. |
| C6 historical transition | 38 | Local synthetic reference; historical seeded setup and fixed settlement research. |
| Profile V2 genesis | 31 (992 bytes) | Declared ABI and synthetic relation evaluations; no production proving artifacts or integrated verifier. |
| Profile V2 transition | 53 (1,696 bytes) | Declared ABI and synthetic relation evaluations; no production proving artifacts or integrated verifier. |

**Incompatibility:** the old 38-field verifier is not valid for the new 53-field transition profile. Field counts and canonical encoding are described in `protocol/profile-v2/market-identity/MARKET-ABI.md`. Source-level parsers return unverified objects. They cannot authenticate a spend or replace cryptographic proof verification. A separate integrated runtime and exact final compiled/verifier artifacts must be reviewed.

The five intended operations are Buy, Sell, Graduate, CreatorClaim and PlatformClaim. Genesis and graduation should be bound to the correct market and funded reserve; claims must not extract reserve principal. The design intent is that verified economic updates and native asset changes commit together, or neither commits. Those actual guarantees are not implemented or independently demonstrated for Profile V2 today.

## 4. Privacy limitations

Economic state openings, request values, receipts and other witness data are designed to remain private in the new relations. Market identity, role/context data, operation flags, counts, versions and commitments remain public. Observer linkage, timing, metadata, proving-service access and disclosure behavior require evaluation. The historical synthetic fixtures use predictable test identities/salts and insecure setup. Do not describe the current product as anonymous, fully confidential, or safe for funds. Review privacy, user consent, legal/compliance obligations and honest disclosures as part of the production design.
