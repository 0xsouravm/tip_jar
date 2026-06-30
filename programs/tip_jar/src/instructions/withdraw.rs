use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::TipJar;
use crate::constants::TIP_JAR_SEED;
use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        has_one = owner @ ErrorCode::Unauthorized,
        seeds = [TIP_JAR_SEED, owner.key().as_ref()],
        bump = tip_jar.bump
    )]
    pub tip_jar: Account<'info, TipJar>,

    pub system_program: Program<'info, System>,
}

pub(crate) fn handler(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    require!(amount > 0, ErrorCode::ZeroAmount);

    let minimum_balance = Rent::get()?.minimum_balance(TipJar::SPACE);
    let withdrawable = ctx
        .accounts
        .tip_jar
        .get_lamports()
        .checked_sub(minimum_balance)
        .ok_or(ErrorCode::InsufficientFunds)?;

    require!(amount <= withdrawable, ErrorCode::InsufficientFunds);

    let owner_key  = ctx.accounts.owner.key();
    let bump_bytes = [ctx.accounts.tip_jar.bump];

    let signer_seeds: &[&[&[u8]]] = &[
        &[
            TIP_JAR_SEED,       // b"tip_jar"
            owner_key.as_ref(), // 32-byte owner pubkey
            &bump_bytes,        // 1-byte canonical bump
        ]
    ];

    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.system_program.to_account_info().key(),
        system_program::Transfer {
            from: ctx.accounts.tip_jar.to_account_info(),
            to:   ctx.accounts.owner.to_account_info(),
        },
        signer_seeds,
    );
    system_program::transfer(cpi_ctx, amount)?;

    msg!(
        "Withdrew {} lamports to owner {}. Jar: {}.",
        amount,
        ctx.accounts.owner.key(),
        ctx.accounts.tip_jar.key()
    );

    Ok(())
}