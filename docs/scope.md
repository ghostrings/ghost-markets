# Public snapshot scope and provenance

This is a deliberately bounded public technical review source tree, assembled from the available project archives. It is not an export of the owner's entire WSL machine, live website repository, or complete protocol implementation. No correspondence, email drafts, social posts, conditional approval letters, detailed private audit reports or private acceptance registers are included.

The included source files are preserved byte-for-byte. `provenance/source-origins.json` maps them to original archive hashes and member digests. Original manifests for partially selected source packages are retained under `provenance/original-manifests/` as historical references only. The repository-level `SHA256SUMS` is the current snapshot integrity manifest. `reproduction/market-identity-genesis.zip` is retained unchanged solely to satisfy the original non-spending runner's archive fingerprint checks in a separately established environment.

Omitted from this public snapshot:

- Live/operational PrivacyCash.fun website/server/admin/deployment code and environment configurations. The integration requirements are documented in architecture; the historical private review bundle had only a selected legacy source copy, not a complete runnable new website.
- Historical native signing and settlement harnesses, raw transaction/ledger artifacts, test proving runners for older C6/C14 profiles, proving/witness material, and compiled artifacts. No generalized or production spending implementation is supplied.
- Private specialist review records and raw historical workspace evidence; original archive identities for the selected source packages remain available.
- Third-party SDK archive binaries/tarballs. Exact registry artifact identity, version and declared license metadata are included, but not a full vendored cache. Review upstream license and provenance before redistribution.

A limited credential-pattern check is part of packaging. It is not a guarantee of absence of secrets. Review the intended publication scope and rights to the source before opening the repository publicly. Missing technical implementation and missing runtime inputs cannot be repaired by publishing an archive. Provide additional non-secret evidence to qualified reviewers over a private channel, not through public issues. Never publish real wallet credentials, recovery secrets, private witnesses or production proving secrets.
