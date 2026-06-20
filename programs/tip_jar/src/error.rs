use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Arithmetic overflow")]
    Overflow,

    #[msg("Only the owner can withdraw funds")]
    Unauthorized,

    #[msg("Insufficient funds in tip jar")]
    InsufficientFunds,
}