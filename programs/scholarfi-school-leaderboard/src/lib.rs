pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use state::*;

declare_id!("9H5oUgPiu6AZKP6BTwSZ2z7gQSCg3d1Gxmk6q3ZSK9yF");

#[program]
pub mod scholarfi_school_leaderboard {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize::handler(ctx)
    }

    pub fn init_school(
        ctx: Context<InitSchool>,
        institution_id: u64,
        name_hash: [u8; 32],
    ) -> Result<()> {
        instructions::init_school::handler(ctx, institution_id, name_hash)
    }

    pub fn record_score(
        ctx: Context<RecordScore>,
        submission_hash: [u8; 32],
        points: u64,
        student: Pubkey,
    ) -> Result<()> {
        instructions::record_score::handler(ctx, submission_hash, points, student)
    }

    pub fn set_paused(ctx: Context<SetPaused>, paused: bool) -> Result<()> {
        instructions::set_paused::handler(ctx, paused)
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + GlobalConfig::INIT_SPACE,
        seeds = [CONFIG_SEED],
        bump
    )]
    pub global_config: Account<'info, GlobalConfig>,
    pub authority: Signer<'info>,
    /// CHECK: stored as the initial oracle pubkey; may equal authority.
    pub oracle: UncheckedAccount<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(institution_id: u64)]
pub struct InitSchool<'info> {
    #[account(
        seeds = [CONFIG_SEED],
        bump = global_config.bump,
    )]
    pub global_config: Account<'info, GlobalConfig>,
    #[account(
        init,
        payer = payer,
        space = 8 + SchoolBoard::INIT_SPACE,
        seeds = [SCHOOL_SEED, &institution_id.to_le_bytes()],
        bump
    )]
    pub school_board: Account<'info, SchoolBoard>,
    #[account(
        constraint = oracle.key() == global_config.oracle @ crate::error::ErrorCode::UnauthorizedOracle
    )]
    pub oracle: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(submission_hash: [u8; 32], points: u64, student: Pubkey)]
pub struct RecordScore<'info> {
    #[account(
        seeds = [CONFIG_SEED],
        bump = global_config.bump,
    )]
    pub global_config: Account<'info, GlobalConfig>,
    #[account(
        mut,
        seeds = [SCHOOL_SEED, &school_board.institution_id.to_le_bytes()],
        bump = school_board.bump,
    )]
    pub school_board: Account<'info, SchoolBoard>,
    #[account(
        init,
        payer = payer,
        space = 8 + ProcessedAchievement::INIT_SPACE,
        seeds = [PROCESSED_SEED, submission_hash.as_ref()],
        bump
    )]
    pub processed_achievement: Account<'info, ProcessedAchievement>,
    /// CHECK: PDA created on first score for this student; verified by seeds.
    #[account(
        mut,
        seeds = [STUDENT_SEED, school_board.key().as_ref(), student.as_ref()],
        bump
    )]
    pub student_score: UncheckedAccount<'info>,
    #[account(
        constraint = oracle.key() == global_config.oracle @ crate::error::ErrorCode::UnauthorizedOracle
    )]
    pub oracle: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetPaused<'info> {
    #[account(
        mut,
        seeds = [CONFIG_SEED],
        bump = global_config.bump,
        constraint = authority.key() == global_config.authority @ crate::error::ErrorCode::UnauthorizedAuthority
    )]
    pub global_config: Account<'info, GlobalConfig>,
    pub authority: Signer<'info>,
}
