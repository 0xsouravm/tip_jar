use anchor_lang::prelude::*;

use crate::{
    constants::SEED,
    error::ErrorCode,
    state::TipJar,
};

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [
            SEED,
            owner.key().as_ref()
        ],
        bump = tip_jar.bump,
        has_one = owner
    )]
    pub tip_jar: Account<'info, TipJar>,

    #[account(mut)]
    pub owner: Signer<'info>,
}

pub fn handler(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let tip_jar = &ctx.accounts.tip_jar;
    let owner = &ctx.accounts.owner;


    let tip_jar_info = tip_jar.to_account_info();

    require!(
        tip_jar_info.lamports() >= amount,
        ErrorCode::InsufficientFunds
    );

    **tip_jar_info.try_borrow_mut_lamports()? -= amount;
    **owner.to_account_info().try_borrow_mut_lamports()? += amount;

    Ok(())
}