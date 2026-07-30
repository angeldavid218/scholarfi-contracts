use anchor_lang::prelude::*;

/// Singleton program config: who may admin vs who may publish scores.
#[account]
#[derive(InitSpace)]
pub struct GlobalConfig {
    pub authority: Pubkey,
    pub oracle: Pubkey,
    pub season_id: u64,
    pub paused: bool,
    pub bump: u8,
}

/// Aggregate on-chain standing for one institution (school).
#[account]
#[derive(InitSpace)]
pub struct SchoolBoard {
    pub institution_id: u64,
    pub name_hash: [u8; 32],
    pub total_points: u64,
    pub achievement_count: u64,
    pub season_id: u64,
    pub last_updated: i64,
    pub bump: u8,
}

/// Per-student aggregate under one school (outstanding-student ranking).
#[account]
#[derive(InitSpace)]
pub struct StudentScore {
    pub school: Pubkey,
    pub student: Pubkey,
    pub points: u64,
    pub contribution_count: u64,
    pub bump: u8,
}

/// Idempotency marker: one submission_hash → one score credit.
#[account]
#[derive(InitSpace)]
pub struct ProcessedAchievement {
    pub submission_hash: [u8; 32],
    pub school: Pubkey,
    pub student: Pubkey,
    pub points: u64,
    pub season_id: u64,
    pub bump: u8,
}
