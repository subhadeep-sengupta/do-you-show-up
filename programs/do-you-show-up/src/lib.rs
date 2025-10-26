use anchor_lang::prelude::*;

declare_id!("4oZZ9YesANSgMbPUVo6kGdrG34BZVs68E6zzvZeVPzak");

pub mod error;
pub mod instructions;
pub mod state;

use instructions::*;

#[program]
pub mod do_you_show_up {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        _initialize(ctx)
    }
}
