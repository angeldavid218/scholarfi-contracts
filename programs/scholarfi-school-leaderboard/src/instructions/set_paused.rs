use anchor_lang::prelude::*;

use crate::SetPaused;

pub fn handler(ctx: Context<SetPaused>, paused: bool) -> Result<()> {
    ctx.accounts.global_config.paused = paused;
    Ok(())
}
