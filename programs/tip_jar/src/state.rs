use anchor_lang::prelude::*;

#[account]
pub struct TipJar{
    pub owner: Pubkey,
    pub total_tips: u64,
    pub bump: u8,
}

impl TipJar{
    pub const LEN: usize = 32 + 8 + 1 + 8;
}
//space calculation : 32 + 8  + 1 = 41 byte and 41+8 for discriminator = 49 bytes (Well I was confused about byte calculation took help from gpt lol :)