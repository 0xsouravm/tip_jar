pub mod constants;
pub mod error;
pub mod state;

use anchor_lang::prelude::*;
use state::TipJar;
use error::TipJarError;

declare_id!("7cf6rZq9y6aUYumD5fTSXRbFNQpCBSAhN6T9kFhYPq1R");

#[program]
pub mod tip_jar {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let tip_jar = &mut ctx.accounts.tip_jar;
        tip_jar.owner = ctx.accounts.owner.key();
        tip_jar.total_tips = 0;
        tip_jar.bump = ctx.bumps.tip_jar;
        Ok(())
    }

    pub fn tip(ctx: Context<Tip>, amount: u64) -> Result<()> {
        let cpi_accounts = anchor_lang::system_program::Transfer {
            from: ctx.accounts.tipper.to_account_info(),
            to: ctx.accounts.tip_jar.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(
            ctx.accounts.system_program.key(),
            cpi_accounts,
        );
        anchor_lang::system_program::transfer(cpi_ctx, amount)?;

        let tip_jar = &mut ctx.accounts.tip_jar;
        tip_jar.total_tips = tip_jar.total_tips
            .checked_add(amount)
            .ok_or(TipJarError::Overflow)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = TipJar::LEN,
        seeds = [b"tip_jar", owner.key().as_ref()],
        bump
    )]
    pub tip_jar: Account<'info, TipJar>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Tip<'info> {
    #[account(mut)]
    pub tipper: Signer<'info>,

    #[account(
        mut,
        seeds = [b"tip_jar", tip_jar.owner.as_ref()],
        bump = tip_jar.bump,
    )]
    pub tip_jar: Account<'info, TipJar>,

    pub system_program: Program<'info, System>,
}