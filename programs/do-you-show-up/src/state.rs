use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct User {
    #[max_len(50)]
    pub name: String,
    pub user_authority: Pubkey,
    pub streak: u64,
}
