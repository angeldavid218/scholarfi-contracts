use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Program is paused")]
    Paused,
    #[msg("Signer is not the configured oracle")]
    UnauthorizedOracle,
    #[msg("Signer is not the configured authority")]
    UnauthorizedAuthority,
    #[msg("Points must be greater than zero and within the allowed maximum")]
    InvalidPoints,
    #[msg("School board season does not match the active global season")]
    SeasonMismatch,
}
