use anchor_lang::prelude::*;
use crate::state::TipJar;
use crate::constants::TIP_JAR_SEED;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = TipJar::SPACE,
        seeds = [TIP_JAR_SEED, owner.key().as_ref()],
        bump
    )]
    pub tip_jar: Account<'info, TipJar>,

    pub system_program: Program<'info, System>,
}

pub(crate) fn handler(ctx: Context<Initialize>) -> Result<()> {
    let jar = &mut ctx.accounts.tip_jar;

    jar.owner = ctx.accounts.owner.key();

    jar.total_tips = 0;

    jar.bump = ctx.bumps.tip_jar;

    let jar_key = ctx.accounts.tip_jar.key();
    let jar = &mut ctx.accounts.tip_jar;

    msg!(
        "TipJar initialized. Owner: {}. PDA: {}.",
        jar.owner,
        jar_key,
    );

    Ok(())
}