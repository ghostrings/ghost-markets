#!/usr/bin/env python3
import copy,csv,io,json,sys,tempfile,unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT))
import oracle,prepare as p,state_format as sf,manifest as m

# Mocked public fields only: non-cryptographic parser/evidence test.
# These values are not SDK openings or proofs and are never sent to Xark.
def mock_inputs(root):
    rows,_=oracle.fixture();old_base=111;old_quote=0;old_root=300;count=2;head=700
    for i,(label,row) in enumerate(zip(p.LABELS,rows)):
        v=row[3:];op=row[1];moving=op!='graduate';trade=op in ('buy','sell');qi=sum(v[17:20]);qo=sum(v[28:31]);r=v[34:45]
        if i==4:count+=1;old_root+=1000
        ni=(int(trade)*2+int(qi>0)) if moving else 0
        no=(int(trade)+int(qo>0)+int(r[1]+r[3]>0)+int(r[4]+r[5]>0)) if moving else 0
        base=old_base+1 if trade else old_base;quote=(old_quote+1 if moving else old_quote) if qo>0 else 0
        root2=old_root+1 if moving else old_root
        public=v[:4]+v[7:12]+[old_base,old_quote,base,quote]+[500+i if moving else 0,ni,no,old_root,root2,count,count+no]+list(range(1001,1013))+[6200,i,i+1,head,head+1,900+i]
        assert len(public)==38
        o={};pos=0
        for name,w in sf.PUBLIC:o[name]=public[pos] if w==1 else public[pos:pos+w];pos+=w
        o.update({n:0 for n in p.PRIVATE});o.update(request=v[4:7],old=v[12:23],new=v[23:34],receipt=v[34:45])
        (root/(label+'.json')).write_text(json.dumps(o));(root/(label+'.public.le')).write_bytes(sf.encode(public))
        old_base,old_quote,old_root,count,head=base,quote,root2,count+no,head+1
    (root/'labels.txt').write_text('\n'.join(p.LABELS)+'\n')

def modify(root,i,key,value):
    label=p.LABELS[i];file=root/(label+'.json');o=json.loads(file.read_text());o[key]=value;file.write_text(json.dumps(o));(root/(label+'.public.le')).write_bytes(sf.flatten(o,sf.PUBLIC))

class Tests(unittest.TestCase):
    def test_exact_vectors(self):
        rows,_=oracle.fixture();stream=io.StringIO();w=csv.writer(stream,lineterminator='\n');w.writerow(['case','label','expected']+[f'v{i}' for i in range(47)]);w.writerows(rows)
        self.assertEqual(stream.getvalue(),(ROOT/'funded-vectors.csv').read_text())
    def test_finite_funding(self):
        rows,r=oracle.fixture();self.assertEqual(r['base_funding_raw'],10**15);self.assertEqual(r['quote_funding_lamports'],107349019762);self.assertEqual(r['new_fundings'],3);self.assertTrue(all(x[8]<2**64-1 for x in rows))
    def test_prior_output_reuse(self):
        _,r=oracle.fixture();self.assertEqual([x['source'] for x in r['steps'] if ':' in x['source']],['0:proceeds','4:proceeds','6:proceeds'])
    def test_lifecycle_phases(self):
        _,r=oracle.fixture();self.assertEqual([x['phase'] for x in r['steps']],['Curve']*4+['Ready']+['Pool']*5)
        self.assertEqual(r['steps'][4]['quote'],88576623264);self.assertEqual(r['steps'][4]['base'],210896722074316)
    def test_final_accounting(self):
        _,r=oracle.fixture();s=r['final_state'];self.assertEqual((s['creator_due'],s['platform_due']),(0,0));self.assertEqual((s['creator_paid'],s['platform_paid']),(1574212329,3673162101));self.assertEqual((s['base'],s['quote']),(217699502772014,85808737554))
    def test_early_graduate_and_overclaim(self):
        with self.assertRaises(ValueError):oracle.step(oracle.State(),'graduate',0)
        with self.assertRaises(ValueError):oracle.step(oracle.State(),'creator_claim',1)
    def test_manifest_paths(self):
        h='a'*64
        self.assertEqual(m.parse(f'{h}  ./x\n'.encode()),{'x':h})
        for t in (f'{h}  ../x\n',f'{h}  x\n{h}  ./x\n'):
            with self.assertRaises(ValueError):m.parse(t.encode())
    def test_mock_statements(self):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td);mock_inputs(root);self.assertEqual(len(p.validate_statements(root)),10)
    def test_bad_economic_statement(self):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td);mock_inputs(root);modify(root,2,'request',[2,1,0])
            with self.assertRaises(ValueError):p.validate_statements(root)
    def test_broken_state_link(self):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td);mock_inputs(root);modify(root,3,'state_commitments',[123456,123457])
            with self.assertRaises(ValueError):p.validate_statements(root)
    def test_unexpected_tree_advance(self):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td);mock_inputs(root);modify(root,3,'roots',[123456,123457])
            with self.assertRaises(ValueError):p.validate_statements(root)
    def test_funding_marker_at_graduation(self):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td);mock_inputs(root);modify(root,5,'movement_hash',12)
            with self.assertRaises(ValueError):p.validate_statements(root)
    def test_authorization_absent(self):
        full=(ROOT/'funded_lifecycle.rs').read_text()
        for n in ('ProverClient','prove_transact(','invoke_signed(','sendTransaction','std::net::'):
            self.assertNotIn(n,full)
        self.assertIn('fn finite_funded_lifecycle()',full)

if __name__=='__main__':unittest.main(verbosity=2)
