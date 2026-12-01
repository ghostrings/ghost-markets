//! Unsigned, fixed synthetic SDK assembly only. Never deploy.
//! No native proof requests, encryption, RPC, wallet reads, signatures, or asset transfers.
use ghost_market_bound_transition::reserve_joint_transition;
use ghost_market_bound_genesis::market_genesis;
use spr_circuit::{from_bytes,to_bytes,Field,SigningPubkey,UtxoOwner};
use spr_circuit::protocol::Utxo as CircuitNote;
use spr_hasher::{Hash,Hasher,Poseidon};
use spr_instruction::{PrivateTxHash,derive_output_blinding_seed,derive_private_tx_blinding,derive_transact_output_blinding};
use spr_interface::{pda,instruction::deposit_blinding};
use spr_keypair::{ShieldedKeypair,ShieldedAddress};
use spr_transaction::{Utxo,Data,Mint,utxo::SppProofInputUtxo,instructions::transact::{ConfidentialTransaction,SppProofOutputUtxo,shape::canonical_shape}};
use solana_keypair::Keypair;
use solana_address::Address;
use std::{collections::HashSet,io::{self,Write}};
fn f(n:u64)->Field{Field::from(n)}
fn fields<const N:usize>(v:&[u128])->[Field;N]{assert_eq!(v.len(),N);core::array::from_fn(|i|Field::from(v[i]))}
fn u(n:u128)->u64{n.try_into().expect("fixture amount fits u64")}
// Three different invented mint addresses, with all 32 bytes significant.
fn base(case:u64)->Mint{
    assert!([0,100,200].contains(&case));
    Mint::new(Address::new_from_array(core::array::from_fn(|i|31u8.wrapping_add((case/100) as u8*37).wrapping_add(i as u8))),2)
}
fn amounts(v:&[u128])->[u64;4]{[v[16],v[17]+v[18]+v[19],v[27],v[28]+v[29]+v[30]].map(u)}
fn deposit(k:&ShieldedKeypair,asset:Mint,amount:u64,tree:&mut Tree)->SppProofInputUtxo{
    let index=tree.count() as u64;
    let blind=deposit_blinding(&pda::tree(0).to_bytes(),index).unwrap();
    let n=opening(k,asset,amount,index,blind);
    assert_eq!(tree.append(from_bytes(&n.utxo_hash).unwrap()) as u64,index); n
}
fn opening(k:&ShieldedKeypair,asset:Mint,amount:u64,index:u64,blinding:[u8;32])->SppProofInputUtxo{
    assert!(amount>0);
    let a=k.shielded_address().unwrap();
    let utxo=Utxo{owner:a.signing_pubkey,asset,amount,blinding,ring_program_id:None,data:Data::default()};
    let utxo_hash=utxo.hash(&a.nullifier_pubkey,&[0;32],&[0;32],0).unwrap();
    let nullifier=k.nullifier(&utxo_hash,&blinding).unwrap();
    assert_ne!(nullifier,[0;32]);assert_ne!(utxo_hash,[0;32]);
    SppProofInputUtxo{address:false,utxo,nullifier_pubkey:a.nullifier_pubkey,utxo_hash,nullifier,data_hash:None,ring_data_hash:None,tree_id:0,leaf_index:index,cache_slot:None,compact:false}
}
fn circuit_open(n:Option<&SppProofInputUtxo>,a:&ShieldedAddress,asset:Mint)->CircuitNote{
    let owner=UtxoOwner::new(SigningPubkey::new(0x53,*a.solana_address().unwrap().as_array()),from_bytes(&a.nullifier_pubkey).unwrap());
    let mut c=CircuitNote{owner,asset:*asset.asset.as_array(),amount:0,blinding:f(0),..CircuitNote::default()};
    if let Some(n)=n{
        assert!(n.utxo.owner==a.signing_pubkey && n.utxo.asset==asset && n.nullifier_pubkey==a.nullifier_pubkey && n.tree_id==0);
        c.amount=n.utxo.amount;c.blinding=from_bytes(&n.utxo.blinding).unwrap();
        assert_eq!(to_bytes(&c.hash().unwrap()),n.utxo_hash,"SDK opening parity");
    } c
}
fn anchor(n:Option<&SppProofInputUtxo>)->Field{n.map(|x|from_bytes(&x.utxo_hash).unwrap()).unwrap_or(f(0))}
fn path(tree:&Tree,n:Option<&SppProofInputUtxo>)->(Field,[Field;32]){tree.path(n.map(|x|x.leaf_index as usize),anchor(n))}
fn policy_for(a:&[ShieldedAddress;4])->[Field;12]{
    core::array::from_fn(|i|{let x=&a[i/3];let addr=x.solana_address().unwrap();let b=addr.as_array();match i%3{0=>Field::from(u128::from_le_bytes(b[..16].try_into().unwrap())),1=>Field::from(u128::from_le_bytes(b[16..].try_into().unwrap())),_=>from_bytes(&x.nullifier_pubkey).unwrap()}})
}
include!("support/tree.rs");
struct Record{
    v:Vec<u128>,label:String,policy:[Field;12],r:[CircuitNote;4],a:[CircuitNote;3],anchors:[Field;4],q:[Field;2],
    movement:Field,mc:[Field;2],change:Field,blind:Field,roots:[Field;2],counts:[Field;2],positions:[Field;4],paths:[[Field;32];4],
}

fn copy_note(n:&CircuitNote)->CircuitNote{
    CircuitNote{domain:n.domain,owner:UtxoOwner::new(SigningPubkey::new(n.owner.key().tag(),*n.owner.key().bytes()),n.owner.nullifier_pk()),asset:n.asset,amount:n.amount,blinding:n.blinding,data_hash:n.data_hash,ring_data_hash:n.ring_data_hash,ring_program_id:n.ring_program_id,tree_id:n.tree_id,meta:Default::default()}
}
impl Clone for Record{
    fn clone(&self)->Self{Self{v:self.v.clone(),label:self.label.clone(),policy:self.policy,r:core::array::from_fn(|i|copy_note(&self.r[i])),a:core::array::from_fn(|i|copy_note(&self.a[i])),anchors:self.anchors,q:self.q,movement:self.movement,mc:self.mc,change:self.change,blind:self.blind,roots:self.roots,counts:self.counts,positions:self.positions,paths:self.paths}}
}
const SELECTED:[u128;7]=[0,1,5,25,26,29,31];
fn records()->Vec<Record>{
    let mut records=Vec::new();let mut tree=Tree::new();let mut spent=HashSet::new();
    let mut keys:[ShieldedKeypair;4]=core::array::from_fn(|i|ShieldedKeypair::from_keypair(&Keypair::new_from_array([100+i as u8;32])).unwrap());
    let mut addr:[ShieldedAddress;4]=core::array::from_fn(|i|keys[i].shielded_address().unwrap());
    let mut prior:[Option<SppProofInputUtxo>;2]=[None,None];let mut prev_case=None;let mut prev_state=Vec::new();
    let mut input_total=0;let mut output_total=0;let mut movements=0;let mut graduates=0;let mut funded=0;let mut appends=0;
    for line in include_str!("../../reference/state-vectors.csv").lines().skip(1){
        let row:Vec<_>=line.split(',').collect();assert_eq!(row.len(),50);if row[2]!="OK"{continue;}
        let case=row[0].parse::<u64>().unwrap();assert!([0,100,200].contains(&case));
        let mut v:Vec<u128>=row[3..].iter().map(|x|x.parse().unwrap()).collect();assert_eq!((v[0],v[2]),(1,1));v[0]=2;v[2]=2;let ver=v[15];let am=amounts(&v);
        if prev_case!=Some(case){
            if prev_case.is_some(){assert_eq!(prev_state[6]+prev_state[7],0);}
            assert_eq!(ver,0);assert_eq!(am[1],0);tree=Tree::new();spent.clear();
            keys=core::array::from_fn(|i|ShieldedKeypair::from_keypair(&Keypair::new_from_array([100+(case/100*4) as u8+i as u8;32])).unwrap());
            addr=core::array::from_fn(|i|keys[i].shielded_address().unwrap());
            assert_eq!(addr.iter().map(|a|a.solana_address().unwrap()).collect::<HashSet<_>>().len(),4);
            prior=[Some(deposit(&keys[0],base(case),am[0],&mut tree)),None];funded+=1;
        }else{assert_eq!(prev_state.as_slice(),&v[12..23]);}
        assert_eq!(prior[0].as_ref().unwrap().utxo.amount,am[0]);assert_eq!(prior[1].as_ref().map(|n|n.utxo.amount).unwrap_or(0),am[1]);
        let op=row[1];let buy=op=="buy";let sell=op=="sell";let trade=buy||sell;let moving=op!="graduate";
        let role=match op{"buy"|"sell"|"graduate"=>1,"creator_claim"=>2,"platform_claim"=>3,_=>panic!("unknown fixture operation")};
        let ai_asset=if sell{base(case)}else{Mint::SOL};let proceeds_asset=if buy{base(case)}else{Mint::SOL};
        let ai=if trade{funded+=1;Some(deposit(&keys[role],ai_asset,u(v[5]),&mut tree))}else{None};
        let root0=tree.root();let count0=tree.count();let (p0,w0)=path(&tree,prior[0].as_ref());let (p1,w1)=path(&tree,prior[1].as_ref());
        let mut after=prior.clone();let mut proceeds=None;let mut change=None;let mut blind=f(0);let mut movement=f(0);let mut mc=[f(0);2];
        if moving{
            let mut ins=Vec::new();if trade{ins.push(prior[0].as_ref().unwrap().clone());}if let Some(n)=&prior[1]{ins.push(n.clone());}if let Some(n)=&ai{ins.push(n.clone());}
            assert!(!ins.is_empty());for n in &ins{assert_eq!(tree.node(0,n.leaf_index as usize),n.utxo_hash);assert!(spent.insert(n.nullifier),"fixture input reused");}
            let receipt=&v[34..45];let amount_proceeds=u(receipt[1]+receipt[3]);let amount_change=u(receipt[4]+receipt[5]);
            let specs=[(base(case),if trade{am[2]}else{0},0usize),(Mint::SOL,am[3],0),(proceeds_asset,amount_proceeds,role),(ai_asset,amount_change,role)];
            let nonzero=specs.iter().filter(|s|s.1>0).count();
            // Explicit per-asset conservation check independent of SDK change logic.
            for asset in [base(case),Mint::SOL]{let input:u128=ins.iter().filter(|x|x.utxo.asset==asset).map(|x|x.utxo.amount as u128).sum();let output:u128=specs.iter().filter(|x|x.0==asset).map(|x|x.1 as u128).sum();assert_eq!(input,output);}
            let sender=if trade{role}else{0};let payer=addr[sender].solana_address().unwrap();
            let mut signers=vec![addr[0].solana_address().unwrap()];if trade{signers.push(payer);}
            let seed=to_bytes(&f(460_000+case*100+u(ver)));let first=ins[0].nullifier;
            // These are only SDK shape hints for ordinary synthetic owners. No signatures are created.
            let mut t=ConfidentialTransaction::from_proof_inputs_compact(ins.clone(),payer).unwrap().with_blinding_seed(seed).unwrap().with_output_tree_id(0).unwrap().with_transaction_signers(&signers);
            for &(asset,amount,owner) in &specs{if amount!=0{t.add_output_utxo(SppProofOutputUtxo::new(asset,amount,addr[owner]).unwrap()).unwrap();}}
            let shape=canonical_shape(ins.len(),nonzero).unwrap();t.pad_utxos_with_empty_outputs(shape,&addr[sender]).unwrap();
            let tx=t.finalize(&addr[sender]).unwrap();assert!(tx.interface_transfers().is_empty());assert_eq!(tx.output_tree_id(),0);
            assert_eq!(&tx.input_utxos()[..ins.len()],ins.as_slice());assert!(tx.input_utxos()[ins.len()..].iter().all(|x|x.is_dummy()&&x.is_compact()));
            assert!(tx.output_utxos()[nonzero..].iter().all(|x|x.is_dummy()&&x.compact));
            let output_seed=derive_output_blinding_seed(&first,&seed).unwrap();let mut j=0;let mut oh=Vec::new();
            if !trade{after[0]=prior[0].clone();}else{after[0]=None;}after[1]=None;
            for (i,&(asset,amount,owner)) in specs.iter().enumerate(){
                if amount==0{continue;}
                let o=&tx.output_utxos()[j];assert!(!o.is_dummy());assert_eq!(o.amount,amount);assert_eq!(o.asset,asset);assert!(o.owner_address.as_ref()==Some(&addr[owner]));assert!(o.ring_program_id.is_none());
                assert_eq!(o.blinding,derive_transact_output_blinding(&first,&output_seed,j as u32).unwrap());
                let n=opening(&keys[owner],asset,amount,tree.count() as u64,o.blinding);assert_eq!(n.utxo_hash,o.hash(0).unwrap());
                assert_eq!(tree.append(from_bytes(&n.utxo_hash).unwrap()) as u64,n.leaf_index);oh.push(n.utxo_hash);appends+=1;
                match i{0=>after[0]=Some(n),1=>after[1]=Some(n),2=>proceeds=Some(n),3=>change=Some(n),_=>unreachable!()};j+=1;
            }
            assert_eq!(j,nonzero);
            assert_eq!(&tx.output_hashes().unwrap()[..nonzero],oh.as_slice());
            let ih:Vec<_>=ins.iter().map(|x|x.utxo_hash).collect();
            let b=tx.private_tx_blinding().unwrap();assert_eq!(b,derive_private_tx_blinding(&first,&seed).unwrap());
            let digest=tx.padding_independent_private_tx_hash().unwrap();assert_eq!(digest,PrivateTxHash::new(&ih,&oh,&b).hash().unwrap());
            blind=from_bytes(&b).unwrap();movement=from_bytes(&digest).unwrap();assert_ne!(movement,f(0));
            mc=[f(ins.len() as u64),f(nonzero as u64)];movements+=1;input_total+=ins.len();output_total+=nonzero;
        }else{graduates+=1;assert_eq!(tree.count(),count0);assert_eq!(tree.root(),root0);}
        assert_eq!(after[0].as_ref().unwrap().utxo.amount,am[2]);assert_eq!(after[1].as_ref().map(|n|n.utxo.amount).unwrap_or(0),am[3]);
        let (p2,w2)=path(&tree,after[0].as_ref());let(p3,w3)=path(&tree,after[1].as_ref());
        let r=[circuit_open(prior[0].as_ref(),&addr[0],base(case)),circuit_open(prior[1].as_ref(),&addr[0],Mint::SOL),circuit_open(after[0].as_ref(),&addr[0],base(case)),circuit_open(after[1].as_ref(),&addr[0],Mint::SOL)];
        let a=[circuit_open(ai.as_ref(),&addr[role],ai_asset),circuit_open(proceeds.as_ref(),&addr[role],proceeds_asset),circuit_open(change.as_ref(),&addr[role],ai_asset)];
        let anchors=[anchor(prior[0].as_ref()),anchor(prior[1].as_ref()),anchor(after[0].as_ref()),anchor(after[1].as_ref())];
        let q=[f(u64::from(am[1]>0)),f(u64::from(am[3]>0))];
        let label=format!("{}-{:02}-{}",v[1],ver,op);
        records.push(Record{v:v.clone(),label,policy:policy_for(&addr),r,a,anchors,q,movement,mc,change:f(u64::from(change.is_some())),blind,roots:[root0,tree.root()],counts:[f(count0 as u64),f(tree.count() as u64)],positions:[p0,p1,p2,p3],paths:[w0,w1,w2,w3]});
        prev_case=Some(case);prev_state=v[23..34].to_vec();prior=after;
        if ver==35{assert_eq!(prev_state[6]+prev_state[7],0);println!("GHOST MARKET SDK arithmetic history complete tier={} transitions=36",v[1]);io::stdout().flush().unwrap();}
    }
    assert_eq!((records.len(),movements,graduates,input_total,output_total,appends,funded),(108,105,3,141,234,234,24));
    println!("GHOST MARKET UNSIGNED SDK HISTORIES MATCHED transitions=108 statements=105 inputs=141 outputs=234 fixture_fundings=24 graduations=3"); records
}
// Independent SDK host Poseidon implementation. Fixed arity, no omission of zero fields.
fn hp<const N:usize>(v:[Field;N])->Field{
    let b:Vec<[u8;32]>=v.iter().map(to_bytes).collect();
    let s:Vec<&[u8]>=b.iter().map(|x|&x[..]).collect();
    from_bytes(&Poseidon::hashv(&s).unwrap()).unwrap()
}

fn persistent(p:[Field;12])->[Field;9]{[p[0],p[1],p[2],p[6],p[7],p[8],p[9],p[10],p[11]]}
fn limbs(b:[u8;32])->[Field;2]{
    [Field::from(u128::from_le_bytes(b[..16].try_into().unwrap())),Field::from(u128::from_le_bytes(b[16..].try_into().unwrap()))]
}
// The identity values below are synthetic placeholders, not actual deployed
// identities or verification-key digests. The circuit MUST bind both limbs.
fn identity_for(tier:u128)->[Field;16]{
    let case=u64::try_from(tier-200).unwrap();
    let mint=*base(case).asset.as_array();
    let ids=[[11;32],[12;32],[13+(case/100) as u8;32],mint,[21;32],[22;32],[23;32],[24;32]];
    let mut out=[f(0);16];
    for i in 0..8{let pair=limbs(ids[i]);out[2*i]=pair[0];out[2*i+1]=pair[1];}
    out
}
fn host_identity(identity:[Field;16])->Field{
    hp([f(470100),hp(fields_from::<8>(&identity[..8])),hp(fields_from::<8>(&identity[8..]))])
}
fn fields_from<const N:usize>(v:&[Field])->[Field;N]{v.try_into().unwrap()}
fn host_config(identity:[Field;16],config:[Field;2],policy:[Field;12])->Field{
    hp([f(470101),host_identity(identity),config[0],config[1],f(10_000),hp(persistent(policy))])
}
fn host_state(identity:[Field;16],config:[Field;2],policy:[Field;12],state:[Field;11],anchors:[Field;2],salt:Field)->Field{
    hp([f(470102),host_config(identity,config,policy),hp(state),anchors[0],anchors[1],salt])
}
#[derive(Clone)]
struct Envelope{identity:[Field;16],versions:[Field;2],states:[Field;2],transition:Field,salts:[Field;2],transition_salt:Field}
fn host_transition(r:&Record,e:&Envelope)->Field{
    let v=&r.v;
    let ctx=hp([r.movement,r.counts[0],r.counts[1],r.roots[0],r.roots[1],r.mc[0],r.mc[1],r.policy[3],r.policy[4],r.policy[5]]);
    let detail=hp([hp(fields::<3>(&v[4..7])),hp(fields::<5>(&v[7..12])),hp(fields::<11>(&v[34..45]))]);
    hp([f(470103),host_config(e.identity,fields::<2>(&v[..2]),r.policy),e.versions[0],e.versions[1],e.states[0],e.states[1],ctx,detail,e.transition_salt])
}
fn envelope_for(r:&Record,identity:[Field;16])->Envelope{
    let v=&r.v;
    // Predictable fixture salts. Not secret or suitable for production.
    let salts=[f(1000000+u(v[1])*100+u(v[15])),f(1000000+u(v[1])*100+u(v[26]))];
    let states=[host_state(identity,fields::<2>(&v[..2]),r.policy,fields::<11>(&v[12..23]),[r.anchors[0],r.anchors[1]],salts[0]),
                host_state(identity,fields::<2>(&v[2..4]),r.policy,fields::<11>(&v[23..34]),[r.anchors[2],r.anchors[3]],salts[1])];
    let mut e=Envelope{identity,versions:[Field::from(v[15]),Field::from(v[26])],states,transition:f(0),salts,transition_salt:f(2000000+u(v[1])*100+u(v[15]))};
    e.transition=host_transition(r,&e);e
}
fn envelope(r:&Record)->Envelope{envelope_for(r,identity_for(r.v[1]))}
macro_rules! check {($r:expr,$e:expr)=>{{let r=$r;let e=$e;let v=&r.v;
    reserve_joint_transition(fields::<2>(&v[..2]),fields::<2>(&v[2..4]),fields::<3>(&v[4..7]),fields::<5>(&v[7..12]),fields::<11>(&v[12..23]),fields::<11>(&v[23..34]),fields::<11>(&v[34..45]),r.anchors,r.movement,r.mc,r.roots,r.counts,r.policy,e.identity,e.versions,e.states,e.transition,e.salts,e.transition_salt,Field::from(v[45]),Field::from(v[46]),r.q,core::array::from_fn(|i|copy_note(&r.r[i])),core::array::from_fn(|i|copy_note(&r.a[i])),r.change,r.blind,r.positions,r.paths)
}};}
macro_rules! genesis_check {($r:expr,$e:expr)=>{{let r=$r;let e=$e;
    market_genesis(fields::<2>(&r.v[..2]),e.identity,persistent(r.policy),r.anchors[0],r.roots[0],r.counts[0],e.states[0],e.salts[0],copy_note(&r.r[0]),r.positions[0],r.paths[0])
}};}
macro_rules! refuse {($expr:expr,$label:expr)=>{{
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
    // Alter every 32-byte identity category separately without changing the head.
    // These are binding checks, not assertions about external account authenticity.
    for i in 0..8{let mut b=e.clone();b.identity[2*i+1]+=f(1);refuse!(genesis_check!(first,&b),format!("genesis_identity_{i}"));}
    let mut bad=e.clone();bad.identity[4]+=f(1);refuse!(check!(first,&bad),"cross_market_old_head");
    let mut wrong_mint=e.identity;wrong_mint[6]+=f(1);
    let b=envelope_for(first,wrong_mint);
    refuse!(genesis_check!(first,&b),"genesis_mint_recommitted");
    refuse!(check!(first,&b),"transition_mint_recommitted");
    let mut malformed=e.identity;malformed[0]=Field::from(u128::MAX)+f(1);
    let b=envelope_for(first,malformed);refuse!(genesis_check!(first,&b),"identity_limb_out_of_range");
    let mut short=(*first).clone();short.r[0].amount-=1;
    let mut tree=Tree::new();short.anchors[0]=short.r[0].hash().unwrap();
    tree.append(short.anchors[0]);short.roots[0]=tree.root();short.counts[0]=f(1);
    let (pos,path)=tree.path(Some(0),short.anchors[0]);short.positions[0]=pos;short.paths[0]=path;
    let b=envelope(&short);refuse!(genesis_check!(&short,&b),"genesis_short_supply_with_matching_root");
    let mut b=e.clone();let mut st=fields::<11>(&first.v[12..23]);st[3]=f(1);
    b.states[0]=host_state(b.identity,fields::<2>(&first.v[..2]),first.policy,st,[first.anchors[0],f(0)],b.salts[0]);
    refuse!(genesis_check!(first,&b),"genesis_nonzero_version_recommitted");
    let mut changed=(*first).clone();changed.v[1]=250;changed.v[3]=250;
    let b=envelope_for(&changed,e.identity);refuse!(genesis_check!(&changed,&b),"unsupported_genesis_fee_tier");
    let mut changed=(*first).clone();changed.v[0]=1;changed.v[2]=1;let b=envelope_for(&changed,e.identity);
    refuse!(genesis_check!(&changed,&b),"legacy_profile_refused");
    let mut changed=(*first).clone();changed.v[7..12].fill(0);let b=envelope(&changed);
    refuse!(check!(&changed,&b),"unsupported_redemption_operation");
    let claim=rows.iter().find(|r|r.label.ends_with("creator_claim")).unwrap();
    let mut changed=(*claim).clone();changed.v[28]+=1;let b=envelope(&changed);
    refuse!(check!(&changed,&b),"fee_claim_changes_principal");
    let grad=rows.iter().find(|r|r.label.ends_with("graduate")).unwrap();
    let mut changed=(*grad).clone();changed.v[27]-=1;let b=envelope(&changed);
    refuse!(check!(&changed,&b),"graduation_changes_base_principal");
    println!("GHOST MARKET GENESIS AND TRANSITION RELATIONS MATCHED genesis=3 transitions=21 links=105 refusals=19 scope=COMPILED_SYNTHETIC_PROOF_LAYER_ONLY release=BLOCKED");
}
