//! Read-only canonical market-configuration and genesis admission checks.
//! This module does not authenticate RPC observations, verify Groth16, write
//! accounts, mint tokens, derive signing authority, or move funds.
//! A future reviewed account initializer MUST obtain the observations from
//! the actual runtime accounts, verify the genesis proof with the approved
//! verifier, check the exact canonical root and unspent state, and enforce
//! single initialization. Nothing returned here is a spending permit.
#![forbid(unsafe_code)]

pub type Bytes32=[u8;32];
pub const PROFILE:u16=2;
pub const SUPPLY_RAW:u64=1_000_000_000_000_000;
pub const DECIMALS:u8=6;
pub const GENESIS_LOCK_BPS:u16=10_000;
pub const INITIAL_FDV_LAMPORTS:u64=30_000_000_000;
pub const GRADUATION_FDV_LAMPORTS:u64=420_000_000_000;
pub const GRADUATION_NET_LAMPORTS:u64=88_576_623_264;
pub const GRADUATION_BASE_RAW:u64=210_896_722_074_316;
pub const CREATOR_FEE_SHARE_BPS:u16=3_000;
pub const PLATFORM_FEE_SHARE_BPS:u16=7_000;
pub const GENESIS_FIELDS:usize=31;
pub const TRANSITION_FIELDS:usize=53;
const CLASSIC_TOKEN_PROGRAM:Bytes32=[6,221,246,225,215,101,161,147,217,203,225,70,206,235,121,172,28,180,133,237,95,91,55,145,58,140,245,133,126,255,0,169];
// Owner-provided public platform mint; identity is not verified by this module.
pub const PUBLIC_PRV_MINT:Bytes32=[227,167,241,50,12,123,197,240,225,226,242,143,72,20,51,8,39,177,111,15,106,76,225,63,9,24,183,117,5,15,125,246];
const SCALAR_MODULUS_BE:Bytes32=[48,100,78,114,225,49,160,41,184,80,69,182,129,129,88,93,40,51,232,72,121,185,112,145,67,225,245,147,240,0,0,1];
const ZERO:Bytes32=[0;32];

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Identity {
    pub deployment_domain:Bytes32,
    pub market_program:Bytes32,
    pub market_account:Bytes32,
    pub base_mint:Bytes32,
    pub native_program:Bytes32,
    pub native_tree:Bytes32,
    pub genesis_vk_sha256:Bytes32,
    pub transition_vk_sha256:Bytes32,
}
impl Identity {
    pub fn fields(self)->[Bytes32;8]{
        [self.deployment_domain,self.market_program,self.market_account,self.base_mint,
         self.native_program,self.native_tree,self.genesis_vk_sha256,self.transition_vk_sha256]
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Role {pub signing_key:Bytes32,pub nullifier_key_be:Bytes32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Config {
    pub identity:Identity,pub fee_bps:u16,pub reserve:Role,pub creator:Role,pub platform:Role,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Error { Identity, Tier, Role, PublicPlatformMint, MintAccount, MintAuthority, Supply, Decimals, Encoding, Binding, Head }
fn canonical_be(v:&Bytes32)->bool{*v<SCALAR_MODULUS_BE}
fn scalar_le(v:Bytes32)->Result<Bytes32,Error>{let mut b=v;b.reverse();if !canonical_be(&b){return Err(Error::Encoding)}Ok(v)}
fn nonzero_scalar_le(v:Bytes32)->Result<Bytes32,Error>{let x=scalar_le(v)?;if x==ZERO{return Err(Error::Head)}Ok(x)}
fn u64_field(n:u64)->Bytes32{let mut b=ZERO;b[..8].copy_from_slice(&n.to_le_bytes());b}
fn split_key(key:Bytes32)->[Bytes32;2]{
    let mut a=ZERO;let mut b=ZERO;a[..16].copy_from_slice(&key[..16]);b[..16].copy_from_slice(&key[16..]);[a,b]
}
impl Config {
    pub fn roles(self)->[Role;3]{[self.reserve,self.creator,self.platform]}
    pub fn validate(self)->Result<(),Error>{
        if !matches!(self.fee_bps,200|300|400){return Err(Error::Tier)}
        let ids=self.identity.fields();
        if ids.iter().any(|k|*k==ZERO)||ids[6]==ids[7]{return Err(Error::Identity)}
        // Account/program identities are separate; digest values are not
        // account keys and need not be compared to them.
        for i in 1..6{if ids[1..i].contains(&ids[i]){return Err(Error::Identity)}}
        if self.identity.base_mint==PUBLIC_PRV_MINT{return Err(Error::PublicPlatformMint)}
        let roles=self.roles();
        for (i,r) in roles.iter().enumerate(){
            if r.signing_key==ZERO||r.nullifier_key_be==ZERO||!canonical_be(&r.nullifier_key_be)
                ||ids[1..6].contains(&r.signing_key)
                ||roles[..i].iter().any(|p|p.signing_key==r.signing_key||p.nullifier_key_be==r.nullifier_key_be){
                return Err(Error::Role)
            }
        }
        Ok(())
    }
    /// Exact profile-v2 public prefix, each BN254 scalar in 32-byte LE form.
    /// Requires a valid descriptor; still not runtime account authentication.
    pub fn genesis_prefix(self)->Result<Vec<Bytes32>,Error>{
        self.validate()?;
        let mut out=vec![u64_field(PROFILE.into()),u64_field(self.fee_bps.into())];
        for id in self.identity.fields(){out.extend(split_key(id))}
        for role in self.roles(){
            out.extend(split_key(role.signing_key));let mut pk=role.nullifier_key_be;pk.reverse();out.push(pk);
        }
        debug_assert_eq!(out.len(),27);
        Ok(out)
    }
}
/// Raw classic SPL mint account view supplied by the caller. The caller must
/// establish account provenance and the observed commitment/finality level.
pub struct MintObservation<'a>{pub key:Bytes32,pub owner:Bytes32,pub executable:bool,pub data:&'a[u8]}
pub fn check_genesis_mint(config:Config,mint:MintObservation<'_>)->Result<(),Error>{
    config.validate()?;
    if mint.key!=config.identity.base_mint||mint.owner!=CLASSIC_TOKEN_PROGRAM||mint.executable||mint.data.len()!=82||mint.data[45]!=1{
        return Err(Error::MintAccount)
    }
    // COption tags are LE u32. A revoked COption need not zero its unused
    // pubkey body. Only exact tag zero (None) is accepted.
    if mint.data[..4]!=[0;4]||mint.data[46..50]!=[0;4]{return Err(Error::MintAuthority)}
    if u64::from_le_bytes(mint.data[36..44].try_into().unwrap())!=SUPPLY_RAW{return Err(Error::Supply)}
    if mint.data[44]!=DECIMALS{return Err(Error::Decimals)}
    Ok(())
}
/// A parsed, UNVERIFIED genesis public statement. This struct is never an
/// authorization: proof validity, root provenance, note unspent status and
/// runtime initialization uniqueness must be established separately.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct UnverifiedGenesis {
    pub base_anchor_le:Bytes32,pub root_le:Bytes32,pub count:u64,pub head_le:Bytes32,
}
pub fn parse_genesis_public(config:Config,statement:&[u8])->Result<UnverifiedGenesis,Error>{
    let prefix=config.genesis_prefix()?;
    if statement.len()!=GENESIS_FIELDS*32{return Err(Error::Encoding)}
    let mut fields=Vec::with_capacity(GENESIS_FIELDS);
    for f in statement.chunks_exact(32){fields.push(scalar_le(f.try_into().unwrap())?)}
    if fields[..27]!=prefix[..]{return Err(Error::Binding)}
    let count=fields[29];if count[8..].iter().any(|x|*x!=0){return Err(Error::Encoding)}
    let count=u64::from_le_bytes(count[..8].try_into().unwrap());
    if count==0||count>(1u64<<32){return Err(Error::Head)}
    Ok(UnverifiedGenesis{base_anchor_le:nonzero_scalar_le(fields[27])?,root_le:nonzero_scalar_le(fields[28])?,count,head_le:nonzero_scalar_le(fields[30])?})
}

fn read_u64_field(v:Bytes32)->Result<u64,Error>{
    if v[8..].iter().any(|b|*b!=0){return Err(Error::Encoding)}
    Ok(u64::from_le_bytes(v[..8].try_into().unwrap()))
}
fn read_key(a:Bytes32,b:Bytes32)->Result<Bytes32,Error>{
    if a[16..].iter().chain(b[16..].iter()).any(|x|*x!=0){return Err(Error::Encoding)}
    let mut key=ZERO;key[..16].copy_from_slice(&a[..16]);key[16..].copy_from_slice(&b[..16]);Ok(key)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Operation{Buy,Sell,Graduate,CreatorClaim,PlatformClaim}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct UnverifiedTransition{
    pub operation:Operation,pub old_version:u64,pub new_version:u64,
    pub old_head_le:Bytes32,pub new_head_le:Bytes32,
    pub transition_commitment_le:Bytes32,
}
/// Parse and bind the proposed transition to the caller's current head.
/// Does not verify a proof, authenticate a root, establish unspent status,
/// validate a native instruction, authorize signing or write a market account.
pub fn parse_transition_public(config:Config,current_version:u64,current_head_le:Bytes32,statement:&[u8])->Result<UnverifiedTransition,Error>{
    let prefix=config.genesis_prefix()?;
    if statement.len()!=TRANSITION_FIELDS*32{return Err(Error::Encoding)}
    let mut f=Vec::with_capacity(TRANSITION_FIELDS);
    for v in statement.chunks_exact(32){f.push(scalar_le(v.try_into().unwrap())?)}
    if f[..2]!=prefix[..2]||f[2..4]!=prefix[..2]||f[32..48]!=prefix[2..18]
        ||f[20..23]!=prefix[18..21]||f[26..32]!=prefix[21..27]{return Err(Error::Binding)}
    let trader=read_key(f[23],f[24])?;
    if trader==ZERO||f[25]==ZERO||config.identity.fields()[1..6].contains(&trader)
        ||config.roles().iter().any(|r|r.signing_key==trader){return Err(Error::Role)}
    let mut op=None;
    let ops=[Operation::Buy,Operation::Sell,Operation::Graduate,Operation::CreatorClaim,Operation::PlatformClaim];
    for (i,field) in f[4..9].iter().enumerate(){match read_u64_field(*field)?{
        0=>(),1 if op.is_none()=>op=Some(ops[i]),_=>return Err(Error::Binding),
    }}
    let operation=op.ok_or(Error::Binding)?;
    let old_version=read_u64_field(f[48])?;let new_version=read_u64_field(f[49])?;
    let old_head_le=nonzero_scalar_le(f[50])?;let new_head_le=nonzero_scalar_le(f[51])?;
    if old_version!=current_version||old_version.checked_add(1)!=Some(new_version)
        ||old_head_le!=current_head_le||old_head_le==new_head_le{return Err(Error::Head)}
    Ok(UnverifiedTransition{operation,old_version,new_version,old_head_le,new_head_le,transition_commitment_le:nonzero_scalar_le(f[52])?})
}

#[cfg(test)]
mod tests{
    use super::*;
    fn role(n:u8)->Role{let mut pk=ZERO;pk[31]=n;Role{signing_key:[n;32],nullifier_key_be:pk}}
    fn config(tier:u16)->Config{Config{identity:Identity{deployment_domain:[1;32],market_program:[2;32],market_account:[3;32],base_mint:[4;32],native_program:[5;32],native_tree:[6;32],genesis_vk_sha256:[7;32],transition_vk_sha256:[8;32]},fee_bps:tier,reserve:role(9),creator:role(10),platform:role(11)}}
    fn mint_bytes()->[u8;82]{let mut m=[0;82];m[36..44].copy_from_slice(&SUPPLY_RAW.to_le_bytes());m[44]=6;m[45]=1;m}
    fn check(c:Config,m:&[u8])->Result<(),Error>{check_genesis_mint(c,MintObservation{key:c.identity.base_mint,owner:CLASSIC_TOKEN_PROGRAM,executable:false,data:m})}
    fn statement(c:Config)->Vec<u8>{let mut f=c.genesis_prefix().unwrap();f.extend([u64_field(1),u64_field(2),u64_field(1),u64_field(3)]);f.concat()}
    #[test]fn all_fee_tiers(){for t in [200,300,400]{assert_eq!(check(config(t),&mint_bytes()),Ok(()));assert_eq!(parse_genesis_public(config(t),&statement(config(t))).unwrap().count,1)}assert_eq!(config(250).validate(),Err(Error::Tier));}
    #[test]fn supply_and_decimals(){let c=config(200);let mut m=mint_bytes();m[36]^=1;assert_eq!(check(c,&m),Err(Error::Supply));let mut m=mint_bytes();m[44]=9;assert_eq!(check(c,&m),Err(Error::Decimals));}
    #[test]fn revocation_and_account_shape(){let c=config(300);let mut m=mint_bytes();m[0]=1;assert_eq!(check(c,&m),Err(Error::MintAuthority));let mut m=mint_bytes();m[46]=1;assert_eq!(check(c,&m),Err(Error::MintAuthority));let m=mint_bytes();assert_eq!(check(c,&m[..81]),Err(Error::MintAccount));assert_eq!(check_genesis_mint(c,MintObservation{key:[99;32],owner:CLASSIC_TOKEN_PROGRAM,executable:false,data:&m}),Err(Error::MintAccount));assert_eq!(check_genesis_mint(c,MintObservation{key:c.identity.base_mint,owner:[99;32],executable:false,data:&m}),Err(Error::MintAccount));}
    #[test]fn no_duplicate_roles_or_prv(){let mut c=config(400);c.creator=c.reserve;assert_eq!(c.validate(),Err(Error::Role));let mut c=config(400);c.identity.base_mint=PUBLIC_PRV_MINT;assert_eq!(c.validate(),Err(Error::PublicPlatformMint));}
    #[test]fn exact_public_identity(){let c=config(200);let s=statement(c);for i in 0..8{let mut bad=s.clone();bad[(2+2*i+1)*32]^=1;assert_eq!(parse_genesis_public(c,&bad),Err(Error::Binding));}let mut b=c;b.identity.market_account=[21;32];assert_eq!(parse_genesis_public(b,&s),Err(Error::Binding));}
    #[test]fn invalid_head_fields(){let c=config(200);let mut s=statement(c);s[30*32..].fill(0);assert_eq!(parse_genesis_public(c,&s),Err(Error::Head));let mut s=statement(c);s[29*32..30*32].copy_from_slice(&u64_field((1u64<<32)+1));assert_eq!(parse_genesis_public(c,&s),Err(Error::Head));let mut s=statement(c);s[27*32..28*32].fill(255);assert_eq!(parse_genesis_public(c,&s),Err(Error::Encoding));}
    fn transition(c:Config)->Vec<u8>{
        let prefix=c.genesis_prefix().unwrap();let mut f=vec![ZERO;TRANSITION_FIELDS];
        f[..2].copy_from_slice(&prefix[..2]);f[2..4].copy_from_slice(&prefix[..2]);
        f[4]=u64_field(1);f[20..23].copy_from_slice(&prefix[18..21]);
        let t=split_key([12;32]);f[23]=t[0];f[24]=t[1];f[25]=u64_field(12);
        f[26..32].copy_from_slice(&prefix[21..27]);f[32..48].copy_from_slice(&prefix[2..18]);
        f[48]=u64_field(0);f[49]=u64_field(1);f[50]=u64_field(99);f[51]=u64_field(100);f[52]=u64_field(101);f.concat()
    }
    #[test]fn transition_market_and_head_binding(){
        let c=config(200);let s=transition(c);
        assert_eq!(parse_transition_public(c,0,u64_field(99),&s).unwrap().operation,Operation::Buy);
        assert_eq!(parse_transition_public(c,1,u64_field(99),&s),Err(Error::Head));
        let mut d=c;d.identity.market_account=[21;32];assert_eq!(parse_transition_public(d,0,u64_field(99),&s),Err(Error::Binding));
        let mut bad=s.clone();bad[32*26]^=1;assert_eq!(parse_transition_public(c,0,u64_field(99),&bad),Err(Error::Binding));
    }
    #[test]fn no_redemption_or_multiple_operations(){
        let c=config(200);let mut s=transition(c);s[32*4..32*9].fill(0);
        assert_eq!(parse_transition_public(c,0,u64_field(99),&s),Err(Error::Binding));
        s[32*4]=1;s[32*5]=1;assert_eq!(parse_transition_public(c,0,u64_field(99),&s),Err(Error::Binding));
    }

}
