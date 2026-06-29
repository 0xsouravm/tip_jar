use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Only the owner can withdraw from this jar")]
    Unauthorized,

    #[msg("Arithmetic overflow: total_tips counter would exceed u64::MAX")]
    Overflow,

    #[msg("Amount must be greater than zero")]
    ZeroAmount,

    #[msg("Insufficient funds: jar does not hold enough lamports")]
    InsufficientFunds,
}