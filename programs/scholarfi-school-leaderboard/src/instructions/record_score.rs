use anchor_lang::prelude::*;

use crate::constants::MAX_POINTS_PER_SCORE;
use crate::error::ErrorCode;
use crate::RecordScore;

pub fn handler(
    ctx: Context<RecordScore>,
    submission_hash: [u8; 32],
    points: u64,
    student: Pubkey,
) -> Result<()> {
    let config = &ctx.accounts.global_config;
    require!(!config.paused, ErrorCode::Paused);
    require!(
        points > 0 && points <= MAX_POINTS_PER_SCORE,
        ErrorCode::InvalidPoints
    );

    let school_key = ctx.accounts.school_board.key();
    let board = &mut ctx.accounts.school_board;
    require!(
        board.season_id == config.season_id,
        ErrorCode::SeasonMismatch
    );

    let clock = Clock::get()?;
    board.total_points = board
        .total_points
        .checked_add(points)
        .ok_or(ErrorCode::InvalidPoints)?;
    board.achievement_count = board
        .achievement_count
        .checked_add(1)
        .ok_or(ErrorCode::InvalidPoints)?;
    board.last_updated = clock.unix_timestamp;

    let processed = &mut ctx.accounts.processed_achievement;
    processed.submission_hash = submission_hash;
    processed.school = school_key;
    processed.student = student;
    processed.points = points;
    processed.season_id = config.season_id;
    processed.bump = ctx.bumps.processed_achievement;

    Ok(())
}
