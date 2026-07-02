use anchor_lang::prelude::*;
use crate::constants::TIP_JAR_SEED;
use crate::error::TipJarError;
use crate::state::TipJar;

pub fn withdraw_handler(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let tip_jar = &mut ctx.accounts.tip_jar;
    let owner = &ctx.accounts.owner;

    require!(tip_jar.owner == owner.key(), TipJarError::Unauthorized);

    let rent = Rent::get()?;
    let min_balance = rent.minimum_balance(TipJar::LEN);
    let current_balance = **tip_jar.to_account_info().lamports.borrow();

    let available_balance = current_balance.saturating_sub(min_balance);

    require!(available_balance >= amount, TipJarError::InsufficientFunds);

    **tip_jar.to_account_info().try_borrow_mut_lamports()? -= amount;
    **owner.to_account_info().try_borrow_mut_lamports()? += amount;

    Ok(())
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [TIP_JAR_SEED, owner.key().as_ref()],
        bump = tip_jar.bump
    )]
    pub tip_jar: Account<'info, TipJar>,
}