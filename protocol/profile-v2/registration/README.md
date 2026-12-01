# Profile V2 — inactive descriptor registration source

**Not the GHOST AMM, not market activation, not a deployable release.**

This isolated Anchor 0.32.1 source component creates a distinct, inactive draft account. It reuses the audited handoff's admission module byte for byte. It checks the real runtime classic SPL mint account and requires a submitting signer to pay for registration. It has no trading, custody, token transfer, proof verification, activation, administrator withdrawal or reserve-signing instruction. The draft is an unverified declaration, not a market or a guarantee about funds. The existing website and market program are untouched.

## Design decisions

- Separate synthetic program identifier and `ghost-pv2-draft` namespace; no production identity was selected. Draft address is per mint and submitting signer. This avoids making a permissionless registration into a global mint claim.
- The draft is not the proposed `market_account`. It does not solve unique *actual* market creation or authenticate the proposed creator/platform/reserve roles.
- No update, close or activation handler exists in the submitted source. This does not establish immutable deployed code or permanent liquidity lock; upgrade governance is unresolved.
- Anchor account creation can charge rent to the submitting signer. No actual deployment or wallet use is requested. The crate is a review candidate only.
- All economics and existing public PRV exclusion are inherited from the verified baseline. The supplied PRV mint's live identity is not verified.

## Layout

8-byte Anchor discriminator, 1-byte record version, 1-byte status (always zero, meaning UNVERIFIED), 1-byte PDA bump, 32-byte registrant, then a 450-byte descriptor: eight 32-byte identity/digest values, LE u16 fee tier, three pairs of 32-byte signing/nullifier identities. Total intended length: 493 bytes. The included Rust layout test is not executed here.

## Verification

The handoff ZIP CRC and its 11 SHA-256 manifest entries were verified. The embedded initializer ZIP CRC and seven manifest entries were verified. The admission module is unchanged. The Anchor dependency version matches the historical website's V41 candidate; this is a source choice, not evidence that the new crate compiles. This environment has no Rust/Cargo/Solana toolchain. The crate, account derivation and serialization have not been compiled or run. No Cargo.lock, ELF, proof or runtime evidence is supplied. No independent audit was performed. No previous Market Genesis rerun is requested.

## Status

All five critical and four high-priority findings from the handoff remain open for the actual AMM. In particular this package does not implement full-supply funding, the approved native custody architecture, native and application proof agreement, atomic settlement, permanent lock, user recovery, or website cutover. It does not close GHOST-H01 for the actual market. Do not feed draft records into the settlement path or publish them as active markets. Release remains BLOCKED.
