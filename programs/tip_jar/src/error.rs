use anchor_lang::prelude::*;

#[error_code]
pub enum TipJarError {
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("Unauthorized")]
    Unauthorized,
}