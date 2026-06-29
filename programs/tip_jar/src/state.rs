use anchor_lang::prelude::*;

#[account]
pub struct TipJar {
    pub owner: Pubkey,

    pub total_tips: u64,

    pub bump: u8,
}

impl TipJar {
    pub const SPACE: usize = 8  // Anchor discriminator
        + 32                    // owner: Pubkey
        + 8                     // total_tips: u64
        + 1;                    // bump: u8
}