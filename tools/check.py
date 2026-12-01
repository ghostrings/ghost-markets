#!/usr/bin/env python3
"""Run original source/reference checks only, without using native runtime."""
import importlib.util, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
if sys.version_info < (3,11):
    sys.exit('Python 3.11+ required')
spec = importlib.util.spec_from_file_location('integrity',ROOT/'tools/verify.py')
mod = importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
n,p = mod.verify()
print(f'INTEGRITY PASSED: {n} snapshot files; {p} original source identities.',flush=True)
CASES=[
 ('protocol/profile-v2/market-identity',[('check-source.py',[],10)]),
 ('tools/runner-guard',[('test-runner.py',[],15)]),
 ('reference/c6',[('check_package.py',['--selftest'],9),('test_prior.py',[],1)]),
 ('reference/c14',[('test_prepare.py',[],13)]),
]
env={'PATH':os.environ.get('PATH','/usr/bin:/bin'),'LANG':'C.UTF-8','LC_ALL':'C.UTF-8','PYTHONDONTWRITEBYTECODE':'1'}
passed=0
with tempfile.TemporaryDirectory(prefix='ghost-public-checks-') as scratch:
    scratch=Path(scratch);env['HOME']=str(scratch)
    for rel,tests in CASES:
        dest=scratch/rel
        shutil.copytree(ROOT/rel,dest,ignore=shutil.ignore_patterns('__pycache__','target'))
        for script,args,count in tests:
            print(f'\n=== {rel}/{script} ===',flush=True)
            result=subprocess.run([sys.executable,'-B',script,*args],cwd=dest,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=60)
            print(result.stdout,end='',flush=True)
            if result.returncode or not re.search(rf'^Ran {count} tests? in ',result.stdout,re.M) or not re.search(r'^OK$',result.stdout,re.M):
                sys.exit('Source check failed; no complete result granted')
            passed+=count
print(f'\nSOURCE CHECKS PASSED: {passed}/48 Python tests only. No Rust/SBF/proof/runtime/audit pass granted.')
