use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("Invalid amount provided. Amount must be greater than zero.")]
    InvalidAmount,

    #[msg("Unauthorized access. Only the initializer can perform this action.")]
    Unauthorized,

    #[msg("Invalid token account owner.")]
    InvalidOwner,

    #[msg("Invalid token mint.")]
    InvalidMint,

    #[msg("Invalid token account.")]
    InvalidTokenAccount,

    #[msg("Invalid initializer account.")]
    InvalidInitializer,

    #[msg("Insufficient funds in the account.")]
    InsufficientFunds,

    #[msg("Insufficient balance in the vault.")]
    InsufficientVaultBalance,

    #[msg("Escrow has already been completed or cancelled.")]
    EscrowAlreadyClosed,

    #[msg("Numerical overflow occurred.")]
    Overflow,
}