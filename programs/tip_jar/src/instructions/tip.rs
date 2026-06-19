use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, transfer, Transfer};

use crate::{error::ErrorCode, TipJar, TIP_JAR_SEED};

#[derive(Accounts)]
pub struct Tip<'info> {
    #[account(
        mut,
        seeds = [TIP_JAR_SEED, tip_jar.owner.as_ref()],
        bump = tip_jar.bump
    )]
    pub tip_jar: Account<'info, TipJar>,
    #[account(mut)]
    pub tipper: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub(crate) fn handler(ctx: Context<Tip>, amount: u64) -> Result<()> {
    transfer(
        CpiContext::new(
            system_program::ID,
            Transfer {
                from: ctx.accounts.tipper.to_account_info(),
                to: ctx.accounts.tip_jar.to_account_info(),
            },
        ),
        amount,
    )?;

    let tip_jar = &mut ctx.accounts.tip_jar;
    tip_jar.total_tips = tip_jar
        .total_tips
        .checked_add(amount)
        .ok_or(ErrorCode::ArithmeticOverflow)?;

    Ok(())
}
