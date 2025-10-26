use anchor_lang::prelude::*;

use crate::{error::Errors, state::User};

pub fn _initialize(ctx: Context<Initialize>) -> Result<()> {
    if !ctx.accounts.user.to_account_info().data_is_empty() {
        return Err(error!(Errors::CountAlreadyInitialized));
    }

    msg!("User is Initialized");

    ctx.accounts.user.streak = 0;

    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init,
        payer = signer,
        seeds = [signer.key().as_ref()],
        space = 8 + User::INIT_SPACE,
        bump
    )]
    pub user: Account<'info, User>,

    pub system_program: Program<'info, System>,
}
