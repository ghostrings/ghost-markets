// C14 fixed finite, synthetic ordinary-owner schedule. Host test only.
// This helper creates no signing relay, accepts no caller-supplied keys or transactions.
#[path="support/economics.rs"] mod economics;
use economics::{Action,FeeRole,Phase,Snapshot,State};

fn state_values(s:Snapshot)->Vec<u128>{
    vec![u128::from(s.phase==Phase::Curve),u128::from(s.phase==Phase::Ready),u128::from(s.phase==Phase::Pool),
        s.version.into(),s.base.into(),s.quote.into(),s.creator.into(),s.platform.into(),s.carry.into(),s.creator_paid,s.platform_paid]
}
struct ActorNote { created:usize, change:bool, role:usize, note:SppProofInputUtxo }
const OPS:[&str;10]=["buy","creator_claim","platform_claim","sell","buy","graduate","sell","buy","creator_claim","platform_claim"];
fn records()->Vec<Record>{
    let mut records=Vec::new();let mut tree=Tree::new();let mut spent=HashSet::new();
    // These are publicly known, local-only test identities. No wallet access.
    let keys:[ShieldedKeypair;4]=core::array::from_fn(|i|ShieldedKeypair::from_keypair(&Keypair::new_from_array([100+i as u8;32])).unwrap());
    let addr:[ShieldedAddress;4]=core::array::from_fn(|i|keys[i].shielded_address().unwrap());
    assert_eq!(addr.iter().map(|a|a.solana_address().unwrap()).collect::<HashSet<_>>().len(),4);
    let mut prior:[Option<SppProofInputUtxo>;2]=[Some(deposit(&keys[0],base(),economics::SUPPLY,&mut tree)),None];
    let mut actor_notes:Vec<ActorNote>=Vec::new();let mut econ=State::new(200).unwrap();
    let mut quote_funded=0u128;let mut funding_count=1usize;let mut reused=0usize;let mut movements=0usize;let mut graduates=0usize;let mut input_total=0usize;let mut output_total=0usize;
    for (i,line) in include_str!("../../reference/funded-vectors.csv").lines().skip(1).enumerate(){
        assert!(i<OPS.len());let row:Vec<_>=line.split(',').collect();assert_eq!(row.len(),50);assert_eq!(row[0].parse::<usize>().unwrap(),i);assert_eq!(row[1],OPS[i]);assert_eq!(row[2],"OK");
        let v:Vec<u128>=row[3..].iter().map(|x|x.parse().unwrap()).collect();let op=OPS[i];let old=econ.snapshot();assert_eq!(old.version,i as u64);
        assert_eq!(&v[..4],&[1,200,1,200]);assert_eq!(&v[12..23],state_values(old).as_slice());assert_eq!(v[4],i as u128);assert_eq!(v[6],0);
        let buy=op=="buy";let sell=op=="sell";let trade=buy||sell;let moving=op!="graduate";
        let role=match op{"buy"|"sell"|"graduate"=>1,"creator_claim"=>2,"platform_claim"=>3,_=>unreachable!()};
        let ai_asset=if sell{base()}else{Mint::SOL};let proceeds_asset=if buy{base()}else{Mint::SOL};
        let amount=match i{
            0=>16_964_710_308,
            4=>{let net=u128::from(economics::THRESHOLD-old.quote);u((net*10_000+9_799)/9_800)},
            1|8=>old.creator,
            2|9=>old.platform,
            5=>0,
            3|6|7=>{let source=match i{3=>0,6=>4,7=>6,_=>unreachable!()};let a=actor_notes.iter().find(|a|a.created==source&&!a.change).expect("earlier actor proceeds must exist");assert_eq!(a.role,1);assert_eq!(a.note.utxo.asset,ai_asset);a.note.utxo.amount},
            _=>unreachable!(),
        };
        assert_eq!(u(v[5]),amount,"Python and Rust schedule differ");
        let action=match op{"buy"=>Action::Buy{max_quote:amount,min_base:0},"sell"=>Action::Sell{max_base:amount,min_quote:0},"graduate"=>Action::Graduate,"creator_claim"=>Action::PreviewFeeClaim{role:FeeRole::Creator,amount},"platform_claim"=>Action::PreviewFeeClaim{role:FeeRole::Platform,amount},_=>unreachable!()};
        let (next,r)=econ.apply(i as u64,action).unwrap();let new=next.snapshot();
        let receipt:[u128;11]=[r.base_in,r.base_out,r.quote_in,r.quote_out,r.unused_base,r.unused_quote,r.fee,r.creator_delta,r.platform_delta,r.creator_claim,r.platform_claim].map(u128::from);
        assert_eq!(&v[23..34],state_values(new).as_slice());assert_eq!(&v[34..45],&receipt);
        if i==5{assert_eq!(old.phase,Phase::Ready);assert_eq!(new.phase,Phase::Pool);assert_eq!((old.base,old.quote),(new.base,new.quote));assert!(econ.apply(i as u64,Action::RedeemGenesis).is_err());}
        let am=amounts(&v);assert_eq!(prior[0].as_ref().unwrap().utxo.amount,am[0]);assert_eq!(prior[1].as_ref().map(|n|n.utxo.amount).unwrap_or(0),am[1]);
        let ai=match i{
            0|4=>{assert!(buy);funding_count+=1;quote_funded+=u128::from(amount);Some(deposit(&keys[1],Mint::SOL,amount,&mut tree))},
            3|6|7=>{let source=match i{3=>0,6=>4,7=>6,_=>unreachable!()};let j=actor_notes.iter().position(|a|a.created==source&&!a.change).unwrap();let a=actor_notes.remove(j);assert_eq!(a.role,1);assert_eq!(a.note.utxo.amount,amount);reused+=1;Some(a.note)},
            _=>None,
        };
        let root0=tree.root();let count0=tree.count();let(p0,w0)=path(&tree,prior[0].as_ref());let(p1,w1)=path(&tree,prior[1].as_ref());
        let mut after=prior.clone();let mut proceeds=None;let mut change=None;let mut blind=f(0);let mut movement=f(0);let mut mc=[f(0);2];
        if moving{
            let mut ins=Vec::new();if trade{ins.push(prior[0].as_ref().unwrap().clone());}if let Some(n)=&prior[1]{ins.push(n.clone());}if let Some(n)=&ai{ins.push(n.clone());}
            assert!(!ins.is_empty());for n in &ins{assert_eq!(tree.node(0,n.leaf_index as usize),n.utxo_hash);assert!(spent.insert(n.nullifier),"fixed fixture note reused");}
            let specs=[(base(),if trade{am[2]}else{0},0usize),(Mint::SOL,am[3],0),(proceeds_asset,u(receipt[1]+receipt[3]),role),(ai_asset,u(receipt[4]+receipt[5]),role)];
            let nonzero=specs.iter().filter(|s|s.1>0).count();
            for asset in [base(),Mint::SOL]{let a:u128=ins.iter().filter(|n|n.utxo.asset==asset).map(|n|n.utxo.amount as u128).sum();let b:u128=specs.iter().filter(|n|n.0==asset).map(|n|n.1 as u128).sum();assert_eq!(a,b,"SDK funding must conserve both assets");}
            let sender=if trade{1}else{0};let payer=addr[sender].solana_address().unwrap();let mut signers=vec![addr[0].solana_address().unwrap()];if trade{signers.push(payer);}
            let seed=to_bytes(&f(470_000+i as u64));let first=ins[0].nullifier;
            let mut t=ConfidentialTransaction::from_proof_inputs_compact(ins.clone(),payer).unwrap().with_blinding_seed(seed).unwrap().with_output_tree_id(0).unwrap().with_transaction_signers(&signers);
            for &(asset,amount,owner) in &specs{if amount!=0{t.add_output_utxo(SppProofOutputUtxo::new(asset,amount,addr[owner]).unwrap()).unwrap();}}
            let shape=canonical_shape(ins.len(),nonzero).unwrap();t.pad_utxos_with_empty_outputs(shape,&addr[sender]).unwrap();
            let tx=t.finalize(&addr[sender]).unwrap();assert!(tx.interface_transfers().is_empty());assert_eq!(tx.output_tree_id(),0);
            assert_eq!(&tx.input_utxos()[..ins.len()],ins.as_slice());assert!(tx.input_utxos()[ins.len()..].iter().all(|n|n.is_dummy()&&n.is_compact()));assert!(tx.output_utxos()[nonzero..].iter().all(|n|n.is_dummy()&&n.compact));
            let output_seed=derive_output_blinding_seed(&first,&seed).unwrap();let mut j=0;let mut oh=Vec::new();
            if trade{after[0]=None;}after[1]=None;
            for (slot,&(asset,amount,owner)) in specs.iter().enumerate(){
                if amount==0{continue;}
                let o=&tx.output_utxos()[j];assert_eq!(o.amount,amount);assert_eq!(o.asset,asset);assert!(o.owner_address.as_ref()==Some(&addr[owner]));assert!(o.ring_program_id.is_none());assert_eq!(o.blinding,derive_transact_output_blinding(&first,&output_seed,j as u32).unwrap());
                let n=opening(&keys[owner],asset,amount,tree.count() as u64,o.blinding);assert_eq!(n.utxo_hash,o.hash(0).unwrap());assert_eq!(tree.append(from_bytes(&n.utxo_hash).unwrap()) as u64,n.leaf_index);oh.push(n.utxo_hash);
                match slot{0=>after[0]=Some(n),1=>after[1]=Some(n),2=>proceeds=Some(n),3=>change=Some(n),_=>unreachable!()};j+=1;
            }
            assert_eq!(j,nonzero);assert_eq!(&tx.output_hashes().unwrap()[..nonzero],oh.as_slice());
            let ih:Vec<_>=ins.iter().map(|n|n.utxo_hash).collect();let b=tx.private_tx_blinding().unwrap();assert_eq!(b,derive_private_tx_blinding(&first,&seed).unwrap());
            let digest=tx.padding_independent_private_tx_hash().unwrap();assert_eq!(digest,PrivateTxHash::new(&ih,&oh,&b).hash().unwrap());blind=from_bytes(&b).unwrap();movement=from_bytes(&digest).unwrap();assert_ne!(movement,f(0));mc=[f(ins.len() as u64),f(nonzero as u64)];movements+=1;input_total+=ins.len();output_total+=nonzero;
        }else{graduates+=1;assert_eq!(tree.root(),root0);assert_eq!(tree.count(),count0);}
        assert_eq!(after[0].as_ref().unwrap().utxo.amount,am[2]);assert_eq!(after[1].as_ref().map(|n|n.utxo.amount).unwrap_or(0),am[3]);
        let(p2,w2)=path(&tree,after[0].as_ref());let(p3,w3)=path(&tree,after[1].as_ref());
        let r=[circuit_open(prior[0].as_ref(),&addr[0],base()),circuit_open(prior[1].as_ref(),&addr[0],Mint::SOL),circuit_open(after[0].as_ref(),&addr[0],base()),circuit_open(after[1].as_ref(),&addr[0],Mint::SOL)];
        let a=[circuit_open(ai.as_ref(),&addr[role],ai_asset),circuit_open(proceeds.as_ref(),&addr[role],proceeds_asset),circuit_open(change.as_ref(),&addr[role],ai_asset)];
        let anchors=[anchor(prior[0].as_ref()),anchor(prior[1].as_ref()),anchor(after[0].as_ref()),anchor(after[1].as_ref())];let q=[f(u64::from(am[1]>0)),f(u64::from(am[3]>0))];
        let change_present=f(u64::from(change.is_some()));
        if let Some(n)=proceeds{actor_notes.push(ActorNote{created:i,change:false,role,note:n});}if let Some(n)=change{actor_notes.push(ActorNote{created:i,change:true,role,note:n});}
        let mut live=HashSet::new();for n in after.iter().flatten().chain(actor_notes.iter().map(|a|&a.note)){assert!(live.insert(n.nullifier));assert!(!spent.contains(&n.nullifier));assert_eq!(tree.node(0,n.leaf_index as usize),n.utxo_hash);}
        assert_eq!(live.len()+spent.len(),tree.count(),"every created fixture note must be live or consumed");
        let outside_base:u128=actor_notes.iter().filter(|a|a.note.utxo.asset==base()).map(|a|a.note.utxo.amount as u128).sum();let outside_quote:u128=actor_notes.iter().filter(|a|a.note.utxo.asset==Mint::SOL).map(|a|a.note.utxo.amount as u128).sum();
        assert_eq!(u128::from(am[2])+outside_base,u128::from(economics::SUPPLY),"no extra base funding");assert_eq!(u128::from(am[3])+outside_quote,quote_funded);
        let label=format!("200-{:02}-{}",i,op);
        records.push(Record{v:v.clone(),label,policy:policy_for(&addr),r,a,anchors,q,movement,mc,change:change_present,blind,roots:[root0,tree.root()],counts:[f(count0 as u64),f(tree.count() as u64)],positions:[p0,p1,p2,p3],paths:[w0,w1,w2,w3]});
        prior=after;econ=next;
        println!("GHOST C14 FUNDED SDK STEP {}/10 {}",i+1,op);io::stdout().flush().unwrap();
    }
    let last=econ.snapshot();assert_eq!(last.phase,Phase::Pool);assert_eq!((last.version,last.creator,last.platform),(10,0,0));assert_eq!((records.len(),funding_count,reused,movements,graduates),(10,3,3,9,1));assert_eq!(quote_funded,107_349_019_762);assert_eq!(last.base,217_699_502_772_014);assert_eq!(last.quote,85_808_737_554);assert_eq!((last.creator_paid,last.platform_paid),(1_574_212_329,3_673_162_101));
    assert_eq!(tree.count(),funding_count+output_total);assert_eq!(spent.len(),input_total);
    println!("GHOST C14 FINITE FUNDED SDK LIFECYCLE MATCHED transitions=10 movements=9 funding_events=3 reused_actor_outputs=3 base_units=1000000000000000 quote_lamports=107349019762 outstanding_fee_liabilities=0 scope=SDK_FIXTURE_ONLY release=BLOCKED");records
}
