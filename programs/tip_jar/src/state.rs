use anchor_lang::prelude::*;

#[account]
pub struct TipJar {
    pub owner: Pubkey,    // who owns this jar
    pub total_tips: u64,  // running total of lamports tipped
    pub bump: u8,         // canonical bump
}

impl TipJar {
    pub const LEN: usize = 32 + 8 + 1; // Pubkey + u64 + u8
}
