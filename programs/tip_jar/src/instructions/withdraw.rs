use anchor_lang::prelude::*;
use crate::{error::ErrorCode, Tipjar, TIP_JAR_SEED};

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(mut, has_one = owner @ ErrorCode::Unauthorized, seeds = [TIP_JAR_SEED, owner.key().as_ref()], bump = tip_jar.bump)]
    pub tip_jar: Account<'info, Tipjar>,
}

//now the tip_jar;s owner -> the program so can directly change the fiels

pub fn handle_withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let tipjar_bal = ctx.accounts.tip_jar.to_account_info().lamports();
    let owner_bal = ctx.accounts.owner.to_account_info().lamports();

    // now our prog will change the fields directly. 
    // try_borrow_lamp() gives Ref<&mut u64> so to get u64 => **
    **ctx.accounts.tip_jar.to_account_info().try_borrow_mut_lamports()? = tipjar_bal.checked_sub(amount).ok_or(ErrorCode::InsufficientFunds)?;
    **ctx.accounts.owner.to_account_info().try_borrow_mut_lamports()? = owner_bal.checked_add(amount).ok_or(ErrorCode::ArithmeticOverflow)?;

    Ok(())
}