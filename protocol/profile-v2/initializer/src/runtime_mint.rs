//! Profile-v2 initializer component: validate the actual runtime mint account.
//! No account creation, proof verification, reserve authority, CPI, activation,
//! token movement or market state updates are implemented by this module.
//! The integration must supply AccountInfo values from the actual instruction
//! context, not construct them from an RPC response or caller-supplied bytes.

use anchor_lang::prelude::{AccountInfo, Pubkey};
use crate::market_config::{check_genesis_mint, Config, Error, MintObservation};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeMintError {
    ProgramIdentity,
    MarketIdentity,
    MintDataUnavailable,
    InvalidMintOrConfig(Error),
}

/// The account key and owner are read from the runtime AccountInfo. The mint
/// data borrow is fallible. Success means only that the mint and descriptor
/// pass these checks at this point in instruction execution. It does NOT mean
/// that reserves are funded, unspent, locked or proven, nor that the market
/// address is canonical or the caller is authorized to initialize it.
pub fn check_runtime_mint(
    executing_program_id: &Pubkey,
    intended_market: &AccountInfo<'_>,
    mint: &AccountInfo<'_>,
    config: Config,
) -> core::result::Result<(), RuntimeMintError> {
    if config.identity.market_program != executing_program_id.to_bytes() {
        return Err(RuntimeMintError::ProgramIdentity);
    }
    if config.identity.market_account != intended_market.key.to_bytes()
        || intended_market.executable
    {
        return Err(RuntimeMintError::MarketIdentity);
    }
    let data = mint.try_borrow_data()
        .map_err(|_| RuntimeMintError::MintDataUnavailable)?;
    check_genesis_mint(config, MintObservation {
        key: mint.key.to_bytes(),
        owner: mint.owner.to_bytes(),
        executable: mint.executable,
        data: &data[..],
    }).map_err(RuntimeMintError::InvalidMintOrConfig)
}
