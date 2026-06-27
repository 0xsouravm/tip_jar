use anchor_lang::prelude::*;
use crate::state::TipJar;
use crate::error::TipJarError;

pub fn handler(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    require!(
        ctx.accounts.owner.key() == ctx.accounts.tip_jar.owner,
        TipJarError::UnauthorizedWithdraw
    );

    // Transfer from PDA to owner
    **ctx.accounts.tip_jar.to_account_info().try_borrow_mut_lamports()? -= amount;
    **ctx.accounts.owner.to_account_info().try_borrow_mut_lamports()? += amount;

    Ok(())
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"tip_jar", owner.key().as_ref()],
        bump = tip_jar.bump
    )]
    pub tip_jar: Account<'info, TipJar>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}
