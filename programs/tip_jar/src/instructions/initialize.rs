use anchor_lang::prelude::*;
use crate::constants::TIP_JAR_SEED;
use crate::state::TipJar;

pub fn initialize_handler(ctx: Context<Initialize>) -> Result<()> {
    let tip_jar = &mut ctx.accounts.tip_jar;

    tip_jar.owner = ctx.accounts.owner.key();
    tip_jar.total_tips = 0;
    tip_jar.bump = *ctx.bumps.get("tip_jar").unwrap();

    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = TipJar::LEN,
        seeds = [TIP_JAR_SEED, owner.key().as_ref()],
        bump
    )]
    pub tip_jar: Account<'info, TipJar>,

    pub system_program: Program<'info, System>,
}
