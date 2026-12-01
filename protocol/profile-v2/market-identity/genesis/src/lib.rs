//! GHOST market-bound genesis relation, profile v2.
//! Proves the canonical zero-version economic opening and a full-supply
//! reserve note at the supplied root. It does NOT prove actual SPL issuance,
//! mint authority revocation, unspent status, or authenticated ledger roots.
//! No spending, signatures, or account creation. Never deploy.
use xark::{circuit, Field, Private, Public, require_eq};
use spr_circuit::{require, poseidon, protocol::Utxo};
fn f(n: u64) -> Field { Field::from(n) }
fn supply() -> Field { f(1_000_000_000_000_000) }
fn r64(x: Field) { require_eq(Field::from_bits::<64>(x.to_bits::<64>()), x); }
fn r128(x: Field) { require_eq(Field::from_bits::<128>(x.to_bits::<128>()), x); }
fn bit(x: Field) { require_eq(x * (x - f(1)), f(0)); }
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
/// Initial state must be Curve, version zero, full base supply, zero
/// real SOL principal, zero fees/claims/carry, and no quote reserve note.
/// The authenticated initializer must enforce one-time initialization and
/// bind the actual market/mint/tree/verifier identities before acceptance.
#[circuit]
pub fn market_genesis(
    config: Public<[Field;2]>, market_identity: Public<[Field;16]>,
    roles: Public<[Field;9]>, base_anchor: Public<Field>,
    root: Public<Field>, count: Public<Field>, head: Public<Field>,
    salt: Private<Field>, reserve: Private<Utxo>,
    position: Private<Field>, path: Private<[Field;32]>,
) {
    check_config(config); check_identity(market_identity);
    for i in 0..3 { check_role([roles[3*i],roles[3*i+1],roles[3*i+2]]); }
    require(salt!=f(0)); require(head!=f(0)); require(root!=f(0));
    let mint=[market_identity[6],market_identity[7]];
    let reserve_role=[roles[0],roles[1],roles[2]];
    backing(&reserve,mint,supply(),f(1),base_anchor,reserve_role);
    membership(base_anchor,f(1),root,count,position,path);
    let initial=[f(1),f(0),f(0),f(0),supply(),f(0),f(0),f(0),f(0),f(0),f(0)];
    require_eq(head,state_commitment(market_identity,config,roles,initial,[base_anchor,f(0)],salt));
}
