use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

use crate::errors::EscrowError;
use crate::state::EscrowAccount;

#[derive(Accounts)]
#[instruction(escrow_seed: u64)]
pub struct Initialize<'info> {
    /// The initializer creating the escrow
    #[account(mut)]
    pub initializer: Signer<'info>,

    /// The mint of the token the initializer is offering
    pub initializer_mint: Account<'info, Mint>,

    /// The mint of the token the initializer wants to receive
    pub taker_mint: Account<'info, Mint>,

    /// The initializer's token account holding the tokens to escrow
    #[account(
        mut,
        constraint = initializer_token_account.owner == initializer.key() @ EscrowError::InvalidOwner,
        constraint = initializer_token_account.mint == initializer_mint.key() @ EscrowError::InvalidMint
    )]
    pub initializer_token_account: Account<'info, TokenAccount>,

    /// The initializer's token account to receive taker's tokens
    #[account(
        constraint = initializer_receive_token_account.owner == initializer.key() @ EscrowError::InvalidOwner,
        constraint = initializer_receive_token_account.mint == taker_mint.key() @ EscrowError::InvalidMint
    )]
    pub initializer_receive_token_account: Account<'info, TokenAccount>,

    /// The escrow account PDA
    #[account(
        init,
        payer = initializer,
        space = 8 + EscrowAccount::INIT_SPACE,
        seeds = [
            EscrowAccount::ESCROW_SEED,
            initializer.key().as_ref(),
            escrow_seed.to_le_bytes().as_ref()
        ],
        bump
    )]
    pub escrow_account: Account<'info, EscrowAccount>,

    /// The vault token account PDA to hold escrowed tokens
    #[account(
        init,
        payer = initializer,
        seeds = [
            EscrowAccount::VAULT_SEED,
            escrow_account.key().as_ref()
        ],
        bump,
        token::mint = initializer_mint,
        token::authority = escrow_account
    )]
    pub vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(
    ctx: Context<Initialize>,
    escrow_seed: u64,
    initializer_amount: u64,
    taker_amount: u64,
) -> Result<()> {
    require!(initializer_amount > 0, EscrowError::InvalidAmount);
    require!(taker_amount > 0, EscrowError::InvalidAmount);

    let escrow_account = &mut ctx.accounts.escrow_account;

    // Store escrow state
    escrow_account.initializer = ctx.accounts.initializer.key();
    escrow_account.initializer_mint = ctx.accounts.initializer_mint.key();
    escrow_account.taker_mint = ctx.accounts.taker_mint.key();
    escrow_account.initializer_amount = initializer_amount;
    escrow_account.taker_amount = taker_amount;
    escrow_account.initializer_receive_token_account = ctx.accounts.initializer_receive_token_account.key();
    escrow_account.escrow_seed = escrow_seed;
    escrow_account.escrow_bump = ctx.bumps.escrow_account;
    escrow_account.vault_bump = ctx.bumps.vault;

    // Transfer tokens from initializer to vault
    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.initializer_token_account.to_account_info(),
            to: ctx.accounts.vault.to_account_info(),
            authority: ctx.accounts.initializer.to_account_info(),
        },
    );

    token::transfer(transfer_ctx, initializer_amount)?;

    msg!("Escrow initialized successfully");
    msg!("Initializer: {}", escrow_account.initializer);
    msg!("Initializer amount: {}", initializer_amount);
    msg!("Taker amount expected: {}", taker_amount);

    Ok(())
}