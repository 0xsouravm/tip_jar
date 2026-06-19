use anchor_lang::prelude::*;

use crate::{error::ErrorCode, TipJar, TIP_JAR_SEED};

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        has_one = owner,
        seeds = [TIP_JAR_SEED, owner.key().as_ref()],
        bump = tip_jar.bump
    )]
    pub tip_jar: Account<'info, TipJar>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

pub(crate) fn handler(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let minimum_balance = Rent::get()?.minimum_balance(TipJar::SPACE);
    let tip_jar_info = ctx.accounts.tip_jar.to_account_info();
    let withdrawable_balance = tip_jar_info
        .lamports()
        .checked_sub(minimum_balance)
        .ok_or(ErrorCode::InsufficientFunds)?;

    require!(amount <= withdrawable_balance, ErrorCode::InsufficientFunds);

    **tip_jar_info.try_borrow_mut_lamports()? -= amount;
    **ctx
        .accounts
        .owner
        .to_account_info()
        .try_borrow_mut_lamports()? += amount;

    Ok(())
}
