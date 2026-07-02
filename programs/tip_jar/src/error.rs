use anchor_lang::prelude::*;

#[error_code]
pub enum TipJarError {
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Overflow")]
    Overflow,
    #[msg("Insufficient funds")]
    InsufficientFunds,
}