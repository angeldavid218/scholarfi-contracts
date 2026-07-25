use anchor_lang::prelude::*;

use crate::Initialize;

pub fn handler(ctx: Context<Initialize>) -> Result<()> {
    let config = &mut ctx.accounts.global_config;
    config.authority = ctx.accounts.authority.key();
    config.oracle = ctx.accounts.oracle.key();
    config.season_id = 1;
    config.paused = false;
    config.bump = ctx.bumps.global_config;
    Ok(())
}
