#!/usr/bin/env python3
"""C14 finite synthetic SDK fixture and application-proof test preparation.
No native prover, wallet access, signature creation, live RPC, or deployment.
"""
import csv, json, hashlib, re, shutil, sys, zipfile
from pathlib import Path
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT))
import manifest as m
import state_format as sf
import oracle
need=m.need; sha=m.sha; read=m.read; obj=m.obj; write=m.write
NAME='ghost-v46-committed-state-test'
ART=f'circuit/target/xark/{NAME}/circuit.xbc'
HOST_ART=f'host/target/xark/{NAME}/circuit.xbc'
E5_ZIP='50828381f79d64f4fde45e5c8942f080c98cff052e759eb489274dd1c00c5cd7'
C6_SOURCE='80029017aa1160121813f8ace2ad58aacc5c89c9f96ed7a631eec084cecdc821'
LABELS=[f'200-{i:02}-{op}' for i,op in enumerate(oracle.OPS)]
C13_EXPECT={'revision':'V46 C13','scope':'TWO_FIXED_SYNTHETIC_LINKED_PDA_TRANSITIONS_SIGNED_LOCAL_ONLY','result':'PASSED_LOCAL_SIGNED_LINKED_ATOMIC_SETTLEMENT','signed_transactions':9,'applied':2,'refusals_unchanged_except_fees':7,'versions':[0,1,2],'native_nullifiers':3,'forced_claim_rollback':'PASSED_LOCAL','creator_claim_note_settlement':'PASSED_FIXED_LOCAL_ONLY','outer_reserve_signer':False,'funded_accounts':'PRELOADED_MOLLUSK_REFERENCE','dynamic_authorization':'OPEN','actual_confidentiality':'NOT_ESTABLISHED','native_custody':'REVIEW_REQUIRED','integrated_lifecycle':'OPEN','production':'BLOCKED','release':'BLOCKED'}
FUND_MARKER='GHOST C14 FINITE FUNDED SDK LIFECYCLE MATCHED transitions=10 movements=9 funding_events=3 reused_actor_outputs=3 base_units=1000000000000000 quote_lamports=107349019762 outstanding_fee_liabilities=0 scope=SDK_FIXTURE_ONLY release=BLOCKED'
COMPILE_MARKER='GHOST C14 COMPILED FUNDED LIFECYCLE MATCHED transitions=10 state_links=9 public_fields=38 scope=SYNTHETIC_ORDINARY_OWNER_SDK_ONLY release=BLOCKED'
PRIVATE=set('request old new receipt state_salts transition_salt q_nonzero version_nonzero quote_present reserves actors change_present private_blinding positions paths'.split())
SOURCE_FILES=('circuit/Cargo.toml','circuit/Cargo.lock','circuit/rust-toolchain.toml','circuit/src/lib.rs','host/Cargo.toml','host/Cargo.lock','host/tests/support/tree.rs','host/tests/committed_state.rs')

def record(c,n,o):write(c,'evidence/'+n,(json.dumps(o,sort_keys=True)+'\n').encode())

def check_source_transform(src,full,body):
    s=src.decode(); a=s.index('const SELECTED:'); b=s.index('// Independent SDK host Poseidon'); c=s.index('#[test]\nfn committed_joint_lifecycle')
    prefix=s[:a]+body.decode()+'\n'+s[b:c]
    need(full.decode().startswith(prefix),'original C6 helper transformation differs')
    tail=full.decode()[len(prefix):];need(tail.startswith('#[test]\nfn finite_funded_lifecycle()') and 'fn committed_joint_lifecycle(' not in tail,'new fixture test differs')
    for forbidden in ('invoke_signed(', 'ProverClient', 'prove_transact(', 'sendTransaction', 'Keypair::read', 'std::net::'):
        need(forbidden not in full.decode(),'unexpected authorization/network capability')

def check_e5(z):
    need(sha(z.read_bytes())==E5_ZIP,'wrong E5 FIX1 archive')
    with zipfile.ZipFile(z) as f:
        pre='ghost-v46-e5-fix1-fee-accounting/'
        for dest,src in (('economics.rs','src/lib.rs'),('e3_economics.py','reference/e3_economics.py')):
            need(f.namelist().count(pre+src)==1 and f.read(pre+src)==read(ROOT,dest),'E5 source differs: '+src)
    return E5_ZIP

def prior(c6,c13,e5):
    _,c6src=m.checked(c6,'SHA256SUMS',SOURCE_FILES,True);need(c6src==C6_SOURCE,'C6 source manifest differs')
    _,c6result=m.checked(c6,'results.sha256',('SHA256SUMS','evidence/status.json','evidence/prior.json','evidence/proof-records.jsonl','evidence/artifacts.sha256'),True)
    st=obj(read(c6,'evidence/status.json'));need(st.get('revision')=='V46 C6' and st.get('result')=='PASSED_LOCAL_COMMITTED_ECONOMIC_RELATION' and st.get('public_fields')==38 and st.get('release')=='BLOCKED','C6 status differs')
    artifacts,_=m.checked(c6,'evidence/artifacts.sha256',(ART,HOST_ART),True);need(set(artifacts)=={ART,HOST_ART} and artifacts[ART]==artifacts[HOST_ART],'C6 artifact pin differs')
    p6=obj(read(c6,'evidence/prior.json'));need(m.hex_digest(p6['xark_sha256']),'missing Xark digest')
    proofs=[obj(l) for l in read(c6,'evidence/proof-records.jsonl').splitlines()];need([r['label'] for r in proofs]==['200-00-buy','300-26-buy','400-31-sell'] and all(r['public_fields']==38 for r in proofs),'C6 proof records differ')
    vk=proofs[0]['test_vk_sha256'];need(m.hex_digest(vk) and all(r['test_vk_sha256']==vk for r in proofs),'wrong C6 verifying key')
    _,c13result=m.checked(c13,'results.sha256',('DO_NOT_DEPLOY.txt','evidence/status.json','evidence/prior.json','evidence/finalized.json','evidence/linked-state.json','evidence/signed.txt','evidence/c13-prior.json','evidence/cpi-0.json','evidence/cpi-1.json'),True)
    need(obj(read(c13,'evidence/status.json'))==C13_EXPECT,'C13 status differs')
    p13=obj(read(c13,'evidence/prior.json'));need(p13['c7_checkpoints']['c6_results_sha256']==c6result and p13['artifact_sha256']==artifacts[ART] and p13['test_vk_sha256']==vk and p13['xark_sha256']==p6['xark_sha256'],'C13 predecessor pin differs')
    final=obj(read(c13,'evidence/finalized.json'));tx=final['transactions'];need(len(tx)==9 and [r['version'] for r in tx]==[0,0,1,1,1,1,1,2,2],'C13 version history differs')
    need(final['native_nullifiers']==3 and final['fees_lamports']==sum(r['fee_lamports'] for r in tx),'C13 fee/nullifier records differ')
    need(sum(r['expected_custom_error'] is None for r in tx)==2,'C13 outcomes differ')
    link=obj(read(c13,'evidence/linked-state.json'));need(final['final_state_sha256']==link['final_state_sha256'],'C13 final head differs')
    need(all(obj(read(c13,f'evidence/cpi-{i}.json'))['matched'] is True for i in (0,1)),'C13 CPI records differ')
    need('GHOST C13 FINALIZED LINKED SETTLEMENT MATCHED transactions=9 applied=2 refused_unchanged=7 versions=0-1-2 native_nullifiers=3 scope=LOCAL_FIXED_ONLY release=BLOCKED' in read(c13,'evidence/signed.txt').decode(),'C13 success marker missing')
    check_source_transform(read(c6,'host/tests/committed_state.rs'),read(ROOT,'funded_lifecycle.rs'),read(ROOT,'funded_records.rs'))
    return {'c6_results_sha256':c6result,'c13_results_sha256':c13result,'e5_archive_sha256':check_e5(e5),'artifact_sha256':artifacts[ART],'test_vk_sha256':vk,'xark_sha256':p6['xark_sha256'],'scope':'RECORDED_LOCAL_BASELINES_ONLY','release':'BLOCKED'}

def prepare(c6,c13,e5,c):
    p=prior(c6,c13,e5);record(c,'prior.json',p);s=c/'scratch';(s/'inputs').mkdir(parents=True)
    for n in SOURCE_FILES:
        if n!='host/tests/committed_state.rs':write(s,n,read(c6,n))
    write(s,'host/tests/funded_lifecycle.rs',read(ROOT,'funded_lifecycle.rs'))
    write(s,'host/tests/support/economics.rs',read(ROOT,'economics.rs'))
    write(s,'reference/funded-vectors.csv',read(ROOT,'funded-vectors.csv'))
    # Copy only the original synthetic C6 circuit's local artifact directory.
    # No setup, wallets, or native prover requests; scratch is deleted on exit.
    src=c6/Path(ART).parent;need(src.is_dir() and not src.is_symlink() and src.resolve().is_relative_to(c6),'unsafe C6 artifact directory')
    for x in src.rglob('*'):need(not x.is_symlink() and (x.is_file() or x.is_dir()),'unsafe artifact entry')
    shutil.copytree(src,s/Path(ART).parent)
    need(sha(read(s,ART))==p['artifact_sha256'],'copied circuit differs')
    write(s,HOST_ART,read(s,ART))
    print('GHOST C14 C6 C13 AND E5 FIX1 BASELINE PINS MATCHED',flush=True)

def validate_statements(root):
    expected_rows,_=oracle.fixture();prev=None;digests=[];pol=None
    need(read(root,'labels.txt').decode().splitlines()==LABELS,'unexpected proof labels')
    need({p.name for p in root.iterdir()}=={'labels.txt'}|{label+ext for label in LABELS for ext in ('.json','.public.le')},'unexpected input directory contents')
    for i,(label,row) in enumerate(zip(LABELS,expected_rows)):
        v=row[3:];o=obj(read(root,label+'.json'));pub=read(root,label+'.public.le');a=sf.fields(pub)
        need(set(o)=={n for n,_ in sf.PUBLIC}|PRIVATE,'unexpected witness field layout')
        need(sf.flatten(o,sf.PUBLIC)==pub,'public statement encoding differs')
        for key,vals in [('request',v[4:7]),('old',v[12:23]),('new',v[23:34]),('receipt',v[34:45])]:
            need(sf.fields(sf.flatten(o,[(key,len(vals))]),len(vals))==vals,'funded arithmetic input differs: '+key)
        need(a[:4]==v[:4] and a[4:9]==v[7:12] and a[32]==6200 and a[33:35]==[i,i+1],'configuration/version differs')
        need(0<a[35]!=a[36] and a[36]>0 and a[37]>0,'invalid commitment shape')
        if pol is None:pol=a[20:32]
        else:need(a[20:32]==pol,'fixture policy changed')
        trade=row[1] in ('buy','sell');moving=row[1]!='graduate'
        qi=sum(v[17:20]);qo=sum(v[28:31]);receipt=v[34:45]
        ni=(int(trade)+int(qi>0)+int(trade)) if moving else 0
        no=(int(trade)+int(qo>0)+int(receipt[1]+receipt[3]>0)+int(receipt[4]+receipt[5]>0)) if moving else 0
        need(a[14:16]==[ni,no] and a[19]==a[18]+no,'movement/count shape differs')
        need((a[13]!=0)==moving and (a[16]!=a[17])==moving,'movement/root shape differs')
        if prev is None:need(a[18]==2,'initial funding count differs')
        else:
            need(prev[36]==a[35] and prev[11:13]==a[9:11],'economic state/anchor continuity differs')
            need(a[18]==prev[19]+int(i==4) and (a[16]!=prev[17])==(i==4),'funding tree context differs')
        need(a[9]!=0 and a[11]!=0 and (a[10]!=0)==(qi>0) and (a[12]!=0)==(qo>0),'reserve opening presence differs')
        digests.append(sha(pub));prev=a
    need(len(set(digests))==10,'duplicate fixture statements')
    return digests

def inputs(c):
    s=c/'scratch';log=read(c,'evidence/runtime.txt').decode()
    need(FUND_MARKER in log and COMPILE_MARKER in log and 'test result: ok. 1 passed; 0 failed' in log,'compiled fixture marker missing')
    need(log.count('GHOST C14 FUNDED SDK STEP ')==10 and log.count('GHOST C14 COMPILED FUNDED STEP ')==10,'incomplete progress')
    digests=validate_statements(s/'inputs');record(c,'statement-digests.json',{'labels':LABELS,'statement_sha256':digests,'release':'BLOCKED'})
    print('GHOST C14 TEN FUNDED APPLICATION STATEMENTS MATCHED',flush=True)

def export(c,i):
    need(0<=i<len(LABELS),'invalid proof index');s=c/'scratch';d=s/f'export-{i}';label=LABELS[i];pub=read(s/'inputs',label+'.public.le')
    expect=obj(read(c,'evidence/statement-digests.json'));need(sha(pub)==expect['statement_sha256'][i],'fixture changed')
    blob=read(d,'instruction_data.bin');vk=read(d,'verifying_key.solana.bin');lib=read(d,'src/lib.rs')
    prior_record=obj(read(c,'evidence/prior.json'))
    need(read(d,'public_inputs.solana.bin')==pub and len(blob)==1472 and blob[256:]==pub,'exported statement differs')
    need(len(vk)==2944 and sha(vk)==prior_record['test_vk_sha256'],'existing test key changed')
    need(b'pub const NUM_PUBLIC_INPUTS: usize = 38;' in lib and b'pub const SETUP: &str = "seeded";' in lib,'unexpected verifier layout/setup')
    record(c,f'proof-{i}.json',{'label':label,'statement_sha256':sha(pub),'proof_sha256':sha(blob[:256]),'test_vk_sha256':sha(vk),'release':'BLOCKED'})
    print(f'GHOST C14 FUNDED APPLICATION PROOF VERIFIED {label} ({i+1}/10)',flush=True)

def finish(c6,c13,e5,c):
    p=prior(c6,c13,e5);need(p==obj(read(c,'evidence/prior.json')),'prior changed')
    expect=obj(read(c,'evidence/statement-digests.json'));digests=validate_statements(c/'scratch/inputs');need(digests==expect['statement_sha256'],'input changed')
    proofs=[obj(read(c,f'evidence/proof-{i}.json')) for i in range(10)]
    need([r['label'] for r in proofs]==LABELS and [r['statement_sha256'] for r in proofs]==digests and all(r['test_vk_sha256']==p['test_vk_sha256'] and r['release']=='BLOCKED' for r in proofs),'proof evidence differs')
    need(len({r['proof_sha256'] for r in proofs})==10,'duplicate proof records')
    result={'revision':'V46 C14','scope':'FINITE_FUNDED_SYNTHETIC_ORDINARY_OWNER_SDK_AND_APPLICATION_PROOFS_ONLY','result':'PASSED_LOCAL_FINITE_FUNDED_APPLICATION_LIFECYCLE','compiled_transitions':10,'application_proofs_verified':10,'state_links':9,'unsigned_sdk_movements':9,'graduations':1,'funding_events':3,'base_funding_raw':1000000000000000,'quote_funding_lamports':107349019762,'reused_actor_outputs':3,'outstanding_fee_liabilities':0,'final_base_raw':217699502772014,'final_quote_lamports':85808737554,'creator_paid_accounting_lamports':1574212329,'platform_paid_accounting_lamports':3673162101,'native_proofs':'NOT_GENERATED','native_ledger':'NOT_EXECUTED','native_custody':'REVIEW_REQUIRED','dynamic_authorization':'OPEN','actual_confidentiality':'NOT_ESTABLISHED','integrated_lifecycle':'OPEN','production':'BLOCKED','release':'BLOCKED'}
    record(c,'status.json',result);print(json.dumps(result,sort_keys=True),flush=True)

if __name__=='__main__':
    try:
        mode=sys.argv[1]
        if mode=='export':export(Path(sys.argv[2]).resolve(strict=True),int(sys.argv[3]))
        else:{'prepare':prepare,'inputs':inputs,'finish':finish}[mode](*[Path(x).resolve(strict=True) for x in sys.argv[2:]])
    except (ValueError,TypeError,KeyError,OSError,UnicodeError,zipfile.BadZipFile) as e:raise SystemExit('C14 stopped: '+str(e))
