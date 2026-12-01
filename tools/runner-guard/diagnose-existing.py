#!/usr/bin/env python3
"""One previously scheduled synthetic test, with resource diagnostics. No suite pass."""
import argparse
import importlib.util
import json
import os
import resource
import tempfile
from pathlib import Path

spec=importlib.util.spec_from_file_location('runner',Path(__file__).with_name('resume-isolated.py'))
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)

def main():
    os.umask(0o077)
    resource.setrlimit(resource.RLIMIT_CORE,(0,0))
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('workspace',type=Path)
    p.add_argument('isolated_candidate',type=Path)
    p.add_argument('original_zip',type=Path)
    p.add_argument('--case',choices=m.PLAN,default='transition:200-05-sell')
    a=p.parse_args()
    try:
        w,c,z=(x.resolve(strict=True) for x in (a.workspace,a.isolated_candidate,a.original_zip))
        m.need(c.name.startswith(('market-genesis-isolated-fix1.','market-genesis-isolated-guard.')),'expected an existing isolated candidate')
        m.need(all((w/n).is_dir() for n in ('home','cargo/registry','host/target')),'expected existing offline workspace')
        sources=m.original_sources(z,c)
        harness=m.isolated_source(sources[m.TEST])
        m.need(m.safe_file(c,m.NEW_TEST).read_bytes()==harness,'isolated source mismatch')
        prior=json.loads(m.safe_file(c,'evidence/prior-failure.json').read_text())
        m.need(prior['original_archive_sha256']==m.ARCHIVE_SHA256,'original archive pin mismatch')
        pins=prior['compiled_artifacts']
        m.need(set(pins)==set(m.ARTIFACTS),'unexpected artifact set')
        for n,h in pins.items(): m.need(m.file_sha(m.safe_file(c,n))==h,'artifact mismatch: '+n)
        # Separate directory: never add diagnostic results to the old evidence manifest.
        out=Path(tempfile.mkdtemp(prefix='market-runner-diagnostic.',dir=c.parent))/'case.txt'
        print('Diagnostic only:',a.case,'\nLog:',out,flush=True)
        rc=m.run_test(c,{**m.env_for(w),m.CASE_ENV:a.case},['--test','market_bound_isolated'],['--exact','market_bound_relations','--nocapture','--test-threads=1'],out)
        m.check_log(a.case,out.read_text(errors='replace'),rc)
        print('Selected synthetic test completed; full suite status unchanged.',flush=True)
    except KeyboardInterrupt:
        p.exit(130,'Interrupted. No suite pass granted.\n')
    except (ValueError,OSError,KeyError) as e:
        p.exit(1,'Diagnostic stopped: '+str(e)+'\nNo suite pass granted.\n')
if __name__=='__main__':main()
