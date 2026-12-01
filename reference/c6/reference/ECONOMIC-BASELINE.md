# Economic baseline for review — E5 FIX1

## Confirmed product decisions

The owner explicitly approved 1 billion tokens, a 30 SOL starting nominal FDV, a 420 SOL graduation nominal FDV, 100% permanently locked launch liquidity, and a 30% creator / 70% PrivacyCash platform split of distributable trading fees in both phases. Preserve the existing 2%, 3%, 4% selectable fee tiers and existing launch form. Keep $PRV public, preserve legacy holder and reward claims, and use private-only new launches after review. The owner-supplied PRV mint remains unverified on-chain.

## Numerical candidate (not final approval)

E3 R2, E4 and E5 FIX1 use six token decimals and nine SOL decimals. E5 is an aggregate, dependency-free host kernel with private state representation and a read-only snapshot API; its expected version is an arithmetic guard, not authenticated state. Its fee-claim role is a hypothetical accounting category, not a recipient identity. It intentionally rejects genesis redemption, but has no on-chain lock. Its `Graduate` transition changes phase without executing any movement. The state `Ready` refuses further trades until graduation; readiness liveness therefore needs explicit review.

| Value | Exact candidate |
|---|---:|
| Supply (base units) | 1000000000000000 |
| Virtual base (base units) | 76923076900000 |
| Virtual quote (lamports) | 32307692307 |
| Invariant | 34792899406792899408300000 |
| Net graduation reserve (lamports) | 88576623264 |
| Initial pool base (base units) | 210896722074316 |
| Sold (base units) | 789103277925684 |
| Graduation burn | 0 |
| New migration charge (candidate) | 0 |

The replacement constant-product curve and integer inventory rules are not the exact Meteora curve. The graduation reserve is 88.576623264 SOL, distinct from the nominal valuation of 420 SOL. The host regression reaches the exact endpoint in 300 reported paths; this is not exhaustive proof of every possible input or execution path. Fee liabilities do not count toward graduation. The initial pool reserves describe the starting inventory, not a promise that a trading pool's balances remain fixed thereafter.

## Proposed choices for owner decision and independent engineering review

- First reviewed profile: SOL pair only; keep other pair routes disabled until their economics and custody are separately specified.
- Adopt the E3/E4 constant-product candidate and canonical integer inventory with partial acceptance and explicit unused-input accounting; disclose actual accepted amounts, fee rounding and slippage. The exact endpoint and no-burn inventory above are the reference.
- Adopt quote-denominated fees rounded up in integer units and the E5 cumulative fractional creator carry, kept through graduation and claims. Track outstanding and lifetime paid entitlements independently. The 30/70 split is of distributable fees, not trade principal.
- Target no new migration surcharge. Network fees, account rent and other separately authorized settlement costs need explicit disclosed funding, never an undisclosed deduction from locked principal or another recipient's liability. E5 models zero deductions from trading fees. If a mandatory fee must come from trading fees, specify its basis and recipient and revalidate the accounting before freezing the relation.
- Keep claim previews in curve, ready and pool phases as the candidate accounting policy. Actual authenticated recipient claims, fee availability, cost funding and liveness remain under review.
- Keep 100% of genesis liquidity non-redeemable by creator, platform and administrators; define separate independent user exits, fee claims and safe recovery so a lock is not implemented as loss of ordinary user access.

These choices are proposed implementation details, not reviewer sign-off. Record the owner's decision and independent review against the same version-pinned policy. Do not confuse the permanent launch-lock requirement with the earlier redeemable synthetic pool tests.
