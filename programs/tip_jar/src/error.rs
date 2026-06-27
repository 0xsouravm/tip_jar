use anchor_lang::prelude::*;

#[error_code]
pub enum TipJarError {
    #[msg("Only the owner can withdraw")]
    UnauthorizedWithdraw,
    #[msg("Arithmetic overflow occurred")]
    ArithmeticOverflow,
}
