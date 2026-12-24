#[derive(Debug, thiserror::Error)]
pub enum OptDmgError {
    #[error("too many combinations of candidates to try")]
    TooManyCombinations,
    #[error("too many types of candidates which do different things")]
    TooManyTypes,
    #[error("fit fails validation with any combination of candidates")]
    FitFailsValidation,
}
