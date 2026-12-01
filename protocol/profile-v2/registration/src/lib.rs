//! Inactive descriptor registration only. No market, proof acceptance, custody,
//! reserve signer, token instructions, trading, activation or withdrawal.
use anchor_lang::prelude::*;
use crate::market_config::{check_genesis_mint, Config, Identity, MintObservation, Role};
pub mod market_config;

// Synthetic review identifier, NOT the existing market program address and
// not an established deployment identity. Never substitute for a reviewed ID.
declare_id!("4ACZ2cAxEfEG9AiBgLgTDPWQQMtpvXQkEaYQZj86Liur");

pub const DRAFT_SEED: &[u8] = b"ghost-pv2-draft";
pub const DRAFT_VERSION: u8 = 1;
pub const UNVERIFIED: u8 = 0;

#[program]
pub mod ghost_pv2_registration {
    use super::*;

    /// Register a non-authoritative proposal. The payer's signature attests
    /// only to submitting this record. It does not attest to token ownership,
    /// role control, reserve availability or proof validity.
    pub fn register(ctx: Context<Register>, descriptor: Descriptor) -> Result<()> {
        let config = descriptor.to_config();
        let mint = ctx.accounts.mint.to_account_info();
        let data = mint.try_borrow_data()?;
        check_genesis_mint(config, MintObservation {
            key: mint.key.to_bytes(), owner: mint.owner.to_bytes(),
            executable: mint.executable, data: &data[..],
        }).map_err(|_| error!(RegistrationError::InvalidMintOrDescriptor))?;
        // Never allow this registration-only program or its account to be
        // proposed as the actual market identity.
        require!(config.identity.market_program != crate::ID.to_bytes(),
                 RegistrationError::NotAMarket);
        require!(config.identity.market_account != ctx.accounts.draft.key().to_bytes(),
                 RegistrationError::NotAMarket);
        let draft = &mut ctx.accounts.draft;
        draft.version = DRAFT_VERSION;
        draft.status = UNVERIFIED;
        draft.bump = ctx.bumps.draft;
        draft.registrant = ctx.accounts.registrant.key();
        draft.descriptor = descriptor;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Register<'info> {
    #[account(mut)]
    pub registrant: Signer<'info>,
    /// CHECK: The existing classic SPL mint shape, owner, identity, supply,
    /// decimals and revoked authorities are validated by check_genesis_mint.
    pub mint: UncheckedAccount<'info>,
    // Per submitter, not a global mint registry. An unverified submitter
    // must not be able to reserve or squat a canonical market address.
    #[account(init, payer = registrant, space = 8 + Draft::LEN,
              seeds = [DRAFT_SEED, mint.key().as_ref(), registrant.key().as_ref()], bump)]
    pub draft: Account<'info, Draft>,
    pub system_program: Program<'info, System>,
}

/// Declaration order is intentionally explicit, and follows MARKET-ABI.md.
/// The digest fields and proposed identities are UNVERIFIED declarations.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq, Eq)]
pub struct Descriptor {
    pub deployment_domain: [u8;32],
    pub market_program: [u8;32],
    pub market_account: [u8;32],
    pub base_mint: [u8;32],
    pub native_program: [u8;32],
    pub native_tree: [u8;32],
    pub genesis_vk_sha256: [u8;32],
    pub transition_vk_sha256: [u8;32],
    pub fee_bps: u16,
    pub reserve_signing_key: [u8;32],
    pub reserve_nullifier_key_be: [u8;32],
    pub creator_signing_key: [u8;32],
    pub creator_nullifier_key_be: [u8;32],
    pub platform_signing_key: [u8;32],
    pub platform_nullifier_key_be: [u8;32],
}
impl Descriptor {
    pub const LEN: usize = 14 * 32 + 2;
    fn to_config(&self) -> Config {
        Config {
            identity: Identity {
                deployment_domain: self.deployment_domain,
                market_program: self.market_program,
                market_account: self.market_account,
                base_mint: self.base_mint,
                native_program: self.native_program,
                native_tree: self.native_tree,
                genesis_vk_sha256: self.genesis_vk_sha256,
                transition_vk_sha256: self.transition_vk_sha256,
            },
            fee_bps: self.fee_bps,
            reserve: Role { signing_key: self.reserve_signing_key, nullifier_key_be: self.reserve_nullifier_key_be },
            creator: Role { signing_key: self.creator_signing_key, nullifier_key_be: self.creator_nullifier_key_be },
            platform: Role { signing_key: self.platform_signing_key, nullifier_key_be: self.platform_nullifier_key_be },
        }
    }
}

#[account]
pub struct Draft {
    pub version: u8,
    pub status: u8,
    pub bump: u8,
    pub registrant: Pubkey,
    pub descriptor: Descriptor,
}
impl Draft {
    pub const LEN: usize = 3 + 32 + Descriptor::LEN;
}

#[error_code]
pub enum RegistrationError {
    #[msg("Mint or proposed descriptor failed registration checks")]
    InvalidMintOrDescriptor,
    #[msg("The registration program and draft account are not a market")]
    NotAMarket,
}

#[cfg(test)]
mod layout_tests {
    use super::*;
    #[test]
    fn serialized_descriptor_and_record_lengths() {
        let mut scalar = [0;32]; scalar[31] = 9;
        let mut creator = [0;32]; creator[31] = 10;
        let mut platform = [0;32]; platform[31] = 11;
        let desc = Descriptor {
            deployment_domain: [1;32], market_program: [2;32], market_account: [3;32], base_mint: [4;32],
            native_program: [5;32], native_tree: [6;32], genesis_vk_sha256: [7;32], transition_vk_sha256: [8;32],
            fee_bps: 200, reserve_signing_key: [9;32], reserve_nullifier_key_be: scalar,
            creator_signing_key: [10;32], creator_nullifier_key_be: creator,
            platform_signing_key: [11;32], platform_nullifier_key_be: platform,
        };
        assert_eq!(desc.to_config().validate(), Ok(()));
        let mut descriptor_bytes = Vec::new();
        desc.serialize(&mut descriptor_bytes).unwrap();
        assert_eq!(descriptor_bytes.len(), Descriptor::LEN);
        let d = Draft { version: DRAFT_VERSION, status: UNVERIFIED, bump: 254,
            registrant: Pubkey::new_from_array([12;32]), descriptor: desc };
        let mut bytes = Vec::new();
        d.try_serialize(&mut bytes).unwrap();
        assert_eq!(bytes.len(), 8 + Draft::LEN);
        assert_eq!(bytes[8], DRAFT_VERSION);
        assert_eq!(bytes[9], UNVERIFIED);
    }
}
