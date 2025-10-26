use anchor_lang::prelude::*;

use crate::{error::Errors, state::User};

pub fn _increment(ctx: Context<Increment>) -> Result<()> {
    if ctx.accounts.user.to_account_info().data_is_empty() == true {
        return Err(error!(Errors::CountNotInitialized));
    }

    if ctx.accounts.user.user_authority != ctx.accounts.signer.key() {
        return Err(error!(Errors::UserNotAuthorized));
    }

    let user = &mut ctx.accounts.user;

    user.streak = user.streak.checked_add(1).expect("Failed to increment");

    msg!("Congralations for Showing up!");
    Ok(())
}

#[derive(Accounts)]
pub struct Increment<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(mut)]
    pub user: Account<'info, User>,
}
