use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("Invalid escrow authority")]
    InvalidAuthority,
    #[msg("Condition not met")]
    ConditionNotMet,
    #[msg("Escrow already completed")]
    EscrowCompleted,
    #[msg("Invalid recipient")]
    InvalidRecipient,
    #[msg("Insufficient escrow balance")]
    InsufficientBalance,
}