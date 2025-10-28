//! GitHub sync service
//!
//! Provides bidirectional synchronization with GitHub repositories

pub mod sync;
pub mod github;

/// Result type for sync operations
pub type Result<T> = std::result::Result<T, Error>;

/// Error types for sync operations
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("GitHub API error: {0}")]
    GitHub(#[from] octocrab::Error),

    #[error("Git operation error: {0}")]
    Git(#[from] git_core::Error),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Sync conflict: {0}")]
    Conflict(String),
}
