use crate::{error::TipError, state::TipJar};
use anchor_lang::prelude::*;
use anchor_lang::system_program;

#[derive(Accounts)]
pub struct Tip<'info> {
    #[account(
        mut,
        seeds = [b"tip_jar", tip_jar.owner.as_ref()],
        bump = tip_jar.bump
    )]
    pub tip_jar: Account<'info, TipJar>,

    #[account(mut)]
    pub tipper: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Tip>, amount: u64) -> Result<()> {
    let cpi_context = CpiContext::new(
        ctx.accounts.system_program.key(),
        system_program::Transfer {
            from: ctx.accounts.tipper.to_account_info(),
            to: ctx.accounts.tip_jar.to_account_info(),
        },
    );
    system_program::transfer(cpi_context, amount)?;

    let tip_jar = &mut ctx.accounts.tip_jar;
    tip_jar.total_tips = tip_jar
        .total_tips
        .checked_add(amount)
        .ok_or(TipError::MathOverflow)?;

    Ok(())
}
