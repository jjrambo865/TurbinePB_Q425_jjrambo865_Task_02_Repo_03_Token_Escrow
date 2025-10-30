use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};
use crate::state::*;
use crate::events::*;

#[derive(Accounts)]
#[instruction(unlock_time: i64)]
pub struct InitializeEscrow<'info> {
    #[account(
        init,
        payer = depositor,
        space = Escrow::LEN,
        seeds = [b"escrow", mint.key().as_ref(), depositor.key().as_ref(), recipient.key().as_ref()],
        bump
    )]
    pub escrow: Account<'info, Escrow>,
    
    pub mint: Account<'info, Mint>,
    
    #[account(
        init,
        payer = depositor,
        seeds = [b"escrow_token", escrow.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = escrow,
    )]
    pub escrow_token_account: Account<'info, TokenAccount>,
    
    /// CHECK: This is the recipient address
    pub recipient: AccountInfo<'info>,
    
    #[account(mut)]
    pub depositor: Signer<'info>,
    
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn initialize_escrow(ctx: Context<InitializeEscrow>, unlock_time: i64) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;
    escrow.depositor = ctx.accounts.depositor.key();
    escrow.recipient = ctx.accounts.recipient.key();
    escrow.mint = ctx.accounts.mint.key();
    escrow.escrow_token_account = ctx.accounts.escrow_token_account.key();
    escrow.amount = 0;
    escrow.unlock_time = unlock_time;
    escrow.is_completed = false;
    escrow.bump = ctx.bumps.escrow;
    
    emit!(EscrowInitialized {
        escrow: ctx.accounts.escrow.key(),
        depositor: ctx.accounts.depositor.key(),
        recipient: ctx.accounts.recipient.key(),
        mint: ctx.accounts.mint.key(),
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    msg!("Escrow initialized with unlock time: {}", unlock_time);
    Ok(())
}