use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::TipJar;
use crate::constants::TIP_JAR_SEED;
use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct Tip<'info> {
    #[account(mut)]
    pub tipper: Signer<'info>,

    #[account(
        mut,
        seeds = [TIP_JAR_SEED, tip_jar.owner.as_ref()],
        bump = tip_jar.bump
    )]
    pub tip_jar: Account<'info, TipJar>,

    pub system_program: Program<'info, System>,
}

pub(crate) fn handler(ctx: Context<Tip>, amount: u64) -> Result<()> {
    require!(amount > 0, ErrorCode::ZeroAmount);

    let cpi_ctx = CpiContext::new(
        ctx.accounts.system_program.to_account_info().key(),
        system_program::Transfer {
            from: ctx.accounts.tipper.to_account_info(),
            to:   ctx.accounts.tip_jar.to_account_info(),
        },
    );
    system_program::transfer(cpi_ctx, amount)?;

    let jar_key = ctx.accounts.tip_jar.key();
    let jar = &mut ctx.accounts.tip_jar;
    jar.total_tips = jar
        .total_tips
        .checked_add(amount)
        .ok_or(ErrorCode::Overflow)?;

    msg!(
        "Tip received: {} lamports. New total_tips: {}. Jar: {}.",
        amount,
        jar.total_tips,
        jar_key,
    );

    Ok(())
}