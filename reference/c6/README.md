# GHOST V46 C6 — Committed economic relation

**Local synthetic test only. Production blocked.** The reported C5 FIX1 result demonstrates one signed, finalized fixed-PDA buy with public economic fields. C6 addresses the changed application proof interface before further native custody design. It contains no native proving requests, RPC driver, payment instructions, or reserve-signing adapter.

## New relation

The original C1 arithmetic, backing, membership and ordered movement constraints are retained. The 36 entries in the original request, old state, new state and receipt arrays become private witness inputs. Six fields are added to the public ABI: a synthetic market domain, two state versions, two state commitments and one transition commitment. The total public width changes from 68 to 38. Versions are intentionally still public. Fee configuration, operation flags, role identities, movement/root/count fields and reserve-note anchors remain public. There is no anonymity or complete confidentiality claim: these public values and external ledger information can disclose facts about the economic transition.

The prior/successor commitments include the synthetic market domain, economic profile/fee tier, persistent role policy (reserve, creator and platform), full economic state, reserve anchors and a fixture salt. The transition commitment includes the market, versions, state commitments, operation/request/receipt hashes and the existing movement/tree context. The independently calculated host Poseidon commitments are checked by the compiled circuit. The three existing 36-transition SDK histories give 105 consecutive host commitment links. Selected compiled evaluations cover all seven operation/phase combinations and all three fee tiers. Fifteen invalid vectors test commitment inconsistencies and representative original constraints, including checks where the fixture commitment is recomputed. No C1 or C5 validator run is repeated.

The public market identifier is a small test number derived from the fee tier; it is not an authenticated on-chain market identity. The base mint is still the synthetic C1 mint. State versions and roles are fixture-supplied. The test salts are predictable; they do not provide real-world secrecy. Future confidential-state availability/recovery, entropy, actual disclosure boundaries and authenticated native-state binding need separate design and testing. Because the relation has changed, the old C1 key cannot verify C6 proofs. The runner makes a separate insecure deterministic local setup and checks that each proof export has exactly 38 public fields. This is not a production setup ceremony.

## One local execution

Extract the archive into a new directory and run:

```
bash run-local.sh "$W" "$C1" "$C5"
```

Arguments are the existing atomic-CPI workspace, successful C1 candidate and successful C5 FIX1 candidate. The runner checks the recorded source and result manifests, copies no prior witness/key/proof data, uses the existing offline Cargo cache, Rust 1.98.1 and the C1-pinned Xark 0.3.1 executable. No downloads or installations. The local fixture builder makes unsigned synthetic SDK statements, no real transactions. The build prints a marker after every selected compiled evaluation. The exact public ABI is checked against the generated proof export. On a failure no pass is granted. Never upload the generated fixture, input, proving-key or witness directories.

Expected result: `PASSED_LOCAL_COMMITTED_ECONOMIC_RELATION`.

## Authoring limits

Python ABI/manifest checks, archived fixture arithmetic, source equality checks and shell syntax can be run without Rust. Actual Rust compilation, Xark constraint evaluation, proof generation, and proof export require the operator's local toolchain. H4 independent custody design approval, dynamic authenticated authorization, actual integrated private settlement, recovery, independent audit, production setup and final PrivacyCash integration remain open. No live website change is included.
