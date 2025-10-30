use anchor_lang::prelude::*;

pub mod errors;
pub mod events;
pub mod state;
pub mod instructions;

use instructions::*;

declare_id!("FEvA7bXmCGTHigU57SqTau4EdUMUnQrKzuuDbTdcMWME");

#[program]
pub mod token_escrow {
    use super::*;

    pub fn initialize_escrow(ctx: Context<InitializeEscrow>, unlock_time: i64) -> Result<()> {
        instructions::initialize_escrow(ctx, unlock_time)
    }

    pub fn deposit_tokens(ctx: Context<DepositTokens>, amount: u64) -> Result<()> {
        instructions::deposit_tokens(ctx, amount)
    }

    pub fn complete_escrow(ctx: Context<CompleteEscrow>) -> Result<()> {
        instructions::complete_escrow(ctx)
    }
}