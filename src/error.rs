// src/error.rs
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid email")]
    InvalidEmail,
    // add more
}

pub type Result<T> = std::result::Result<T, Error>;
