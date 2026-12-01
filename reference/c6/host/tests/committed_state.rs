//! Unsigned, fixed synthetic SDK assembly only. Never deploy.
//! No native proof requests, encryption, RPC, wallet reads, signatures, or asset transfers.
use ghost_v46_committed_state_test::{reserve_joint_transition, ReserveJointTransitionInputs};
use spr_circuit::{from_bytes,to_bytes,Field,SigningPubkey,UtxoOwner};
use spr_circuit::protocol::Utxo as CircuitNote;
use spr_hasher::{Hash,Hasher,Poseidon};
use spr_instruction::{PrivateTxHash,derive_output_blinding_seed,derive_private_tx_blinding,derive_transact_output_blinding};
use spr_interface::{pda,instruction::deposit_blinding};
use spr_keypair::{ShieldedKeypair,ShieldedAddress};
use spr_transaction::{Utxo,Data,Mint,utxo::SppProofInputUtxo,instructions::transact::{ConfidentialTransaction,SppProofOutputUtxo,shape::canonical_shape}};
use solana_keypair::Keypair;
use solana_address::Address;
use std::{collections::HashSet,fs,io::{self,Write},path::PathBuf};
fn f(n:u64)->Field{Field::from(n)}
fn fields<const N:usize>(v:&[u128])->[Field;N]{assert_eq!(v.len(),N);core::array::from_fn(|i|Field::from(v[i]))}
fn u(n:u128)->u64{n.try_into().expect("fixture amount fits u64")}
fn base()->Mint{Mint::new(Address::new_from_array([66;32]),2)}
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
const PROVE:[u128;3]=[0,26,31]; // one proof per tier: first buy, pool buy, pool sell
fn records()->Vec<Record>{
    let mut records=Vec::new();let mut tree=Tree::new();let mut spent=HashSet::new();
    let mut keys:[ShieldedKeypair;4]=core::array::from_fn(|i|ShieldedKeypair::from_keypair(&Keypair::new_from_array([100+i as u8;32])).unwrap());
    let mut addr:[ShieldedAddress;4]=core::array::from_fn(|i|keys[i].shielded_address().unwrap());
    let mut prior:[Option<SppProofInputUtxo>;2]=[None,None];let mut prev_case=None;let mut prev_state=Vec::new();
    let mut input_total=0;let mut output_total=0;let mut movements=0;let mut graduates=0;let mut funded=0;let mut appends=0;
    for line in include_str!("../../reference/state-vectors.csv").lines().skip(1){
        let row:Vec<_>=line.split(',').collect();assert_eq!(row.len(),50);if row[2]!="OK"{continue;}
        let case=row[0].parse::<u64>().unwrap();assert!([0,100,200].contains(&case));
        let v:Vec<u128>=row[3..].iter().map(|x|x.parse().unwrap()).collect();let ver=v[15];let am=amounts(&v);
        if prev_case!=Some(case){
            if prev_case.is_some(){assert_eq!(prev_state[6]+prev_state[7],0);}
            assert_eq!(ver,0);assert_eq!(am[1],0);tree=Tree::new();spent.clear();
            keys=core::array::from_fn(|i|ShieldedKeypair::from_keypair(&Keypair::new_from_array([100+(case/100*4) as u8+i as u8;32])).unwrap());
            addr=core::array::from_fn(|i|keys[i].shielded_address().unwrap());
            assert_eq!(addr.iter().map(|a|a.solana_address().unwrap()).collect::<HashSet<_>>().len(),4);
            prior=[Some(deposit(&keys[0],base(),am[0],&mut tree)),None];funded+=1;
        }else{assert_eq!(prev_state.as_slice(),&v[12..23]);}
        assert_eq!(prior[0].as_ref().unwrap().utxo.amount,am[0]);assert_eq!(prior[1].as_ref().map(|n|n.utxo.amount).unwrap_or(0),am[1]);
        let op=row[1];let buy=op=="buy";let sell=op=="sell";let trade=buy||sell;let moving=op!="graduate";
        let role=match op{"buy"|"sell"|"graduate"=>1,"creator_claim"=>2,"platform_claim"=>3,_=>panic!("unknown fixture operation")};
        let ai_asset=if sell{base()}else{Mint::SOL};let proceeds_asset=if buy{base()}else{Mint::SOL};
        let ai=if trade{funded+=1;Some(deposit(&keys[role],ai_asset,u(v[5]),&mut tree))}else{None};
        let root0=tree.root();let count0=tree.count();let (p0,w0)=path(&tree,prior[0].as_ref());let (p1,w1)=path(&tree,prior[1].as_ref());
        let mut after=prior.clone();let mut proceeds=None;let mut change=None;let mut blind=f(0);let mut movement=f(0);let mut mc=[f(0);2];
        if moving{
            let mut ins=Vec::new();if trade{ins.push(prior[0].as_ref().unwrap().clone());}if let Some(n)=&prior[1]{ins.push(n.clone());}if let Some(n)=&ai{ins.push(n.clone());}
            assert!(!ins.is_empty());for n in &ins{assert_eq!(tree.node(0,n.leaf_index as usize),n.utxo_hash);assert!(spent.insert(n.nullifier),"fixture input reused");}
            let receipt=&v[34..45];let amount_proceeds=u(receipt[1]+receipt[3]);let amount_change=u(receipt[4]+receipt[5]);
            let specs=[(base(),if trade{am[2]}else{0},0usize),(Mint::SOL,am[3],0),(proceeds_asset,amount_proceeds,role),(ai_asset,amount_change,role)];
            let nonzero=specs.iter().filter(|s|s.1>0).count();
            // Explicit per-asset conservation check independent of SDK change logic.
            for asset in [base(),Mint::SOL]{let input:u128=ins.iter().filter(|x|x.utxo.asset==asset).map(|x|x.utxo.amount as u128).sum();let output:u128=specs.iter().filter(|x|x.0==asset).map(|x|x.1 as u128).sum();assert_eq!(input,output);}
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
        let r=[circuit_open(prior[0].as_ref(),&addr[0],base()),circuit_open(prior[1].as_ref(),&addr[0],Mint::SOL),circuit_open(after[0].as_ref(),&addr[0],base()),circuit_open(after[1].as_ref(),&addr[0],Mint::SOL)];
        let a=[circuit_open(ai.as_ref(),&addr[role],ai_asset),circuit_open(proceeds.as_ref(),&addr[role],proceeds_asset),circuit_open(change.as_ref(),&addr[role],ai_asset)];
        let anchors=[anchor(prior[0].as_ref()),anchor(prior[1].as_ref()),anchor(after[0].as_ref()),anchor(after[1].as_ref())];
        let q=[f(u64::from(am[1]>0)),f(u64::from(am[3]>0))];
        let label=format!("{}-{:02}-{}",v[1],ver,op);
        records.push(Record{v:v.clone(),label,policy:policy_for(&addr),r,a,anchors,q,movement,mc,change:f(u64::from(change.is_some())),blind,roots:[root0,tree.root()],counts:[f(count0 as u64),f(tree.count() as u64)],positions:[p0,p1,p2,p3],paths:[w0,w1,w2,w3]});
        prev_case=Some(case);prev_state=v[23..34].to_vec();prior=after;
        if ver==35{assert_eq!(prev_state[6]+prev_state[7],0);println!("GHOST C1 SDK fixture path complete tier={} transitions=36",v[1]);io::stdout().flush().unwrap();}
    }
    assert_eq!((records.len(),movements,graduates,input_total,output_total,appends,funded),(108,105,3,141,234,234,24));
    println!("GHOST C1 UNSIGNED SDK LIFECYCLES MATCHED transitions=108 statements=105 inputs=141 outputs=234 fixture_fundings=24 graduations=3"); records
}
// Independent SDK host Poseidon implementation. Fixed arity, no omission of zero fields.
fn hp<const N:usize>(v:[Field;N])->Field{
    let b:Vec<[u8;32]>=v.iter().map(to_bytes).collect();
    let s:Vec<&[u8]>=b.iter().map(|x|&x[..]).collect();
    from_bytes(&Poseidon::hashv(&s).unwrap()).unwrap()
}
fn host_state(market:Field,config:[Field;2],policy:[Field;12],state:[Field;11],anchors:[Field;2],salt:Field)->Field{
    let roles=hp([policy[0],policy[1],policy[2],policy[6],policy[7],policy[8],policy[9],policy[10],policy[11]]);
    let cfg=hp([f(460601),market,config[0],config[1],roles]);
    hp([f(460602),cfg,hp(state),anchors[0],anchors[1],salt])
}
#[derive(Clone)]
struct Envelope{market:Field,versions:[Field;2],states:[Field;2],transition:Field,salts:[Field;2],transition_salt:Field}
fn host_transition(r:&Record,e:&Envelope)->Field{
    let v=&r.v;
    let ctx=hp([r.movement,r.counts[0],r.counts[1],r.roots[0],r.roots[1],r.mc[0],r.mc[1],r.policy[3],r.policy[4],r.policy[5]]);
    let detail=hp([hp(fields::<3>(&v[4..7])),hp(fields::<5>(&v[7..12])),hp(fields::<11>(&v[34..45]))]);
    hp([f(460603),e.market,e.versions[0],e.versions[1],e.states[0],e.states[1],ctx,detail,e.transition_salt])
}
fn envelope(r:&Record)->Envelope{
    let v=&r.v;let market=f(6000+u(v[1]));
    // Publicly predictable fixture salts. These provide NO real-world secrecy; never reuse.
    let salts=[f(1000000+u(v[1])*100+u(v[15])),f(1000000+u(v[1])*100+u(v[26]))];
    let states=[host_state(market,fields::<2>(&v[..2]),r.policy,fields::<11>(&v[12..23]),[r.anchors[0],r.anchors[1]],salts[0]),
                host_state(market,fields::<2>(&v[2..4]),r.policy,fields::<11>(&v[23..34]),[r.anchors[2],r.anchors[3]],salts[1])];
    assert_ne!(states[0],states[1]);assert!(states.iter().all(|x|*x!=f(0)));
    let mut e=Envelope{market,versions:[Field::from(v[15]),Field::from(v[26])],states,transition:f(0),salts,transition_salt:f(2000000+u(v[1])*100+u(v[15]))};
    e.transition=host_transition(r,&e);assert_ne!(e.transition,f(0));e
}
macro_rules! check {($r:expr,$e:expr)=>{{let r=$r;let e=$e;let v=&r.v;
    reserve_joint_transition(fields::<2>(&v[..2]),fields::<2>(&v[2..4]),fields::<3>(&v[4..7]),fields::<5>(&v[7..12]),fields::<11>(&v[12..23]),fields::<11>(&v[23..34]),fields::<11>(&v[34..45]),r.anchors,r.movement,r.mc,r.roots,r.counts,r.policy,e.market,e.versions,e.states,e.transition,e.salts,e.transition_salt,Field::from(v[45]),Field::from(v[46]),r.q,core::array::from_fn(|i|copy_note(&r.r[i])),core::array::from_fn(|i|copy_note(&r.a[i])),r.change,r.blind,r.positions,r.paths)
}};}
fn public_fields(r:&Record,e:&Envelope)->Vec<Field>{
    let v=&r.v;
    let mut p:Vec<Field>=v[..4].iter().map(|x|Field::from(*x)).collect();
    p.extend(fields::<5>(&v[7..12]));p.extend(r.anchors);p.push(r.movement);p.extend(r.mc);p.extend(r.roots);p.extend(r.counts);p.extend(r.policy);
    p.push(e.market);p.extend(e.versions);p.extend(e.states);p.push(e.transition);
    assert_eq!(p.len(),38);p
}
fn save_input(out:&std::path::Path,r:&Record,e:&Envelope){
    let v=&r.v;let mut bytes=Vec::new();for x in public_fields(r,e){let mut b=to_bytes(&x);b.reverse();bytes.extend_from_slice(&b);}
    let inputs=ReserveJointTransitionInputs{old_config:fields::<2>(&v[..2]),new_config:fields::<2>(&v[2..4]),request:fields::<3>(&v[4..7]),flags:fields::<5>(&v[7..12]),old:fields::<11>(&v[12..23]),new:fields::<11>(&v[23..34]),receipt:fields::<11>(&v[34..45]),anchors:r.anchors,movement_hash:r.movement,movement_counts:r.mc,roots:r.roots,counts:r.counts,policy:r.policy,market_domain:e.market,state_versions:e.versions,state_commitments:e.states,transition_commitment:e.transition,state_salts:e.salts,transition_salt:e.transition_salt,q_nonzero:Field::from(v[45]),version_nonzero:Field::from(v[46]),quote_present:r.q,reserves:core::array::from_fn(|i|copy_note(&r.r[i])),actors:core::array::from_fn(|i|copy_note(&r.a[i])),change_present:r.change,private_blinding:r.blind,positions:r.positions,paths:r.paths};
    fs::write(out.join(format!("{}.json",r.label)),inputs.to_json().unwrap()).unwrap();fs::write(out.join(format!("{}.public.le",r.label)),bytes).unwrap();
}
#[test]
fn committed_joint_lifecycle(){
    let rows=records();let out=PathBuf::from(std::env::var_os("GHOST_C6_INPUTS").expect("fresh local inputs directory"));assert!(out.is_dir());
    let mut links=0;let mut good=0;let mut labels=Vec::new();let mut prev:Option<Envelope>=None;let mut digests=HashSet::new();
    for r in &rows{
        let e=envelope(r);let v=&r.v;
        if v[15]!=0{let p=prev.as_ref().unwrap();assert_eq!(p.market,e.market);assert_eq!(p.versions[1],e.versions[0]);assert_eq!(p.states[1],e.states[0]);assert_eq!(p.salts[1],e.salts[0]);links+=1;}
        assert!(digests.insert(to_bytes(&e.transition)));prev=Some(e.clone());
        if !SELECTED.contains(&v[15]){continue;}
        check!(r,&e).unwrap_or_else(|err|panic!("C6 fixture {}: {err:?}",r.label));good+=1;
        println!("GHOST C6 COMPILED PROGRESS {good}/21 {}",r.label);io::stdout().flush().unwrap();
        let i=match v[1]{200=>0,300=>1,400=>2,_=>unreachable!()};if v[15]==PROVE[i]{save_input(&out,r,&e);labels.push(r.label.clone());}
    }
    assert_eq!((links,good,digests.len()),(105,21,108));
    assert_eq!(labels.iter().map(String::as_str).collect::<Vec<_>>(),vec!["200-00-buy","300-26-buy","400-31-sell"]);fs::write(out.join("labels.txt"),labels.join("\n")+"\n").unwrap();
    let row=rows.iter().find(|r|r.label=="300-26-buy").unwrap();let e=envelope(row);
    for label in ["old_commitment","new_commitment","market_domain","state_version","state_salt","transition_salt","transition_commitment","receipt","request","reserve_policy","movement","root","economic_receipt_recommitted","membership_root_recommitted","output_blinding"]{
        let mut bad=(*row).clone();let mut b=e.clone();
        match label{"old_commitment"=>b.states[0]+=f(1),"new_commitment"=>b.states[1]+=f(1),"market_domain"=>b.market+=f(1),"state_version"=>b.versions[0]+=f(1),"state_salt"=>b.salts[0]+=f(1),"transition_salt"=>b.transition_salt+=f(1),"transition_commitment"=>b.transition+=f(1),"receipt"=>bad.v[35]+=1,"request"=>bad.v[5]+=1,"reserve_policy"=>bad.policy[0]+=f(1),"movement"=>bad.movement+=f(1),"root"=>bad.roots[0]+=f(1),"economic_receipt_recommitted"=>{bad.v[35]+=1;b=envelope(&bad);},"membership_root_recommitted"=>{bad.roots[0]+=f(1);b=envelope(&bad);},"output_blinding"=>bad.a[1].blinding+=f(1),_=>unreachable!()}
        match check!(&bad,&b){Ok(())=>panic!("invalid fixture accepted: {label}"),Err(err)=>assert!(format!("{err:?}").contains("witness does not satisfy the circuit"),"unexpected error: {err:?}")}
        println!("GHOST C6 CONSTRAINT REFUSAL {label}");io::stdout().flush().unwrap();
    }
    println!("GHOST C6 COMMITTED STATE LINKS MATCHED transitions=108 links=105 markets=3");
    println!("GHOST C6 COMPILED COMMITTED STATEMENTS MATCHED positives=21 negatives=15 proof_inputs=3 public_fields=38");
}
