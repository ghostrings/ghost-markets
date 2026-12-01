# Build and verification

## Runnable from a clean checkout

Python 3.11 or newer, Linux/WSL, no external Python packages:

```sh
python3 -I -B tools/verify.py
python3 -I -B tools/check.py
```

The first command validates all files listed in `SHA256SUMS`, including source provenance. The second runs the selected unmodified Python tests in private temporary copies with a reduced environment and per-process time limits. It also checks the snapshot manifest before executing the tests. These commands do not call Cargo, Xark, a validator, native proof generation, wallet code, or RPC. They do not download dependencies.

| Test suite | Tests | Scope |
|---|---:|---|
| Profile V2 market identity | 10 | Source invariants, ABI shape and integer reference data |
| Runner guard | 15 | Mock orchestration, timeouts, process cleanup and evidence checks |
| C6 | 10 | Old ABI and prior-record shape checks |
| C14 | 13 | Finite reference accounting and mocked consistency |
| Total | 48 | Source/reference checks only |

`make check` is a convenience alias. GitHub Actions executes these checks using a read-only checkout, with a five-minute job limit. The workflow has not yet been executed on GitHub.

## Optional standalone Rust admission tests

On Linux/WSL with GNU timeout and the pinned Rust 1.98.1 toolchain installed via rustup, run `bash tools/test-admission.sh`. It uses `rustup run`, so it does not install a toolchain, and compiles only `protocol/profile-v2/market-identity/host/src/market_config.rs` with Rust's built-in unit test harness. Eight tests are expected. The command does not compile the circuit crates or Anchor registration crate. It was not executed in the packaging environment.

## Compiled relation reproduction: prerequisites are not bundled

The full historical Profile V2 test ran in an established offline Linux/WSL workspace. That original combined invocation encountered a segmentation fault; the isolated runner subsequently completed 43 relation processes plus eight admission tests after environment recovery. The root cause of the earlier crash remains unconfirmed.

The original non-spending relation runner and watchdog are retained under `protocol/profile-v2/market-identity/` and `tools/runner-guard/`. They require existing trusted compiler and workspace inputs and matching prior manifests. `reproduction/market-identity-genesis.zip` is the exact original source archive used in those fingerprint checks. It is not a standalone installer. The historical commands are documented in the original component READMEs; do not invoke them on a fresh machine expecting the complete suite to run, or bypass required provenance checks.

Required inputs not supplied here: the original compatible offline Cargo cache (or reviewer-controlled replacement with authenticated dependencies), the pinned Xark CLI and its binary provenance, the prior C6 compiled/source manifest evidence, and the original combined candidate's artifact records for the guard. No proving keys or private witness data are needed for the non-spending Profile V2 relation evaluation. Independent reviewers should reproduce with trusted inputs in their own controlled environment.

## Recorded toolchain and dependency pins

| Component | Version / source status |
|---|---|
| Rust | 1.98.1 in original project toolchain manifests |
| Xark | 0.3.1; historical CLI commit reported as `28ae048f25f6` |
| SPR | 0.10.0; spr-hasher 0.8.0 |
| SBF tools / Agave | Historical local runtime used v1.54 / 4.3.2; not used by default checks |
| Anchor | 0.32.1 for draft registration; no registration Cargo.lock provided |
| JS SPR / Node | Historical website used `@heliuslabs/spr` 0.9.0-alpha and Node >=22.13; website integration is not included or validated here |

Original Rust manifests and supplied lockfiles are preserved byte-for-byte. `dependencies/sdk-pins.json` records the nine exact supplied registry artifact identities. It is not a complete dependency graph or a vendored cache. Check upstream version provenance, license terms, and compatibility before further engineering. This snapshot does not choose a production compiler, verifier, proving setup, or deployment identity.

## Release build status

No current integrated runtime or full project build exists in these sources. The initializer modules and inactive draft registration crate are uncompiled here. There are no current SBF binaries, final verification keys, production proving artifacts, full website cutover or deployment scripts. Do not describe the 48 checks, an optional Rust test, or a historical local result as a production build.

The C6 and C14 original README files describe older local workflows. Their historical proof-generating launch scripts are intentionally omitted from this public snapshot; only the source and mock/reference checks are provided.
