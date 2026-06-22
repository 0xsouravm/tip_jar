use anchor_lang::prelude::*;

#[account]
pub struct TipJar {
    /// The owner of this tip jar
    pub owner: Pubkey,

    /// Total lamports ever tipped into this jar
    pub total_tips: u64,

    /// PDA bump
    pub bump: u8,
}

impl TipJar {
    pub const LEN: usize =
        8 +     // Anchor discriminator
        32 +    // Pubkey
        8 +     // total_tips
        1;      // bump
}