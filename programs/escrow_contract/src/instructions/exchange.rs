use anchor_lang::prelude::*;
use anchor_spl::token::{self, CloseAccount, Token, TokenAccount, Transfer};

use crate::errors::EscrowError;
use crate::state::EscrowAccount;

#[derive(Accounts)]
pub struct Exchange<'info> {
    /// The taker executing the exchange
    #[account(mut)]
    pub taker: Signer<'info>,

    /// The initializer who created the escrow (receives rent back)
    /// CHECK: This is validated against the escrow account's stored initializer
    #[account(
        mut,
        constraint = initializer.key() == escrow_account.initializer @ EscrowError::InvalidInitializer
    )]
    pub initializer: AccountInfo<'info>,

    /// The taker's token account holding the tokens to send to initializer
    #[account(
        mut,
        constraint = taker_token_account.owner == taker.key() @ EscrowError::InvalidOwner,
        constraint = taker_token_account.mint == escrow_account.taker_mint @ EscrowError::InvalidMint,
        constraint = taker_token_account.amount >= escrow_account.taker_amount @ EscrowError::InsufficientFunds
    )]
    pub taker_token_account: Account<'info, TokenAccount>,

    /// The taker's token account to receive the escrowed tokens
    #[account(
        mut,
        constraint = taker_receive_token_account.owner == taker.key() @ EscrowError::InvalidOwner,
        constraint = taker_receive_token_account.mint == escrow_account.initializer_mint @ EscrowError::InvalidMint
    )]
    pub taker_receive_token_account: Account<'info, TokenAccount>,

    /// The initializer's token account to receive taker's tokens
    #[account(
        mut,
        constraint = initializer_receive_token_account.key() == escrow_account.initializer_receive_token_account @ EscrowError::InvalidTokenAccount
    )]
    pub initializer_receive_token_account: Account<'info, TokenAccount>,

    /// The escrow account PDA
    #[account(
        mut,
        seeds = [
            EscrowAccount::ESCROW_SEED,
            escrow_account.initializer.as_ref(),
            escrow_account.escrow_seed.to_le_bytes().as_ref()
        ],
        bump = escrow_account.escrow_bump,
        close = initializer
    )]
    pub escrow_account: Account<'info, EscrowAccount>,

    /// The vault token account holding the escrowed tokens
    #[account(
        mut,
        seeds = [
            EscrowAccount::VAULT_SEED,
            escrow_account.key().as_ref()
        ],
        bump = escrow_account.vault_bump,
        constraint = vault.amount >= escrow_account.initializer_amount @ EscrowError::InsufficientVaultBalance
    )]
    pub vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<Exchange>) -> Result<()> {
    let escrow_account = &ctx.accounts.escrow_account;

    // Build signer seeds for the escrow PDA
    let initializer_key = escrow_account.initializer;
    let escrow_seed = escrow_account.escrow_seed.to_le_bytes();
    let escrow_bump = escrow_account.escrow_bump;

    let seeds: &[&[u8]] = &[
        EscrowAccount::ESCROW_SEED,
        initializer_key.as_ref(),
        escrow_seed.as_ref(),
        &[escrow_bump],
    ];
    let signer_seeds = &[&seeds[..]];

    // Transfer tokens from taker to initializer
    let transfer_to_initializer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.taker_token_account.to_account_info(),
            to: ctx.accounts.initializer_receive_token_account.to_account_info(),
            authority: ctx.accounts.taker.to_account_info(),
        },
    );

    token::transfer(transfer_to_initializer_ctx, escrow_account.taker_amount)?;

    // Transfer tokens from vault to taker
    let transfer_to_taker_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.vault.to_account_info(),
            to: ctx.accounts.taker_receive_token_account.to_account_info(),
            authority: ctx.accounts.escrow_account.to_account_info(),
        },
        signer_seeds,
    );

    token::transfer(transfer_to_taker_ctx, escrow_account.initializer_amount)?;

    // Close the vault token account
    let close_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        CloseAccount {
            account: ctx.accounts.vault.to_account_info(),
            destination: ctx.accounts.initializer.to_account_info(),
            authority: ctx.accounts.escrow_account.to_account_info(),
        },
        signer_seeds,
    );

    token::close_account(close_ctx)?;

    msg!("Exchange completed successfully");
    msg!("Taker sent: {} tokens", escrow_account.taker_amount);
    msg!("Taker received: {} tokens", escrow_account.initializer_amount);

    Ok(())
}