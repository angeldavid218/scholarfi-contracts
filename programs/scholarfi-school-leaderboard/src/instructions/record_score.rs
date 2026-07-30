use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke_signed, system_instruction};

use crate::constants::MAX_POINTS_PER_SCORE;
use crate::error::ErrorCode;
use crate::state::StudentScore;
use crate::{RecordScore, STUDENT_SEED};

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

    let student_bump = ctx.bumps.student_score;
    let needs_init = ctx.accounts.student_score.data_is_empty();
    if needs_init {
        let space = 8 + StudentScore::INIT_SPACE;
        let lamports = Rent::get()?.minimum_balance(space);
        let school_key_bytes = school_key.to_bytes();
        let student_bytes = student.to_bytes();
        let seeds: &[&[u8]] = &[
            STUDENT_SEED,
            school_key_bytes.as_ref(),
            student_bytes.as_ref(),
            &[student_bump],
        ];
        invoke_signed(
            &system_instruction::create_account(
                ctx.accounts.payer.key,
                ctx.accounts.student_score.key,
                lamports,
                space as u64,
                ctx.program_id,
            ),
            &[
                ctx.accounts.payer.to_account_info(),
                ctx.accounts.student_score.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
            &[seeds],
        )?;
    }

    {
        let mut data = ctx.accounts.student_score.try_borrow_mut_data()?;
        let mut account = if needs_init {
            StudentScore {
                school: school_key,
                student,
                points: 0,
                contribution_count: 0,
                bump: student_bump,
            }
        } else {
            let mut slice: &[u8] = &data;
            StudentScore::try_deserialize(&mut slice)?
        };
        account.points = account
            .points
            .checked_add(points)
            .ok_or(ErrorCode::InvalidPoints)?;
        account.contribution_count = account
            .contribution_count
            .checked_add(1)
            .ok_or(ErrorCode::InvalidPoints)?;
        if needs_init {
            account.school = school_key;
            account.student = student;
            account.bump = student_bump;
        }
        let mut dst: &mut [u8] = &mut data;
        account.try_serialize(&mut dst)?;
    }

    let processed = &mut ctx.accounts.processed_achievement;
    processed.submission_hash = submission_hash;
    processed.school = school_key;
    processed.student = student;
    processed.points = points;
    processed.season_id = config.season_id;
    processed.bump = ctx.bumps.processed_achievement;

    Ok(())
}
