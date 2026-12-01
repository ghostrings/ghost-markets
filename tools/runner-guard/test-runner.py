#!/usr/bin/env python3
"""Authoring checks only; Rust/Xark execution is not simulated as real evidence."""
import contextlib
import importlib.util
import io
import json
import os
import tempfile
import sys
import time
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

ROOT=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location('isolate',ROOT/'resume-isolated.py')
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
# Exact scheduling anchors from the prior authored harness. This is a text
# fixture, not a Rust program or a copy of the user's compiled candidate.
SOURCE=b'''macro_rules! refuse {($expr:expr,$label:expr)=>{{
    match $expr{Ok(())=>panic!("invalid fixture accepted: {}",$label),Err(err)=>assert!(format!("{err:?}").contains("witness does not satisfy the circuit"),"unexpected error {}: {err:?}",$label)}
    println!("GHOST MARKET RELATION REFUSAL {}",$label);io::stdout().flush().unwrap();
}};}
#[test]
fn market_bound_relations(){
    let rows=records();let mut prev:Option<Envelope>=None;let mut links=0;let mut good=0;let mut genesis_count=0;let mut ids=HashSet::new();
    for r in &rows{
        let e=envelope(r);let v=&r.v;
        assert_ne!(e.states[0],e.states[1]);
        if v[15]==0{
            assert!(ids.insert(to_bytes(&host_identity(e.identity))));
            genesis_check!(r,&e).unwrap_or_else(|err|panic!("genesis {}: {err:?}",r.label));
            genesis_count+=1;println!("GHOST MARKET GENESIS AND FIRST TRANSITION HEAD MATCHED tier={}",v[1]);
        }else{
            let p=prev.as_ref().unwrap();
            assert_eq!(p.identity,e.identity);assert_eq!(p.versions[1],e.versions[0]);assert_eq!(p.states[1],e.states[0]);links+=1;
        }
        prev=Some(e.clone());
        if !SELECTED.contains(&v[15]){continue;}
        check!(r,&e).unwrap_or_else(|err|panic!("market fixture {}: {err:?}",r.label));good+=1;
        println!("GHOST MARKET TRANSITION ACCEPTED {good}/21 {}",r.label);io::stdout().flush().unwrap();
    }
    assert_eq!((links,good,genesis_count,ids.len()),(105,21,3,3));
    let first=rows.iter().find(|r|r.label=="200-00-buy").unwrap();
    let e=envelope(first);
    for i in 0..8{let mut b=e.clone();b.identity[2*i+1]+=f(1);refuse!(genesis_check!(first,&b),format!("genesis_identity_{i}"));}
    let mut bad=e.clone();bad.identity[4]+=f(1);refuse!(check!(first,&bad),"cross_market_old_head");
    println!("GHOST MARKET GENESIS AND TRANSITION RELATIONS MATCHED genesis=3 transitions=21 links=105 refusals=19 scope=COMPILED_SYNTHETIC_PROOF_LAYER_ONLY release=BLOCKED");
}
'''

def sample_log(case):
    kind,label=case.split(':',1)
    marker={'genesis':'GHOST MARKET ISOLATED GENESIS ACCEPTED tier=','transition':'GHOST MARKET ISOLATED TRANSITION ACCEPTED ','negative':'GHOST MARKET RELATION REFUSAL '}[kind]+label
    return f'{marker}\n{m.HISTORY_MARKER}\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured;\n'

class Tests(unittest.TestCase):
    def test_watchdog_clean_exit(self):
        with tempfile.TemporaryDirectory() as d:
            out=Path(d)/'child.txt'
            with contextlib.redirect_stdout(io.StringIO()):
                rc=m.run_bounded([sys.executable,'-c','print("hello")'],Path(d),os.environ.copy(),out,timeout=4,heartbeat=1)
            self.assertEqual(rc,0);self.assertEqual(out.read_text(),'hello\n')
    def test_watchdog_nonzero_exit(self):
        with tempfile.TemporaryDirectory() as d:
            out=Path(d)/'child.txt'
            with contextlib.redirect_stdout(io.StringIO()):
                rc=m.run_bounded([sys.executable,'-c','raise SystemExit(7)'],Path(d),os.environ.copy(),out,timeout=4,heartbeat=1)
            self.assertEqual(rc,7)
    def test_watchdog_timeout_with_child(self):
        with tempfile.TemporaryDirectory() as d:
            out=Path(d)/'child.txt'
            code='import subprocess,sys,time; p=subprocess.Popen([sys.executable,"-c","import time; time.sleep(60)"]); print(p.pid,flush=True); time.sleep(60)'
            start=time.monotonic()
            with contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaises(TimeoutError):m.run_bounded([sys.executable,'-c',code],Path(d),os.environ.copy(),out,timeout=0.7,heartbeat=0.2)
            self.assertLess(time.monotonic()-start,8)
            self.assertIn('TIMEOUT',out.with_suffix('.txt.watchdog').read_text())
            pid=int(out.read_text().strip())
            proc=Path(f'/proc/{pid}/stat')
            # A reparented zombie is dead; its reaping belongs to the system.
            if proc.exists(): self.assertEqual(proc.read_text().rsplit(')',1)[1].split()[0],'Z')

    def test_schedule(self):
        self.assertEqual(len(m.PLAN),43)
        self.assertEqual(len(set(m.PLAN)),43)
        self.assertEqual(m.PLAN[0],'transition:400-00-buy')
        self.assertEqual(sum(c.startswith('genesis:') for c in m.PLAN),3)
        self.assertEqual(sum(c.startswith('transition:') for c in m.PLAN),21)
        self.assertEqual(sum(c.startswith('negative:') for c in m.PLAN),19)
    def test_source_isolation(self):
        s=m.isolated_source(SOURCE)
        for anchor in (b'genesis_check!(r,&e).unwrap_or_else',b'check!(r,&e).unwrap_or_else',b'assert_eq!((links,good,genesis_count,ids.len()),(105,21,3,3));',b'assert_eq!(p.identity,e.identity);assert_eq!(p.versions[1],e.versions[0]);assert_eq!(p.states[1],e.states[0]);links+=1;',b'match $expr{Ok(())=>panic!',b'contains("witness does not satisfy the circuit")',b'bad.identity[4]+=f(1);refuse!(check!(first,&bad),"cross_market_old_head");'):
            self.assertEqual(s.count(anchor),SOURCE.count(anchor),anchor)
        self.assertIn(b'if selected==format!("transition:{}",r.label)',s)
        self.assertIn(b'==format!("negative:{}",$label)',s)
        self.assertNotIn(b'GHOST MARKET GENESIS AND TRANSITION RELATIONS MATCHED',s)
    def test_bad_anchor(self):
        with self.assertRaises(ValueError):m.isolated_source(SOURCE.replace(b'let rows=records();',b'let rows=other();'))
    def test_log_complete(self):
        for case in m.PLAN:m.check_log(case,sample_log(case),0)
    def test_crashes_never_pass(self):
        for rc in (101,-11,139,1):
            with self.assertRaises(ValueError):m.check_log(m.PLAN[0],sample_log(m.PLAN[0]),rc)
    def test_missing_and_duplicate_marker(self):
        case=m.PLAN[0];text=sample_log(case)
        for bad in (text.replace('400-00-buy','400-05-sell'),text.replace(m.HISTORY_MARKER,''),text.replace('test result: ok.','test result: FAILED.'),text+text.splitlines()[0]+'\n'):
            with self.assertRaises(ValueError):m.check_log(case,bad,0)
    def test_negative_not_positive(self):
        with self.assertRaises(ValueError):m.check_log('negative:cross_market_old_head',sample_log(m.PLAN[0]),0)
    def test_manifest_path_rejection(self):
        for n in ('../outside','/etc/passwd','host/../../x','x\\y',''):
            with self.assertRaises(ValueError):m.valid_path(n)
        with self.assertRaises(ValueError):m.manifest((('a'*64+'  x\n')*2).encode())
    def mock_setup(self,td):
        r=Path(td);w=r/'workspace';(w/'cargo/registry').mkdir(parents=True);(w/'home').mkdir();(w/'host/target').mkdir(parents=True)
        failed=r/'failed-run/ghost-market-identity-genesis';failed.mkdir(parents=True)
        files={m.TEST:SOURCE,'transition/src/lib.rs':b'unchanged transition','genesis/src/lib.rs':b'unchanged genesis'}
        files.update({f'extra-{i}.txt':str(i).encode() for i in range(24)})
        self.assertEqual(len(files),27)
        files['SHA256SUMS']=''.join(f'{m.sha(b)}  ./{n}\n' for n,b in sorted(files.items())).encode()
        archive=r/'test.zip'
        with zipfile.ZipFile(archive,'w') as z:
            for n,b in files.items():z.writestr(m.PREFIX+n,b)
        for n,b in files.items():m.write(failed/n,b)
        art={n:('fake '+('genesis' if 'genesis' in n else 'transition')).encode() for n in m.ARTIFACTS}
        for n,b in art.items():m.write(failed/n,b)
        m.write(failed/'evidence/artifacts.sha256',''.join(f'{m.sha(b)}  {n}\n' for n,b in art.items()).encode())
        m.write(failed/'evidence/market-config.txt',b'test result: ok. 8 passed; 0 failed;\n')
        m.write(failed/'evidence/relations.txt',b'GHOST MARKET TRANSITION ACCEPTED 14/21 300-31-sell\nGHOST MARKET GENESIS AND FIRST TRANSITION HEAD MATCHED tier=400\nSIGSEGV\n')
        m.write(failed/'evidence/baseline.json',b'{"mock":true}\n')
        return w,failed,archive,files
    def test_mock_orchestration_and_evidence(self):
        with tempfile.TemporaryDirectory() as d:
            w,failed,archive,files=self.mock_setup(d);calls=[]
            def test(root,env,target,args,out):
                case=env.get(m.CASE_ENV)
                calls.append(case)
                m.write(out,(sample_log(case) if case else 'test result: ok. 8 passed; 0 failed;\n').encode());return 0
            with patch.object(m,'ARCHIVE_SHA256',m.file_sha(archive)),patch.object(m,'run_test',test),patch.object(m.subprocess,'run',return_value=type('P',(),{'stdout':b'rustc 1.98.1 (mock)\n'})()),contextlib.redirect_stdout(io.StringIO()):m.run(w,failed,archive)
            self.assertEqual(calls,[*m.PLAN,None])
            out,=Path(d).glob('market-genesis-isolated-guard.*')
            status=json.loads((out/'evidence/status.json').read_text());self.assertEqual(status['fresh_relation_processes'],43);self.assertEqual(status['release'],'BLOCKED')
            for n,b in files.items():self.assertEqual((failed/n).read_bytes(),b);self.assertEqual((out/n).read_bytes(),b)
            for n,h in m.manifest((out/'results.sha256').read_bytes()).items():self.assertEqual(m.file_sha(out/n),h)
    def test_mock_first_crash_stops(self):
        with tempfile.TemporaryDirectory() as d:
            w,failed,archive,_=self.mock_setup(d);calls=[]
            def fail(root,env,target,args,out):
                calls.append(env.get(m.CASE_ENV));m.write(out,b'SIGSEGV\n');return 101
            with patch.object(m,'ARCHIVE_SHA256',m.file_sha(archive)),patch.object(m,'run_test',fail),patch.object(m.subprocess,'run',return_value=type('P',(),{'stdout':b'rustc 1.98.1 (mock)\n'})()),contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaises(ValueError):m.run(w,failed,archive)
            self.assertEqual(calls,[m.PLAN[0]])
            out,=Path(d).glob('market-genesis-isolated-guard.*');self.assertFalse((out/'evidence/status.json').exists())
            self.assertFalse((out/'results.sha256').exists())
    def test_wrong_archive_and_changed_source(self):
        with tempfile.TemporaryDirectory() as d:
            _,failed,archive,_=self.mock_setup(d)
            with self.assertRaises(ValueError):m.original_sources(archive,failed)
            with patch.object(m,'ARCHIVE_SHA256',m.file_sha(archive)):
                self.assertEqual(len(m.original_sources(archive,failed)),28)
                (failed/m.TEST).write_bytes(b'changed')
                with self.assertRaises(ValueError):m.original_sources(archive,failed)
    def test_artifact_tamper(self):
        with tempfile.TemporaryDirectory() as d:
            _,failed,_,_=self.mock_setup(d);self.assertEqual(len(m.previous_artifacts(failed)),4)
            (failed/m.ARTIFACTS[0]).write_bytes(b'tampered')
            with self.assertRaises(ValueError):m.previous_artifacts(failed)

if __name__=='__main__':unittest.main(verbosity=2)
