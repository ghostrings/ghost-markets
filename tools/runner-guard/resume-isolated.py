#!/usr/bin/env python3
"""Local synthetic relation-test isolation; no changes to either circuit.
No network, proof generation, keys, signing, settlement or deployment.
"""
import argparse
import hashlib
import json
import os
import re
import resource
import select
import signal
import time
import shutil
import subprocess
import tempfile
import zipfile
from pathlib import Path, PurePosixPath

ARCHIVE_SHA256 = 'd7276424b5dbae81ecab50b889416c2c4fc29ff161ad54f6b4c1561127e78029'
PREFIX = 'ghost-market-identity-genesis/'
TEST = 'host/tests/market_bound.rs'
NEW_TEST = 'host/tests/market_bound_isolated.rs'
CASE_ENV = 'GHOST_MARKET_ISOLATED_CASE'
ARTIFACTS = tuple(f'{d}/target/xark/ghost-market-bound-{kind}/circuit.xbc' for kind in ('genesis','transition') for d in (kind,'host'))
TIERS = (200, 300, 400)
TRANSITIONS = tuple(f'{tier}-{step}' for tier in TIERS for step in ('00-buy','01-creator_claim','05-sell','25-graduate','26-buy','29-platform_claim','31-sell'))
NEGATIVES = tuple(f'genesis_identity_{i}' for i in range(8)) + (
    'cross_market_old_head','genesis_mint_recommitted','transition_mint_recommitted','identity_limb_out_of_range',
    'genesis_short_supply_with_matching_root','genesis_nonzero_version_recommitted','unsupported_genesis_fee_tier',
    'legacy_profile_refused','unsupported_redemption_operation','fee_claim_changes_principal','graduation_changes_base_principal')
HISTORY_MARKER = 'GHOST MARKET HOST HISTORY CHECKED transitions=108 links=105 markets=3'
# Start with the evaluation which the combined process did not complete.
SUSPECT = 'transition:400-00-buy'
PLAN = (SUSPECT,) + tuple(f'genesis:{t}' for t in TIERS) + tuple(f'transition:{x}' for x in TRANSITIONS if f'transition:{x}' != SUSPECT) + tuple(f'negative:{x}' for x in NEGATIVES)


def need(ok, message):
    if not ok:
        raise ValueError(message)


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def file_sha(path):
    h = hashlib.sha256()
    with path.open('rb') as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b''):
            h.update(chunk)
    return h.hexdigest()


def valid_path(name):
    p = PurePosixPath(name)
    need(not p.is_absolute() and p.as_posix() == name and '..' not in p.parts and '\\' not in name and '\x00' not in name, 'invalid relative path')
    return p


def manifest(raw):
    out = {}
    for line in raw.decode('utf-8').splitlines():
        match = re.fullmatch(r'([a-f0-9]{64})  (.+)', line)
        need(match is not None, 'invalid manifest entry')
        h,n=match.groups(); n=n.removeprefix('./'); valid_path(n)
        need(n not in out, 'duplicate manifest entry'); out[n]=h
    need(bool(out),'empty manifest')
    return out


def safe_file(root, name):
    valid_path(name)
    p=root/name
    need(p.is_file() and not p.is_symlink() and p.resolve().is_relative_to(root), 'missing or unsafe file: '+name)
    return p


def original_sources(archive, failed):
    need(file_sha(archive)==ARCHIVE_SHA256,'original market-genesis ZIP fingerprint differs')
    with zipfile.ZipFile(archive) as z:
        members=z.namelist()
        need(len(members)==len(set(members))==28 and z.testzip() is None,'unexpected original ZIP shape')
        files={}
        for n in members:
            need(n.startswith(PREFIX),'wrong archive root')
            rel=n[len(PREFIX):];valid_path(rel);info=z.getinfo(n)
            need(not info.is_dir() and (info.external_attr>>16)&0o170000 != 0o120000,'unsafe archive member')
            files[rel]=z.read(info)
        pins=manifest(files['SHA256SUMS'])
        need(set(pins)==set(files)-{'SHA256SUMS'} and len(pins)==27,'original source manifest shape differs')
        for n,h in pins.items(): need(sha(files[n])==h,'archive source differs: '+n)
    for n,b in files.items():
        need(file_sha(safe_file(failed,n))==sha(b),'failed candidate source differs: '+n)
    return files


def previous_artifacts(failed):
    pins=manifest(safe_file(failed,'evidence/artifacts.sha256').read_bytes())
    need(set(pins)==set(ARTIFACTS),'unexpected compiled artifact manifest')
    for n,h in pins.items(): need(file_sha(safe_file(failed,n))==h,'compiled artifact differs: '+n)
    for kind in ('genesis','transition'):
        a=f'{kind}/target/xark/ghost-market-bound-{kind}/circuit.xbc'
        b=f'host/target/xark/ghost-market-bound-{kind}/circuit.xbc'
        need(pins[a]==pins[b],'compiled circuit copies disagree')
    return pins


def once(s,a,b):
    need(s.count(a)==1,'source anchor mismatch: '+a[:90]);return s.replace(a,b,1)


def isolated_source(raw):
    """Preserve all original test expressions and witness constructions.
    Only schedule one compiled evaluation per process; parent checks coverage.
    """
    s=raw.decode('utf-8')
    s=once(s,'fn market_bound_relations(){\n    let rows=records();',
           'fn market_bound_relations(){\n    let selected=std::env::var("'+CASE_ENV+'").expect("isolated case required");\n    let mut evaluated=0usize;\n    let rows=records();')
    s=once(s,'            genesis_check!(r,&e).unwrap_or_else(|err|panic!("genesis {}: {err:?}",r.label));\n            genesis_count+=1;println!("GHOST MARKET GENESIS AND FIRST TRANSITION HEAD MATCHED tier={}",v[1]);',
           '''            if selected==format!("genesis:{}",v[1]){
                genesis_check!(r,&e).unwrap_or_else(|err|panic!("genesis {}: {err:?}",r.label));
                evaluated+=1;
                println!("GHOST MARKET ISOLATED GENESIS ACCEPTED tier={}",v[1]);io::stdout().flush().unwrap();
            }
            genesis_count+=1;''')
    s=once(s,'        check!(r,&e).unwrap_or_else(|err|panic!("market fixture {}: {err:?}",r.label));good+=1;\n        println!("GHOST MARKET TRANSITION ACCEPTED {good}/21 {}",r.label);io::stdout().flush().unwrap();',
           '''        if selected==format!("transition:{}",r.label){
            check!(r,&e).unwrap_or_else(|err|panic!("market fixture {}: {err:?}",r.label));
            evaluated+=1;
            println!("GHOST MARKET ISOLATED TRANSITION ACCEPTED {}",r.label);io::stdout().flush().unwrap();
        }
        good+=1;''')
    s=once(s,'    assert_eq!((links,good,genesis_count,ids.len()),(105,21,3,3));',
           '''    // Counts here enumerate the full unchanged host schedule. The outer
    // runner requires each actual circuit evaluation to pass in its own process.
    assert_eq!((links,good,genesis_count,ids.len()),(105,21,3,3));
    println!("'''+HISTORY_MARKER+'''");io::stdout().flush().unwrap();
    if selected=="links"{assert_eq!(evaluated,0);return;}
    if !selected.starts_with("negative:"){assert_eq!(evaluated,1,"unknown or duplicate isolated positive");return;}
    assert_eq!(evaluated,0);''')
    # The original negative match expression stays byte-for-byte unchanged.
    s=once(s,'macro_rules! refuse {($expr:expr,$label:expr)=>{{\n    match $expr',
           'macro_rules! refuse {($expr:expr,$label:expr)=>{{\n    if std::env::var("'+CASE_ENV+'").expect("isolated case required")==format!("negative:{}",$label){\n    match $expr')
    s=once(s,'    println!("GHOST MARKET RELATION REFUSAL {}",$label);io::stdout().flush().unwrap();\n}};}',
           '    println!("GHOST MARKET RELATION REFUSAL {}",$label);io::stdout().flush().unwrap();\n    }\n}};}')
    s=once(s,'    println!("GHOST MARKET GENESIS AND TRANSITION RELATIONS MATCHED genesis=3 transitions=21 links=105 refusals=19 scope=COMPILED_SYNTHETIC_PROOF_LAYER_ONLY release=BLOCKED");',
           '    println!("GHOST MARKET ISOLATED NEGATIVE PROCESS COMPLETE");')
    return s.encode('utf-8')


def check_log(case, text, rc):
    need(rc==0, f'{case}: process failed (exit/signal {rc}); no pass granted')
    need(len(re.findall(r'test result: ok\. 1 passed; 0 failed;',text))==1,case+': missing successful test summary')
    need(text.count(HISTORY_MARKER)==1,case+': missing host-history verification')
    markers=[]
    for line in text.splitlines():
        if line.startswith(('GHOST MARKET ISOLATED GENESIS ACCEPTED ','GHOST MARKET ISOLATED TRANSITION ACCEPTED ','GHOST MARKET RELATION REFUSAL ')):markers.append(line)
    if case=='links': expected=[]
    else:
        kind,label=case.split(':',1)
        expected=[{'genesis':'GHOST MARKET ISOLATED GENESIS ACCEPTED tier=', 'transition':'GHOST MARKET ISOLATED TRANSITION ACCEPTED ', 'negative':'GHOST MARKET RELATION REFUSAL '}[kind]+label]
    need(markers==expected,case+': actual evaluation markers differ from schedule')


def write(path, data):
    path.parent.mkdir(parents=True,exist_ok=True)
    with path.open('xb') as f: f.write(data)


def json_write(path, data):
    write(path,(json.dumps(data,sort_keys=True,indent=2)+'\n').encode())


def env_for(w):
    return dict(HOME=str(w/'home'),CARGO_HOME=str(w/'cargo'),RUSTUP_HOME=str(Path(os.environ.get('RUSTUP_HOME',str(Path.home()/'.rustup'))).resolve()),
        RUSTUP_TOOLCHAIN='1.98.1',PATH=os.environ['PATH'],LANG='C.UTF-8',LC_ALL='C',TERM='dumb',CARGO_NET_OFFLINE='true',CARGO_TARGET_DIR=str(w/'host/target'),RUST_MIN_STACK=str(16*1024*1024))


# Bound the runner, not the underlying relation or its acceptance criteria.
CASE_TIMEOUT_SECONDS = 120
HEARTBEAT_SECONDS = 15


def process_summary(pgid):
    """Best-effort resource diagnostics. No command arguments or memory contents."""
    try:
        result = subprocess.run(['ps','-eo','pid,ppid,pgid,stat,etime,time,pcpu,rss,comm'],
                                capture_output=True,text=True,timeout=2,check=True)
        rows = [line.strip() for line in result.stdout.splitlines()[1:]
                if len(line.split()) >= 9 and line.split()[2] == str(pgid)]
        return ' | '.join(rows) if rows else 'no group members visible'
    except (OSError,subprocess.SubprocessError):
        return 'process metrics unavailable'


def stop_group(p):
    # The child was started in its own session. Never signal unrelated jobs.
    try: os.killpg(p.pid,signal.SIGTERM)
    except ProcessLookupError: pass
    deadline=time.monotonic()+1.0
    while time.monotonic()<deadline:
        p.poll()
        try: os.killpg(p.pid,0)
        except ProcessLookupError: break
        time.sleep(0.05)
    try: os.killpg(p.pid,signal.SIGKILL)
    except ProcessLookupError: pass
    p.wait(timeout=5)


def run_bounded(cmd,cwd,env,out,timeout=CASE_TIMEOUT_SECONDS,heartbeat=HEARTBEAT_SECONDS):
    if timeout<=0 or heartbeat<=0: raise ValueError('invalid process limits')
    with out.open('xb') as f:
        p=subprocess.Popen(cmd,cwd=cwd,env=env,stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT,start_new_session=True)
        start=time.monotonic(); deadline=start+timeout; next_beat=start+heartbeat
        def note(msg):
            raw=('RUNNER '+msg+'\n').encode()
            with out.with_suffix(out.suffix+'.watchdog').open('ab') as diag: diag.write(raw)
            print('\n'+raw.decode(),end='',flush=True)
        try:
            fd=p.stdout.fileno(); eof=False
            while True:
                now=time.monotonic()
                if eof and p.poll() is not None: return p.returncode
                if now>=deadline:
                    note(f'TIMEOUT after {now-start:.1f}s; PID PPID PGID STAT ELAPSED CPU_TIME CPU_PCT RSS_KIB COMMAND: '+process_summary(p.pid))
                    raise TimeoutError('test process exceeded wall-clock limit; no pass granted; log: '+str(out))
                if now>=next_beat:
                    note(f'HEARTBEAT elapsed={now-start:.1f}s; PID PPID PGID STAT ELAPSED CPU_TIME CPU_PCT RSS_KIB COMMAND: '+process_summary(p.pid))
                    next_beat=time.monotonic()+heartbeat
                delay=max(0,min(deadline-time.monotonic(),next_beat-time.monotonic(),0.25))
                if eof: time.sleep(delay); continue
                if select.select([fd],[],[],delay)[0]:
                    data=os.read(fd,65536)
                    if not data: eof=True;continue
                    f.write(data);f.flush();print(data.decode(errors='replace'),end='',flush=True)
        finally:
            try: stop_group(p)
            finally: p.stdout.close()


def run_test(root, env, target, args, out):
    cmd=['cargo','test','--release','--locked','--offline',*target,'--',*args]
    return run_bounded(cmd,root/'host',env,out)


def run(w, failed, archive):
    need(w.is_dir() and (w/'cargo/registry').is_dir() and (w/'host/target').is_dir() and (w/'home').is_dir(),'existing offline workspace required')
    need(failed.name=='ghost-market-identity-genesis','unexpected candidate directory')
    files=original_sources(archive,failed);pins=previous_artifacts(failed)
    admission=safe_file(failed,'evidence/market-config.txt').read_text()
    need('test result: ok. 8 passed; 0 failed' in admission,'previous admission result missing')
    log=safe_file(failed,'evidence/relations.txt').read_text()
    need('SIGSEGV' in log and 'GHOST MARKET TRANSITION ACCEPTED 14/21 300-31-sell' in log and 'GHOST MARKET GENESIS AND FIRST TRANSITION HEAD MATCHED tier=400' in log,'expected failed run not found')
    need(not (failed/'evidence/status.json').exists(),'candidate unexpectedly already has status')
    baseline=safe_file(failed,'evidence/baseline.json').read_bytes()
    isolated=isolated_source(files[TEST]);need(isolated!=files[TEST],'no scheduling change')
    root=Path(tempfile.mkdtemp(prefix='market-genesis-isolated-guard.',dir=failed.parent.parent)).resolve()
    print('Isolated candidate:',root,flush=True)
    print('Original failed candidate remains unchanged.',flush=True)
    for n,b in files.items():write(root/n,b)
    for n in ARTIFACTS:
        dest=root/n;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(safe_file(failed,n),dest)
        need(file_sha(dest)==pins[n],'copied artifact digest mismatch')
    write(root/NEW_TEST,isolated)
    write(root/'evidence/baseline.json',baseline)
    write(root/'evidence/original-admission.txt',admission.encode())
    json_write(root/'evidence/prior-failure.json',{'original_archive_sha256':ARCHIVE_SHA256,'failed_runtime_sha256':sha(log.encode()),'original_admission_sha256':sha(admission.encode()),'compiled_artifacts':pins,'original_test_sha256':sha(files[TEST]),'isolated_test_sha256':sha(isolated),'previous_combined_run':'FAILED_SIGSEGV','release':'BLOCKED'})
    env=env_for(w)
    r=subprocess.run(['rustc','--version'],env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True)
    need(re.match(rb'^rustc 1\.98\.1(?:\s|$)',r.stdout) is not None,'Rust version differs')
    write(root/'evidence/rustc.txt',r.stdout)
    json_write(root/'evidence/test-execution.json',{'stack_bytes':int(env['RUST_MIN_STACK']),'execution':'FRESH_CARGO_TEST_PROCESS_PER_VECTOR','timeout_seconds':CASE_TIMEOUT_SECONDS,'heartbeat_seconds':HEARTBEAT_SECONDS})
    results=[]
    for i,case in enumerate(PLAN,1):
        print(f'[{i}/{len(PLAN)}] {case}',flush=True)
        out=root/'evidence'/f'{i:02d}-{case.replace(":","-")}.txt'
        child_env={**env,CASE_ENV:case}
        rc=run_test(root,child_env,['--test','market_bound_isolated'],['--exact','market_bound_relations','--nocapture','--test-threads=1'],out)
        text=out.read_text(errors='replace')
        if rc!=0:
            print('Isolated case failed:',case,'return code:',rc,'log:',out,flush=True)
        check_log(case,text,rc)
        results.append({'case':case,'log_sha256':file_sha(out),'exit_code':rc})
    need([r['case'] for r in results]==list(PLAN) and len(set(PLAN))==43,'incomplete isolated evaluation coverage')
    # All relation cases passed. Re-seal the cheap read-only admission checks
    # from this candidate, rather than relying solely on the failed run's log.
    admission_path=root/'evidence/market-config.txt'
    rc=run_test(root,env,['--lib'],['--nocapture','--test-threads=1'],admission_path)
    need(rc==0 and 'test result: ok. 8 passed; 0 failed' in admission_path.read_text(),'read-only admission checks failed')
    # Verify both original and copied source/artifacts again. No circuit is rebuilt.
    need(original_sources(archive,failed)==files and previous_artifacts(failed)==pins,'original inputs changed')
    for n,b in files.items():need(file_sha(root/n)==sha(b),'copied source changed: '+n)
    for n,h in pins.items():need(file_sha(root/n)==h,'copied circuit changed: '+n)
    need(file_sha(root/NEW_TEST)==sha(isolated),'isolated harness changed')
    json_write(root/'evidence/isolated-results.json',results)
    result={'result':'PASSED_LOCAL_MARKET_BOUND_GENESIS_AND_TRANSITION_RELATIONS','revision':'MARKET IDENTITY GENESIS RUNNER GUARD','scope':'COMPILED_SYNTHETIC_PROOF_LAYER_AND_READ_ONLY_ADMISSION_ONLY','genesis_relations':3,'transition_relations':21,'state_links':105,'relation_refusals':19,'admission_unit_tests':8,'admission_unit_tests_source':'REEXECUTED_READ_ONLY_HOST_CHECKS','fresh_relation_processes':43,'original_combined_run':'FAILED_SIGSEGV','isolated_vectors':'PASSED','segfault_root_cause':'NOT_ESTABLISHED','compiled_circuits':'UNCHANGED','profile':2,'public_fields_genesis_expected':31,'public_fields_transition_expected':53,'proof_generation':'NOT_PERFORMED','actual_onchain_initialization':'NOT_IMPLEMENTED','on_chain_permanent_lock':'NOT_ESTABLISHED','native_custody':'REVIEW_REQUIRED','production':'BLOCKED','release':'BLOCKED'}
    json_write(root/'evidence/status.json',result)
    names=['SHA256SUMS',NEW_TEST,*ARTIFACTS]+[p.relative_to(root).as_posix() for p in sorted((root/'evidence').iterdir()) if p.is_file()]
    write(root/'results.sha256',''.join(f'{file_sha(root/n)}  {n}\n' for n in names).encode())
    print(json.dumps(result,sort_keys=True),flush=True)
    print('GHOST MARKET-BOUND ISOLATED VALIDATION COMPLETE:',root,flush=True)
    print('No proving keys, native transactions or release approval. Never deploy.',flush=True)


def main():
    os.umask(0o077)
    resource.setrlimit(resource.RLIMIT_CORE,(0,0))
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('workspace',type=Path);p.add_argument('failed_candidate',type=Path);p.add_argument('original_zip',type=Path)
    a=p.parse_args()
    try: run(*(x.resolve(strict=True) for x in (a.workspace,a.failed_candidate,a.original_zip)))
    except KeyboardInterrupt:
        p.exit(130,'Interrupted; current test group stopped; no pass granted. Preserve candidate evidence.\n')
    except (ValueError,OSError,KeyError,subprocess.SubprocessError,zipfile.BadZipFile) as e:
        p.exit(1,'Runner guard stopped: '+str(e)+'; no pass granted. Preserve candidate evidence.\n')

if __name__=='__main__':main()
