pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;
use instructions::*;

// KEEP YOUR UNIQUE ID HERE
declare_id!("AwUtoUWiJD6NKWufgNH9EXeYVDDQpujrDyahrrfXZvGm");

#[program]
pub mod tip_jar {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize::handler(ctx)
    }

    pub fn tip(ctx: Context<Tip>, amount: u64) -> Result<()> {
        instructions::tip::handler(ctx, amount)
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        instructions::withdraw::handler(ctx, amount)
    }
}
