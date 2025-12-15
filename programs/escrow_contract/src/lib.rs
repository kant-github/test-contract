use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use errors::*;
pub use instructions::*;
pub use state::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod escrow_contract {
    use super::*;

    /// Initialize a new escrow account
    /// The initializer deposits tokens they want to exchange
    pub fn initialize(
        ctx: Context<Initialize>,
        escrow_seed: u64,
        initializer_amount: u64,
        taker_amount: u64,
    ) -> Result<()> {
        instructions::initialize::handler(ctx, escrow_seed, initializer_amount, taker_amount)
    }

    /// Cancel an existing escrow
    /// Only the initializer can cancel and reclaim their tokens
    pub fn cancel(ctx: Context<Cancel>) -> Result<()> {
        instructions::cancel::handler(ctx)
    }

    /// Execute the exchange
    /// The taker provides their tokens and receives the initializer's tokens
    pub fn exchange(ctx: Context<Exchange>) -> Result<()> {
        instructions::exchange::handler(ctx)
    }
}