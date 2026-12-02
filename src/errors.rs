//! Centralized error types (roadmap M0-8).

use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum NovaError {
    AssetNotFound(String),
    Parse(String),
    InvalidState(String),
    Backend(String),
    Io(String),
}

impl fmt::Display for NovaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AssetNotFound(s) => write!(f, "asset not found: {s}"),
            Self::Parse(s) => write!(f, "parse error: {s}"),
            Self::InvalidState(s) => write!(f, "invalid state: {s}"),
            Self::Backend(s) => write!(f, "backend error: {s}"),
            Self::Io(s) => write!(f, "io error: {s}"),
        }
    }
}

impl std::error::Error for NovaError {}

impl From<std::io::Error> for NovaError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e.to_string())
    }
}

pub type NovaResult<T> = Result<T, NovaError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_nicely() {
        let e = NovaError::AssetNotFound("hero.png".into());
        assert!(e.to_string().contains("hero.png"));
    }
}
