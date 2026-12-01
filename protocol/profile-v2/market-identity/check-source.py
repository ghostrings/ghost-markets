#!/usr/bin/env python3
"""Source and exact-arithmetic checks only. No compiler, proof, or network."""
import csv, hashlib, json, re, runpy, tomllib, unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parent
def read(n):return (ROOT/n).read_text()
def sha(b):return hashlib.sha256(b).hexdigest()
TRANS=read('transition/src/lib.rs')
GEN=read('genesis/src/lib.rs')
POLICY=read('host/src/market_config.rs')
HOST=read('host/tests/market_bound.rs')
META=json.loads(read('reference/provenance.json'))
def between(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
def abi(source,name):
    args=between(source,'pub fn '+name+'(',') {')
    entries=re.findall(r'(\w+): Public<(Field|\[Field;\s*(\d+)\])>',args)
    return [(key,int(n) if n else 1) for key,_,n in entries]
class Checks(unittest.TestCase):
    def test_economic_relation_preserved(self):
        old=read('reference/c6-economic-relation.rs.txt')
        new=between(TRANS,'fn check_economic_transition(','// Public identifiers must be authenticated outside the circuit.')
        expected=old.replace('require_eq(old_config[0], one);','require_eq(old_config[0], f(2));').replace('Public candidate profile and immutable fee tier; not market authentication.', 'Immutable relation profile and fee tier; not market authentication.')
        self.assertEqual(new,expected)
        self.assertEqual(sha(old.encode()),META['economic_relation_original_sha256'])
        self.assertEqual(sha(new.encode()),META['economic_relation_v2_sha256'])
    def test_shared_commitment_implementation(self):
        a=between(TRANS,'fn check_identity(','fn statement_commitment(')
        b=between(GEN,'fn check_identity(','/// Initial state must be Curve')
        self.assertEqual(a,b)
        self.assertIn('poseidon(&[f(470101),identity_hash(identity),config[0],config[1],f(10_000),role_hash])',a)
        self.assertIn('poseidon(&[f(470102),cfg,values,anchors[0],anchors[1],salt])',a)
    def test_exact_public_abi(self):
        self.assertEqual(abi(GEN,'market_genesis'),[('config',2),('market_identity',16),('roles',9),('base_anchor',1),('root',1),('count',1),('head',1)])
        self.assertEqual(abi(TRANS,'reserve_joint_transition'),[('old_config',2),('new_config',2),('flags',5),('anchors',4),('movement_hash',1),('movement_counts',2),('roots',2),('counts',2),('policy',12),('market_identity',16),('state_versions',2),('state_commitments',2),('transition_commitment',1)])
        self.assertEqual(sum(n for _,n in abi(GEN,'market_genesis')),31)
        self.assertEqual(sum(n for _,n in abi(TRANS,'reserve_joint_transition')),53)
    def test_bound_mint_and_genesis(self):
        self.assertNotIn('f(66)',TRANS)
        self.assertNotIn('market_domain',TRANS)
        for s in (TRANS,GEN):
            self.assertIn('let mint=[market_identity[6],market_identity[7]];',s)
            self.assertIn('require_eq(limbs[0],asset[0]); require_eq(limbs[1],asset[1]);',s)
        self.assertIn('backing(&reserve,mint,supply(),f(1),base_anchor,reserve_role);',GEN)
        self.assertIn('membership(base_anchor,f(1),root,count,position,path);',GEN)
        self.assertIn('[base_anchor,f(0)],salt',GEN)
    def test_operation_scope(self):
        self.assertIn('require_eq(b+s+g+c+p,one);',TRANS)
        self.assertIn('require_eq((flags[2]+flags[3]+flags[4])*(new[4]-old[4]),f(0));',TRANS)
        self.assertIn('require_eq((flags[2]+flags[3]+flags[4])*(new[5]-old[5]),f(0));',TRANS)
        self.assertIn('pub enum Operation{Buy,Sell,Graduate,CreatorClaim,PlatformClaim}',POLICY)
        self.assertNotIn('fn redeem',POLICY)
    def test_mint_admission_and_binding(self):
        for text in ['mint.data.len()!=82','mint.data[45]!=1','mint.data[..4]!=[0;4]','mint.data[46..50]!=[0;4]','!=SUPPLY_RAW','mint.data[44]!=DECIMALS','==PUBLIC_PRV_MINT','f[32..48]!=prefix[2..18]','old_head_le!=current_head_le']:
            self.assertIn(text,POLICY)
    def test_original_economic_profile(self):
        mod=runpy.run_path(str(ROOT/'reference/e3_economics.py'))
        p=mod['PROFILE']
        self.assertEqual((mod['SUPPLY'],mod['TOKEN_DECIMALS'],mod['START_FDV'],mod['TARGET_FDV']), (10**15,6,30_000_000_000,420_000_000_000))
        self.assertEqual((p.virtual_base_units,p.virtual_quote_lamports,p.invariant,p.graduation_net_lamports,p.graduation_base_units),(76923076900000,32307692307,34792899406792899408300000,88576623264,210896722074316))
        self.assertEqual(mod['TIERS'],(200,300,400))
        self.assertEqual(mod['graduation_reference']()['launch_liquidity_lock_bps_required'],10000)
    def test_all_three_retained_histories(self):
        with (ROOT/'reference/state-vectors.csv').open() as f: rows=[r for r in csv.DictReader(f) if r['expected']=='OK']
        self.assertEqual(len(rows),108)
        for tier in (200,300,400):
            hist=[r for r in rows if int(r['v1'])==tier]
            self.assertEqual(len(hist),36)
            self.assertEqual([int(r['v15']) for r in hist],list(range(36)))
            self.assertEqual({r['label'] for r in hist},{'buy','sell','graduate','creator_claim','platform_claim'})
            for a,b in zip(hist,hist[1:]):
                self.assertEqual([a[f'v{i}'] for i in range(23,34)],[b[f'v{i}'] for i in range(12,23)])
    def test_crate_pins(self):
        for d in ('genesis','transition','host'):
            t=tomllib.loads(read(d+'/Cargo.toml')); l=tomllib.loads(read(d+'/Cargo.lock'))
            self.assertTrue(any(x['name']==t['package']['name'] for x in l['package']))
            for name in ('spr-circuit','spr-interface'):
                v=t['dependencies'][name];self.assertEqual(v if isinstance(v,str) else v['version'],'=0.10.0')
            self.assertIn('channel = "1.98.1"',read(d+'/rust-toolchain.toml'))
        for d in ('genesis','transition'):
            self.assertEqual(tomllib.loads(read(d+'/Cargo.toml'))['dependencies']['xark'],'=0.3.1')
    def test_no_new_spending_or_proving_path(self):
        for s in (TRANS,GEN,POLICY,HOST):
            for bad in ('invoke_signed(', 'sendTransaction', 'RpcClient::', 'request_airdrop(', 'sign_transaction('):
                self.assertNotIn(bad,s)
        self.assertIn('UnverifiedGenesis',POLICY)
        self.assertIn('UnverifiedTransition',POLICY)
        self.assertEqual(GEN.count('#[circuit]'),1)
        self.assertEqual(TRANS.count('#[circuit]'),1)
if __name__=='__main__':unittest.main(verbosity=2)
