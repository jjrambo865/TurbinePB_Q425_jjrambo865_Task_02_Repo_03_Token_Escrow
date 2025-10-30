use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use anchor_spl::associated_token::AssociatedToken;
use crate::state::*;
use crate::events::*;
use crate::errors::*;

#[derive(Accounts)]
pub struct CompleteEscrow<'info> {
    #[account(
        mut,
        seeds = [b"escrow", mint.key().as_ref(), escrow.depositor.as_ref(), recipient.key().as_ref()],
        bump = escrow.bump,
        has_one = recipient,
        has_one = escrow_token_account,
    )]
    pub escrow: Account<'info, Escrow>,
    
    /// The mint account - needed for associated token
    pub mint: Account<'info, token::Mint>,
    
    #[account(mut)]
    pub escrow_token_account: Account<'info, TokenAccount>,
    
    #[account(
        init_if_needed,
        payer = recipient,
        associated_token::mint = mint,
        associated_token::authority = recipient,
    )]
    pub recipient_token_account: Account<'info, TokenAccount>,
    
    #[account(mut)]
    pub recipient: Signer<'info>,
    
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn complete_escrow(ctx: Context<CompleteEscrow>) -> Result<()> {
    let escrow = &ctx.accounts.escrow;
    
    require!(!escrow.is_completed, EscrowError::EscrowCompleted);
    require!(escrow.amount > 0, EscrowError::InsufficientBalance);
    
    let current_time = Clock::get()?.unix_timestamp;
    require!(current_time >= escrow.unlock_time, EscrowError::ConditionNotMet);
    
    let mint_key = ctx.accounts.mint.key();
    let depositor_key = escrow.depositor.key();
    let recipient_key = ctx.accounts.recipient.key();
    
    let seeds = &[
        b"escrow",
        mint_key.as_ref(),
        depositor_key.as_ref(),
        recipient_key.as_ref(),
        &[escrow.bump],
    ];
    let signer = &[&seeds[..]];
    
    let cpi_accounts = Transfer {
        from: ctx.accounts.escrow_token_account.to_account_info(),
        to: ctx.accounts.recipient_token_account.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    };
    
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);
    
    token::transfer(cpi_ctx, escrow.amount)?;
    
    let escrow = &mut ctx.accounts.escrow;
    let transferred_amount = escrow.amount;
    escrow.is_completed = true;
    
    emit!(EscrowCompleted {
        escrow: ctx.accounts.escrow.key(),
        recipient: ctx.accounts.recipient.key(),
        amount: transferred_amount,
        timestamp: current_time,
    });
    
    msg!("Escrow completed! Transferred {} tokens to recipient", transferred_amount);
    Ok(())
}