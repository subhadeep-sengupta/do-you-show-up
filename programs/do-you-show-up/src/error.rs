use anchor_lang::prelude::*;

#[error_code]
pub enum Errors {
    #[msg("Count is not Initialized")]
    CountNotInitialized,

    #[msg("Count is already Initialized")]
    CountAlreadyInitialized,

    #[msg("User is not authorized")]
    UserNotAuthorized,
}
