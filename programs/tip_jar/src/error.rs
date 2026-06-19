use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,
    #[msg("The tip jar does not have enough withdrawable lamports")]
    InsufficientFunds,
}
