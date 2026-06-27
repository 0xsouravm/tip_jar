use anchor_lang::prelude::*;
use crate::state::TipJar;

pub fn handler(ctx: Context<Initialize>) -> Result<()> {
    let tip_jar = &mut ctx.accounts.tip_jar;
    tip_jar.owner = ctx.accounts.owner.key();
    tip_jar.total_tips = 0;
    tip_jar.bump = ctx.bumps.tip_jar;
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + TipJar::LEN,
        seeds = [b"tip_jar", owner.key().as_ref()],
        bump
    )]
    pub tip_jar: Account<'info, TipJar>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}
