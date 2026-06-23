use anchor_lang::prelude::*;

use crate::{Tipjar, TIP_JAR_SEED};

#[derive(Accounts)]
pub struct Initialize<'info>{
    #[account(mut)]
    pub owner: Signer<'info>, 
    #[account(init, payer = owner, space = 8 + 32 + 8+1, seeds = [TIP_JAR_SEED, owner.key().as_ref()], bump)] //like find_prog_add()
    pub tip_jar: Account<'info, Tipjar>,
    pub system_program: Program<'info, System>,
}

pub fn handle_initialize(ctx: Context<Initialize>) -> Result<()>{
    let tip_jar = &mut ctx.accounts.tip_jar;
    tip_jar.owner = ctx.accounts.owner.key();
    tip_jar.total_tips = 0;
    tip_jar.bump = ctx.bumps.tip_jar;
    Ok(())
}
