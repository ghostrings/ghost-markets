//! GHOST market-bound transition relation, profile v2.
//! Unreviewed circuit source candidate. No authenticated account reads,
//! native proof verification, signing, or settlement. Never deploy.
use xark::{circuit, Field, Private, Public, require_eq};

fn f(n: u64) -> Field { Field::from(n) }
fn k() -> Field { Field::from(34_792_899_406_792_899_408_300_000u128) }
fn supply() -> Field { f(1_000_000_000_000_000) }
fn vb() -> Field { f(76_923_076_900_000) }
fn vq() -> Field { f(32_307_692_307) }
fn threshold() -> Field { f(88_576_623_264) }
fn grad_base() -> Field { f(210_896_722_074_316) }
fn r64(x: Field) { require_eq(Field::from_bits::<64>(x.to_bits::<64>()), x); }
fn r128(x: Field) { require_eq(Field::from_bits::<128>(x.to_bits::<128>()), x); }
fn bit(x: Field) { require_eq(x * (x - f(1)), f(0)); }

// [curve, ready, pool, version, base, quote, creator_due, platform_due,
//  carry_tenths, creator_paid, platform_paid]. The economic state openings are private in the C6 entry.
fn state(x: [Field; 11]) {
    let one = f(1); let z = f(0);
    bit(x[0]); bit(x[1]); bit(x[2]);
    require_eq(x[0] + x[1] + x[2], one);
    for i in 3..9 { r64(x[i]); }
    r128(x[9]); r128(x[10]);
    r64(x[4] - one); r64(supply() - x[4]);
    r64(f(9) - x[8]);
    r64(x[5] + x[6] + x[7]);
    let creator = x[6] + x[9];
    let platform = x[7] + x[10];
    r128(creator); r128(platform); r128(creator + platform);
    require_eq(f(10)*creator + x[8], f(3)*(creator + platform));
    r64(x[0]*(threshold() - one - x[5]));
    require_eq(x[1]*(x[5] - threshold()), z);
    require_eq(x[1]*(x[4] - grad_base()), z);
    r64(x[2]*(x[5] - one));
    // Canonical curve inventory: base+VB = ceil(K/(quote+VQ)).
    // Products bounded by u64 * approximately 2^51, not by the field modulus.
    let curve_like = x[0] + x[1];
    r128(curve_like*((x[4]+vb())*(x[5]+vq()) - k()));
    r128(curve_like*(k()-one-(x[4]+vb()-one)*(x[5]+vq())));
}

/// Economic arithmetic helper. Both auxiliary bits are derived from the supplied state.
/// Config = [candidate profile version (1), fee tier bps]. No authenticated identity.
/// request=[expected_version, max_input_or_claim_amount, min_output]
/// flags=[buy,sell,graduate,creator_claim,platform_claim]; no redemption opcode.
/// receipt=[base_in,base_out,quote_in,quote_out,unused_base,unused_quote,fee,
///          creator_delta,platform_delta,creator_claim,platform_claim].
/// This checks ONE proposed arithmetic transition, not state authenticity or custody.
fn check_economic_transition(
    old_config: Public<[Field; 2]>, new_config: Public<[Field; 2]>, request: Private<[Field; 3]>, flags: Public<[Field; 5]>,
    old: Private<[Field; 11]>, new: Private<[Field; 11]>,
    receipt: Private<[Field; 11]>, q_nonzero: Private<Field>, version_nonzero: Private<Field>,
) {
    let z=f(0); let one=f(1);
    // Immutable relation profile and fee tier; not market authentication.
    require_eq(old_config[0], f(2));
    require_eq(new_config[0], old_config[0]);
    require_eq(new_config[1], old_config[1]);
    let tier = old_config[1];
    let b=flags[0]; let s=flags[1]; let g=flags[2]; let c=flags[3]; let p=flags[4];
    let trade=b+s; let claim=c+p;
    for i in 0..5 { bit(flags[i]); }
    require_eq(b+s+g+c+p,one);
    require_eq((tier-f(200))*(tier-f(300))*(tier-f(400)),z);
    for i in 0..3 { r64(request[i]); }
    for i in 0..11 { r64(receipt[i]); }
    state(old); state(new);
    // Version zero denotes canonical initial accounting state, not a funded account.
    bit(version_nonzero);
    require_eq(old[3]*(one-version_nonzero),z);
    r64(old[3]-version_nonzero);
    let initial=one-version_nonzero;
    require_eq(initial*(old[0]-one),z);
    require_eq(initial*(old[4]-supply()),z);
    for i in 5..11 { require_eq(initial*old[i],z); }

    bit(q_nonzero);
    require_eq(new[5]*(one-q_nonzero),z); r64(new[5]-q_nonzero);
    require_eq(request[0],old[3]); require_eq(new[3],old[3]+one);
    // One-way graduation; claims preserve the phase; trades unavailable in Ready.
    require_eq(trade*old[1],z);
    require_eq(g*(one-old[1]),z);
    require_eq(new[2],old[2]+g);
    require_eq(claim*(new[1]-old[1]),z);
    require_eq(s*new[1],z);
    require_eq(g*request[1],z); require_eq((g+claim)*request[2],z);
    r64(claim*(request[1]-one));
    // Inactive receipt entries must be zero.
    require_eq((one-s)*receipt[0],z);
    require_eq((one-b)*receipt[1],z);
    require_eq((one-b)*receipt[2],z);
    require_eq((one-s-claim)*receipt[3],z);
    require_eq((one-s)*receipt[4],z);
    require_eq((one-b)*receipt[5],z);
    require_eq((one-trade)*receipt[6],z);
    require_eq((one-c)*receipt[9],z); require_eq((one-p)*receipt[10],z);
    // Input caps and minimum outputs. A curve sell may return unused base.
    require_eq(b*(receipt[2]+receipt[5]-request[1]),z);
    require_eq(s*(receipt[0]+receipt[4]-request[1]),z);
    r64(b*(receipt[1]-one)); r64(b*(receipt[1]-request[2]));
    r64(b*(receipt[2]-receipt[6]-one));
    r64(s*(receipt[0]-one)); r64(s*(receipt[3]-one)); r64(s*(receipt[3]-request[2]));
    r64(s*(supply()-old[4]-request[1]));
    require_eq(old[2]*(receipt[4]+receipt[5]),z);
    require_eq(b*old[0]*new[0]*receipt[5],z);
    // Quote-denominated ceil fee. Both inequalities are integer bounded.
    let gross=receipt[2]+s*(receipt[3]+receipt[6]);
    r64(gross);
    let fee_slack=receipt[6]*f(10_000)-gross*tier;
    r64(fee_slack); r64(f(9999)-fee_slack);
    require_eq(receipt[7]+receipt[8],receipt[6]);
    require_eq(f(3)*receipt[6]+old[8],f(10)*receipt[7]+new[8]);
    // Principal transitions and per-category fee liability/payment updates.
    require_eq(claim*(receipt[3]-request[1]),z);
    require_eq(c*(receipt[9]-request[1]),z);
    require_eq(p*(receipt[10]-request[1]),z);
    require_eq(new[4]+receipt[1],old[4]+receipt[0]);
    require_eq(new[5]+s*(receipt[3]+receipt[6]),old[5]+b*(receipt[2]-receipt[6]));
    require_eq(new[6]+receipt[9],old[6]+receipt[7]);
    require_eq(new[7]+receipt[10],old[7]+receipt[8]);
    require_eq(new[9],old[9]+receipt[9]); require_eq(new[10],old[10]+receipt[10]);
    require_eq(old[5]+old[6]+old[7]+receipt[2],new[5]+new[6]+new[7]+receipt[3]);
    // Terminal buy uses the least gross input that reaches the canonical endpoint.
    r128(b*old[0]*new[1]*(f(10_000)*(receipt[2]-receipt[6])-one-(receipt[2]-one)*(f(10_000)-tier)));
    // Curve sell maximality: if some quote remains, one more lamport of gross
    // output would require more base than the request allows.
    r128(s*old[0]*q_nonzero*(k()-one-(old[4]+request[1]+vb())*(new[5]+vq()-one)));
    // Exact ceiling rounding of the post-graduation constant-product swap.
    let prior_k=old[4]*old[5]; let next_k=new[4]*new[5];
    r128(trade*old[2]*(next_k-prior_k));
    r128(b*old[2]*(prior_k-one-(new[4]-one)*new[5]));
    r128(s*old[2]*(prior_k-one-new[4]*(new[5]-one)));
}


// Public identifiers must be authenticated outside the circuit.
// These note openings do not establish native ledger inclusion or spend authority.
use spr_circuit::{require, protocol::Utxo};
// Same two little-endian limbs as the V45 circuit's key_limbs helper.
fn key_limbs(bytes: &[u8;32]) -> [Field;2] {
    let mut out = [f(0);2];
    for i in 0..16 { out[0]=out[0]*f(256)+Field::from(bytes[15-i]); out[1]=out[1]*f(256)+Field::from(bytes[31-i]); }
    out
}
fn fixture_owner(note: &Utxo, who: [Field;3]) {
    let limbs=key_limbs(note.owner.key().bytes());
    require_eq(limbs[0],who[0]); require_eq(limbs[1],who[1]);
    require_eq(note.owner.nullifier_pk(),who[2]);
}
fn backing(note: &Utxo, asset: [Field;2], amount: Field, present: Field, anchor: Field, who: [Field;3]) {
    let one=f(1); let z=f(0);
    bit(present);
    require_eq(amount*(one-present), z);
    r64(amount-present);
    require_eq(Field::from(note.amount), amount);
    require_eq(Field::from(note.domain), Field::from(Utxo::default().domain));
    require_eq(Field::from(note.tree_id), z);
    require_eq(Field::from(note.owner.key().tag()), f(0x53));
    fixture_owner(note,who);
    let limbs=key_limbs(&note.asset);
    require_eq(limbs[0],asset[0]); require_eq(limbs[1],asset[1]);
    require_eq(note.data_hash,z);
    require_eq(note.ring_program_id,z);
    require_eq(note.ring_data_hash,z);
    // Canonical unused metadata in this test; do not treat it as authenticated.
    require_eq(note.meta.nullifier,z);
    require_eq(Field::from(note.meta.latest_tree_id),z);
    require_eq(Field::from(note.meta.has_latest_tree_id),z);
    // A zero amount is an absent abstract slot, never an actual native dummy note.
    require_eq((one-present)*note.blinding,z);
    require(present*note.blinding+(one-present)!=z);
    let h=note.hash().unwrap();
    require(present*h+(one-present)!=z);
    require_eq(anchor,present*h);
}

/// Synthetic reserve snapshot backing. Four openings: old base, old quote,
/// new base, new quote. Public anchors use zero to represent an absent slot.
/// This is not a native transaction hash or evidence of membership/spend authority.
fn check_reserve_backing(
    old_config: Public<[Field; 2]>, new_config: Public<[Field; 2]>, request: Private<[Field; 3]>, flags: Public<[Field; 5]>,
    old: Private<[Field; 11]>, new: Private<[Field; 11]>, receipt: Private<[Field; 11]>,
    anchors: Public<[Field; 4]>, q_nonzero: Private<Field>, version_nonzero: Private<Field>,
    quote_present: Private<[Field;2]>, notes: Private<[Utxo;4]>, who: [Field;3], mint: [Field;2],
) {
    check_economic_transition(old_config,new_config,request,flags,old,new,receipt,q_nonzero,version_nonzero);
    backing(&notes[0],mint,old[4],f(1),anchors[0],who);
    backing(&notes[1],[f(0);2],old[5]+old[6]+old[7],quote_present[0],anchors[1],who);
    backing(&notes[2],mint,new[4],f(1),anchors[2],who);
    backing(&notes[3],[f(0);2],new[5]+new[6]+new[7],quote_present[1],anchors[3],who);
    // In this restricted fixture, graduation is an accounting-only phase change.
    // Claims and graduation leave the base reserve opening unchanged.
    require_eq((flags[2]+flags[3]+flags[4])*(anchors[2]-anchors[0]),f(0));
    require_eq(flags[2]*(anchors[3]-anchors[1]),f(0));
}


// H5-N2: fixture-only receipt to movement-commitment agreement.
// Combined with N1 membership below; never a native transaction or a signing policy.
use spr_circuit::{nonzero_hash_chain, poseidon};

// Public identities; not authenticated account configuration.
// A zero slot is an abstract absence, not an SDK dummy note or proof input.
fn actor_commitment(note: &Utxo, role: [Field;3], asset: [Field;2], amount: Field, present: Field) -> Field {
    let z=f(0); let one=f(1);
    bit(present);
    require_eq(amount*(one-present),z);
    r64(amount-present);
    require_eq(Field::from(note.amount),amount);
    require_eq(Field::from(note.domain),Field::from(Utxo::default().domain));
    require_eq(Field::from(note.tree_id),z);
    require_eq(Field::from(note.owner.key().tag()),f(0x53));
    fixture_owner(note,role);
    let limbs=key_limbs(&note.asset);
    require_eq(limbs[0],asset[0]); require_eq(limbs[1],asset[1]);
    require_eq(note.data_hash,z); require_eq(note.ring_data_hash,z); require_eq(note.ring_program_id,z);
    require_eq(note.meta.nullifier,z);
    require_eq(Field::from(note.meta.latest_tree_id),z);
    require_eq(Field::from(note.meta.has_latest_tree_id),z);
    require_eq((one-present)*note.blinding,z);
    require(present*note.blinding+(one-present)!=z);
    let h=note.hash().unwrap();
    require(present*h+(one-present)!=z);
    present*h
}

// H5-N3: exact N1 fixture membership helper, sharing N2 reserve anchors.
const PATH_DEPTH: usize = 32;

fn membership(anchor: Field, present: Field, root: Field, count: Field,
              position: Field, siblings: [Field; PATH_DEPTH]) {
    let one=f(1); let z=f(0);
    // Counts/positions are supplied by the synthetic harness. They are NOT
    // authenticated ledger state. A full depth-32 tree has 2^32 leaves.
    r64(count); r64(f(4_294_967_296)-count);
    let bits=position.to_bits::<PATH_DEPTH>();
    require_eq(Field::from_bits::<PATH_DEPTH>(bits),position);
    require_eq((one-present)*position,z);
    r64(present*(count-one-position));
    let mut h=anchor;
    for level in 0..PATH_DEPTH {
        let sibling=siblings[level];
        require_eq((one-present)*sibling,z);
        let d=bits[level];
        // Little-endian position bits: zero means the current node is left.
        let left=h+d*(sibling-h);
        let right=sibling+d*(h-sibling);
        h=poseidon(&[left,right]).unwrap();
    }
    // The absent quote slot has no claimed membership and a zero path.
    require_eq(present*(h-root),z);
}

/// Joint unsigned SDK fixture movement and reserve-membership statement. Reserve openings and economic receipts
/// are constrained together with fixture-root paths. No authenticated ledger or spend authorization.
/// Slots (before omitting zeros):
/// inputs = [old base on trade, old quote on trade/claim, actor input on trade]
/// outputs = [new base on trade, new quote on trade/claim, actor proceeds, actor change]
/// Graduation has no movement in this particular fixture and uses a zero sentinel.
// Market profile v2. These public values are claims until an authenticated
// market record and the pinned verifier/native accounts check them.
// Identity: eight exact 32-byte values, each encoded in two little-endian
// 128-bit field limbs. No truncation or field reduction of addresses.
fn check_identity(identity: [Field;16]) {
    for i in 0..8 {
        r128(identity[2*i]); r128(identity[2*i+1]);
        require(identity[2*i]+identity[2*i+1]!=f(0));
    }
}
fn check_role(role: [Field;3]) {
    r128(role[0]); r128(role[1]);
    require(role[0]+role[1]!=f(0)); require(role[2]!=f(0));
}
fn check_config(config: [Field;2]) {
    require_eq(config[0],f(2));
    let tier=config[1];
    require_eq((tier-f(200))*(tier-f(300))*(tier-f(400)),f(0));
}
fn identity_hash(identity: [Field;16]) -> Field {
    let a=poseidon(&[identity[0],identity[1],identity[2],identity[3],
                    identity[4],identity[5],identity[6],identity[7]]).unwrap();
    let b=poseidon(&[identity[8],identity[9],identity[10],identity[11],
                    identity[12],identity[13],identity[14],identity[15]]).unwrap();
    poseidon(&[f(470100),a,b]).unwrap()
}
// Persistent roles: reserve, creator, platform. The transaction-specific
// trader is intentionally excluded from the persistent market commitment.
fn market_config_hash(identity: [Field;16], config: [Field;2], roles: [Field;9]) -> Field {
    let role_hash=poseidon(&roles).unwrap();
    // 10,000 bps lock is an immutable relation profile, not a balance
    // of LP tokens. Neither circuit supports a liquidity redemption action.
    poseidon(&[f(470101),identity_hash(identity),config[0],config[1],f(10_000),role_hash]).unwrap()
}
fn state_commitment(identity: [Field;16], config: [Field;2], roles: [Field;9],
                    state: [Field;11], anchors: [Field;2], salt: Field) -> Field {
    let cfg=market_config_hash(identity,config,roles);
    let values=poseidon(&state).unwrap();
    poseidon(&[f(470102),cfg,values,anchors[0],anchors[1],salt]).unwrap()
}
fn statement_commitment(config_hash: Field, versions: [Field;2], states: [Field;2],
                        request: [Field;3], flags: [Field;5], receipt: [Field;11],
                        movement: Field, counts: [Field;2], roots: [Field;2], mc: [Field;2],
                        policy: [Field;12], salt: Field) -> Field {
    let ctx=poseidon(&[movement,counts[0],counts[1],roots[0],roots[1],mc[0],mc[1],policy[3],policy[4],policy[5]]).unwrap();
    let details=poseidon(&[poseidon(&request).unwrap(),poseidon(&flags).unwrap(),poseidon(&receipt).unwrap()]).unwrap();
    poseidon(&[f(470103),config_hash,versions[0],versions[1],states[0],states[1],ctx,details,salt]).unwrap()
}

#[circuit]
pub fn reserve_joint_transition(
    old_config: Public<[Field;2]>, new_config: Public<[Field;2]>, request: Private<[Field;3]>, flags: Public<[Field;5]>,
    old: Private<[Field;11]>, new: Private<[Field;11]>, receipt: Private<[Field;11]>,
    anchors: Public<[Field;4]>, movement_hash: Public<Field>, movement_counts: Public<[Field;2]>,
    roots: Public<[Field;2]>, counts: Public<[Field;2]>,
    policy: Public<[Field;12]>,
    market_identity: Public<[Field;16]>, state_versions: Public<[Field;2]>,
    state_commitments: Public<[Field;2]>, transition_commitment: Public<Field>,
    state_salts: Private<[Field;2]>, transition_salt: Private<Field>,
    q_nonzero: Private<Field>, version_nonzero: Private<Field>, quote_present: Private<[Field;2]>,
    reserves: Private<[Utxo;4]>, actors: Private<[Utxo;3]>, change_present: Private<Field>, private_blinding: Private<Field>,
    positions: Private<[Field;4]>, paths: Private<[[Field;32];4]>,
) {
    // Commit to exactly the same state openings used by the original C1 constraints.
    check_identity(market_identity); check_config(old_config); check_config(new_config);
    for i in 0..4 { check_role([policy[i*3],policy[i*3+1],policy[i*3+2]]); }
    let roles=[policy[0],policy[1],policy[2],policy[6],policy[7],policy[8],policy[9],policy[10],policy[11]];
    let mint=[market_identity[6],market_identity[7]];
    let cfg_hash=market_config_hash(market_identity,old_config,roles);
    require_eq(state_versions[0],old[3]); require_eq(state_versions[1],new[3]);
    require(state_salts[0]!=f(0)); require(state_salts[1]!=f(0));
    require(state_salts[0]!=state_salts[1]); require(transition_salt!=f(0));
    require(state_commitments[0]!=f(0)); require(state_commitments[1]!=f(0));
    require(transition_commitment!=f(0));
    require_eq(state_commitments[0],state_commitment(market_identity,old_config,roles,old,[anchors[0],anchors[1]],state_salts[0]));
    require_eq(state_commitments[1],state_commitment(market_identity,new_config,roles,new,[anchors[2],anchors[3]],state_salts[1]));
    require_eq(transition_commitment,statement_commitment(cfg_hash,state_versions,state_commitments,request,flags,receipt,movement_hash,counts,roots,movement_counts,policy,transition_salt));
    // Public role policy: reserve, current trader, creator, platform; each is two signing-key limbs and a nullifier public key.
    // This parameter is not authenticated market configuration and grants no authority.
    check_reserve_backing(old_config,new_config,request,flags,old,new,receipt,anchors,q_nonzero,version_nonzero,quote_present,reserves,[policy[0],policy[1],policy[2]],mint);
    let z=f(0); let one=f(1);
    let b=flags[0]; let s=flags[1]; let g=flags[2]; let c=flags[3]; let p=flags[4];
    let trade=b+s; let moving=one-g;
    let role=[(trade+g)*policy[3]+c*policy[6]+p*policy[9],
              (trade+g)*policy[4]+c*policy[7]+p*policy[10],
              (trade+g)*policy[5]+c*policy[8]+p*policy[11]];
    // User supplies the requested input, and gets any unused amount back.
    // Claims consume no user input; only the quote reserve changes.
    let input=actor_commitment(&actors[0],role,[mint[0]*s,mint[1]*s],trade*request[1],trade);
    let proceeds=actor_commitment(&actors[1],role,[mint[0]*b,mint[1]*b],receipt[1]+receipt[3],moving);
    let change=actor_commitment(&actors[2],role,[mint[0]*s,mint[1]*s],receipt[4]+receipt[5],change_present);
    require_eq(g*change_present,z);
    let old_quote=moving*quote_present[0]; let new_quote=moving*quote_present[1];
    require_eq(movement_counts[0],trade+old_quote+trade);
    require_eq(movement_counts[1],trade+new_quote+moving+change_present);
    let ih=[trade*anchors[0],old_quote*anchors[1],input];
    let oh=[trade*anchors[2],new_quote*anchors[3],proceeds,change];
    // SDK nonzero-chain convention; address creation omitted in this fixture.
    // The host fixture uses the SDK-derived blinding. This circuit checks the hash, not native nullifier derivation.
    require_eq(g*private_blinding,z);
    require(moving*private_blinding+g!=z);
    let digest=poseidon(&[nonzero_hash_chain(&ih).unwrap(),nonzero_hash_chain(&oh).unwrap(),z,private_blinding]).unwrap();
    require_eq(movement_hash,moving*digest);
    require(moving*movement_hash+g!=z);
    // Same anchors as the economic and movement checks above.
    membership(anchors[0],f(1),roots[0],counts[0],positions[0],paths[0]);
    membership(anchors[1],quote_present[0],roots[0],counts[0],positions[1],paths[1]);
    membership(anchors[2],f(1),roots[1],counts[1],positions[2],paths[2]);
    membership(anchors[3],quote_present[1],roots[1],counts[1],positions[3],paths[3]);
    r64(counts[1]-counts[0]);
    // Liquidity-lock policy: no LP redemption is in the one-hot operation set.
    // Fee claims and graduation cannot move reserve principal. Legitimate
    // swaps may exchange principal only by the retained economic constraints.
    require_eq((flags[2]+flags[3]+flags[4])*(new[4]-old[4]),f(0));
    require_eq((flags[2]+flags[3]+flags[4])*(new[5]-old[5]),f(0));
    // Accounting-only graduation; no tree change.
    require_eq(flags[2]*(roots[1]-roots[0]),f(0));
    require_eq(flags[2]*(counts[1]-counts[0]),f(0));
    // Unchanged slots retain their position in this synthetic append history.
    require_eq((flags[2]+flags[3]+flags[4])*(positions[2]-positions[0]),f(0));
    require_eq(flags[2]*(positions[3]-positions[1]),f(0));
}
