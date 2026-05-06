use thiserror::Error;

#[derive(Error, Debug)]
pub enum VaultError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Cryptography error: {0}")]
    Crypto(String),
    #[error("Invalid container format")]
    InvalidFormat,
    #[error("Wrong password or corrupted data")]
    WrongPassword,
    #[error("Entry not found")]
    EntryNotFound,
    #[error("Container not mounted")]
    NotMounted,
    #[error("Serialization error: {0}")]
    Serialization(#[from] bincode::Error),
}