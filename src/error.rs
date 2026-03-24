use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Token '{0}' not found in input dictionary")]
    TokenNotFound(String),
    #[error("Type mismatch: expected {expected}, found {found}")]
    TypeMismatch {
        expected: String,
        found: String,
    },
    #[error("Rule row not evaluated")]
    RuleRowNotEvaluated,
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    #[error("Other error: {0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, Error>;
