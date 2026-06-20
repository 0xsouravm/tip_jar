use anchor_lang::prelude::*;
use crate::{state::TipJar, error::TipError};

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"tip_jar", owner.key().as_ref()],
        bump = tip_jar.bump,
        has_one = owner 
    )]
    pub tip_jar: Account<'info, TipJar>,
    
    #[account(mut)]
    pub owner: Signer<'info>,
}

pub fn handler(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let tip_jar = &mut ctx.accounts.tip_jar;
    
    let jar_balance = tip_jar.to_account_info().lamports();
    require!(jar_balance >= amount, TipError::InsufficientFunds);

    **tip_jar.to_account_info().try_borrow_mut_lamports()? -= amount;
    **ctx.accounts.owner.to_account_info().try_borrow_mut_lamports()? += amount;

    Ok(())
}
