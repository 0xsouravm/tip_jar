use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;
use anchor_lang::solana_program::system_instruction;
use crate::error::TipJarError;
use crate::state::TipJar;

pub fn tip_handler(ctx: Context<Tip>, amount: u64) -> Result<()> {
    let tip_jar = &mut ctx.accounts.tip_jar;

    let ix = system_instruction::transfer(
        &ctx.accounts.tipper.key(),
        &ctx.accounts.tip_jar.key(),
        amount,
    );

    invoke(
        &ix,
        &[
            ctx.accounts.tipper.to_account_info(),
            ctx.accounts.tip_jar.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    tip_jar.total_tips = tip_jar
        .total_tips
        .checked_add(amount)
        .ok_or(TipJarError::Overflow)?;

    Ok(())
}

#[derive(Accounts)]
pub struct Tip<'info> {
    #[account(mut)]
    pub tipper: Signer<'info>,

    #[account(mut)]
    pub tip_jar: Account<'info, TipJar>,

    pub system_program: Program<'info, System>,
}