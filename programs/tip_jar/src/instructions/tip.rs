use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

use crate::{
    constants::SEED,
    error::ErrorCode,
    state::TipJar,
};

#[derive(Accounts)]
pub struct Tip<'info> {
    #[account(mut)]
    pub tipper: Signer<'info>,

    #[account(
        mut,
        seeds = [
            SEED,
            tip_jar.owner.as_ref()
        ],
        bump = tip_jar.bump
    )]
    pub tip_jar: Account<'info, TipJar>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Tip>, amount: u64) -> Result<()> {

    let cpi_accounts = Transfer {
        from: ctx.accounts.tipper.to_account_info(),
        to: ctx.accounts.tip_jar.to_account_info(),
    };

    let cpi_ctx = CpiContext::new(
        ctx.accounts.system_program.key(),
        cpi_accounts,
    );

    transfer(cpi_ctx, amount)?;

    let tip_jar = &mut ctx.accounts.tip_jar;

    tip_jar.total_tips = tip_jar
        .total_tips
        .checked_add(amount)
        .ok_or(ErrorCode::Overflow)?;

    Ok(())
}