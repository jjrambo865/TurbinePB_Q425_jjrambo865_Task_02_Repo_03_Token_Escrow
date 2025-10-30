use anchor_lang::prelude::*;

#[account]
pub struct Escrow {
    pub depositor: Pubkey,
    pub recipient: Pubkey,
    pub mint: Pubkey,
    pub escrow_token_account: Pubkey,
    pub amount: u64,
    pub unlock_time: i64,
    pub is_completed: bool,
    pub bump: u8,
}

impl Escrow {
    pub const LEN: usize = 8 + 32 + 32 + 32 + 32 + 8 + 8 + 1 + 1;
}