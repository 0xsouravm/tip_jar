use anchor_lang::{prelude::*, solana_program::{program::invoke, system_instruction}, system_program::{Transfer, transfer}};
use crate::{TIP_JAR_SEED, Tipjar, error::ErrorCode, tip_jar};

#[derive(Accounts)]
pub struct Tip<'info> {
    #[account(mut)]
    pub tipper: Signer<'info>,
    #[account(mut, seeds = [TIP_JAR_SEED, tip_jar.owner.as_ref()], bump = tip_jar.bump)]
    pub tip_jar: Account<'info, Tipjar>,
    pub system_program: Program<'info, System>,
}

pub fn handle_tip(ctx: Context<Tip>, amount: u64) -> Result<()> {

    //cause owner of tipper;s wallet -> system prog o/w directly change the fields. 
    let cpi_acc = Transfer {
        from: ctx.accounts.tipper.to_account_info(),// it expects AccountInfo type
        to: ctx.accounts.tip_jar.to_account_info(),
        
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.system_program.key(), cpi_acc);
    transfer(cpi_ctx, amount)?;


    //just changing the acc's data the pda one 
    let tip_jar = &mut ctx.accounts.tip_jar;
    tip_jar.total_tips = tip_jar.total_tips.checked_add(amount).ok_or(ErrorCode::ArithmeticOverflow)?;
    Ok(())
}