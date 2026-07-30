use anchor_lang::prelude::*;

pub const CONFIG_SEED: &[u8] = b"config";
pub const SCHOOL_SEED: &[u8] = b"school";
pub const PROCESSED_SEED: &[u8] = b"processed";
pub const STUDENT_SEED: &[u8] = b"student";

/// Soft upper bound to catch accidental huge point credits.
pub const MAX_POINTS_PER_SCORE: u64 = u16::MAX as u64;
