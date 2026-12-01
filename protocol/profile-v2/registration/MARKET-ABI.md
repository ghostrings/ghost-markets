# Profile v2 market identity, genesis and transition interface

## Immutable descriptor

Two scalar limbs encode every 32-byte identity. Each limb is the little-endian integer of exactly 16 address/digest bytes and is range constrained to 128 bits. The eight values, in order, are:

| Identity pair index | Value |
|---:|---|
| 0 | Deployment domain (reviewed, chain/deployment-specific identifier) |
| 1 | Application market program address |
| 2 | Unique market account address |
| 3 | Base mint address |
| 4 | Native shielded-pool program address |
| 5 | Native tree account address |
| 6 | Genesis verification-key SHA-256 digest |
| 7 | Transition verification-key SHA-256 digest |

The candidate is confined to the existing native note representation (SOL sentinel, default ring, tree ID 0, depth 32, no native interface transfers in the retained reference). It is not a generic ring or multi-tree protocol. An authenticated runtime must establish the correct canonical native tree and actual deployment domain. The full identities are commitments, not authority to use arbitrary public accounts.

`config=[2, fee_bps]`. The genesis roles are reserve, creator, platform. Each role contains two 128-bit little-endian signing-key limbs and its canonical nonzero BN254 nullifier public-key scalar. The trader is transaction-specific and is not part of the persistent role set. The admission layer requires distinct role identities. The actual native authority and persistent role derivation must be reviewed and authenticated by the runtime. The user-supplied public PRV mint is excluded from new private launch admission. Its live identity and website classification are not verified here.

## Genesis public fields (31, proposed declaration order)

All public fields are encoded as canonical BN254 scalars, 32 bytes little endian. Offsets below are zero-based scalar indexes.

| Index | Meaning |
|---|---|
| 0–1 | Profile and immutable fee tier |
| 2–17 | Full market identity |
| 18–26 | Persistent reserve, creator, platform roles |
| 27 | Full-supply base reserve note commitment |
| 28 | Supplied Merkle root |
| 29 | Supplied leaf count |
| 30 | Version-zero economic state commitment |

Private witness: nonzero state salt, reserve note opening, its leaf position, and 32 Merkle siblings. The relation fixes the initial state to `[1,0,0,0,10^15,0,0,0,0,0,0]`, with the full-supply base anchor and zero quote anchor.

## Transition public fields (53, proposed declaration order)

| Index | Meaning |
|---|---|
| 0–1 | Old profile and fee tier |
| 2–3 | New profile and fee tier (unchanged) |
| 4–8 | Buy, sell, graduate, creator claim, platform claim (one-hot) |
| 9–12 | Old base/quote and new base/quote reserve anchors |
| 13 | Movement commitment |
| 14–15 | Input/output counts |
| 16–17 | Prior/successor roots |
| 18–19 | Prior/successor leaf counts |
| 20–31 | Reserve, trader, creator, platform roles |
| 32–47 | Full market identity |
| 48–49 | Prior/successor state versions |
| 50–51 | Prior/successor state commitments |
| 52 | Transition commitment |

The request, economic state openings, receipts, salts, note openings and Merkle paths remain private witness inputs. The mint and role identities, flags, counts, versions and commitments are still public. Actual confidentiality and metadata leakage are not established. The exact compiled ABI/export format must be independently checked before any verifier is generated or integrated. The old 38-field proof records cannot be reused.

## Domain separation

`470100`: full identity digest; `470101`: immutable config digest including profile, fee tier, 10,000 bps lock policy and persistent role hash; `470102`: economic state commitment including the full state hash, reserve anchors and salt; `470103`: transition commitment including config digest, versions, state heads, movement/root/count/trader context, request/flags/receipt hashes and transition salt.

The same commitment functions are included in both relation sources. The host checks independently recompute them with the SDK host Poseidon implementation. Fixture salts and identities are synthetic and predictable, not suitable for real privacy.

## Required account-initializer / settlement integration

Before enabling an actual launch, a reviewed runtime must independently establish the full canonical descriptor and real initialized mint metadata, one-time unique market creation, full-supply actual deposit, immutable identities and verifier digests, the correct native root and currently unspent reserve state, and verified genesis proof. Persist the initial commitment and anchors only after all such conditions hold. Supply/decimals/authority revocation and no external LP redemption must be checked in the actual on-chain system. No caller assertion or successful read-only parser call can replace these checks.

Each future transition must be authenticated against that actual immutable market record and current committed state, using the approved verifier and independently checked native proof/context. The native operation and economic update must remain atomic; failure cannot change the prior market or reserve state. A fee claim may pay only its authenticated category and accrued liability and cannot extract principal. The transition relation preserves the existing pool-product, trade, fee and graduation constraints. An unsupported operation is not a permit to move assets. Production custody and the complete authorization surface require independent review; this package introduces no new signer path.

Permanent lock means no liquidity-owner or admin principal-redemption path. It does not mean base and SOL reserves have fixed amounts: legitimate holder swaps change reserves subject to the economic invariant. No LP share creation/redemption facility is included. Actual permanence depends on the reviewed deployed code and its upgrade/governance policy. The candidate must not be described as permanently locked until those requirements are verified.

## Validation boundary

The new runner only compiles and evaluates the two proof relations and host admission checks in synthetic cases. It does not implement a production initializer or establish live proof validity, finality, spendability, permanent custody, actual confidentiality or release readiness. Keep the existing passed BUILD 1 and BUILD 2 artifacts intact.
