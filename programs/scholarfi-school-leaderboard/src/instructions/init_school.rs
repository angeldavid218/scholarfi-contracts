use anchor_lang::prelude::*;

use crate::error::ErrorCode;
use crate::InitSchool;

pub fn handler(
    ctx: Context<InitSchool>,
    institution_id: u64,
    name_hash: [u8; 32],
) -> Result<()> {
    require!(!ctx.accounts.global_config.paused, ErrorCode::Paused);

    let board = &mut ctx.accounts.school_board;
    board.institution_id = institution_id;
    board.name_hash = name_hash;
    board.total_points = 0;
    board.achievement_count = 0;
    board.season_id = ctx.accounts.global_config.season_id;
    board.last_updated = 0;
    board.bump = ctx.bumps.school_board;
    Ok(())
}
