use std::path::PathBuf;

pub type Result<T> = std::result::Result<T, Error>;

/// Errors that can occur in Nora
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// File already added to the index
    #[error("File `{0}` already added")]
    AlreadyAdded(PathBuf),

    /// Repository already initialized
    #[error("Repository already initialized at `{0}`")]
    AlreadyInitialized(PathBuf),

    /// Glob couldn't be built from the given pattern
    #[error("Glob error: {0}")]
    GlobSet(#[from] globset::Error),

    /// Path is ignored
    #[error("Path `{0}` is ignored")]
    Ignored(PathBuf),

    /// `std::io` IO error
    #[error("IO error: {0}")]
    IO(#[from] std::io::Error),

    /// JSON error from `serde_json`
    #[error("JSON error: {0}")]
    JSON(#[from] serde_json::Error),
}
