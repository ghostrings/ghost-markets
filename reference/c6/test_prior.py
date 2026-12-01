#!/usr/bin/env python3
import importlib.util,json,shutil,tempfile,unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location('pkg',ROOT/'check_package.py');p=importlib.util.module_from_spec(spec);spec.loader.exec_module(p)
class Prior(unittest.TestCase):
    def test_c1_c5_record_shapes(self):
        # Exercise the result-manifest and source-artifact comparisons against stand-in evidence.
        # The actual C1 source/manifest check is performed separately by the runner.
        with tempfile.TemporaryDirectory() as t:
            r=Path(t).resolve();c=r/'c1';z=r/'c5';c.mkdir();z.mkdir()
            def write(d,n,v):
                f=d/n;f.parent.mkdir(parents=True,exist_ok=True);f.write_bytes(v if isinstance(v,bytes) else v.encode())
            def seal(d,n,names):write(d,n,''.join(f'{p.sha((d/x).read_bytes())}  {x}\n' for x in names))
            write(c,'SHA256SUMS',(ROOT/'reference/C1-SHA256SUMS.txt').read_bytes())
            for n in (p.ART,'host/target/xark/'+p.OLD_NAME+'/circuit.xbc'):write(c,n,b'synthetic artifact')
            seal(c,'evidence/artifacts.sha256',[p.ART,'host/target/xark/'+p.OLD_NAME+'/circuit.xbc'])
            write(c,'evidence/status.json',json.dumps(p.C1_STATUS));write(c,'evidence/runtime.txt','GHOST C1 COMPILED JOINT FIXTURES MATCHED positives=21 negatives=6 proof_inputs=3 fields=68')
            write(c,'evidence/proof-records.jsonl','\n'.join(json.dumps({'label':l,'public_fields':68}) for l in p.LABELS))
            write(c,'evidence/prior.json',json.dumps({'xark_version':'xark 0.3.1 (28ae048f25f6)','xark_sha256':'a'*64}))
            seal(c,'results.sha256',['SHA256SUMS','evidence/artifacts.sha256','evidence/status.json','evidence/runtime.txt','evidence/proof-records.jsonl','evidence/prior.json'])
            write(z,'evidence/status.json',json.dumps(p.C5_STATUS));write(z,'evidence/runtime.txt',p.C5_MARKER+'\nGHOST C5 FIX1 EXACT NATIVE SETTLEMENT AND NESTED EVENT MATCHED')
            write(z,'evidence/c5-prior.json','{}');write(z,'evidence/c5-prior-after.json','{}');write(z,'evidence/build-inputs.sha256',f"{p.PINS['c1_circuit_sha256']}  circuit/src/lib.rs\n{p.sha(b'synthetic artifact')}  {p.ART}\n{p.PINS['c5_adapter_source_sha256']}  adapter/program/src/lib.rs\n")
            names=['evidence/status.json','evidence/runtime.txt','evidence/c5-prior.json','evidence/c5-prior-after.json','evidence/build-inputs.sha256'];seal(z,'results.sha256',names)
            original=p.manifest;source=p.source_checks
            def fake_manifest(d,n):
                if d==c and n=='SHA256SUMS':return {},p.PINS['c1_manifest_sha256']
                return original(d,n)
            p.manifest=fake_manifest;p.source_checks=lambda _:None
            try:
                self.assertEqual(p.prior(c,z)['release'],'BLOCKED')
                write(z,'evidence/runtime.txt','no final pass');seal(z,'results.sha256',names)
                with self.assertRaises(ValueError):p.prior(c,z)
            finally:p.manifest=original;p.source_checks=source
if __name__=='__main__':unittest.main(verbosity=2)
