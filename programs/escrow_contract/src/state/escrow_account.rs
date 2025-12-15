use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct EscrowAccount {
    /// The initializer who created the escrow
    pub initializer: Pubkey,
    /// The mint of the token the initializer is offering
    pub initializer_mint: Pubkey,
    /// The mint of the token the initializer wants to receive
    pub taker_mint: Pubkey,
    /// The amount of tokens the initializer is offering
    pub initializer_amount: u64,
    
    /// The amount of tokens the initializer expects to receive
    pub taker_amount: u64,
    /// The initializer's token account to receive taker's tokens
    pub initializer_receive_token_account: Pubkey,
    /// Seed used to derive the escrow PDA
    pub escrow_seed: u64,
    
    /// Bump seed for the escrow account PDA
    pub escrow_bump: u8,
    
    /// Bump seed for the vault token account PDA
    pub vault_bump: u8,
}

impl EscrowAccount {
    pub const ESCROW_SEED: &'static [u8] = b"escrow";
    pub const VAULT_SEED: &'static [u8] = b"vault";
}