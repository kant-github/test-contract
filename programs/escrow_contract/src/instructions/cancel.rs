use anchor_lang::prelude::*;
use anchor_spl::token::{self, CloseAccount, Token, TokenAccount, Transfer};

use crate::errors::EscrowError;
use crate::state::EscrowAccount;

#[derive(Accounts)]
pub struct Cancel<'info> {
    /// The initializer who created the escrow (must be signer to cancel)
    #[account(mut)]
    pub initializer: Signer<'info>,

    /// The initializer's token account to receive back the escrowed tokens
    #[account(
        mut,
        constraint = initializer_token_account.owner == initializer.key() @ EscrowError::InvalidOwner,
        constraint = initializer_token_account.mint == escrow_account.initializer_mint @ EscrowError::InvalidMint
    )]
    pub initializer_token_account: Account<'info, TokenAccount>,

    /// The escrow account PDA
    #[account(
        mut,
        seeds = [
            EscrowAccount::ESCROW_SEED,
            initializer.key().as_ref(),
            escrow_account.escrow_seed.to_le_bytes().as_ref()
        ],
        bump = escrow_account.escrow_bump,
        constraint = escrow_account.initializer == initializer.key() @ EscrowError::Unauthorized,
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
        bump = escrow_account.vault_bump
    )]
    pub vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<Cancel>) -> Result<()> {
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

    // Transfer tokens from vault back to initializer
    let vault_balance = ctx.accounts.vault.amount;

    if vault_balance > 0 {
        let transfer_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.initializer_token_account.to_account_info(),
                authority: ctx.accounts.escrow_account.to_account_info(),
            },
            signer_seeds,
        );

        token::transfer(transfer_ctx, vault_balance)?;
    }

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

    msg!("Escrow cancelled successfully");
    msg!("Tokens returned to initializer: {}", vault_balance);

    Ok(())
}