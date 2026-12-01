#!/usr/bin/env python3
"""Offline synthetic fixture and recorded-baseline checks. Never read wallet or runtime scratch."""
import hashlib, json, re, sys, tempfile, unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parent
NAME='ghost-v46-committed-state-test'
OLD_NAME='ghost-v46-native-sdk-bridge-test'
LABELS=['200-00-buy','300-26-buy','400-31-sell']
MOD=21888242871839275222246405745257275088548364400416034343698204186575808495617
PUBLIC=[('old_config',2),('new_config',2),('flags',5),('anchors',4),('movement_hash',1),('movement_counts',2),('roots',2),('counts',2),('policy',12),('market_domain',1),('state_versions',2),('state_commitments',2),('transition_commitment',1)]
PRIVATE=set('request old new receipt state_salts transition_salt q_nonzero version_nonzero quote_present reserves actors change_present private_blinding positions paths'.split())
DEPS=['circuit/Cargo.lock','circuit/Cargo.toml','circuit/rust-toolchain.toml','host/Cargo.lock','host/Cargo.toml','host/tests/support/tree.rs','reference/state-vectors.csv','reference/ECONOMIC-BASELINE.md']
PINS=json.loads((ROOT/'reference/pins.json').read_text())
C1_STATUS={"revision":"V46 C1","scope":"UNSIGNED_SDK_FIXTURES_AND_JOINT_APPLICATION_PROOFS_ONLY","result":"PASSED_LOCAL_UNSIGNED_SDK_JOINT_BRIDGE","fixture_transitions":108,"sdk_finalized_statements":105,"compiled_positive":21,"compiled_refusals":6,"application_test_proofs":3,"public_fields":68,"native_proofs":"NOT_GENERATED","native_ledger":"FIXTURE_ONLY","native_spend_authority":"NOT_IMPLEMENTED","custody_policy":"REVIEW_REQUIRED","dynamic_authorization":"OPEN","integrated_lifecycle":"OPEN","production":"BLOCKED","release":"BLOCKED"}
C5_STATUS={"revision":"V46 C5 FIX1","scope":"SIGNED_FINALIZED_FIXED_PDA_FIRST_BUY_FUNDED_GENESIS_ONLY","result":"PASSED_LOCAL_SIGNED_FIXED_PDA_ATOMIC_PAIR","signed_transactions":7,"applied":1,"refusals_unchanged_except_fees":6,"forced_post_cpi_rollback":1,"native_nullifiers":2,"outer_reserve_signer":False,"funded_accounts":"PRELOADED_MOLLUSK_REFERENCE","native_custody":"REVIEW_REQUIRED","dynamic_authorization":"OPEN","integrated_lifecycle":"OPEN","economic_fields":"PUBLIC","production":"BLOCKED","release":"BLOCKED"}
ART=f'circuit/target/xark/{OLD_NAME}/circuit.xbc'
C5_MARKER='GHOST C5 FINALIZED FIXED PDA ATOMIC PAIR MATCHED transactions=7 applied=1 refused_unchanged=6 forced_post_cpi_rollback=1 native_nullifiers=2 outer_reserve_signer=false scope=LOCAL_SYNTHETIC_ONLY release=BLOCKED'

def need(ok,msg):
    if not ok:raise ValueError(msg)
def sha(b):return hashlib.sha256(b).hexdigest()
def obj(b):
    def pairs(v):
        d={}
        for k,x in v:
            need(k not in d,'duplicate JSON key');d[k]=x
        return d
    return json.loads(b,object_pairs_hook=pairs)
def read(root,n):
    need(all(x not in ('','.','..') for x in n.split('/')),'unsafe path')
    p=root/n
    for q in (p,*p.parents):
        if q==root:break
        need(not q.is_symlink(),'symlink refused: '+n)
    need(p.is_file() and p.resolve().is_relative_to(root),'missing or unsafe: '+n)
    return p.read_bytes()
def parse(data):
    out={}
    for line in data.decode().splitlines():
        m=re.fullmatch(r'([0-9a-f]{64})  (.+)',line);need(m is not None,'invalid manifest')
        h,n=m.groups();n=n.removeprefix('./');need(all(x not in ('','.','..') for x in n.split('/')),'unsafe manifest path');need(n not in out,'duplicate manifest path');out[n]=h
    need(bool(out),'empty manifest');return out
def manifest(root,n):
    data=read(root,n);r=parse(data)
    for name,d in r.items():need(sha(read(root,name))==d,'checksum mismatch: '+name)
    return r,sha(data)
def integer(x):
    need(type(x) is int or (type(x) is str and re.fullmatch(r'0|[1-9][0-9]*',x) is not None),'noncanonical integer')
    n=int(x);need(0<=n<MOD,'field out of range');return n
def statement(x):
    need(set(x)=={n for n,_ in PUBLIC}|PRIVATE,'unexpected input shape')
    v=[]
    for n,w in PUBLIC:
        q=[x[n]] if w==1 else x[n];need(type(q) is list and len(q)==w,'wrong public array: '+n);v.extend(map(integer,q))
    need(len(v)==38,'wrong public field count');return v

def source_checks(c1):
    old=read(c1,'circuit/src/lib.rs').decode();new=read(ROOT,'circuit/src/lib.rs').decode()
    need(sha(old.encode())==PINS['c1_circuit_sha256'],'C1 circuit source pin')
    need(old.encode()==read(ROOT,'reference/C1-lib.rs.txt'),'C1 reference source differs')
    # All original constraint functions and the old main relation body are retained.
    def core(t):
        s=t[t.index('use xark::'):t.index('/// Joint unsigned SDK')]
        s=s.replace('The economic state openings are private in the C6 entry.','All supplied state is PUBLIC.').replace('Economic arithmetic helper. Both auxiliary bits are derived from the supplied state.','Public arithmetic only. Both auxiliary bits are derived from public state.')
        for field,w in [('request',3),('old',11),('new',11),('receipt',11)]:
            s=re.sub(rf'\b{field}: Private<\[Field;\s*{w}\]>',lambda m:m.group(0).replace('Private<','Public<'),s)
        return s
    need(core(old)==core(new),'original arithmetic/backing/membership helpers changed')
    marker='    // Fixture policy: reserve, trader, creator, platform;'
    need(old[old.index(marker):]==new[new.index(marker):],'original joint relation body changed')
    h=new[new.index('pub fn reserve_joint_transition('):new.index('\n) {',new.index('pub fn reserve_joint_transition('))]
    found=[(n,int(w or '1')) for n,w in re.findall(r'\b(\w+):\s*Public<(?:Field|\[Field;\s*(\d+)\])>',h)]
    need(found==PUBLIC and sum(w for _,w in found)==38,'public circuit ABI differs')
    for n,w in [('request',3),('old',11),('new',11),('receipt',11),('state_salts',2)]:
        need(re.search(rf'\b{n}:\s*Private<\[Field;\s*{w}\]>',h) is not None,'private annotation missing: '+n)
    need('transition_salt: Private<Field>' in h,'transition salt must be private')
    old_host=read(c1,'host/tests/sdk_bridge.rs').decode();new_host=read(ROOT,'host/tests/committed_state.rs').decode()
    need(sha(old_host.encode())==PINS['c1_host_sha256'],'C1 host source pin')
    need(old_host.encode()==read(ROOT,'reference/C1-sdk_bridge.rs.txt'),'C1 host reference differs')
    need(old_host[:old_host.index('macro_rules! check')].replace(OLD_NAME.replace('-','_'),NAME.replace('-','_'))==new_host[:new_host.index('// Independent SDK host Poseidon implementation.')],'SDK fixture builder changed')
    for n in DEPS:
        want=read(c1,n).replace(OLD_NAME.encode(),NAME.encode()) if n.endswith(('.toml','.lock')) else read(c1,n)
        need(want==read(ROOT,n),'dependency or vector pin differs: '+n)

def prior(c1,c5):
    need(read(c1,'SHA256SUMS')==read(ROOT,'reference/C1-SHA256SUMS.txt'),'C1 manifest differs')
    _,p=manifest(c1,'SHA256SUMS');need(p==PINS['c1_manifest_sha256'],'C1 manifest pin')
    c1m,c1digest=manifest(c1,'results.sha256');need({'SHA256SUMS','evidence/status.json','evidence/runtime.txt','evidence/proof-records.jsonl','evidence/artifacts.sha256','evidence/prior.json'}<=set(c1m),'C1 evidence incomplete')
    need(obj(read(c1,'evidence/status.json'))==C1_STATUS,'C1 status differs')
    a,_=manifest(c1,'evidence/artifacts.sha256');need(set(a)=={ART,'host/target/xark/'+OLD_NAME+'/circuit.xbc'},'C1 artifacts differ')
    need(len(set(a.values()))==1,'C1 host/circuit artifact mismatch')
    need('GHOST C1 COMPILED JOINT FIXTURES MATCHED positives=21 negatives=6 proof_inputs=3 fields=68' in read(c1,'evidence/runtime.txt').decode(),'C1 runtime marker absent')
    rows=[obj(l) for l in read(c1,'evidence/proof-records.jsonl').decode().splitlines()];need([x['label'] for x in rows]==LABELS and all(x['public_fields']==68 for x in rows),'C1 proof records differ')
    c5m,c5digest=manifest(c5,'results.sha256');need({'evidence/status.json','evidence/runtime.txt','evidence/build-inputs.sha256','evidence/c5-prior.json','evidence/c5-prior-after.json'}<=set(c5m),'C5 evidence incomplete')
    need(obj(read(c5,'evidence/status.json'))==C5_STATUS,'C5 status differs')
    need(read(c5,'evidence/c5-prior.json')==read(c5,'evidence/c5-prior-after.json'),'C5 predecessor records differ')
    rt=read(c5,'evidence/runtime.txt').decode();need(C5_MARKER in rt and 'GHOST C5 FIX1 EXACT NATIVE SETTLEMENT AND NESTED EVENT MATCHED' in rt,'C5 runtime evidence incomplete')
    bi=parse(read(c5,'evidence/build-inputs.sha256'));need(bi.get('circuit/src/lib.rs')==PINS['c1_circuit_sha256'] and bi.get(ART)==a[ART],'C5 C1 source/artifact differs');need(bi.get('adapter/program/src/lib.rs')==PINS['c5_adapter_source_sha256'],'C5 adapter source differs')
    source_checks(c1)
    prev=obj(read(c1,'evidence/prior.json'));need(prev['xark_version']=='xark 0.3.1 (28ae048f25f6)' and re.fullmatch(r'[0-9a-f]{64}',prev['xark_sha256']) is not None,'C1 tool pin differs')
    return {'c1_results_sha256':c1digest,'c5_results_sha256':c5digest,'c1_circuit_sha256':a[ART],'xark_sha256':prev['xark_sha256'],'release':'BLOCKED'}

def inputs(d):
    need(read(d,'labels.txt').decode().splitlines()==LABELS,'unexpected proof selection')
    need({p.name for p in d.iterdir()}=={'labels.txt'}|{label+s for label in LABELS for s in ('.json','.public.le')},'unexpected fixture files')
    vector_rows={}
    import csv
    for row in csv.reader((ROOT/'reference/state-vectors.csv').open()):
        if len(row)==50 and row[2]=='OK':
            v=list(map(int,row[3:]));label=f'{v[1]}-{v[15]:02}-{row[1]}'
            if label in LABELS:vector_rows[label]=v
    for label in LABELS:
        o=obj(read(d,label+'.json'));v=statement(o);r=vector_rows[label]
        for k,w in [('request',r[4:7]),('old',r[12:23]),('new',r[23:34]),('receipt',r[34:45])]:need(list(map(integer,o[k]))==w,'synthetic private vector differs: '+k)
        need(v[:4]==r[:4] and v[4:9]==r[7:12],'public configuration differs')
        need(v[32]==6000+r[1] and v[33:35]==[r[15],r[26]],'market/version fixture differs')
        need(all(v[i]!=0 for i in (35,36,37)) and v[35]!=v[36],'state commitment shape differs')
        need(read(d,label+'.public.le')==b''.join(x.to_bytes(32,'little') for x in v),'public field bytes differ')
    print('GHOST C6 EXACT 38-FIELD PUBLIC STATEMENTS MATCHED count=3')

def export(d,ins,label):
    need(label in LABELS,'unexpected fixture label');expected=read(ins,label+'.public.le');need(len(expected)==38*32,'public width differs')
    need(read(d,'public_inputs.solana.bin')==expected,'export public ABI differs')
    blob=read(d,'instruction_data.bin');need(len(blob)==256+len(expected) and blob[256:]==expected,'export instruction statement differs')
    lib=read(d,'src/lib.rs').decode();need('pub const NUM_PUBLIC_INPUTS: usize = 38;' in lib and 'pub const SETUP: &str = "seeded";' in lib,'export ABI or setup differs')
    return {'label':label,'public_fields':38,'statement_sha256':sha(expected),'proof_sha256':sha(blob[:256]),'test_vk_sha256':sha(read(d,'verifying_key.solana.bin'))}

class Checks(unittest.TestCase):
    def sample(self):
        o={n:0 if w==1 else [0]*w for n,w in PUBLIC};o.update({n:0 for n in PRIVATE});return o
    def test_abi(self):self.assertEqual(len(statement(self.sample())),38)
    def test_abi_private(self):
        o=self.sample();v=statement(o);o['request']=[1,2,3];o['old']=[7]*11;o['receipt']=[8]*11;self.assertEqual(v,statement(o))
    def test_abi_width(self):
        o=self.sample();o['policy']=[0]*11
        with self.assertRaises(ValueError):statement(o)
    def test_abi_extra(self):
        o=self.sample();o['unknown']=0
        with self.assertRaises(ValueError):statement(o)
    def test_field(self):
        self.assertEqual(integer('19'),19)
        for x in (True,'01',-1,MOD,None):
            with self.assertRaises(ValueError):integer(x)
    def test_duplicate_json(self):
        with self.assertRaises(ValueError):obj('{"a":1,"a":2}')
    def test_manifest(self):
        with tempfile.TemporaryDirectory() as t:
            p=Path(t);(p/'x').write_bytes(b'a');(p/'m').write_text(sha(b'a')+'  ./x\n');self.assertEqual(manifest(p,'m')[0],{'x':sha(b'a')});(p/'x').write_bytes(b'b')
            with self.assertRaises(ValueError):manifest(p,'m')
    def test_manifest_paths(self):
        for n in ('../x','./../x','x//y','/x'):
            with self.assertRaises(ValueError):parse((sha(b'a')+'  '+n+'\n').encode())
        with self.assertRaises(ValueError):parse((sha(b'a')+'  x\n'+sha(b'a')+'  ./x\n').encode())
    def test_export(self):
        with tempfile.TemporaryDirectory() as t:
            p=Path(t);(p/'src').mkdir();(p/'src/lib.rs').write_text('pub const NUM_PUBLIC_INPUTS: usize = 38;\npub const SETUP: &str = "seeded";');b=bytes(38*32);(p/(LABELS[0]+'.public.le')).write_bytes(b);(p/'public_inputs.solana.bin').write_bytes(b);(p/'instruction_data.bin').write_bytes(bytes(256)+b);(p/'verifying_key.solana.bin').write_bytes(b'fixture');self.assertEqual(export(p,p,LABELS[0])['public_fields'],38);(p/'public_inputs.solana.bin').write_bytes(b'bad')
            with self.assertRaises(ValueError):export(p,p,LABELS[0])

if __name__=='__main__':
    mode=sys.argv[1]
    if mode=='--selftest':unittest.main(argv=[sys.argv[0]],verbosity=2)
    elif mode=='prior':print(json.dumps(prior(*(Path(x).resolve(strict=True) for x in sys.argv[2:])),sort_keys=True))
    elif mode=='sources':source_checks(Path(sys.argv[2]).resolve(strict=True));print('GHOST C6 ORIGINAL C1 CONSTRAINTS AND SDK BUILDER PRESERVED')
    elif mode=='inputs':inputs(Path(sys.argv[2]).resolve(strict=True))
    elif mode=='export':print(json.dumps(export(Path(sys.argv[2]).resolve(strict=True),Path(sys.argv[3]).resolve(strict=True),sys.argv[4]),sort_keys=True))
    else:raise SystemExit('unknown command')
