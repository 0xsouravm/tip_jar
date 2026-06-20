use anchor_lang::prelude::*;

#[error_code]
pub enum TipError {
    #[msg("Math operation overflowed.")]
    MathOverflow,
    #[msg("You are not authorized to withdraw from this jar.")]
    Unauthorized,
    #[msg("Not enough lamports in the tip jar.")]
    InsufficientFunds,
}
