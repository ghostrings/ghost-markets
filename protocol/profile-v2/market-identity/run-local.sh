#!/usr/bin/env bash
# Compile and evaluate new market-bound source only. No setup/proofs,
# signing, native prover, validator, public RPC, or deployment.
set -euo pipefail
umask 077
ulimit -c 0
unset PYTHONOPTIMIZE PYTHONPATH PYTHONHOME
[[ $# == 2 ]] || { echo 'Usage: bash run-local.sh <workspace> <passed C6>' >&2; exit 2; }
ROOT=$(cd -- "$(dirname -- "$0")" && pwd -P)
W=$(realpath -e "$1"); C6=$(realpath -e "$2")
[[ "$W" == "$(realpath "$HOME")"/ghost-amm-atomic-cpi.* && -d "$W/cargo/registry" && -d "$W/home" && -d "$W/host/target" ]]
cd "$ROOT"
[[ ! -e evidence && ! -e genesis/target && ! -e transition/target && ! -e host/target ]] || { echo 'Extract into a fresh directory.' >&2; exit 1; }
sha256sum -c SHA256SUMS
python3 -I -B check-source.py
XARK=$(realpath -e "${GHOST_XARK:-$W/tools/xark}"); [[ -x "$XARK" ]]
RUSTUP_DIR=$(realpath "${RUSTUP_HOME:-$HOME/.rustup}")
local_run(){ env -i HOME="$W/home" CARGO_HOME="$W/cargo" RUSTUP_HOME="$RUSTUP_DIR" RUSTUP_TOOLCHAIN=1.98.1 PATH="$PATH" LANG=C.UTF-8 LC_ALL=C TERM=dumb CARGO_NET_OFFLINE=true "$@"; }
mkdir evidence
trap 'rc=$?; echo "GHOST market-bound candidate stopped (exit $rc); no pass granted; source and diagnostics at $ROOT. Never deploy." >&2' ERR
python3 -I -B - "$C6" "$XARK" <<'PY' > evidence/baseline.json
import hashlib,json,sys
from pathlib import Path
c,x=map(Path,sys.argv[1:]); sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
meta=json.loads(Path('reference/provenance.json').read_text())
assert sha(c/'SHA256SUMS')==meta['c6_manifest_sha256']
assert sha(c/'circuit/src/lib.rs')==meta['c6_circuit_sha256']
pins=dict((n.removeprefix('./'),h) for h,n in (l.split('  ',1) for l in (c/'results.sha256').read_text().splitlines()))
for n in ('SHA256SUMS','evidence/prior.json','evidence/status.json'):
    assert pins[n]==sha(c/n),n
p=json.loads((c/'evidence/prior.json').read_text())
assert p['xark_sha256']==sha(x)
s=json.loads((c/'evidence/status.json').read_text())
assert s['result']=='PASSED_LOCAL_COMMITTED_ECONOMIC_RELATION' and s['release']=='BLOCKED'
print(json.dumps({'c6_results_sha256':sha(c/'results.sha256'),'c6_manifest_sha256':meta['c6_manifest_sha256'],'xark_sha256':sha(x),'release':'BLOCKED'},sort_keys=True))
PY
[[ $(local_run "$XARK" --version) == 'xark 0.3.1 (28ae048f25f6)' ]]
local_run rustc --version | tee evidence/rustc.txt
grep -Eq '^rustc 1\.98\.1([[:space:]]|$)' evidence/rustc.txt
local_run rustup target list --installed --toolchain 1.98.1 | grep -Fxq wasm32-unknown-unknown
echo '=== Compile new genesis and market-bound transition relations (no setup) ==='
for d in genesis transition; do
    (cd "$d" && local_run "$XARK" build) 2>&1 | tee "evidence/$d-build.txt"
    name="ghost-market-bound-$d"
    art="$d/target/xark/$name/circuit.xbc"
    [[ -s "$art" ]]
    mkdir -p "host/target/xark/$name"
    cp "$art" "host/target/xark/$name/circuit.xbc"
    sha256sum "$art" "host/target/xark/$name/circuit.xbc" >> evidence/artifacts.sha256
done
echo '=== Check canonical initialization/market admission and new relation constraints ==='
(cd host && local_run env CARGO_TARGET_DIR="$W/host/target" cargo test --release --locked --offline --lib -- --nocapture --test-threads=1) 2>&1 | tee evidence/market-config.txt
grep -Fq 'test result: ok. 8 passed; 0 failed' evidence/market-config.txt
(cd host && local_run env CARGO_TARGET_DIR="$W/host/target" cargo test --release --locked --offline --test market_bound -- --exact market_bound_relations --nocapture --test-threads=1) 2>&1 | tee evidence/relations.txt
grep -Fq 'test result: ok. 1 passed; 0 failed' evidence/relations.txt
grep -Fq 'GHOST MARKET GENESIS AND TRANSITION RELATIONS MATCHED genesis=3 transitions=21 links=105 refusals=19 scope=COMPILED_SYNTHETIC_PROOF_LAYER_ONLY release=BLOCKED' evidence/relations.txt
[[ $(grep -Fc 'GHOST MARKET GENESIS AND FIRST TRANSITION HEAD MATCHED' evidence/relations.txt) == 3 ]]
[[ $(grep -Fc 'GHOST MARKET TRANSITION ACCEPTED ' evidence/relations.txt) == 21 ]]
[[ $(grep -Fc 'GHOST MARKET RELATION REFUSAL ' evidence/relations.txt) == 19 ]]
sha256sum -c evidence/artifacts.sha256
sha256sum -c SHA256SUMS
printf '%s\n' '{"result":"PASSED_LOCAL_MARKET_BOUND_GENESIS_AND_TRANSITION_RELATIONS","scope":"COMPILED_SYNTHETIC_PROOF_LAYER_AND_READ_ONLY_ADMISSION_ONLY","genesis_relations":3,"transition_relations":21,"state_links":105,"relation_refusals":19,"admission_unit_tests":8,"economic_rules":"C6_UNCHANGED_EXCEPT_PROFILE_VERSION","profile":2,"mint_binding":"FULL_32_BYTE_IDENTITY","public_fields_genesis_expected":31,"public_fields_transition_expected":53,"proof_generation":"NOT_PERFORMED","actual_onchain_initialization":"NOT_IMPLEMENTED","on_chain_permanent_lock":"NOT_ESTABLISHED","native_custody":"REVIEW_REQUIRED","production":"BLOCKED","release":"BLOCKED"}' | tee evidence/status.json
sha256sum SHA256SUMS evidence/* > results.sha256
sha256sum -c results.sha256 >/dev/null
printf 'GHOST MARKET-BOUND SOURCE VALIDATION COMPLETE: %s\nNever deploy. No production authorization or proving keys generated.\n' "$ROOT"
