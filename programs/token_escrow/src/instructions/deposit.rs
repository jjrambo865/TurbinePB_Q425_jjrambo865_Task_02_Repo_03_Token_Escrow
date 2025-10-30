use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::events::*;
use crate::errors::*;

#[derive(Accounts)]
pub struct DepositTokens<'info> {
    #[account(
        mut,
        seeds = [b"escrow", escrow.mint.as_ref(), depositor.key().as_ref(), escrow.recipient.as_ref()],
        bump = escrow.bump,
        has_one = depositor,
        has_one = escrow_token_account,
    )]
    pub escrow: Account<'info, Escrow>,
    
    #[account(mut)]
    pub escrow_token_account: Account<'info, TokenAccount>,
    
    #[account(
        mut,
        token::authority = depositor,
        token::mint = escrow.mint,
    )]
    pub depositor_token_account: Account<'info, TokenAccount>,
    
    #[account(mut)]
    pub depositor: Signer<'info>,
    
    pub token_program: Program<'info, Token>,
}

pub fn deposit_tokens(ctx: Context<DepositTokens>, amount: u64) -> Result<()> {
    require!(!ctx.accounts.escrow.is_completed, EscrowError::EscrowCompleted);
    require!(amount > 0, EscrowError::InsufficientBalance);
    
    let cpi_accounts = Transfer {
        from: ctx.accounts.depositor_token_account.to_account_info(),
        to: ctx.accounts.escrow_token_account.to_account_info(),
        authority: ctx.accounts.depositor.to_account_info(),
    };
    
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    
    token::transfer(cpi_ctx, amount)?;
    
    let escrow = &mut ctx.accounts.escrow;
    escrow.amount += amount;
    
    emit!(TokensDeposited {
        escrow: ctx.accounts.escrow.key(),
        amount,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    msg!("Deposited {} tokens to escrow", amount);
    Ok(())
}